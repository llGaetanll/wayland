use crate::lang::type_field::TypeField;

#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    Name(String),
    Function(Box<Type>, Box<Type>),
    List(Box<Type>),
    Record(Vec<TypeField>),
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Name(name) => write!(f, "{name}"),
            Self::Function(from, to) => match **from {
                Self::Function(_, _) => write!(f, "({from}) -> {to}"),
                _ => write!(f, "{from} -> {to}"),
            },
            Self::List(of) => write!(f, "[{of}]"),
            Self::Record(fields) => {
                write!(f, "{{ ")?;

                for (at, field) in fields.iter().enumerate() {
                    let default = match &field.default {
                        Some(default) => format!(" = {default}"),
                        None => String::new(),
                    };
                    let comma = if at + 1 == fields.len() { "" } else { "," };

                    write!(f, "{} :: {}{default}{comma} ", field.name, field.of)?;
                }

                write!(f, "}}")
            }
        }
    }
}

impl Type {
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Name(left), Self::Name(right)) => left == right,
            (Self::List(left), Self::List(right)) => left.same(right),
            (Self::Function(left, from), Self::Function(right, to)) => {
                left.same(right) && from.same(to)
            }
            (Self::Record(left), Self::Record(right)) => {
                left.len() == right.len()
                    && left.iter().all(|field| {
                        right
                            .iter()
                            .any(|other| other.name == field.name && other.of.same(&field.of))
                    })
            }
            _ => false,
        }
    }

    pub fn arguments(&self) -> Vec<&Self> {
        let mut out = Vec::new();
        let mut rest = self;

        while let Self::Function(from, to) = rest {
            out.push(&**from);
            rest = to;
        }

        out
    }
}
