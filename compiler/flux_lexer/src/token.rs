use smol_str::SmolStr;
use std::fmt;

/// Represents a source location span.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }
}

/// A lexical token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub text: SmolStr,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, text: impl Into<SmolStr>) -> Self {
        Self {
            kind,
            span,
            text: text.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    // Keywords
    Let,
    Mut,
    Const,
    Fn,
    Struct,
    Class,
    Enum,
    Trait,
    Interface,
    Impl,
    Type,
    Mod,
    Use,
    Pub,
    SelfKw, // self
    SelfType, // Self
    If,
    Else,
    Match,
    For,
    While,
    Loop,
    Break,
    Continue,
    Return,
    Yield,
    True,
    False,
    NoneKw,
    And,
    Or,
    Not,
    Is,
    As,
    In,
    New,
    Async,
    Await,
    Spawn,
    Unsafe,
    Where,
    Comptime,
    Extern,
    Static,
    Ref,
    Move,
    Defer,
    
    // Literals
    Ident,
    IntLiteral,
    FloatLiteral,
    StringLiteral,
    RawStringLiteral,
    CharLiteral,
    
    // Operators & Punctuation
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    StarStar,
    Eq,
    EqEq,
    BangEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    Amp,
    Pipe,
    Caret,
    Tilde,
    Shl,
    Shr,
    UShr,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    StarStarEq,
    AmpEq,
    PipeEq,
    CaretEq,
    ShlEq,
    ShrEq,
    DotDot,
    DotDotEq,
    Question,
    PipeGt, // |>
    QuestionDot, // ?.
    QuestionQuestion, // ??
    DotDotDot, // ...
    Arrow, // ->
    FatArrow, // =>
    
    // Delimiters
    LBrace,
    RBrace,
    LParen,
    RParen,
    LBracket,
    RBracket,
    Comma,
    Colon,
    Dot,
    At,
    Hash,
    
    // Special
    LineComment,
    BlockComment,
    DocComment,
    ModComment,
    Whitespace,
    Newline,
    Error,
    Eof,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}
