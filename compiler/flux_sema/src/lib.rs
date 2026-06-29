pub mod error;
pub mod scope;
pub mod symbol;
pub mod resolver;

pub use error::SemanticError;
pub use resolver::Resolver;
pub use symbol::SymbolId;

#[cfg(test)]
mod tests;
