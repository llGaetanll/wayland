use crate::lang::attribute::Attribute;
use crate::lang::r#type::Type;
use crate::lang::type_field::TypeField;

pub const ELEMENTS: [&str; 2] = ["box", "text"];

pub fn attributes(element: &str) -> Option<Vec<Attribute>> {
    let mut out = vec![
        required("id", named("Str")),
        optional("width", named("Num")),
        optional("height", named("Num")),
        optional("radius", named("Num")),
        optional("background", named("Color")),
        optional("opacity", named("Num")),
        optional("at", position()),
    ];

    match element {
        "box" => Some(out),
        "text" => {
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

pub fn position() -> Type {
    Type::Record(vec![field("x"), field("y")])
}

fn field(name: &str) -> TypeField {
    TypeField {
        name: name.to_owned(),
        of: named("Num"),
        default: None,
    }
}

fn required(name: &'static str, of: Type) -> Attribute {
    Attribute {
        name,
        of,
        required: true,
    }
}

fn optional(name: &'static str, of: Type) -> Attribute {
    Attribute {
        name,
        of,
        required: false,
    }
}
