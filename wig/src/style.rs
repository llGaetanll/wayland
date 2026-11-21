use crate::color::Color;
use crate::position::Position;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub border_radius: f64,
    pub background: Option<Color>,
    pub opacity: f64,
    pub position: Position,
}

impl Default for Style {
    fn default() -> Self {
        Self {
            width: None,
            height: None,
            border_radius: 0.0,
            background: None,
            opacity: 1.0,
            position: Position::default(),
        }
    }
}
