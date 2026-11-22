use crate::lang::expr::Expr;
use crate::lang::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    pub name: String,
    pub parameters: Vec<String>,
    pub body: Expr,
    pub span: Span,
}
