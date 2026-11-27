use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

use crate::lang::span::Span;

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    UnknownCharacter {
        span: Span,
        found: char,
    },
    UnterminatedText {
        span: Span,
    },
    UnterminatedComment {
        span: Span,
    },
    BadColour {
        span: Span,
        found: String,
    },
    BadNumber {
        span: Span,
        found: String,
    },
    Unexpected {
        span: Span,
        wanted: String,
        found: String,
    },
    UnexpectedEnd {
        wanted: String,
    },
    NoSignature {
        span: Span,
        name: String,
    },
    NoEquation {
        span: Span,
        name: String,
    },
    Duplicate {
        span: Span,
        name: String,
    },
    Unknown {
        span: Span,
        name: String,
    },
    NotCallable {
        span: Span,
    },
    Arity {
        span: Span,
        name: String,
        wanted: usize,
        found: usize,
    },
    WrongType {
        span: Span,
        wanted: &'static str,
        found: &'static str,
    },
    UnknownField {
        span: Span,
        element: &'static str,
        field: String,
    },
    MissingField {
        span: Span,
        element: &'static str,
        field: &'static str,
    },
    MissingArgument {
        span: Span,
        field: String,
    },
    DivideByZero {
        span: Span,
    },
    Mismatch {
        span: Span,
        wanted: String,
        found: String,
    },
    UnknownType {
        span: Span,
        name: String,
    },
    ExtraField {
        span: Span,
        field: String,
    },
    EmptyList {
        span: Span,
    },
    Cycle {
        name: String,
    },
    NoEntry {
        name: String,
    },
    BadSettings {
        path: String,
        reason: String,
    },
    NoSource {
        path: String,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::UnknownCharacter { span, found } => {
                write!(f, "{span}: {found:?} means nothing here")
            }
            Self::UnterminatedText { span } => write!(f, "{span}: this string never ends"),
            Self::UnterminatedComment { span } => write!(f, "{span}: this comment never ends"),
            Self::BadColour { span, found } => write!(f, "{span}: {found} is not a colour"),
            Self::BadNumber { span, found } => write!(f, "{span}: {found} is not a number"),
            Self::Unexpected {
                span,
                wanted,
                found,
            } => write!(f, "{span}: wanted {wanted}, found {found}"),
            Self::UnexpectedEnd { wanted } => write!(f, "the file ends while wanting {wanted}"),
            Self::NoSignature { span, name } => {
                write!(f, "{span}: {name} is defined without a type signature")
            }
            Self::NoEquation { span, name } => {
                write!(f, "{span}: {name} has a type signature but no definition")
            }
            Self::Duplicate { span, name } => write!(f, "{span}: {name} is defined twice"),
            Self::Unknown { span, name } => write!(f, "{span}: nothing is called {name}"),
            Self::NotCallable { span } => write!(f, "{span}: this is not a function"),
            Self::Arity {
                span,
                name,
                wanted,
                found,
            } => {
                write!(f, "{span}: {name} takes {wanted} arguments, given {found}")
            }
            Self::WrongType {
                span,
                wanted,
                found,
            } => write!(f, "{span}: wanted {wanted}, found {found}"),
            Self::UnknownField {
                span,
                element,
                field,
            } => {
                write!(f, "{span}: {element} has no field {field}")
            }
            Self::MissingField {
                span,
                element,
                field,
            } => {
                write!(f, "{span}: {element} needs a {field}")
            }
            Self::MissingArgument { span, field } => {
                write!(f, "{span}: the record given here has no {field}")
            }
            Self::Mismatch {
                span,
                wanted,
                found,
            } => write!(f, "{span}: wanted {wanted}, found {found}"),
            Self::UnknownType { span, name } => write!(f, "{span}: no type is called {name}"),
            Self::ExtraField { span, field } => {
                write!(f, "{span}: nothing here declares a field {field}")
            }
            Self::EmptyList { span } => {
                write!(
                    f,
                    "{span}: what this empty list holds cannot be told from here"
                )
            }
            Self::DivideByZero { span } => write!(f, "{span}: this divides by zero"),
            Self::Cycle { name } => write!(f, "{name} is defined in terms of itself"),
            Self::NoEntry { name } => write!(f, "nothing is called {name}"),
            Self::BadSettings { path, reason } => write!(f, "{path}: {reason}"),
            Self::NoSource { path } => write!(f, "no wig source at {path}"),
        }
    }
}
