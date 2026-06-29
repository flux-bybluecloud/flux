use flux_lexer::Span;
use smol_str::SmolStr;

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Path(TypePath),
    Tuple(TypeTuple),
    Array(TypeArray),
    Function(TypeFunction),
    Option(Box<Type>),
    Result(Box<Type>, Box<Type>),
    ImplTrait(TypePath),
    DynTrait(TypePath),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypePath {
    pub span: Span,
    pub path: Vec<SmolStr>,
    pub args: Option<Vec<Type>>, // Generic arguments
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeTuple {
    pub span: Span,
    pub elements: Vec<Type>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeArray {
    pub span: Span,
    pub element: Box<Type>,
    pub size: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeFunction {
    pub span: Span,
    pub params: Vec<Type>,
    pub return_ty: Option<Box<Type>>,
}
