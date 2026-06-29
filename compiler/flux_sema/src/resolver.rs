use flux_ast::{
    Block, Expr, FnDecl, IdentExpr, Item, Stmt, StructDecl
};
use std::collections::HashMap;

use crate::{
    error::SemanticError,
    scope::ScopeStack,
    symbol::SymbolId,
};

pub struct Resolver {
    scopes: ScopeStack,
    pub errors: Vec<SemanticError>,
    pub resolutions: HashMap<flux_lexer::Span, SymbolId>, // Maps ident spans to symbol IDs
    /// Maps struct name -> ordered list of field names (index = field position)
    pub struct_defs: HashMap<String, Vec<String>>,
}

impl Resolver {
    pub fn new() -> Self {
        Self {
            scopes: ScopeStack::new(),
            errors: Vec::new(),
            resolutions: HashMap::new(),
            struct_defs: HashMap::new(),
        }
    }

    pub fn resolve(&mut self, items: &[Item]) {
        // First pass: define all top-level items so they can reference each other
        for item in items {
            self.define_item(item);
        }

        // Second pass: resolve bodies
        for item in items {
            self.resolve_item(item);
        }
    }

    fn define_item(&mut self, item: &Item) {
        match item {
            Item::Fn(f) => {
                let id = SymbolId::new();
                if self.scopes.define(f.name.clone(), id).is_err() {
                    self.errors.push(SemanticError::VariableAlreadyDeclared {
                        span: f.span, // Simplified
                        name: f.name.to_string(),
                    });
                }
            }
            Item::Struct(s) => {
                let id = SymbolId::new();
                if self.scopes.define(s.name.clone(), id).is_err() {
                    self.errors.push(SemanticError::VariableAlreadyDeclared {
                        span: s.span,
                        name: s.name.to_string(),
                    });
                }
                // Register field layout: name -> [field0, field1, ...]
                let fields: Vec<String> = s.fields.iter().map(|f| f.name.to_string()).collect();
                self.struct_defs.insert(s.name.to_string(), fields);
            }
            Item::Enum(e) => {
                let id = SymbolId::new();
                if self.scopes.define(e.name.clone(), id).is_err() {
                    self.errors.push(SemanticError::VariableAlreadyDeclared {
                        span: e.span,
                        name: e.name.to_string(),
                    });
                }
            }
            _ => {} // Other items not handled in this basic prototype
        }
    }

    fn resolve_item(&mut self, item: &Item) {
        match item {
            Item::Fn(f) => self.resolve_fn(f),
            Item::Struct(s) => self.resolve_struct(s),
            _ => {}
        }
    }

    fn resolve_fn(&mut self, f: &FnDecl) {
        self.scopes.enter_scope();

        for param in &f.params {
            let id = SymbolId::new();
            if self.scopes.define(param.name.clone(), id).is_err() {
                self.errors.push(SemanticError::VariableAlreadyDeclared {
                    span: param.span,
                    name: param.name.to_string(),
                });
            }
            self.resolutions.insert(param.span, id);
        }

        if let Some(body) = &f.body {
            self.resolve_block(body);
        }

        self.scopes.exit_scope();
    }

    fn resolve_struct(&mut self, _s: &StructDecl) {
        // Struct fields are in their own namespace (handled in type checking), 
        // but default initializers would need resolution here.
    }

    fn resolve_block(&mut self, block: &Block) {
        self.scopes.enter_scope();
        for stmt in &block.stmts {
            self.resolve_stmt(stmt);
        }
        self.scopes.exit_scope();
    }

    fn resolve_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Let(l) => {
                if let Some(init) = &l.initializer {
                    self.resolve_expr(init);
                }
                let id = SymbolId::new();
                if self.scopes.define(l.name.clone(), id).is_err() {
                    self.errors.push(SemanticError::VariableAlreadyDeclared {
                        span: l.span,
                        name: l.name.to_string(),
                    });
                } else {
                    self.resolutions.insert(l.span, id);
                }
            }
            Stmt::Expr(e) => self.resolve_expr(e),
            Stmt::Return(r) => {
                if let Some(val) = &r.value {
                    self.resolve_expr(val);
                }
            }
            Stmt::While(w) => {
                self.resolve_expr(&w.condition);
                self.resolve_block(&w.body);
            }
            Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }

    fn resolve_expr(&mut self, expr: &Expr) {
        match expr {
            Expr::Ident(i) => self.resolve_ident(i),
            Expr::Binary(b) => {
                self.resolve_expr(&b.lhs);
                self.resolve_expr(&b.rhs);
            }
            Expr::Unary(u) => self.resolve_expr(&u.expr),
            Expr::If(i) => {
                self.resolve_expr(&i.condition);
                self.resolve_block(&i.then_branch);
                if let Some(else_b) = &i.else_branch {
                    self.resolve_expr(else_b);
                }
            }
            Expr::Call(c) => {
                self.resolve_expr(&c.callee);
                for arg in &c.args {
                    self.resolve_expr(arg);
                }
            }

            Expr::Block(b) => self.resolve_block(&b.block),
            Expr::Assign(a) => {
                self.resolve_expr(&a.rhs);
                self.resolve_expr(&a.lhs); // In a real language, lhs needs to be checked if it's assignable
            }
            Expr::Struct(s) => {
                if let Some(id) = self.scopes.resolve(&s.name) {
                    self.resolutions.insert(s.span, id);
                } else {
                    self.errors.push(SemanticError::UndefinedVariable {
                        span: s.span,
                        name: s.name.to_string(),
                    });
                }
                for field in &s.fields {
                    self.resolve_expr(&field.value);
                }
            }
            Expr::FieldAccess(f) => {
                self.resolve_expr(&f.expr);
                // The field name itself is resolved during type checking
            }
            _ => {} // Literals don't need resolution
        }
    }

    fn resolve_ident(&mut self, ident: &IdentExpr) {
        if let Some(id) = self.scopes.resolve(&ident.name) {
            self.resolutions.insert(ident.span, id);
        } else {
            self.errors.push(SemanticError::UndefinedVariable {
                span: ident.span,
                name: ident.name.to_string(),
            });
        }
    }
}

impl Default for Resolver {
    fn default() -> Self {
        Self::new()
    }
}
