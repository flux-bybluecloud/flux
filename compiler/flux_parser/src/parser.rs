use flux_lexer::{Lexer, Span, Token, TokenKind};
use flux_ast::Item;

use crate::error::ParseError;

pub struct Parser<'a> {
    lexer: Lexer<'a>,
    current_token: Token,
    next_token: Token,
    pub errors: Vec<ParseError>,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a str) -> Self {
        let mut lexer = Lexer::new(source);
        let current_token = lexer.next_token();
        let next_token = lexer.next_token();
        Self {
            lexer,
            current_token,
            next_token,
            errors: Vec::new(),
        }
    }

    /// Parses the entire file into a list of items.
    pub fn parse_file(&mut self) -> Vec<Item> {
        let mut items = Vec::new();
        while !self.is_at(TokenKind::Eof) {
            // Skip top-level module/doc comments for now in AST
            if self.is_at(TokenKind::ModComment) || self.is_at(TokenKind::DocComment) || self.is_at(TokenKind::Newline) {
                self.advance();
                continue;
            }

            match self.parse_item() {
                Ok(item) => items.push(item),
                Err(err) => {
                    self.errors.push(err);
                    self.synchronize();
                }
            }
        }
        items
    }

    // --- Token Manipulation ---

    pub fn advance(&mut self) -> Token {
        let current = self.current_token.clone();
        self.current_token = self.next_token.clone();
        self.next_token = self.lexer.next_token();
        current
    }

    pub fn current(&self) -> &Token {
        &self.current_token
    }

    pub fn peek(&self) -> &Token {
        &self.next_token
    }

    pub fn is_at(&self, kind: TokenKind) -> bool {
        self.current().kind == kind
    }

    pub fn peek_is(&self, kind: TokenKind) -> bool {
        self.peek().kind == kind
    }

    pub fn consume(&mut self, kind: TokenKind) -> Result<Token, ParseError> {
        if self.is_at(kind) {
            Ok(self.advance())
        } else {
            Err(ParseError::expected(self.current().span, kind, self.current().kind))
        }
    }

    pub fn skip_newlines(&mut self) {
        while self.is_at(TokenKind::Newline) {
            self.advance();
        }
    }

    pub fn consume_statement_end(&mut self) -> Result<(), ParseError> {
        if self.is_at(TokenKind::Newline) {
            self.advance();
            Ok(())
        } else if self.is_at(TokenKind::Eof) || self.is_at(TokenKind::RBrace) {
            Ok(())
        } else {
            Err(ParseError::new(self.current().span, "Expected newline to end statement"))
        }
    }

    // --- Error Recovery ---

    fn synchronize(&mut self) {
        self.advance();
        while !self.is_at(TokenKind::Eof) {
            if self.is_at(TokenKind::Newline) {
                return;
            }
            match self.current().kind {
                TokenKind::Fn | TokenKind::Let | TokenKind::Mut | TokenKind::Struct |
                TokenKind::Class | TokenKind::Enum | TokenKind::Trait | TokenKind::Impl |
                TokenKind::Return | TokenKind::If | TokenKind::For | TokenKind::While => {
                    return;
                }
                _ => { self.advance(); }
            }
        }
    }
}
