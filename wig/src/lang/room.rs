#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub depth: usize,
    pub used: usize,
    pub reserved: usize,
}

impl Room {
    pub fn at(depth: usize) -> Self {
        Self {
            depth,
            used: 0,
            reserved: 0,
        }
    }

    pub fn after(self, used: usize) -> Self {
        Self { used, ..self }
    }

    pub fn before(self, reserved: usize) -> Self {
        Self { reserved, ..self }
    }

    pub fn inside(self) -> Self {
        Self::at(self.depth + 1)
    }
}
