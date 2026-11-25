use crate::lang::expr::Expr;
use crate::lang::r#type::Type;

#[derive(Clone, Debug, PartialEq)]
pub struct TypeField {
    pub name: String,
    pub of: Type,
    pub default: Option<Expr>,
}
