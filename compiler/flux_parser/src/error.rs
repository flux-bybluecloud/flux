use flux_lexer::{Span, TokenKind};
use smol_str::SmolStr;

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub span: Span,
    pub message: String,
}

impl ParseError {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
        }
    }

    pub fn expected(span: Span, expected: TokenKind, found: TokenKind) -> Self {
        Self::new(span, format!("Expected token {:?}, found {:?}", expected, found))
    }
}
