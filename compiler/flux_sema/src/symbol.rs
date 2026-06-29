use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SymbolId(pub usize);

impl SymbolId {
    pub fn new() -> Self {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(1);
        SymbolId(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

impl Default for SymbolId {
    fn default() -> Self {
        Self::new()
    }
}
