#[derive(Clone, Debug, PartialEq)]
pub enum Parameter {
    Name(String),
    Fields(Vec<String>),
}
