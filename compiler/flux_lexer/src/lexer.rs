use crate::cursor::Cursor;
use crate::token::{Span, Token, TokenKind};

/// Flux Lexer that produces tokens from source text.
pub struct Lexer<'a> {
    source: &'a str,
    cursor: Cursor<'a>,
    byte_offset: u32,
    prev_token_kind: Option<TokenKind>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            cursor: Cursor::new(source),
            byte_offset: 0,
            prev_token_kind: None,
        }
    }

    /// Advances to the next token.
    pub fn next_token(&mut self) -> Token {
        let kind;
        
        // Loop is mainly to easily restart after skipping whitespace/comments
        loop {
            self.cursor.reset_pos_within_token();
            let start = self.byte_offset;

            if self.cursor.is_eof() {
                // If previous token expects continuation, EOF shouldn't emit a newline, just EOF.
                // For simplicity, just return EOF.
                return Token::new(TokenKind::Eof, Span::new(start, start), "");
            }

            let c = self.cursor.bump().unwrap();
            kind = match c {
                ' ' | '\t' | '\r' => {
                    self.cursor.eat_while(|c| c == ' ' || c == '\t' || c == '\r');
                    self.advance_token();
                    continue; // Skip standard whitespace
                }
                '\n' => {
                    // Check auto-semicolon rules.
                    if self.should_insert_newline_statement_terminator() {
                        TokenKind::Newline
                    } else {
                        self.advance_token();
                        continue; // Skip newline if it doesn't terminate a statement
                    }
                }
                '/' => {
                    match self.cursor.peek() {
                        '/' => {
                            self.cursor.bump();
                            if self.cursor.peek() == '!' {
                                self.cursor.bump();
                                self.cursor.eat_while(|c| c != '\n');
                                TokenKind::ModComment
                            } else if self.cursor.peek() == '/' {
                                self.cursor.bump();
                                self.cursor.eat_while(|c| c != '\n');
                                TokenKind::DocComment
                            } else {
                                self.cursor.eat_while(|c| c != '\n');
                                self.advance_token();
                                continue; // Skip regular line comments
                            }
                        }
                        '*' => {
                            self.cursor.bump();
                            let is_terminated = self.eat_block_comment();
                            if !is_terminated {
                                TokenKind::Error // Unterminated block comment
                            } else {
                                self.advance_token();
                                continue; // Skip block comments
                            }
                        }
                        '=' => {
                            self.cursor.bump();
                            TokenKind::SlashEq
                        }
                        _ => TokenKind::Slash,
                    }
                }
                'a'..='z' | 'A'..='Z' | '_' => {
                    self.eat_identifier(c)
                }
                '0'..='9' => {
                    self.eat_number(c)
                }
                '"' => self.eat_string(),
                '\'' => self.eat_char(),
                
                // Operators & Delimiters
                '+' => {
                    if self.cursor.peek() == '=' {
                        self.cursor.bump();
                        TokenKind::PlusEq
                    } else {
                        TokenKind::Plus
                    }
                }
                '-' => {
                    match self.cursor.peek() {
                        '=' => { self.cursor.bump(); TokenKind::MinusEq }
                        '>' => { self.cursor.bump(); TokenKind::Arrow }
                        _ => TokenKind::Minus,
                    }
                }
                '*' => {
                    match self.cursor.peek() {
                        '=' => { self.cursor.bump(); TokenKind::StarEq }
                        '*' => {
                            self.cursor.bump();
                            if self.cursor.peek() == '=' {
                                self.cursor.bump();
                                TokenKind::StarStarEq
                            } else {
                                TokenKind::StarStar
                            }
                        }
                        _ => TokenKind::Star,
                    }
                }
                '%' => {
                    if self.cursor.peek() == '=' { self.cursor.bump(); TokenKind::PercentEq } else { TokenKind::Percent }
                }
                '=' => {
                    match self.cursor.peek() {
                        '=' => { self.cursor.bump(); TokenKind::EqEq }
                        '>' => { self.cursor.bump(); TokenKind::FatArrow }
                        _ => TokenKind::Eq,
                    }
                }
                '!' => {
                    if self.cursor.peek() == '=' { self.cursor.bump(); TokenKind::BangEq } else { TokenKind::Error }
                }
                '<' => {
                    match self.cursor.peek() {
                        '=' => { self.cursor.bump(); TokenKind::LtEq }
                        '<' => {
                            self.cursor.bump();
                            if self.cursor.peek() == '=' {
                                self.cursor.bump();
                                TokenKind::ShlEq
                            } else {
                                TokenKind::Shl
                            }
                        }
                        _ => TokenKind::Lt,
                    }
                }
                '>' => {
                    match self.cursor.peek() {
                        '=' => { self.cursor.bump(); TokenKind::GtEq }
                        '>' => {
                            self.cursor.bump();
                            if self.cursor.peek() == '>' {
                                self.cursor.bump();
                                TokenKind::UShr // >>>
                            } else if self.cursor.peek() == '=' {
                                self.cursor.bump();
                                TokenKind::ShrEq // >>=
                            } else {
                                TokenKind::Shr // >>
                            }
                        }
                        _ => TokenKind::Gt,
                    }
                }
                '&' => {
                    if self.cursor.peek() == '=' { self.cursor.bump(); TokenKind::AmpEq } else { TokenKind::Amp }
                }
                '|' => {
                    match self.cursor.peek() {
                        '=' => { self.cursor.bump(); TokenKind::PipeEq }
                        '>' => { self.cursor.bump(); TokenKind::PipeGt }
                        _ => TokenKind::Pipe,
                    }
                }
                '^' => {
                    if self.cursor.peek() == '=' { self.cursor.bump(); TokenKind::CaretEq } else { TokenKind::Caret }
                }
                '~' => TokenKind::Tilde,
                '.' => {
                    match self.cursor.peek() {
                        '.' => {
                            self.cursor.bump();
                            if self.cursor.peek() == '.' {
                                self.cursor.bump();
                                TokenKind::DotDotDot
                            } else if self.cursor.peek() == '=' {
                                self.cursor.bump();
                                TokenKind::DotDotEq
                            } else {
                                TokenKind::DotDot
                            }
                        }
                        _ => TokenKind::Dot,
                    }
                }
                '?' => {
                    match self.cursor.peek() {
                        '.' => { self.cursor.bump(); TokenKind::QuestionDot }
                        '?' => { self.cursor.bump(); TokenKind::QuestionQuestion }
                        _ => TokenKind::Question,
                    }
                }
                '{' => TokenKind::LBrace,
                '}' => TokenKind::RBrace,
                '(' => TokenKind::LParen,
                ')' => TokenKind::RParen,
                '[' => TokenKind::LBracket,
                ']' => TokenKind::RBracket,
                ',' => TokenKind::Comma,
                ':' => TokenKind::Colon,
                '@' => TokenKind::At,
                '#' => TokenKind::Hash,
                
                // For valid unicode letters/identifiers
                _ if c.is_alphabetic() => {
                    self.eat_identifier(c)
                }
                
                _ => TokenKind::Error,
            };
            
            break;
        }

        let consumed = self.cursor.pos_within_token();
        let end = self.byte_offset + consumed;
        let text = &self.source[self.byte_offset as usize .. end as usize];
        
        let token = Token::new(kind, Span::new(self.byte_offset, end), text);
        
        self.byte_offset = end;
        if kind != TokenKind::Error && kind != TokenKind::LineComment && kind != TokenKind::BlockComment && kind != TokenKind::DocComment && kind != TokenKind::ModComment {
            self.prev_token_kind = Some(kind);
        }
        
        token
    }

    fn advance_token(&mut self) {
        let consumed = self.cursor.pos_within_token();
        self.byte_offset += consumed;
    }

    fn should_insert_newline_statement_terminator(&self) -> bool {
        match self.prev_token_kind {
            Some(kind) => matches!(
                kind,
                TokenKind::Ident |
                TokenKind::IntLiteral |
                TokenKind::FloatLiteral |
                TokenKind::StringLiteral |
                TokenKind::RawStringLiteral |
                TokenKind::CharLiteral |
                TokenKind::True |
                TokenKind::False |
                TokenKind::NoneKw |
                TokenKind::Break |
                TokenKind::Continue |
                TokenKind::Return |
                TokenKind::Yield |
                TokenKind::RParen |
                TokenKind::RBracket |
                TokenKind::RBrace |
                TokenKind::Question
            ),
            None => false,
        }
    }

    fn eat_identifier(&mut self, first_char: char) -> TokenKind {
        // Raw string support e.g. r"..."
        if first_char == 'r' && self.cursor.peek() == '"' {
            self.cursor.bump();
            return self.eat_raw_string();
        }

        self.cursor.eat_while(|c| c.is_alphanumeric() || c == '_');
        
        let consumed = self.cursor.pos_within_token();
        let text = &self.source[self.byte_offset as usize .. (self.byte_offset + consumed) as usize];
        
        match text {
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "const" => TokenKind::Const,
            "fn" => TokenKind::Fn,
            "struct" => TokenKind::Struct,
            "class" => TokenKind::Class,
            "enum" => TokenKind::Enum,
            "trait" => TokenKind::Trait,
            "interface" => TokenKind::Interface,
            "impl" => TokenKind::Impl,
            "type" => TokenKind::Type,
            "mod" => TokenKind::Mod,
            "use" => TokenKind::Use,
            "pub" => TokenKind::Pub,
            "self" => TokenKind::SelfKw,
            "Self" => TokenKind::SelfType,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "match" => TokenKind::Match,
            "for" => TokenKind::For,
            "while" => TokenKind::While,
            "loop" => TokenKind::Loop,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "return" => TokenKind::Return,
            "yield" => TokenKind::Yield,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "none" => TokenKind::NoneKw,
            "and" => TokenKind::And,
            "or" => TokenKind::Or,
            "not" => TokenKind::Not,
            "is" => TokenKind::Is,
            "as" => TokenKind::As,
            "in" => TokenKind::In,
            "new" => TokenKind::New,
            "async" => TokenKind::Async,
            "await" => TokenKind::Await,
            "spawn" => TokenKind::Spawn,
            "unsafe" => TokenKind::Unsafe,
            "where" => TokenKind::Where,
            "comptime" => TokenKind::Comptime,
            "extern" => TokenKind::Extern,
            "static" => TokenKind::Static,
            "ref" => TokenKind::Ref,
            "move" => TokenKind::Move,
            "defer" => TokenKind::Defer,
            _ => TokenKind::Ident,
        }
    }

    fn eat_number(&mut self, first_char: char) -> TokenKind {
        let mut is_float = false;
        
        if first_char == '0' {
            match self.cursor.peek() {
                'x' | 'X' => {
                    self.cursor.bump();
                    self.cursor.eat_while(|c| c.is_ascii_hexdigit() || c == '_');
                    return TokenKind::IntLiteral;
                }
                'o' | 'O' => {
                    self.cursor.bump();
                    self.cursor.eat_while(|c| ('0'..='7').contains(&c) || c == '_');
                    return TokenKind::IntLiteral;
                }
                'b' | 'B' => {
                    self.cursor.bump();
                    self.cursor.eat_while(|c| c == '0' || c == '1' || c == '_');
                    return TokenKind::IntLiteral;
                }
                _ => {}
            }
        }
        
        self.cursor.eat_while(|c| c.is_ascii_digit() || c == '_');
        
        if self.cursor.peek() == '.' {
            // Might be a float or method call or range
            let next = self.cursor.peek_next();
            if next.is_ascii_digit() {
                self.cursor.bump(); // consume '.'
                is_float = true;
                self.cursor.eat_while(|c| c.is_ascii_digit() || c == '_');
            }
        }
        
        if self.cursor.peek() == 'e' || self.cursor.peek() == 'E' {
            self.cursor.bump();
            is_float = true;
            let next = self.cursor.peek();
            if next == '+' || next == '-' {
                self.cursor.bump();
            }
            self.cursor.eat_while(|c| c.is_ascii_digit() || c == '_');
        }
        
        // Skip type suffixes like i32, f64
        self.cursor.eat_while(|c| c.is_alphanumeric());
        
        if is_float {
            TokenKind::FloatLiteral
        } else {
            TokenKind::IntLiteral
        }
    }

    fn eat_string(&mut self) -> TokenKind {
        // Handle triple-quote multiline strings
        if self.cursor.peek() == '"' && self.cursor.peek_next() == '"' {
            self.cursor.bump();
            self.cursor.bump();
            // Multi-line string
            while !self.cursor.is_eof() {
                if self.cursor.peek() == '"' {
                    self.cursor.bump();
                    if self.cursor.peek() == '"' {
                        self.cursor.bump();
                        if self.cursor.peek() == '"' {
                            self.cursor.bump();
                            return TokenKind::StringLiteral;
                        }
                    }
                } else if self.cursor.peek() == '\\' {
                    self.cursor.bump();
                    self.cursor.bump(); // skip escaped char
                } else {
                    self.cursor.bump();
                }
            }
            return TokenKind::Error; // Unterminated multi-line string
        }

        while !self.cursor.is_eof() {
            match self.cursor.bump() {
                Some('"') => return TokenKind::StringLiteral,
                Some('\\') => { self.cursor.bump(); } // Skip escaped char
                Some('\n') => return TokenKind::Error, // Unterminated normal string
                _ => {}
            }
        }
        TokenKind::Error
    }

    fn eat_raw_string(&mut self) -> TokenKind {
        while !self.cursor.is_eof() {
            match self.cursor.bump() {
                Some('"') => return TokenKind::RawStringLiteral,
                Some('\n') => return TokenKind::Error, // Assume single line for standard raw strings, unless """ is used
                _ => {}
            }
        }
        TokenKind::Error
    }

    fn eat_char(&mut self) -> TokenKind {
        while !self.cursor.is_eof() {
            match self.cursor.bump() {
                Some('\'') => return TokenKind::CharLiteral,
                Some('\\') => { self.cursor.bump(); } // Skip escaped char
                Some('\n') => return TokenKind::Error, // Unterminated char
                _ => {}
            }
        }
        TokenKind::Error
    }

    fn eat_block_comment(&mut self) -> bool {
        let mut depth = 1;
        while let Some(c) = self.cursor.bump() {
            if c == '/' && self.cursor.peek() == '*' {
                self.cursor.bump();
                depth += 1;
            } else if c == '*' && self.cursor.peek() == '/' {
                self.cursor.bump();
                depth -= 1;
                if depth == 0 {
                    return true;
                }
            }
        }
        false
    }
}
