use crate::color::Color;

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Def,
    Fn,
    Let,
    In,
    Identifier(String),
    TypeIdentifier(String),
    Number(f64),
    Text(String),
    Colour(Color),
    Equals,
    Arrow,
    FatArrow,
    Colon,
    Comma,
    OpenParen,
    CloseParen,
    OpenBracket,
    CloseBracket,
    OpenBrace,
    CloseBrace,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Def => write!(f, "def"),
            Self::Fn => write!(f, "fn"),
            Self::Let => write!(f, "let"),
            Self::In => write!(f, "in"),
            Self::Identifier(name) => write!(f, "{name}"),
            Self::TypeIdentifier(name) => write!(f, "{name}"),
            Self::Number(value) => write!(f, "{value}"),
            Self::Text(value) => write!(f, "\"{value}\""),
            Self::Colour(_) => write!(f, "a colour"),
            Self::Equals => write!(f, "="),
            Self::Arrow => write!(f, "->"),
            Self::FatArrow => write!(f, "=>"),
            Self::Colon => write!(f, ":"),
            Self::Comma => write!(f, ","),
            Self::OpenParen => write!(f, "("),
            Self::CloseParen => write!(f, ")"),
            Self::OpenBracket => write!(f, "["),
            Self::CloseBracket => write!(f, "]"),
            Self::OpenBrace => write!(f, "{{"),
            Self::CloseBrace => write!(f, "}}"),
        }
    }
}
