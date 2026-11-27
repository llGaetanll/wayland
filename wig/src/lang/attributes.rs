use crate::color::Color;
use crate::lang::attribute::Attribute;
use crate::lang::expr::Expr;
use crate::lang::expr::Kind;
use crate::lang::r#type::Type;
use crate::lang::span::Span;
use crate::lang::type_field::TypeField;

pub const ELEMENTS: [&str; 2] = ["box", "text"];

pub fn signature(element: &str) -> Option<Type> {
    let fields = attributes(element)?
        .into_iter()
        .map(|attribute| TypeField {
            name: attribute.name.to_owned(),
            of: attribute.of,
            default: attribute.default,
        })
        .collect();

    let result = named("Node");

    let of = match takes_children(element) {
        true => Type::Function(
            Box::new(Type::List(Box::new(named("Node")))),
            Box::new(result),
        ),
        false => result,
    };

    Some(Type::Function(Box::new(Type::Record(fields)), Box::new(of)))
}

pub fn attributes(element: &str) -> Option<Vec<Attribute>> {
    let shared = vec![
        required("id", named("Str")),
        defaulted("opacity", named("Num"), number(1.0)),
        defaulted("at", position(), origin()),
    ];

    match element {
        "box" => {
            let mut out = shared;
            out.push(required("width", named("Num")));
            out.push(required("height", named("Num")));
            out.push(defaulted("radius", named("Num"), number(0.0)));
            out.push(defaulted(
                "background",
                named("Color"),
                colour(Color::rgba(0, 0, 0, 0.0)),
            ));

            Some(out)
        }
        "text" => {
            let mut out = shared;
            out.push(required("content", named("Str")));

            Some(out)
        }
        _ => None,
    }
}

pub fn takes_children(element: &str) -> bool {
    element == "box"
}

pub fn named(name: &str) -> Type {
    Type::Name(name.to_owned())
}

fn position() -> Type {
    Type::Record(vec![coordinate("x"), coordinate("y")])
}

fn coordinate(name: &str) -> TypeField {
    TypeField {
        name: name.to_owned(),
        of: named("Num"),
        default: None,
    }
}

fn origin() -> Expr {
    Expr {
        kind: Kind::Record(vec![
            ("x".to_owned(), number(0.0)),
            ("y".to_owned(), number(0.0)),
        ]),
        span: Span::default(),
    }
}

fn number(value: f64) -> Expr {
    Expr {
        kind: Kind::Number(value),
        span: Span::default(),
    }
}

fn colour(value: Color) -> Expr {
    Expr {
        kind: Kind::Colour(value),
        span: Span::default(),
    }
}

fn required(name: &'static str, of: Type) -> Attribute {
    Attribute {
        name,
        of,
        default: None,
    }
}

fn defaulted(name: &'static str, of: Type, default: Expr) -> Attribute {
    Attribute {
        name,
        of,
        default: Some(default),
    }
}
