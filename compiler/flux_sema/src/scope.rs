use std::collections::HashMap;
use smol_str::SmolStr;

use crate::symbol::SymbolId;

#[derive(Debug, Clone)]
pub struct Scope {
    symbols: HashMap<SmolStr, SymbolId>,
}

impl Scope {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: SmolStr, id: SymbolId) -> Result<(), ()> {
        if self.symbols.contains_key(&name) {
            Err(())
        } else {
            self.symbols.insert(name, id);
            Ok(())
        }
    }

    pub fn resolve(&self, name: &SmolStr) -> Option<SymbolId> {
        self.symbols.get(name).copied()
    }
}

impl Default for Scope {
    fn default() -> Self {
        Self::new()
    }
}

pub struct ScopeStack {
    scopes: Vec<Scope>,
}

impl ScopeStack {
    pub fn new() -> Self {
        Self {
            scopes: vec![Scope::new()], // Global scope
        }
    }

    pub fn enter_scope(&mut self) {
        self.scopes.push(Scope::new());
    }

    pub fn exit_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn define(&mut self, name: SmolStr, id: SymbolId) -> Result<(), ()> {
        self.scopes.last_mut().unwrap().define(name, id)
    }

    pub fn resolve(&self, name: &SmolStr) -> Option<SymbolId> {
        for scope in self.scopes.iter().rev() {
            if let Some(id) = scope.resolve(name) {
                return Some(id);
            }
        }
        None
    }
}

impl Default for ScopeStack {
    fn default() -> Self {
        Self::new()
    }
}
