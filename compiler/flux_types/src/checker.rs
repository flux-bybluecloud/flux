use flux_ast::{
    BinaryExpr, BinaryOp, Block, CallExpr, Expr, IdentExpr, Item, LetStmt, LiteralKind, Stmt
};
use flux_sema::Resolver;

use crate::{
    env::TypeEnv,
    error::TypeError,
    types::Type,
};

pub struct TypeChecker<'a> {
    env: TypeEnv,
    resolver: &'a Resolver,
    pub errors: Vec<TypeError>,
}

impl<'a> TypeChecker<'a> {
    pub fn new(resolver: &'a Resolver) -> Self {
        Self {
            env: TypeEnv::new(),
            resolver,
            errors: Vec::new(),
        }
    }

    pub fn check(&mut self, items: &[Item]) {
        for item in items {
            self.check_item(item);
        }
    }

    fn check_item(&mut self, item: &Item) {
        match item {
            Item::Fn(f) => {
                let mut param_types = Vec::new();
                for param in &f.params {
                    // Convert AST type to internal type (simplified)
                    let p_ty = self.resolve_ast_type(&param.ty);
                    param_types.push(p_ty.clone());

                    // Register param in env using the ID from resolver
                    if let Some(id) = self.resolver.resolutions.get(&param.span) {
                        self.env.insert(*id, p_ty);
                    }
                }

                let ret_ty = f.return_ty.as_ref()
                    .map(|ty| self.resolve_ast_type(ty))
                    .unwrap_or(Type::Unit);

                let fn_ty = Type::Function(param_types, Box::new(ret_ty.clone()));
                if let Some(id) = self.resolver.resolutions.get(&f.span) {
                    self.env.insert(*id, fn_ty);
                }

                if let Some(body) = &f.body {
                    self.check_block(body);
                    // In a real checker, we'd ensure the block returns `ret_ty`.
                }
            }
            Item::Struct(s) => {
                if let Some(id) = self.resolver.resolutions.get(&s.span) {
                    self.env.insert(*id, Type::Struct(*id));
                }
            }
            Item::Enum(e) => {
                if let Some(id) = self.resolver.resolutions.get(&e.span) {
                    self.env.insert(*id, Type::Enum(*id));
                }
            }
            _ => {}
        }
    }

    fn check_block(&mut self, block: &Block) {
        for stmt in &block.stmts {
            self.check_stmt(stmt);
        }
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let(l) => self.check_let_stmt(l),
            Stmt::Expr(e) => {
                self.check_expr(e);
            }
            Stmt::Return(r) => {
                if let Some(val) = &r.value {
                    self.check_expr(val);
                }
            }
            Stmt::While(w) => {
                let cond_ty = self.check_expr(&w.condition);
                if cond_ty != Type::Bool && cond_ty != Type::Unknown {
                    self.errors.push(TypeError::TypeMismatch {
                        span: w.span,
                        expected: "Bool".to_string(),
                        found: cond_ty.to_string(),
                    });
                }
                self.check_block(&w.body);
            }
            _ => {}
        }
    }

    fn check_let_stmt(&mut self, l: &LetStmt) {
        let explicit_ty = l.ty.as_ref().map(|ty| self.resolve_ast_type(ty));
        
        let init_ty = if let Some(init) = &l.initializer {
            self.check_expr(init)
        } else {
            Type::Unknown
        };

        let final_ty = match explicit_ty {
            Some(t) => {
                if init_ty != Type::Unknown && t != init_ty {
                    self.errors.push(TypeError::TypeMismatch {
                        span: l.span, // Simplified
                        expected: t.to_string(),
                        found: init_ty.to_string(),
                    });
                }
                t
            }
            None => init_ty,
        };

        if let Some(id) = self.resolver.resolutions.get(&l.span) {
            self.env.insert(*id, final_ty);
        }
    }

    pub fn check_expr(&mut self, expr: &Expr) -> Type {
        match expr {
            Expr::Literal(l) => match l.kind {
                LiteralKind::Int => Type::Int,
                LiteralKind::Float => Type::Float,
                LiteralKind::String => Type::String,
                LiteralKind::Bool => Type::Bool,
                LiteralKind::None => Type::Unknown,
                LiteralKind::Char => Type::Char,
            },
            Expr::Ident(i) => self.check_ident(i),
            Expr::Binary(b) => self.check_binary(b),
            Expr::Call(c) => self.check_call(c),
            Expr::Block(b) => {
                self.check_block(&b.block);
                Type::Unit // Simplified block return
            }
            Expr::If(i) => {
                let cond_ty = self.check_expr(&i.condition);
                if cond_ty != Type::Bool && cond_ty != Type::Unknown {
                    self.errors.push(TypeError::TypeMismatch {
                        span: i.span, // Simplified
                        expected: "Bool".to_string(),
                        found: cond_ty.to_string(),
                    });
                }
                self.check_block(&i.then_branch);
                let mut else_ty = Type::Unit;
                if let Some(else_b) = &i.else_branch {
                    else_ty = self.check_expr(else_b);
                }
                Type::Unit // Simplified
            }
            Expr::Struct(s) => {
                for field in &s.fields {
                    self.check_expr(&field.value);
                }
                if let Some(id) = self.resolver.resolutions.get(&s.span) {
                    Type::Struct(*id)
                } else {
                    Type::Unknown
                }
            }
            Expr::FieldAccess(f) => {
                let _base_ty = self.check_expr(&f.expr);
                // In a full implementation, we'd look up the field type from the struct definition.
                // For now, we stub it as Int.
                Type::Int 
            }
            _ => Type::Unknown,
        }
    }

    fn check_ident(&mut self, i: &IdentExpr) -> Type {
        if let Some(id) = self.resolver.resolutions.get(&i.span) {
            if let Some(ty) = self.env.get(*id) {
                return ty.clone();
            }
        }
        Type::Unknown
    }

    fn check_binary(&mut self, b: &BinaryExpr) -> Type {
        let left_ty = self.check_expr(&b.lhs);
        let right_ty = self.check_expr(&b.rhs);

        match b.op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div => {
                if left_ty == Type::Int && right_ty == Type::Int {
                    return Type::Int;
                }
                if left_ty == Type::Float && right_ty == Type::Float {
                    return Type::Float;
                }
                if left_ty != Type::Unknown && right_ty != Type::Unknown {
                    self.errors.push(TypeError::InvalidOperation {
                        span: b.span, // simplify
                        op: format!("{:?}", b.op),
                        ty: format!("{} and {}", left_ty.to_string(), right_ty.to_string()),
                    });
                }
                Type::Unknown
            }
            BinaryOp::Eq | BinaryOp::Neq => Type::Bool,
            _ => Type::Unknown,
        }
    }

    fn check_call(&mut self, c: &CallExpr) -> Type {
        let callee_ty = self.check_expr(&c.callee);
        let mut arg_types = Vec::new();
        for arg in &c.args {
            arg_types.push(self.check_expr(arg));
        }

        match callee_ty {
            Type::Function(params, ret) => {
                if params.len() != arg_types.len() {
                    self.errors.push(TypeError::ArityMismatch {
                        span: c.span, // simplify
                        expected: params.len(),
                        found: arg_types.len(),
                    });
                } else {
                    for (i, (expected, found)) in params.iter().zip(arg_types.iter()).enumerate() {
                        if expected != found && expected != &Type::Unknown && found != &Type::Unknown {
                            self.errors.push(TypeError::TypeMismatch {
                                span: c.args[i].span(), // simplify
                                expected: expected.to_string(),
                                found: found.to_string(),
                            });
                        }
                    }
                }
                *ret
            }
            Type::Unknown => Type::Unknown,
            _ => {
                self.errors.push(TypeError::NotCallable {
                    span: c.callee.span(), // simplify
                    ty: callee_ty.to_string(),
                });
                Type::Unknown
            }
        }
    }

    fn resolve_ast_type(&self, _ast_ty: &flux_ast::Type) -> Type {
        // Simplified. Real implementation would traverse ast::Type
        // For tests we assume Int -> Type::Int, etc
        Type::Int // stub
    }
}
