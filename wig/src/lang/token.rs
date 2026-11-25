use crate::color::Color;

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Let,
    In,
    Comment(String),
    BlockComment(String),
    Identifier(String),
    TypeIdentifier(String),
    Number(f64),
    Text(String),
    Colour(Color),
    Equals,
    Plus,
    Minus,
    Star,
    Slash,
    Arrow,
    DoubleColon,
    Dot,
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
            Self::Let => write!(f, "let"),
            Self::In => write!(f, "in"),
            Self::Comment(text) => write!(f, "--{text}"),
            Self::BlockComment(text) => write!(f, "--[[{text}]]--"),
            Self::Identifier(name) => write!(f, "{name}"),
            Self::TypeIdentifier(name) => write!(f, "{name}"),
            Self::Number(value) => write!(f, "{value}"),
            Self::Text(value) => write!(f, "\"{value}\""),
            Self::Colour(_) => write!(f, "a colour"),
            Self::Equals => write!(f, "="),
            Self::Plus => write!(f, "+"),
            Self::Minus => write!(f, "-"),
            Self::Star => write!(f, "*"),
            Self::Slash => write!(f, "/"),
            Self::Arrow => write!(f, "->"),
            Self::DoubleColon => write!(f, "::"),
            Self::Dot => write!(f, "."),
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

impl Token {
    pub fn is_comment(&self) -> bool {
        matches!(self, Self::Comment(_) | Self::BlockComment(_))
    }
}
