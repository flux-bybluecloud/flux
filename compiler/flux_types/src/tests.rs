use flux_parser::Parser;
use flux_sema::Resolver;
use crate::{TypeChecker, TypeError};

#[test]
fn test_valid_arithmetic() {
    let source = "
    fn main() {
        let x = 10 + 20
    }
    ";
    let mut parser = Parser::new(source);
    let items = parser.parse_file();

    let mut resolver = Resolver::new();
    resolver.resolve(&items);

    let mut checker = TypeChecker::new(&resolver);
    checker.check(&items);
    
    assert!(checker.errors.is_empty(), "Valid arithmetic should have no type errors");
}

#[test]
fn test_type_mismatch_binary() {
    let source = "
    fn main() {
        let x = 10 + \"hello\"
    }
    ";
    let mut parser = Parser::new(source);
    let items = parser.parse_file();

    let mut resolver = Resolver::new();
    resolver.resolve(&items);

    let mut checker = TypeChecker::new(&resolver);
    checker.check(&items);
    
    assert_eq!(checker.errors.len(), 1);
    match &checker.errors[0] {
        TypeError::InvalidOperation { op, ty, .. } => {
            assert!(ty.contains("Int"));
            assert!(ty.contains("String"));
        }
        _ => panic!("Expected InvalidOperation error"),
    }
}
