use std::fs;
use std::path::PathBuf;

use tracing::error;
use tracing::info;

use crate::backend::Backend;
use crate::node::Node;
use crate::svg::to_svg;

pub struct SvgBackend {
    path: PathBuf,
}

impl SvgBackend {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl Backend for SvgBackend {
    fn render(&mut self, root: &Node) {
        match fs::write(&self.path, to_svg(root)) {
            Ok(()) => info!(path = %self.path.display(), "frame written"),
            Err(err) => error!(%err, path = %self.path.display(), "frame not written"),
        }
    }
}
