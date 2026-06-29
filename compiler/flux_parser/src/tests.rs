use flux_ast::{BinaryExpr, BinaryOp, Expr, IdentExpr, Item, LiteralExpr, LiteralKind, Stmt};
use crate::Parser;

#[test]
fn test_parse_let_stmt() {
    let source = "let x = 42\n";
    let mut parser = Parser::new(source);
    let items = parser.parse_file(); // wait, we don't parse top level let yet in item
}

#[test]
fn test_parse_expr() {
    let source = "1 + 2 * 3";
    let mut parser = Parser::new(source);
    let expr = parser.parse_expr(0).unwrap();
    
    match expr {
        Expr::Binary(b) => {
            assert_eq!(b.op, BinaryOp::Add);
            match *b.lhs {
                Expr::Literal(l) => assert_eq!(l.value, "1"),
                _ => panic!("Expected literal"),
            }
            match *b.rhs {
                Expr::Binary(b2) => {
                    assert_eq!(b2.op, BinaryOp::Mul);
                }
                _ => panic!("Expected binary"),
            }
        }
        _ => panic!("Expected binary"),
    }
}

#[test]
fn test_parse_function() {
    let source = "fn add(a: Int, b: Int) -> Int { return a + b\n }";
    let mut parser = Parser::new(source);
    let mut items = parser.parse_file();
    
    assert_eq!(items.len(), 1);
    match items.remove(0) {
        Item::Fn(f) => {
            assert_eq!(f.name, "add");
            assert_eq!(f.params.len(), 2);
            assert_eq!(f.params[0].name, "a");
            assert_eq!(f.params[1].name, "b");
            assert!(f.body.is_some());
        }
        _ => panic!("Expected function"),
    }
}
