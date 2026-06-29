use flux_parser::Parser;
use flux_sema::Resolver;
use flux_types::TypeChecker;
use crate::Codegen;

#[test]
fn test_codegen_basic_math() {
    let source = "
    fn add() -> Int {
        let x = 10 + 20
        return x
    }
    ";
    let mut parser = Parser::new(source);
    let items = parser.parse_file();

    let mut resolver = Resolver::new();
    resolver.resolve(&items);

    let mut checker = TypeChecker::new(&resolver);
    checker.check(&items);

    let mut codegen = Codegen::new(&resolver, &mut checker);
    let ir = codegen.generate(&items);
    println!("IR:\n{}", ir);

    assert!(ir.contains("define i32 @add() {"));
    assert!(ir.contains("add i32 10, 20"));
    assert!(ir.contains("ret i32 %"));
}
