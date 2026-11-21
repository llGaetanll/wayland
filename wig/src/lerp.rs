use crate::color::Color;

pub fn scalar(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

pub fn color(a: Color, b: Color, t: f64) -> Color {
    Color {
        r: channel(a.r, b.r, t),
        g: channel(a.g, b.g, t),
        b: channel(a.b, b.b, t),
        a: scalar(a.a, b.a, t),
    }
}

fn channel(a: u8, b: u8, t: f64) -> u8 {
    scalar(f64::from(a), f64::from(b), t)
        .round()
        .clamp(0.0, 255.0) as u8
}
