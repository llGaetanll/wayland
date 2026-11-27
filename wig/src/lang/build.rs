use crate::color::Color;
use crate::element::Element;
use crate::lang::error::Error;
use crate::lang::span::Span;
use crate::lang::value::Value;
use crate::node::Node;
use crate::position::Position;
use crate::style::Style;

pub fn element(
    name: &'static str,
    fields: Vec<(String, Value)>,
    given: Option<Value>,
    span: Span,
) -> Result<Node, Error> {
    let mut id = None;
    let mut content = None;
    let mut style = Style::default();

    let children = match (name, given) {
        (_, None) => Vec::new(),
        ("box", Some(value)) => nodes(value, span)?,
        (_, Some(_)) => {
            return Err(Error::Arity {
                span,
                name: name.to_owned(),
                wanted: 1,
                found: 2,
            })
        }
    };

    for (field, value) in fields {
        match (name, field.as_str()) {
            (_, "id") => id = Some(text(value, span)?),
            (_, "opacity") => style.opacity = number(value, span)?,
            (_, "at") => style.position = position(value, span)?,
            ("box", "width") => style.width = Some(number(value, span)?),
            ("box", "height") => style.height = Some(number(value, span)?),
            ("box", "radius") => style.border_radius = number(value, span)?,
            ("box", "background") => style.background = Some(colour(value, span)?),
            ("text", "content") => content = Some(text(value, span)?),
            _ => {
                return Err(Error::UnknownField {
                    span,
                    element: name,
                    field,
                })
            }
        }
    }

    let Some(id) = id else {
        return Err(Error::MissingField {
            span,
            element: name,
            field: "id",
        });
    };

    let element = match name {
        "text" => match content {
            Some(content) => Element::Text(content),
            None => {
                return Err(Error::MissingField {
                    span,
                    element: name,
                    field: "content",
                })
            }
        },
        _ => Element::Box,
    };

    Ok(Node {
        id,
        element,
        style,
        children,
    })
}

fn number(value: Value, span: Span) -> Result<f64, Error> {
    match value {
        Value::Number(number) => Ok(number),
        found => Err(Error::WrongType {
            span,
            wanted: "a number",
            found: found.name(),
        }),
    }
}

fn text(value: Value, span: Span) -> Result<String, Error> {
    match value {
        Value::Text(text) => Ok(text),
        found => Err(Error::WrongType {
            span,
            wanted: "a string",
            found: found.name(),
        }),
    }
}

fn colour(value: Value, span: Span) -> Result<Color, Error> {
    match value {
        Value::Colour(colour) => Ok(colour),
        found => Err(Error::WrongType {
            span,
            wanted: "a colour",
            found: found.name(),
        }),
    }
}

fn position(value: Value, span: Span) -> Result<Position, Error> {
    let Value::Record(fields) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a position",
            found: value.name(),
        });
    };

    let mut position = Position::at(0.0, 0.0);

    for (field, value) in fields {
        match field.as_str() {
            "x" => position.x = number(value, span)?,
            "y" => position.y = number(value, span)?,
            field => {
                return Err(Error::UnknownField {
                    span,
                    element: "a position",
                    field: field.to_owned(),
                })
            }
        }
    }

    Ok(position)
}

fn nodes(value: Value, span: Span) -> Result<Vec<Node>, Error> {
    let Value::List(items) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a list of nodes",
            found: value.name(),
        });
    };

    items
        .into_iter()
        .map(|item| match item {
            Value::Element(node) => Ok(node),
            found => Err(Error::WrongType {
                span,
                wanted: "a node",
                found: found.name(),
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::color::Color;
    use crate::lang::attributes::attributes;
    use crate::lang::attributes::ELEMENTS;
    use crate::lang::build::element;
    use crate::lang::r#type::Type;
    use crate::lang::span::Span;
    use crate::lang::value::Value;

    fn sample(of: &Type) -> Value {
        match of {
            Type::Name(name) if name == "Num" => Value::Number(1.0),
            Type::Name(name) if name == "Str" => Value::Text("x".to_owned()),
            Type::Name(name) if name == "Color" => Value::Colour(Color::rgb(1, 2, 3)),
            Type::Record(fields) => Value::Record(
                fields
                    .iter()
                    .map(|field| (field.name.clone(), sample(&field.of)))
                    .collect(),
            ),
            of => panic!("nothing samples {of}"),
        }
    }

    #[test]
    fn every_attribute_the_checker_knows_is_one_the_builder_takes() {
        for element_name in ELEMENTS {
            let declared = attributes(element_name).expect("the element has attributes");

            for attribute in &declared {
                let fields: Vec<(String, Value)> = declared
                    .iter()
                    .filter(|other| other.default.is_none() || other.name == attribute.name)
                    .map(|other| (other.name.to_owned(), sample(&other.of)))
                    .collect();

                let built = element(element_name, fields, None, Span::default());

                assert!(
                    built.is_ok(),
                    "{element_name} will not take {}",
                    attribute.name
                );
            }
        }
    }
}
