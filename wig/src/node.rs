use crate::element::Element;
use crate::style::Style;

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub element: Element,
    pub style: Style,
    pub children: Vec<Node>,
}
