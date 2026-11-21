use crate::node::Node;

pub trait Backend {
    fn render(&mut self, root: &Node);
}
