use flux_lexer::Span;
use smol_str::SmolStr;

use crate::{Expr, Stmt, Type};

#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Fn(FnDecl),
    Struct(StructDecl),
    Class(ClassDecl),
    Enum(EnumDecl),
    Trait(TraitDecl),
    Interface(InterfaceDecl),
    Impl(ImplBlock),
    TypeAlias(TypeAlias),
    Const(ConstDecl),
    Static(StaticDecl),
    Mod(ModDecl),
    Use(UseDecl),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FnDecl {
    pub span: Span,
    pub is_pub: bool,
    pub is_async: bool,
    pub name: SmolStr,
    pub params: Vec<Param>,
    pub return_ty: Option<Type>,
    pub body: Option<Block>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Param {
    pub span: Span,
    pub name: SmolStr,
    pub ty: Type,
    pub default_val: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub span: Span,
    pub stmts: Vec<Stmt>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub fields: Vec<StructField>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StructField {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub ty: Type,
    pub default_val: Option<Expr>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub superclass: Option<Type>,
    pub fields: Vec<StructField>,
    pub methods: Vec<FnDecl>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub variants: Vec<EnumVariant>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EnumVariant {
    pub span: Span,
    pub name: SmolStr,
    pub fields: Option<Vec<StructField>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TraitDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InterfaceDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImplBlock {
    pub span: Span,
    pub trait_name: Option<Type>,
    pub target_ty: Type,
    pub methods: Vec<FnDecl>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeAlias {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub target_ty: Type,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConstDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub ty: Option<Type>,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StaticDecl {
    pub span: Span,
    pub is_pub: bool,
    pub is_mut: bool,
    pub name: SmolStr,
    pub ty: Type,
    pub value: Expr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ModDecl {
    pub span: Span,
    pub is_pub: bool,
    pub name: SmolStr,
    pub items: Option<Vec<Item>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UseDecl {
    pub span: Span,
    pub path: Vec<SmolStr>,
}
