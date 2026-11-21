#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

impl Position {
    pub const fn at(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}
