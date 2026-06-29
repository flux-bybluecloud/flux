#[cfg(test)]
mod tests {
    use crate::lexer::Lexer;
    use crate::token::TokenKind;

    fn get_tokens(source: &str) -> Vec<TokenKind> {
        let mut lexer = Lexer::new(source);
        let mut tokens = Vec::new();
        loop {
            let token = lexer.next_token();
            if token.kind == TokenKind::Eof {
                break;
            }
            tokens.push(token.kind);
        }
        tokens
    }

    #[test]
    fn test_keywords_and_identifiers() {
        let tokens = get_tokens("let mut name = 42");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Mut,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
            ]
        );
    }

    #[test]
    fn test_auto_semicolon() {
        let tokens = get_tokens("let x = 5\nlet y = 10");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
                TokenKind::Newline, // Should be inserted
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
            ]
        );

        let tokens2 = get_tokens("let x = 5 +\n10");
        assert_eq!(
            tokens2,
            vec![
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
                TokenKind::Plus,
                // No newline here since '+' prevents it
                TokenKind::IntLiteral,
            ]
        );
    }

    #[test]
    fn test_comments() {
        let tokens = get_tokens("let x = 5 // some comment\nlet y = 10");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
                // The comment is skipped by next_token
                TokenKind::Newline,
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
            ]
        );
    }

    #[test]
    fn test_nested_block_comments() {
        let tokens = get_tokens("let x = /* a /* b */ c */ 5");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::IntLiteral,
            ]
        );
    }

    #[test]
    fn test_strings() {
        let tokens = get_tokens("let s = \"hello \\\"world\\\"\" let r = r\"raw\"");
        assert_eq!(
            tokens,
            vec![
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::StringLiteral,
                TokenKind::Let,
                TokenKind::Ident,
                TokenKind::Eq,
                TokenKind::RawStringLiteral,
            ]
        );
    }

    #[test]
    fn test_numbers() {
        let tokens = get_tokens("123 3.14 0xFF 0b10 1_000 1e-10");
        assert_eq!(
            tokens,
            vec![
                TokenKind::IntLiteral,
                TokenKind::FloatLiteral,
                TokenKind::IntLiteral,
                TokenKind::IntLiteral,
                TokenKind::IntLiteral,
                TokenKind::FloatLiteral,
            ]
        );
    }

    #[test]
    fn test_operators() {
        let tokens = get_tokens("== != <= >= -> => |> .. ..= ??. >>>");
        assert_eq!(
            tokens,
            vec![
                TokenKind::EqEq,
                TokenKind::BangEq,
                TokenKind::LtEq,
                TokenKind::GtEq,
                TokenKind::Arrow,
                TokenKind::FatArrow,
                TokenKind::PipeGt,
                TokenKind::DotDot,
                TokenKind::DotDotEq,
                TokenKind::QuestionQuestion,
                TokenKind::Dot,
                TokenKind::UShr,
            ]
        );
    }
}
