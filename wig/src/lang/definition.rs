use crate::lang::expr::Expr;
use crate::lang::parameter::Parameter;
use crate::lang::r#type::Type;
use crate::lang::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Definition {
    pub name: String,
    pub signature: Type,
    pub parameters: Vec<Parameter>,
    pub body: Expr,
    pub span: Span,
}
