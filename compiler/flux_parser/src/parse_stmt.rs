use flux_ast::{Block, Expr, LetStmt, ReturnStmt, Stmt};
use flux_lexer::TokenKind;

use crate::{error::ParseError, Parser};

impl<'a> Parser<'a> {
    pub fn parse_block(&mut self) -> Result<Block, ParseError> {
        let start_span = self.current().span;
        self.consume(TokenKind::LBrace)?;
        self.skip_newlines();

        let mut stmts = Vec::new();
        while !self.is_at(TokenKind::RBrace) && !self.is_at(TokenKind::Eof) {
            stmts.push(self.parse_stmt()?);
            self.skip_newlines();
        }

        let end_span = self.current().span;
        self.consume(TokenKind::RBrace)?;

        Ok(Block {
            span: flux_lexer::Span::new(start_span.start, end_span.end),
            stmts,
        })
    }

    pub fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        if self.is_at(TokenKind::Let) || self.is_at(TokenKind::Mut) {
            return self.parse_let_stmt();
        }

        if self.is_at(TokenKind::Return) {
            return self.parse_return_stmt();
        }

        if self.is_at(TokenKind::While) {
            return self.parse_while_stmt();
        }

        // Expression statement
        let expr = self.parse_expr(0)?;
        
        // If it's an assignment
        if self.is_at(TokenKind::Eq) {
            self.advance();
            let rhs = self.parse_expr(0)?;
            self.consume_statement_end()?;
            return Ok(Stmt::Expr(Expr::Assign(flux_ast::AssignExpr {
                span: expr.span(), // simplify
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
            })));
        }

        self.consume_statement_end()?;
        Ok(Stmt::Expr(expr))
    }

    fn parse_let_stmt(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.current().span;
        let is_mut = if self.is_at(TokenKind::Mut) {
            self.advance();
            true
        } else {
            self.consume(TokenKind::Let)?;
            false
        };

        let name = self.consume(TokenKind::Ident)?.text;
        
        let ty = if self.is_at(TokenKind::Colon) {
            self.advance();
            Some(self.parse_type()?)
        } else {
            None
        };

        let initializer = if self.is_at(TokenKind::Eq) {
            self.advance();
            Some(self.parse_expr(0)?)
        } else {
            None
        };

        self.consume_statement_end()?;

        Ok(Stmt::Let(LetStmt {
            span: start_span,
            is_mut,
            name,
            ty,
            initializer,
        }))
    }

    fn parse_return_stmt(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.current().span;
        self.consume(TokenKind::Return)?;

        let value = if self.is_at(TokenKind::Newline) || self.is_at(TokenKind::RBrace) {
            None
        } else {
            Some(self.parse_expr(0)?)
        };

        self.consume_statement_end()?;

        Ok(Stmt::Return(ReturnStmt {
            span: start_span,
            value,
        }))
    }

    fn parse_while_stmt(&mut self) -> Result<Stmt, ParseError> {
        let start_span = self.current().span;
        self.consume(TokenKind::While)?;
        let condition = self.parse_expr(0)?;
        let body = self.parse_block()?;

        Ok(Stmt::While(flux_ast::WhileStmt {
            span: start_span,
            condition,
            body,
        }))
    }
}
