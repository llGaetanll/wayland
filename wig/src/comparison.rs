pub struct Comparison {
    pub width: i32,
    pub height: i32,
    pub differing: usize,
}

impl Comparison {
    pub fn total(&self) -> usize {
        (self.width as usize) * (self.height as usize)
    }

    pub fn matches(&self) -> bool {
        self.differing == 0
    }
}
