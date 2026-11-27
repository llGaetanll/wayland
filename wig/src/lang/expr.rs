use crate::color::Color;
use crate::lang::operator::Operator;
use crate::lang::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub struct Expr {
    pub kind: Kind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Number(f64),
    Text(String),
    Colour(Color),
    Name(String),
    Record(Vec<(String, Expr)>),
    List(Vec<Expr>),
    Field {
        record: Box<Expr>,
        name: String,
    },
    Apply {
        function: Box<Expr>,
        argument: Box<Expr>,
    },
    Binary {
        operator: Operator,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    Negate(Box<Expr>),
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
}

impl std::fmt::Display for Expr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", crate::lang::formatter::single(self))
    }
}
