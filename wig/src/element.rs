#[derive(Clone, Debug, Default, PartialEq)]
pub enum Element {
    #[default]
    Box,
    Text(String),
}
