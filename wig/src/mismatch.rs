use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

#[derive(Clone, Debug, PartialEq)]
pub enum Mismatch {
    TooFewKeyframes,
    Id {
        path: String,
        found: String,
    },
    Element {
        path: String,
    },
    Children {
        path: String,
        counts: (usize, usize),
    },
    Property {
        path: String,
        property: &'static str,
    },
}

impl Display for Mismatch {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::TooFewKeyframes => write!(f, "an animation needs at least two keyframes"),
            Self::Id { path, found } => write!(f, "{path}: expected this id, found {found}"),
            Self::Element { path } => write!(f, "{path}: the element differs between keyframes"),
            Self::Children { path, counts } => write!(
                f,
                "{path}: {} children in one keyframe, {} in another",
                counts.0, counts.1
            ),
            Self::Property { path, property } => {
                write!(
                    f,
                    "{path}: {property} is set in one keyframe but not another"
                )
            }
        }
    }
}
