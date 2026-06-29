pub mod checker;
pub mod env;
pub mod error;
pub mod types;

pub use checker::TypeChecker;
pub use error::TypeError;
pub use types::Type;

#[cfg(test)]
mod tests;
