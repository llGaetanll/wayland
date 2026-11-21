use gtk::cairo::Context;
use gtk::cairo::Error;
use gtk::cairo::RadialGradient;

use crate::harmonic::Harmonic;

const POINTS: usize = 64;

pub struct Blob {
    harmonics: [Harmonic; 3],
}

impl Blob {
    pub fn new() -> Self {
        Self {
            harmonics: [
                Harmonic {
                    lobes: 3.0,
                    amount: 0.11,
                    speed: 0.7,
                },
                Harmonic {
                    lobes: 5.0,
                    amount: 0.07,
                    speed: -1.1,
                },
                Harmonic {
                    lobes: 2.0,
                    amount: 0.05,
                    speed: 0.4,
                },
            ],
        }
    }

    pub fn draw(&self, cr: &Context, width: f64, height: f64, time: f64) -> Result<(), Error> {
        let cx = width / 2.0;
        let cy = height / 2.0;
        let base = 0.34 * width.min(height) * (1.0 + 0.04 * (0.9 * time).sin());

        let points = self.points(cx, cy, base, time);
        trace_closed(cr, &points);

        let gradient = RadialGradient::new(
            cx - base * 0.35,
            cy - base * 0.45,
            base * 0.05,
            cx,
            cy,
            base * 1.4,
        );
        gradient.add_color_stop_rgba(0.0, 0.98, 0.56, 0.38, 1.0);
        gradient.add_color_stop_rgba(0.6, 0.78, 0.29, 0.19, 1.0);
        gradient.add_color_stop_rgba(1.0, 0.44, 0.13, 0.26, 1.0);

        cr.set_source(&gradient)?;
        cr.fill_preserve()?;

        cr.set_source_rgba(1.0, 0.88, 0.80, 0.35);
        cr.set_line_width(1.5);
        cr.stroke()?;

        Ok(())
    }

    fn points(&self, cx: f64, cy: f64, base: f64, time: f64) -> [(f64, f64); POINTS] {
        let mut points = [(0.0, 0.0); POINTS];

        for (i, point) in points.iter_mut().enumerate() {
            let angle = std::f64::consts::TAU * i as f64 / POINTS as f64;
            let wobble: f64 = self.harmonics.iter().map(|h| h.offset(angle, time)).sum();
            let radius = base * (1.0 + wobble);

            *point = (cx + radius * angle.cos(), cy + radius * angle.sin());
        }

        points
    }
}

fn trace_closed(cr: &Context, points: &[(f64, f64)]) {
    let n = points.len();
    cr.move_to(points[0].0, points[0].1);

    for i in 0..n {
        let prev = points[(i + n - 1) % n];
        let here = points[i];
        let next = points[(i + 1) % n];
        let after = points[(i + 2) % n];

        cr.curve_to(
            here.0 + (next.0 - prev.0) / 6.0,
            here.1 + (next.1 - prev.1) / 6.0,
            next.0 - (after.0 - here.0) / 6.0,
            next.1 - (after.1 - here.1) / 6.0,
            next.0,
            next.1,
        );
    }

    cr.close_path();
}
