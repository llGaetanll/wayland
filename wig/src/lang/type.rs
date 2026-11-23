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
                    let comma = if at + 1 == fields.len() { "" } else { "," };

                    write!(f, "{} :: {}{comma} ", field.name, field.of)?;
                }

                write!(f, "}}")
            }
        }
    }
}
