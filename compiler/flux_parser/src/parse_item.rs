use flux_ast::{
    Block, FnDecl, Item, LetStmt, Param, Stmt, StructDecl, StructField, ReturnStmt, Type, Expr, IdentExpr, AssignExpr
};
use flux_lexer::TokenKind;

use crate::{error::ParseError, Parser};

impl<'a> Parser<'a> {
    pub fn parse_item(&mut self) -> Result<Item, ParseError> {
        let is_pub = if self.is_at(TokenKind::Pub) {
            self.advance();
            true
        } else {
            false
        };

        if self.is_at(TokenKind::Fn) || (self.is_at(TokenKind::Async) && self.peek_is(TokenKind::Fn)) {
            let func = self.parse_fn_decl(is_pub)?;
            return Ok(Item::Fn(func));
        }

        if self.is_at(TokenKind::Struct) {
            let struct_decl = self.parse_struct_decl(is_pub)?;
            return Ok(Item::Struct(struct_decl));
        }

        if self.is_at(TokenKind::Enum) {
            let enum_decl = self.parse_enum_decl(is_pub)?;
            return Ok(Item::Enum(enum_decl));
        }

        // Placeholder for other items
        Err(ParseError::new(self.current().span, "Expected top-level item"))
    }

    pub fn parse_fn_decl(&mut self, is_pub: bool) -> Result<FnDecl, ParseError> {
        let start_span = self.current().span;
        
        let is_async = if self.is_at(TokenKind::Async) {
            self.advance();
            true
        } else {
            false
        };

        self.consume(TokenKind::Fn)?;
        let name_tok = self.consume(TokenKind::Ident)?;
        let name = name_tok.text.clone();

        self.consume(TokenKind::LParen)?;
        let mut params = Vec::new();
        while !self.is_at(TokenKind::RParen) && !self.is_at(TokenKind::Eof) {
            let param_span = self.current().span;
            let p_name = self.consume(TokenKind::Ident)?.text;
            self.consume(TokenKind::Colon)?;
            let p_ty = self.parse_type()?;
            
            // default_val not implemented here for simplicity
            params.push(Param {
                span: param_span, // Simplified span
                name: p_name,
                ty: p_ty,
                default_val: None,
            });

            if self.is_at(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }
        self.consume(TokenKind::RParen)?;

        let return_ty = if self.is_at(TokenKind::Arrow) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        // For now, only block bodies
        let body = if self.is_at(TokenKind::LBrace) {
            Some(self.parse_block()?)
        } else {
            // single expr function e.g. fn foo() = 5
            self.consume(TokenKind::Eq)?;
            let expr = self.parse_expr(0)?;
            self.consume_statement_end()?;
            let block = Block {
                span: expr.span(),
                stmts: vec![Stmt::Return(ReturnStmt { span: expr.span(), value: Some(expr) })],
            };
            Some(block)
        };

        Ok(FnDecl {
            span: start_span, // simplified
            is_pub,
            is_async,
            name,
            params,
            return_ty,
            body,
        })
    }

    pub fn parse_struct_decl(&mut self, is_pub: bool) -> Result<StructDecl, ParseError> {
        let start_span = self.current().span;
        self.consume(TokenKind::Struct)?;
        let name = self.consume(TokenKind::Ident)?.text;
        
        self.consume(TokenKind::LBrace)?;
        self.skip_newlines();

        let mut fields = Vec::new();
        while !self.is_at(TokenKind::RBrace) && !self.is_at(TokenKind::Eof) {
            let field_is_pub = if self.is_at(TokenKind::Pub) {
                self.advance();
                true
            } else {
                false
            };

            let f_span = self.current().span;
            let f_name = self.consume(TokenKind::Ident)?.text;
            self.consume(TokenKind::Colon)?;
            let f_ty = self.parse_type()?;

            fields.push(StructField {
                span: f_span,
                is_pub: field_is_pub,
                name: f_name,
                ty: f_ty,
                default_val: None,
            });

            // Commas or newlines
            if self.is_at(TokenKind::Comma) || self.is_at(TokenKind::Newline) {
                self.advance();
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.consume(TokenKind::RBrace)?;

        Ok(StructDecl {
            span: start_span,
            is_pub,
            name,
            fields,
        })
    }

    pub fn parse_enum_decl(&mut self, is_pub: bool) -> Result<flux_ast::EnumDecl, ParseError> {
        let start_span = self.current().span;
        self.consume(TokenKind::Enum)?;
        let name = self.consume(TokenKind::Ident)?.text;

        // Skip generic parameters <T, E> if present
        if self.is_at(TokenKind::Lt) {
            self.advance();
            while !self.is_at(TokenKind::Gt) && !self.is_at(TokenKind::Eof) {
                self.advance();
            }
            self.consume(TokenKind::Gt)?;
        }
        
        self.consume(TokenKind::LBrace)?;
        self.skip_newlines();

        let mut variants = Vec::new();
        while !self.is_at(TokenKind::RBrace) && !self.is_at(TokenKind::Eof) {
            let v_span = self.current().span;
            let v_name = self.consume(TokenKind::Ident)?.text;
            
            // Skip enum variant fields for this simplified prototype
            if self.is_at(TokenKind::LParen) {
                self.advance();
                while !self.is_at(TokenKind::RParen) && !self.is_at(TokenKind::Eof) {
                    self.advance();
                }
                self.consume(TokenKind::RParen)?;
            }

            variants.push(flux_ast::EnumVariant {
                span: v_span,
                name: v_name,
                fields: None,
            });

            if self.is_at(TokenKind::Comma) || self.is_at(TokenKind::Newline) {
                self.advance();
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.consume(TokenKind::RBrace)?;

        Ok(flux_ast::EnumDecl {
            span: start_span,
            is_pub,
            name,
            variants,
        })
    }

    // Stub type parsing
    pub fn parse_type(&mut self) -> Result<Type, ParseError> {
        let tok = self.consume(TokenKind::Ident)?;
        Ok(Type::Path(flux_ast::TypePath {
            span: tok.span,
            path: vec![tok.text],
            args: None,
        }))
    }
}
