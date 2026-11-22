use crate::color::Color;
use crate::node::Node;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
    Colour(Color),
    Record(Vec<(String, Value)>),
    List(Vec<Value>),
    Tuple(Vec<Value>),
    Element(Node),
    Function(String),
}

impl Value {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Number(_) => "a number",
            Self::Text(_) => "a string",
            Self::Colour(_) => "a colour",
            Self::Record(_) => "a record",
            Self::List(_) => "a list",
            Self::Tuple(_) => "a tuple",
            Self::Element(_) => "a node",
            Self::Function(_) => "a function",
        }
    }
}
