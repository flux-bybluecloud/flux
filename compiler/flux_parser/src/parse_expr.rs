use flux_ast::{
    BinaryExpr, BinaryOp, CallExpr, Expr, IdentExpr, LiteralExpr, LiteralKind, UnaryExpr, UnaryOp
};
use flux_lexer::TokenKind;

use crate::{error::ParseError, Parser};

impl<'a> Parser<'a> {
    pub fn parse_expr(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_primary()?;

        loop {
            let op_tok = self.current().kind;
            
            // Function call
            if op_tok == TokenKind::LParen {
                let l_bp = 100; // high precedence for call
                if l_bp < min_bp {
                    break;
                }
                self.advance(); // consume '('
                let mut args = Vec::new();
                while !self.is_at(TokenKind::RParen) && !self.is_at(TokenKind::Eof) {
                    args.push(self.parse_expr(0)?);
                    if self.is_at(TokenKind::Comma) {
                        self.advance();
                    } else {
                        break;
                    }
                }
                self.consume(TokenKind::RParen)?;
                lhs = Expr::Call(CallExpr {
                    span: lhs.span(), // simplify span
                    callee: Box::new(lhs),
                    args,
                });
                continue;
            }

            // Field access
            if op_tok == TokenKind::Dot {
                let l_bp = 110; // high precedence for dot
                if l_bp < min_bp {
                    break;
                }
                self.advance(); // consume '.'
                let field_tok = self.consume(TokenKind::Ident)?;
                lhs = Expr::FieldAccess(flux_ast::FieldAccessExpr {
                    span: lhs.span(),
                    expr: Box::new(lhs),
                    field: field_tok.text,
                    optional_chain: false,
                });
                continue;
            }

            if let Some(op) = BinaryOp::from_token(op_tok) {
                let (l_bp, r_bp) = self.infix_binding_power(op);
                if l_bp < min_bp {
                    break;
                }
                self.advance(); // consume op

                let rhs = self.parse_expr(r_bp)?;
                lhs = Expr::Binary(BinaryExpr {
                    span: lhs.span(), // simplify span
                    lhs: Box::new(lhs),
                    op,
                    rhs: Box::new(rhs),
                });
                continue;
            }

            break;
        }

        Ok(lhs)
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        match self.current().kind {
            TokenKind::IntLiteral => {
                let tok = self.advance();
                Ok(Expr::Literal(LiteralExpr {
                    span: tok.span,
                    kind: LiteralKind::Int,
                    value: tok.text,
                }))
            }
            TokenKind::FloatLiteral => {
                let tok = self.advance();
                Ok(Expr::Literal(LiteralExpr {
                    span: tok.span,
                    kind: LiteralKind::Float,
                    value: tok.text,
                }))
            }
            TokenKind::StringLiteral | TokenKind::RawStringLiteral => {
                let tok = self.advance();
                Ok(Expr::Literal(LiteralExpr {
                    span: tok.span,
                    kind: LiteralKind::String,
                    value: tok.text,
                }))
            }
            TokenKind::Ident => {
                let tok = self.advance();
                if self.is_at(TokenKind::LBrace) {
                    self.advance(); // consume '{'
                    let mut fields = Vec::new();
                    while !self.is_at(TokenKind::RBrace) && !self.is_at(TokenKind::Eof) {
                        let name_tok = self.consume(TokenKind::Ident)?;
                        self.consume(TokenKind::Colon)?;
                        let value = self.parse_expr(0)?;
                        fields.push(flux_ast::StructExprField {
                            span: name_tok.span,
                            name: name_tok.text,
                            value,
                        });
                        if self.is_at(TokenKind::Comma) {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    self.consume(TokenKind::RBrace)?;
                    Ok(Expr::Struct(flux_ast::StructExpr {
                        span: tok.span,
                        name: tok.text,
                        fields,
                    }))
                } else {
                    Ok(Expr::Ident(IdentExpr {
                        span: tok.span,
                        name: tok.text,
                    }))
                }
            }

            TokenKind::True => {
                let tok = self.advance();
                Ok(Expr::Literal(LiteralExpr {
                    span: tok.span,
                    kind: LiteralKind::Bool,
                    value: "true".into(),
                }))
            }
            TokenKind::False => {
                let tok = self.advance();
                Ok(Expr::Literal(LiteralExpr {
                    span: tok.span,
                    kind: LiteralKind::Bool,
                    value: "false".into(),
                }))
            }
            TokenKind::Minus => {
                let tok = self.advance();
                let expr = self.parse_expr(90)?; // high bp for unary
                Ok(Expr::Unary(UnaryExpr {
                    span: tok.span,
                    op: UnaryOp::Neg,
                    expr: Box::new(expr),
                }))
            }
            TokenKind::Not => {
                let tok = self.advance();
                let expr = self.parse_expr(90)?;
                Ok(Expr::Unary(UnaryExpr {
                    span: tok.span,
                    op: UnaryOp::Not,
                    expr: Box::new(expr),
                }))
            }
            TokenKind::If => {
                let start_span = self.advance().span;
                let condition = Box::new(self.parse_expr(0)?);
                let then_branch = self.parse_block()?;
                
                let else_branch = if self.is_at(TokenKind::Else) {
                    self.advance();
                    Some(Box::new(if self.is_at(TokenKind::If) {
                        self.parse_primary()?
                    } else {
                        let b = self.parse_block()?;
                        Expr::Block(flux_ast::BlockExpr {
                            span: b.span,
                            block: b,
                        })
                    }))
                } else {
                    None
                };

                let end_span = else_branch.as_ref().map(|b| b.span()).unwrap_or(then_branch.span);

                Ok(Expr::If(flux_ast::IfExpr {
                    span: flux_lexer::Span::new(start_span.start, end_span.end),
                    condition,
                    then_branch,
                    else_branch,
                }))
            }
            TokenKind::LParen => {
                self.advance();
                let expr = self.parse_expr(0)?;
                self.consume(TokenKind::RParen)?;
                Ok(expr)
            }
            _ => Err(ParseError::new(self.current().span, "Expected expression")),
        }
    }

    fn infix_binding_power(&self, op: BinaryOp) -> (u8, u8) {
        match op {
            BinaryOp::Or => (10, 11),
            BinaryOp::And => (12, 13),
            BinaryOp::Eq | BinaryOp::Neq | BinaryOp::Lt | BinaryOp::Gt | BinaryOp::LtEq | BinaryOp::GtEq => (20, 21),
            BinaryOp::BitOr => (30, 31),
            BinaryOp::BitXor => (32, 33),
            BinaryOp::BitAnd => (34, 35),
            BinaryOp::Shl | BinaryOp::Shr | BinaryOp::UShr => (40, 41),
            BinaryOp::Add | BinaryOp::Sub => (50, 51),
            BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => (60, 61),
            BinaryOp::Pow => (71, 70), // Right associative
            _ => (0, 0),
        }
    }
}
