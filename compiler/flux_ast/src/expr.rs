use flux_lexer::{Span, TokenKind};
use smol_str::SmolStr;

use crate::{Block, Type};

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Literal(LiteralExpr),
    Ident(IdentExpr),
    Binary(BinaryExpr),
    Unary(UnaryExpr),
    Call(CallExpr),
    FieldAccess(FieldAccessExpr),
    Index(IndexExpr),
    If(IfExpr),
    Match(MatchExpr),
    Block(BlockExpr),
    Tuple(TupleExpr),
    Array(ArrayExpr),
    Assign(AssignExpr),
    Struct(StructExpr),
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Literal(l) => l.span,
            Expr::Ident(i) => i.span,
            Expr::Binary(b) => b.span,
            Expr::Unary(u) => u.span,
            Expr::Call(c) => c.span,
            Expr::FieldAccess(f) => f.span,
            Expr::Index(i) => i.span,
            Expr::If(i) => i.span,
            Expr::Match(m) => m.span,
            Expr::Block(b) => b.span,
            Expr::Tuple(t) => t.span,
            Expr::Array(a) => a.span,
            Expr::Assign(a) => a.span,
            Expr::Struct(s) => s.span,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LiteralExpr {
    pub span: Span,
    pub kind: LiteralKind,
    pub value: SmolStr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LiteralKind {
    Int,
    Float,
    String,
    Char,
    Bool,
    None,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IdentExpr {
    pub span: Span,
    pub name: SmolStr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BinaryExpr {
    pub span: Span,
    pub lhs: Box<Expr>,
    pub op: BinaryOp,
    pub rhs: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum BinaryOp {
    Add, Sub, Mul, Div, Rem, Pow,
    Eq, Neq, Lt, Gt, LtEq, GtEq,
    And, Or,
    BitAnd, BitOr, BitXor, Shl, Shr, UShr,
    Range, RangeEq,
    PipeGt, As, Is, In,
}

impl BinaryOp {
    pub fn from_token(kind: TokenKind) -> Option<Self> {
        match kind {
            TokenKind::Plus => Some(BinaryOp::Add),
            TokenKind::Minus => Some(BinaryOp::Sub),
            TokenKind::Star => Some(BinaryOp::Mul),
            TokenKind::Slash => Some(BinaryOp::Div),
            TokenKind::Percent => Some(BinaryOp::Rem),
            TokenKind::StarStar => Some(BinaryOp::Pow),
            TokenKind::EqEq => Some(BinaryOp::Eq),
            TokenKind::BangEq => Some(BinaryOp::Neq),
            TokenKind::Lt => Some(BinaryOp::Lt),
            TokenKind::Gt => Some(BinaryOp::Gt),
            TokenKind::LtEq => Some(BinaryOp::LtEq),
            TokenKind::GtEq => Some(BinaryOp::GtEq),
            TokenKind::And => Some(BinaryOp::And),
            TokenKind::Or => Some(BinaryOp::Or),
            TokenKind::Amp => Some(BinaryOp::BitAnd),
            TokenKind::Pipe => Some(BinaryOp::BitOr),
            TokenKind::Caret => Some(BinaryOp::BitXor),
            TokenKind::Shl => Some(BinaryOp::Shl),
            TokenKind::Shr => Some(BinaryOp::Shr),
            TokenKind::UShr => Some(BinaryOp::UShr),
            TokenKind::DotDot => Some(BinaryOp::Range),
            TokenKind::DotDotEq => Some(BinaryOp::RangeEq),
            TokenKind::PipeGt => Some(BinaryOp::PipeGt),
            TokenKind::As => Some(BinaryOp::As),
            TokenKind::Is => Some(BinaryOp::Is),
            TokenKind::In => Some(BinaryOp::In),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnaryExpr {
    pub span: Span,
    pub op: UnaryOp,
    pub expr: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq, Copy)]
pub enum UnaryOp {
    Neg, Not, BitNot, Ref, MutRef, Deref,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallExpr {
    pub span: Span,
    pub callee: Box<Expr>,
    pub args: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldAccessExpr {
    pub span: Span,
    pub expr: Box<Expr>,
    pub field: SmolStr,
    pub optional_chain: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IndexExpr {
    pub span: Span,
    pub expr: Box<Expr>,
    pub index: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfExpr {
    pub span: Span,
    pub condition: Box<Expr>,
    pub then_branch: Block,
    pub else_branch: Option<Box<Expr>>, // Can be another IfExpr or a BlockExpr
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchExpr {
    pub span: Span,
    pub expr: Box<Expr>,
    pub arms: Vec<MatchArm>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MatchArm {
    pub span: Span,
    pub pattern: SmolStr, // Simplification for now
    pub guard: Option<Expr>,
    pub body: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BlockExpr {
    pub span: Span,
    pub block: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TupleExpr {
    pub span: Span,
    pub elements: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayExpr {
    pub span: Span,
    pub elements: Vec<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssignExpr {
    pub span: Span,
    pub lhs: Box<Expr>,
    pub rhs: Box<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructExpr {
    pub span: Span,
    pub name: SmolStr,
    pub fields: Vec<StructExprField>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructExprField {
    pub span: Span,
    pub name: SmolStr,
    pub value: Expr,
}

