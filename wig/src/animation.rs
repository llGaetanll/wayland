use crate::lerp::color;
use crate::lerp::scalar;
use crate::mismatch::Mismatch;
use crate::node::Node;
use crate::position::Position;
use crate::style::Style;

pub struct Animation {
    keyframes: Vec<Node>,
}

impl Animation {
    pub fn new(keyframes: Vec<Node>) -> Result<Self, Mismatch> {
        let Some(first) = keyframes.first() else {
            return Err(Mismatch::TooFewKeyframes);
        };

        if keyframes.len() < 2 {
            return Err(Mismatch::TooFewKeyframes);
        }

        for keyframe in &keyframes[1..] {
            check(first, keyframe, &first.id)?;
        }

        Ok(Self { keyframes })
    }

    pub fn keyframes(&self) -> &[Node] {
        &self.keyframes
    }

    pub fn sample(&self, p: f64) -> Node {
        let p = p.clamp(0.0, 1.0);
        let last = self.keyframes.len() - 1;
        let scaled = p * last as f64;
        let segment = (scaled.floor() as usize).min(last - 1);
        let t = scaled - segment as f64;

        blend(&self.keyframes[segment], &self.keyframes[segment + 1], t)
    }
}

fn check(a: &Node, b: &Node, path: &str) -> Result<(), Mismatch> {
    if a.id != b.id {
        return Err(Mismatch::Id {
            path: path.to_owned(),
            found: b.id.clone(),
        });
    }

    if a.element != b.element {
        return Err(Mismatch::Element {
            path: path.to_owned(),
        });
    }

    if a.children.len() != b.children.len() {
        return Err(Mismatch::Children {
            path: path.to_owned(),
            counts: (a.children.len(), b.children.len()),
        });
    }

    for (property, set) in [
        ("width", a.style.width.is_some() == b.style.width.is_some()),
        (
            "height",
            a.style.height.is_some() == b.style.height.is_some(),
        ),
        (
            "background",
            a.style.background.is_some() == b.style.background.is_some(),
        ),
    ] {
        if !set {
            return Err(Mismatch::Property {
                path: path.to_owned(),
                property,
            });
        }
    }

    for (left, right) in a.children.iter().zip(b.children.iter()) {
        check(left, right, &format!("{path}/{}", left.id))?;
    }

    Ok(())
}

fn blend(a: &Node, b: &Node, t: f64) -> Node {
    Node {
        id: a.id.clone(),
        element: a.element.clone(),
        style: blend_style(&a.style, &b.style, t),
        children: a
            .children
            .iter()
            .zip(b.children.iter())
            .map(|(left, right)| blend(left, right, t))
            .collect(),
    }
}

fn blend_style(a: &Style, b: &Style, t: f64) -> Style {
    Style {
        width: blend_option(a.width, b.width, t),
        height: blend_option(a.height, b.height, t),
        border_radius: scalar(a.border_radius, b.border_radius, t),
        background: match (a.background, b.background) {
            (Some(left), Some(right)) => Some(color(left, right, t)),
            _ => a.background,
        },
        opacity: scalar(a.opacity, b.opacity, t),
        position: Position {
            x: scalar(a.position.x, b.position.x, t),
            y: scalar(a.position.y, b.position.y, t),
        },
    }
}

fn blend_option(a: Option<f64>, b: Option<f64>, t: f64) -> Option<f64> {
    match (a, b) {
        (Some(left), Some(right)) => Some(scalar(left, right, t)),
        _ => a,
    }
}
