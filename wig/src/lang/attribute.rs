use crate::lang::expr::Expr;
use crate::lang::r#type::Type;

#[derive(Clone, Debug, PartialEq)]
pub struct Attribute {
    pub name: &'static str,
    pub of: Type,
    pub default: Option<Expr>,
}
