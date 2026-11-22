use crate::lang::span::Span;
use crate::lang::token::Token;

#[derive(Clone, Debug, PartialEq)]
pub struct Spanned {
    pub token: Token,
    pub span: Span,
}
