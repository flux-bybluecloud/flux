use flux_lexer::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum SemanticError {
    UndefinedVariable { span: Span, name: String },
    VariableAlreadyDeclared { span: Span, name: String },
}
