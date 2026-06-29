use std::collections::HashMap;
use std::io;
use std::fs;

use flux_ast::item::{Item, FnDecl, Block};
use flux_ast::stmt::Stmt;
use flux_ast::expr::{Expr, BinaryOp, LiteralKind};
use flux_sema::Resolver;

/// Flux runtime value — like Python's internal object model.
/// Every expression evaluates to a Value.
#[derive(Debug, Clone)]
pub enum Value {
    Int(i32),
    Str(String),
    Struct {
        name: String,
        fields: HashMap<String, Value>,
    },
    None,
}

impl Value {
    pub fn as_int(&self) -> i32 {
        match self {
            Value::Int(n) => *n,
            _ => 0,
        }
    }

    pub fn as_str(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            Value::Int(n) => n.to_string(),
            Value::None => "None".to_string(),
            Value::Struct { name, .. } => format!("<{}>", name),
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Int(n) => *n != 0,
            Value::Str(s) => !s.is_empty(),
            Value::None => false,
            Value::Struct { .. } => true,
        }
    }
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Int(n) => write!(f, "{}", n),
            Value::Str(s) => write!(f, "{}", s),
            Value::Struct { name, fields } => {
                write!(f, "{} {{ ", name)?;
                let mut first = true;
                for (k, v) in fields {
                    if !first { write!(f, ", ")?; }
                    write!(f, "{}: {}", k, v)?;
                    first = false;
                }
                write!(f, " }}")
            }
            Value::None => write!(f, "None"),
        }
    }
}

pub struct Interpreter<'a> {
    resolver: &'a Resolver,
    env: Vec<HashMap<String, Value>>,
    functions: HashMap<String, &'a FnDecl>,
}

impl<'a> Interpreter<'a> {
    pub fn new(resolver: &'a Resolver) -> Self {
        Self {
            resolver,
            env: vec![HashMap::new()],
            functions: HashMap::new(),
        }
    }

    fn push_scope(&mut self) {
        self.env.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.env.pop();
    }

    fn set_var(&mut self, name: &str, val: Value) {
        if let Some(scope) = self.env.last_mut() {
            scope.insert(name.to_string(), val);
        }
    }

    fn get_var(&self, name: &str) -> Value {
        for scope in self.env.iter().rev() {
            if let Some(val) = scope.get(name) {
                return val.clone();
            }
        }
        Value::None
    }

    fn update_var(&mut self, name: &str, val: Value) {
        for scope in self.env.iter_mut().rev() {
            if scope.contains_key(name) {
                scope.insert(name.to_string(), val);
                return;
            }
        }
        self.set_var(name, val);
    }

    pub fn run(&mut self, items: &'a [Item]) -> i32 {
        for item in items {
            if let Item::Fn(f) = item {
                self.functions.insert(f.name.to_string(), f);
            }
        }

        if let Some(main_fn) = self.functions.get("main") {
            if let Some(body) = &main_fn.body {
                let result = self.eval_block(body);
                return result.as_int();
            }
            return 0;
        } else {
            eprintln!("Error: No main() function found.");
            return 1;
        }
    }

    // =========================================================
    // Built-in functions — the Flux standard library runtime
    // =========================================================
    fn call_builtin(&mut self, name: &str, args: &[flux_ast::expr::Expr]) -> Option<Value> {
        match name {
            // --- I/O ---
            "print" | "print_int" => {
                if !args.is_empty() {
                    let val = self.eval_expr(&args[0]);
                    println!("{}", val);
                } else {
                    println!();
                }
                Some(Value::None)
            }
            "read_int" => {
                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();
                Some(Value::Int(input.trim().parse::<i32>().unwrap_or(0)))
            }
            "read_line" => {
                let mut input = String::new();
                io::stdin().read_line(&mut input).unwrap();
                Some(Value::Str(input.trim().to_string()))
            }

            // --- String operations ---
            "str" => {
                if !args.is_empty() {
                    let val = self.eval_expr(&args[0]);
                    Some(Value::Str(val.as_str()))
                } else {
                    Some(Value::Str(String::new()))
                }
            }
            "len" => {
                if !args.is_empty() {
                    let val = self.eval_expr(&args[0]);
                    match val {
                        Value::Str(s) => Some(Value::Int(s.len() as i32)),
                        _ => Some(Value::Int(0)),
                    }
                } else {
                    Some(Value::Int(0))
                }
            }

            // --- System monitoring builtins (Linux /proc) ---
            "sys_hostname" => {
                let hostname = fs::read_to_string("/etc/hostname")
                    .unwrap_or_else(|_| "unknown".to_string())
                    .trim().to_string();
                Some(Value::Str(hostname))
            }
            "sys_uptime" => {
                // Returns uptime in seconds
                let content = fs::read_to_string("/proc/uptime")
                    .unwrap_or_else(|_| "0".to_string());
                let secs: f64 = content.split_whitespace().next()
                    .unwrap_or("0").parse().unwrap_or(0.0);
                Some(Value::Int(secs as i32))
            }
            "sys_mem_total" => {
                Some(Value::Int(Self::read_meminfo("MemTotal")))
            }
            "sys_mem_free" => {
                Some(Value::Int(Self::read_meminfo("MemFree")))
            }
            "sys_mem_available" => {
                Some(Value::Int(Self::read_meminfo("MemAvailable")))
            }
            "sys_mem_used" => {
                let total = Self::read_meminfo("MemTotal");
                let available = Self::read_meminfo("MemAvailable");
                Some(Value::Int(total - available))
            }
            "sys_swap_total" => {
                Some(Value::Int(Self::read_meminfo("SwapTotal")))
            }
            "sys_swap_free" => {
                Some(Value::Int(Self::read_meminfo("SwapFree")))
            }
            "sys_cpu_count" => {
                let content = fs::read_to_string("/proc/cpuinfo")
                    .unwrap_or_default();
                let count = content.lines()
                    .filter(|l| l.starts_with("processor"))
                    .count();
                Some(Value::Int(count as i32))
            }
            "sys_cpu_model" => {
                let content = fs::read_to_string("/proc/cpuinfo")
                    .unwrap_or_default();
                let model = content.lines()
                    .find(|l| l.starts_with("model name"))
                    .and_then(|l| l.split(':').nth(1))
                    .unwrap_or("Unknown CPU")
                    .trim().to_string();
                Some(Value::Str(model))
            }
            "sys_load_avg" => {
                // Returns 1-min load average * 100 (as integer percentage)
                let content = fs::read_to_string("/proc/loadavg")
                    .unwrap_or_else(|_| "0".to_string());
                let load: f64 = content.split_whitespace().next()
                    .unwrap_or("0").parse().unwrap_or(0.0);
                Some(Value::Int((load * 100.0) as i32))
            }
            "sys_process_count" => {
                let count = fs::read_dir("/proc")
                    .map(|entries| entries
                        .filter_map(|e| e.ok())
                        .filter(|e| e.file_name().to_str()
                            .map(|n| n.chars().all(|c| c.is_ascii_digit()))
                            .unwrap_or(false))
                        .count())
                    .unwrap_or(0);
                Some(Value::Int(count as i32))
            }
            "sys_kernel" => {
                let version = fs::read_to_string("/proc/version")
                    .unwrap_or_else(|_| "Unknown".to_string());
                // Extract just "Linux X.Y.Z"
                let short: String = version.split_whitespace().take(3).collect::<Vec<_>>().join(" ");
                Some(Value::Str(short))
            }
            "sys_disk_total" => {
                // Returns disk total in MB using statvfs-like info
                Self::disk_info_mb(true)
            }
            "sys_disk_free" => {
                Self::disk_info_mb(false)
            }

            // --- Utility ---
            "sleep" => {
                if !args.is_empty() {
                    let ms = self.eval_expr(&args[0]).as_int();
                    std::thread::sleep(std::time::Duration::from_millis(ms as u64));
                }
                Some(Value::None)
            }
            "clear" => {
                print!("\x1B[2J\x1B[H");
                Some(Value::None)
            }
            "exit" => {
                let code = if !args.is_empty() {
                    self.eval_expr(&args[0]).as_int()
                } else {
                    0
                };
                std::process::exit(code);
            }

            _ => Option::None, // Not a builtin
        }
    }

    /// Read a value from /proc/meminfo (returns KB)
    fn read_meminfo(key: &str) -> i32 {
        let content = fs::read_to_string("/proc/meminfo").unwrap_or_default();
        for line in content.lines() {
            if line.starts_with(key) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    return parts[1].parse::<i32>().unwrap_or(0);
                }
            }
        }
        0
    }

    /// Get disk info in MB
    fn disk_info_mb(total: bool) -> Option<Value> {
        // Use /proc/mounts + statfs would be ideal, but we'll parse `df` output
        // For simplicity, read from statvfs via a simple approach
        let output = std::process::Command::new("df")
            .arg("/")
            .arg("--output=size,avail")
            .arg("--block-size=1M")
            .output();
        match output {
            Ok(o) => {
                let text = String::from_utf8_lossy(&o.stdout);
                let line = text.lines().nth(1).unwrap_or("0 0");
                let parts: Vec<&str> = line.split_whitespace().collect();
                if total {
                    Some(Value::Int(parts.first().unwrap_or(&"0").parse().unwrap_or(0)))
                } else {
                    Some(Value::Int(parts.get(1).unwrap_or(&"0").parse().unwrap_or(0)))
                }
            }
            Err(_) => Some(Value::Int(0)),
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Value {
        match expr {
            Expr::Literal(l) => {
                match l.kind {
                    LiteralKind::Int => Value::Int(l.value.parse::<i32>().unwrap_or(0)),
                    LiteralKind::Bool => {
                        Value::Int(if l.value == "true" { 1 } else { 0 })
                    }
                    LiteralKind::String => {
                        // Strip surrounding quotes if present
                        let s = l.value.as_str();
                        let trimmed = if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
                            &s[1..s.len()-1]
                        } else {
                            s
                        };
                        Value::Str(trimmed.to_string())
                    }
                    _ => Value::None,
                }
            }

            Expr::Ident(i) => {
                self.get_var(i.name.as_str())
            }

            Expr::Binary(b) => {
                // Check if it's string concatenation
                let left_val = self.eval_expr(&b.lhs);
                let right_val = self.eval_expr(&b.rhs);

                match (&left_val, &b.op) {
                    (Value::Str(_), BinaryOp::Add) => {
                        // String concatenation
                        Value::Str(format!("{}{}", left_val.as_str(), right_val.as_str()))
                    }
                    _ => {
                        let left = left_val.as_int();
                        let right = right_val.as_int();
                        let result = match b.op {
                            BinaryOp::Add => left + right,
                            BinaryOp::Sub => left - right,
                            BinaryOp::Mul => left * right,
                            BinaryOp::Div => if right != 0 { left / right } else { 0 },
                            BinaryOp::Rem => if right != 0 { left % right } else { 0 },
                            BinaryOp::Eq => if left == right { 1 } else { 0 },
                            BinaryOp::Neq => if left != right { 1 } else { 0 },
                            BinaryOp::Lt => if left < right { 1 } else { 0 },
                            BinaryOp::Gt => if left > right { 1 } else { 0 },
                            BinaryOp::LtEq => if left <= right { 1 } else { 0 },
                            BinaryOp::GtEq => if left >= right { 1 } else { 0 },
                            BinaryOp::And => if left != 0 && right != 0 { 1 } else { 0 },
                            BinaryOp::Or => if left != 0 || right != 0 { 1 } else { 0 },
                            _ => 0,
                        };
                        Value::Int(result)
                    }
                }
            }

            Expr::Assign(a) => {
                let val = self.eval_expr(&a.rhs);
                if let Expr::Ident(ref i) = *a.lhs {
                    self.update_var(i.name.as_str(), val.clone());
                }
                val
            }

            Expr::Block(b) => {
                self.eval_block(&b.block)
            }

            Expr::If(i) => {
                let cond = self.eval_expr(&i.condition);
                if cond.is_truthy() {
                    self.eval_block(&i.then_branch)
                } else if let Some(else_branch) = &i.else_branch {
                    self.eval_expr(else_branch)
                } else {
                    Value::None
                }
            }

            Expr::Struct(s) => {
                let mut fields = HashMap::new();
                for field in &s.fields {
                    let val = self.eval_expr(&field.value);
                    fields.insert(field.name.to_string(), val);
                }
                Value::Struct {
                    name: s.name.to_string(),
                    fields,
                }
            }

            Expr::FieldAccess(f) => {
                let base = self.eval_expr(&f.expr);
                match base {
                    Value::Struct { fields, .. } => {
                        fields.get(f.field.as_str()).cloned().unwrap_or(Value::None)
                    }
                    _ => {
                        eprintln!("Error: Cannot access field '{}' on {:?}", f.field, base);
                        Value::None
                    }
                }
            }

            Expr::Call(c) => {
                if let Expr::Ident(ref i) = *c.callee {
                    let name = i.name.to_string();

                    // Try built-in first
                    if let Some(result) = self.call_builtin(&name, &c.args) {
                        return result;
                    }

                    // Skip native HTTP calls
                    if name.starts_with("flux_http_") || name == "start_server" {
                        println!("[Interpreter] Skipping native call: {}", name);
                        return Value::Int(0);
                    }

                    // Evaluate arguments
                    let mut evaluated_args: Vec<Value> = Vec::new();
                    for arg_expr in &c.args {
                        evaluated_args.push(self.eval_expr(arg_expr));
                    }

                    // User-defined function call
                    if let Some(func) = self.functions.get(name.as_str()).cloned() {
                        self.push_scope();

                        for (idx, param) in func.params.iter().enumerate() {
                            if idx < evaluated_args.len() {
                                self.set_var(param.name.as_str(), evaluated_args[idx].clone());
                            }
                        }

                        let result = if let Some(body) = &func.body {
                            self.eval_block(body)
                        } else {
                            Value::None
                        };

                        self.pop_scope();
                        return result;
                    }

                    eprintln!("Error: Undefined function '{}'", name);
                }
                Value::None
            }

            _ => Value::None,
        }
    }

    fn eval_block(&mut self, block: &Block) -> Value {
        let mut last_val = Value::None;
        for stmt in &block.stmts {
            match stmt {
                Stmt::Expr(e) => {
                    last_val = self.eval_expr(e);
                }
                Stmt::Let(l) => {
                    let val = if let Some(init) = &l.initializer {
                        self.eval_expr(init)
                    } else {
                        Value::None
                    };
                    self.set_var(l.name.as_str(), val.clone());
                    last_val = val;
                }
                Stmt::While(w) => {
                    while self.eval_expr(&w.condition).is_truthy() {
                        last_val = self.eval_block(&w.body);
                    }
                }
                Stmt::Return(r) => {
                    if let Some(val) = &r.value {
                        return self.eval_expr(val);
                    }
                    return Value::None;
                }
                _ => {}
            }
        }
        last_val
    }
}
