use flux_lexer::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum TypeError {
    TypeMismatch {
        span: Span,
        expected: String,
        found: String,
    },
    InvalidOperation {
        span: Span,
        op: String,
        ty: String,
    },
    NotCallable {
        span: Span,
        ty: String,
    },
    ArityMismatch {
        span: Span,
        expected: usize,
        found: usize,
    },
}
