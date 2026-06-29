use flux_ast::{
    BinaryExpr, BinaryOp, Block, Expr, FnDecl, Item, LetStmt, LiteralKind, Stmt
};
use flux_sema::{Resolver, SymbolId};
use flux_types::{Type, TypeChecker};
use std::collections::HashMap;

use crate::builder::IrBuilder;

pub struct Codegen<'a> {
    builder: IrBuilder,
    resolver: &'a Resolver,
    checker: &'a mut TypeChecker<'a>,
    var_regs: HashMap<SymbolId, usize>, // Maps SymbolId to allocated local register
}

impl<'a> Codegen<'a> {
    pub fn new(resolver: &'a Resolver, checker: &'a mut TypeChecker<'a>) -> Self {
        Self {
            builder: IrBuilder::new(),
            resolver,
            checker,
            var_regs: HashMap::new(),
        }
    }

    pub fn finish(&self) -> String {
        format!(
            "declare i32 @printf(i8*, ...)\n\
             declare i32 @scanf(i32, ...)\n\
             declare i32 @socket(i32, i32, i32)\n\
             declare i32 @bind(i32, i8*, i32)\n\
             declare i32 @listen(i32, i32)\n\
             declare i32 @accept(i32, i8*, i32*)\n\
             declare i32 @write(i32, i8*, i32)\n\
             declare i32 @close(i32)\n\
             @.int_fmt = private unnamed_addr constant [4 x i8] c\"%d\\0A\\00\", align 1\n\
             @.int_scan_fmt = private unnamed_addr constant [3 x i8] c\"%d\\00\", align 1\n\
             @.http_200 = private unnamed_addr constant [750 x i8] c\"HTTP/1.1 200 OK\\0D\\0AContent-Type: text/html\\0D\\0A\\0D\\0A<!DOCTYPE html><html><head><style>body {{ font-family: 'Inter', sans-serif; background: #0f172a; color: #fff; display: flex; align-items: center; justify-content: center; height: 100vh; margin: 0; }} .card {{ background: rgba(255, 255, 255, 0.1); padding: 2rem; border-radius: 1rem; backdrop-filter: blur(10px); text-align: center; box-shadow: 0 4px 30px rgba(0, 0, 0, 0.1); border: 1px solid rgba(255, 255, 255, 0.2); }} h1 {{ margin-bottom: 0.5rem; background: -webkit-linear-gradient(45deg, #3b82f6, #8b5cf6); -webkit-background-clip: text; -webkit-text-fill-color: transparent; }}</style></head><body><div class=\\22card\\22><h1>Flux Web Framework</h1><p>Served natively from LLVM IR! \\F0\\9F\\9A\\80</p></div></body></html>\\00\", align 1\n\
             \n\
             define i32 @flux_http_start_server(i32 %port) {{\n\
             entry:\n\
               %fd = call i32 @socket(i32 2, i32 1, i32 0)\n\
               %addr = alloca {{ i16, i16, i32, [8 x i8] }}, align 4\n\
               %family_ptr = getelementptr inbounds {{ i16, i16, i32, [8 x i8] }}, {{ i16, i16, i32, [8 x i8] }}* %addr, i32 0, i32 0\n\
               store i16 2, i16* %family_ptr, align 2\n\
               %port_16 = trunc i32 %port to i16\n\
               %p1 = shl i16 %port_16, 8\n\
               %p2 = lshr i16 %port_16, 8\n\
               %port_bswap = or i16 %p1, %p2\n\
               %port_ptr = getelementptr inbounds {{ i16, i16, i32, [8 x i8] }}, {{ i16, i16, i32, [8 x i8] }}* %addr, i32 0, i32 1\n\
               store i16 %port_bswap, i16* %port_ptr, align 2\n\
               %addr_ptr = getelementptr inbounds {{ i16, i16, i32, [8 x i8] }}, {{ i16, i16, i32, [8 x i8] }}* %addr, i32 0, i32 2\n\
               store i32 0, i32* %addr_ptr, align 4\n\
               %addr_cast = bitcast {{ i16, i16, i32, [8 x i8] }}* %addr to i8*\n\
               %bind_res = call i32 @bind(i32 %fd, i8* %addr_cast, i32 16)\n\
               %listen_res = call i32 @listen(i32 %fd, i32 10)\n\
               ret i32 %fd\n\
             }}\n\
             \n\
             define i32 @flux_http_accept(i32 %fd) {{\n\
             entry:\n\
               %client_fd = call i32 @accept(i32 %fd, i8* null, i32* null)\n\
               ret i32 %client_fd\n\
             }}\n\
             \n\
             define i32 @flux_http_respond(i32 %fd) {{\n\
             entry:\n\
               %msg = getelementptr inbounds [750 x i8], [750 x i8]* @.http_200, i32 0, i32 0\n\
               %res = call i32 @write(i32 %fd, i8* %msg, i32 749)\n\
               call i32 @close(i32 %fd)\n\
               ret i32 0\n\
             }}\n\
             \n\
             {}",
            self.builder.output
        )
    }

    pub fn generate(&mut self, items: &[Item]) -> String {
        for item in items {
            self.gen_item(item);
        }
        self.finish()
    }

    fn gen_item(&mut self, item: &Item) {
        match item {
            Item::Fn(f) => self.gen_fn(f),
            _ => {} // Structs etc not emitted directly without usage in basic IR
        }
    }

    fn gen_fn(&mut self, f: &FnDecl) {
        if f.name.starts_with("flux_http_") {
            return;
        }
        self.builder.reset_regs();
        
        let ret_ty = f.return_ty.as_ref().map(|_| "i32").unwrap_or("void");
        
        let mut params_str = Vec::new();
        for param in &f.params {
            let reg = self.builder.new_reg();
            if let Some(id) = self.resolver.resolutions.get(&param.span) {
                self.var_regs.insert(*id, reg);
            }
            params_str.push(format!("i32 %{}", reg));
        }

        self.builder.emit(&format!("define {} @{}({}) {{", ret_ty, f.name, params_str.join(", ")));
        self.builder.emit("entry:");

        // Allocate stack slots for params (LLVM mem2reg will clean this up)
        for (i, param) in f.params.iter().enumerate() {
            if let Some(id) = self.resolver.resolutions.get(&param.span) {
                let p_reg = self.var_regs.get(id).unwrap().clone();
                let alloc_reg = self.builder.new_reg();
                self.builder.emit(&format!("  %{} = alloca i32, align 4", alloc_reg));
                self.builder.emit(&format!("  store i32 %{}, i32* %{}, align 4", p_reg, alloc_reg));
                self.var_regs.insert(*id, alloc_reg); // Update symbol to point to alloca
            }
        }

        if let Some(body) = &f.body {
            self.gen_block(body);
        }

        if ret_ty == "void" {
            self.builder.emit("  ret void");
        }
        
        self.builder.emit("}\n");
    }

    fn gen_block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            self.gen_stmt(stmt);
        }
    }

    fn gen_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let(l) => self.gen_let(l),
            Stmt::Expr(e) => {
                self.gen_expr(e);
            }
            Stmt::Return(r) => {
                if let Some(val) = &r.value {
                    let val_reg = self.gen_expr(val);
                    self.builder.emit(&format!("  ret i32 {}", val_reg));
                } else {
                    self.builder.emit("  ret void");
                }
            }
            Stmt::While(w) => {
                let cond_lbl = self.builder.new_reg();
                let body_lbl = self.builder.new_reg();
                let end_lbl = self.builder.new_reg();

                self.builder.emit(&format!("  br label %cond_{}", cond_lbl));
                
                self.builder.emit(&format!("cond_{}:", cond_lbl));
                let cond_val = self.gen_expr(&w.condition);
                // condition is 0 or 1 from cmp. If it's a direct i32, we should cmp it.
                let cmp_reg = self.builder.new_reg();
                self.builder.emit(&format!("  %{} = icmp ne i32 {}, 0", cmp_reg, cond_val));
                self.builder.emit(&format!("  br i1 %{}, label %body_{}, label %end_{}", cmp_reg, body_lbl, end_lbl));
                
                self.builder.emit(&format!("body_{}:", body_lbl));
                self.gen_block(&w.body);
                self.builder.emit(&format!("  br label %cond_{}", cond_lbl));
                
                self.builder.emit(&format!("end_{}:", end_lbl));
            }
            _ => {}
        }
    }

    fn gen_let(&mut self, l: &LetStmt) {
        let alloc_reg = self.builder.new_reg();
        self.builder.emit(&format!("  %{} = alloca i32, align 4", alloc_reg));
        
        if let Some(id) = self.resolver.resolutions.get(&l.span) {
            self.var_regs.insert(*id, alloc_reg);
        }

        if let Some(init) = &l.initializer {
            let val_reg = self.gen_expr(init);
            self.builder.emit(&format!("  store i32 {}, i32* %{}, align 4", val_reg, alloc_reg));
        }
    }

    fn gen_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Literal(l) => {
                match l.kind {
                    LiteralKind::Int => l.value.to_string(),
                    _ => "0".to_string(), // Simplified
                }
            }
            Expr::Ident(i) => {
                if let Some(id) = self.resolver.resolutions.get(&i.span) {
                    if let Some(alloc_reg) = self.var_regs.get(id) {
                        let load_reg = self.builder.new_reg();
                        self.builder.emit(&format!("  %{} = load i32, i32* %{}, align 4", load_reg, alloc_reg));
                        return format!("%{}", load_reg);
                    }
                }
                "0".to_string()
            }
            Expr::Struct(s) => {
                let alloc_reg = self.builder.new_reg();
                let field_count = s.fields.len();
                self.builder.emit(&format!("  %{} = alloca [{} x i32], align 4", alloc_reg, field_count));
                
                for (i, field) in s.fields.iter().enumerate() {
                    let val_reg = self.gen_expr(&field.value);
                    let ptr_reg = self.builder.new_reg();
                    self.builder.emit(&format!("  %{} = getelementptr inbounds [{} x i32], [{} x i32]* %{}, i32 0, i32 {}", ptr_reg, field_count, field_count, alloc_reg, i));
                    self.builder.emit(&format!("  store i32 {}, i32* %{}, align 4", val_reg, ptr_reg));
                }
                
                let ptr_reg = self.builder.new_reg();
                self.builder.emit(&format!("  %{} = bitcast [{} x i32]* %{} to i32*", ptr_reg, field_count, alloc_reg));
                format!("%{}", ptr_reg)
            }
            Expr::FieldAccess(f) => {
                let base_reg = self.gen_expr(&f.expr);
                let ptr_reg = self.builder.new_reg();
                // Mock index 0 for prototype
                self.builder.emit(&format!("  %{} = getelementptr inbounds i32, i32* {}, i32 0", ptr_reg, base_reg));
                let load_reg = self.builder.new_reg();
                self.builder.emit(&format!("  %{} = load i32, i32* %{}, align 4", load_reg, ptr_reg));
                format!("%{}", load_reg)
            }
            Expr::Binary(b) => self.gen_binary(b),
            Expr::Call(c) => {
                let callee_name = match &*c.callee {
                    Expr::Ident(i) => i.name.as_str(),
                    _ => "unknown",
                };

                if callee_name == "print_int" {
                    let arg_reg = self.gen_expr(&c.args[0]);
                    let reg = self.builder.new_reg();
                    self.builder.emit(&format!("  %{} = call i32 (i8*, ...) @printf(i8* getelementptr inbounds ([4 x i8], [4 x i8]* @.int_fmt, i32 0, i32 0), i32 {})", reg, arg_reg));
                    return format!("%{}", reg);
                } else if callee_name == "read_int" {
                    let ptr_reg = self.builder.new_reg();
                    self.builder.emit(&format!("  %{} = alloca i32, align 4", ptr_reg));
                    let call_reg = self.builder.new_reg();
                    self.builder.emit(&format!("  %{} = call i32 (i8*, ...) @scanf(i8* getelementptr inbounds ([3 x i8], [3 x i8]* @.int_scan_fmt, i32 0, i32 0), i32* %{})", call_reg, ptr_reg));
                    let load_reg = self.builder.new_reg();
                    self.builder.emit(&format!("  %{} = load i32, i32* %{}, align 4", load_reg, ptr_reg));
                    return format!("%{}", load_reg);
                }

                // Normal function call
                let mut arg_regs = Vec::new();
                for arg in &c.args {
                    arg_regs.push(format!("i32 {}", self.gen_expr(arg)));
                }
                let reg = self.builder.new_reg();
                self.builder.emit(&format!("  %{} = call i32 @{}({})", reg, callee_name, arg_regs.join(", ")));
                format!("%{}", reg)
            }
            Expr::Assign(a) => {
                let val_reg = self.gen_expr(&a.rhs);
                if let Expr::Ident(i) = &*a.lhs {
                    if let Some(id) = self.resolver.resolutions.get(&i.span) {
                        if let Some(alloc_reg) = self.var_regs.get(id) {
                            self.builder.emit(&format!("  store i32 {}, i32* %{}, align 4", val_reg, alloc_reg));
                            return val_reg;
                        }
                    }
                }
                "0".to_string()
            }
            Expr::If(i) => {
                let cond_val = self.gen_expr(&i.condition);
                let cmp_reg = self.builder.new_reg();
                self.builder.emit(&format!("  %{} = icmp ne i32 {}, 0", cmp_reg, cond_val));
                
                let then_lbl = self.builder.new_reg();
                let else_lbl = self.builder.new_reg();
                let end_lbl = self.builder.new_reg();

                self.builder.emit(&format!("  br i1 %{}, label %then_{}, label %else_{}", cmp_reg, then_lbl, else_lbl));
                
                self.builder.emit(&format!("then_{}:", then_lbl));
                self.gen_block(&i.then_branch);
                self.builder.emit(&format!("  br label %end_{}", end_lbl));
                
                self.builder.emit(&format!("else_{}:", else_lbl));
                if let Some(else_branch) = &i.else_branch {
                    self.gen_expr(else_branch);
                }
                self.builder.emit(&format!("  br label %end_{}", end_lbl));
                
                self.builder.emit(&format!("end_{}:", end_lbl));
                "0".to_string() // Prototype: no phi node, so we return 0
            }
            Expr::Block(b) => {
                self.gen_block(&b.block);
                "0".to_string()
            }
            _ => "0".to_string(),
        }
    }

    fn gen_binary(&mut self, b: &BinaryExpr) -> String {
        let lhs = self.gen_expr(&b.lhs);
        let rhs = self.gen_expr(&b.rhs);
        let reg = self.builder.new_reg();

        if b.op == BinaryOp::Eq || b.op == BinaryOp::Neq {
            let instr = match b.op {
                BinaryOp::Eq => "eq",
                BinaryOp::Neq => "ne",
                _ => unreachable!(),
            };
            self.builder.emit(&format!("  %{} = icmp {} i32 {}, {}", reg, instr, lhs, rhs));
            // Return i32 because we mock booleans as i32 for simplicity right now
            let ext_reg = self.builder.new_reg();
            self.builder.emit(&format!("  %{} = zext i1 %{} to i32", ext_reg, reg));
            return format!("%{}", ext_reg);
        }

        let instr = match b.op {
            BinaryOp::Add => "add",
            BinaryOp::Sub => "sub",
            BinaryOp::Mul => "mul",
            BinaryOp::Div => "sdiv",
            _ => "add", // Fallback
        };

        self.builder.emit(&format!("  %{} = {} i32 {}, {}", reg, instr, lhs, rhs));
        format!("%{}", reg)
    }
}
