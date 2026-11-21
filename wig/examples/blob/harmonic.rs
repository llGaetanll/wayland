pub struct Harmonic {
    pub lobes: f64,
    pub amount: f64,
    pub speed: f64,
}

impl Harmonic {
    pub fn offset(&self, angle: f64, time: f64) -> f64 {
        self.amount * (self.lobes * angle + self.speed * time).sin()
    }
}
