use std::collections::HashMap;
use flux_sema::SymbolId;
use crate::types::Type;

pub struct TypeEnv {
    types: HashMap<SymbolId, Type>,
}

impl TypeEnv {
    pub fn new() -> Self {
        Self {
            types: HashMap::new(),
        }
    }

    pub fn insert(&mut self, id: SymbolId, ty: Type) {
        self.types.insert(id, ty);
    }

    pub fn get(&self, id: SymbolId) -> Option<&Type> {
        self.types.get(&id)
    }
}

impl Default for TypeEnv {
    fn default() -> Self {
        Self::new()
    }
}
