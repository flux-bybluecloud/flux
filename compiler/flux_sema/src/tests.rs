use flux_parser::Parser;
use crate::{Resolver, error::SemanticError};

#[test]
fn test_valid_resolution() {
    let source = "
    fn add(a: Int, b: Int) -> Int {
        let sum = a + b
        return sum
    }
    ";
    let mut parser = Parser::new(source);
    let items = parser.parse_file();
    assert!(parser.errors.is_empty());

    let mut resolver = Resolver::new();
    resolver.resolve(&items);
    assert!(resolver.errors.is_empty());
}

#[test]
fn test_undefined_variable() {
    let source = "
    fn main() {
        let x = y + 1
    }
    ";
    let mut parser = Parser::new(source);
    let items = parser.parse_file();

    let mut resolver = Resolver::new();
    resolver.resolve(&items);
    
    assert_eq!(resolver.errors.len(), 1);
    match &resolver.errors[0] {
        SemanticError::UndefinedVariable { name, .. } => {
            assert_eq!(name, "y");
        }
        _ => panic!("Expected UndefinedVariable error"),
    }
}

#[test]
fn test_shadowing() {
    let source = "
    fn main() {
        let x = 10
        {
            let x = x + 1
        }
    }
    ";
    let mut parser = Parser::new(source);
    let items = parser.parse_file();

    let mut resolver = Resolver::new();
    resolver.resolve(&items);
    
    assert!(resolver.errors.is_empty(), "Shadowing should be allowed across scopes");
}
