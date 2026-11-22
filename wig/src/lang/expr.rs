use crate::color::Color;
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
    Tuple(Vec<Expr>),
    Field {
        record: Box<Expr>,
        name: String,
    },
    Call {
        function: Box<Expr>,
        arguments: Vec<Expr>,
    },
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
}
