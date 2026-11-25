use std::collections::HashMap;

use crate::lang::attributes::attributes;
use crate::lang::attributes::named;
use crate::lang::attributes::takes_children;
use crate::lang::attributes::ELEMENTS;
use crate::lang::definition::Definition;
use crate::lang::error::Error;
use crate::lang::expr::Expr;
use crate::lang::expr::Kind;
use crate::lang::parameter::Parameter;
use crate::lang::r#type::Type;
use crate::lang::span::Span;
use crate::lang::type_field::TypeField;

const BASES: [&str; 4] = ["Num", "Str", "Color", "Node"];

pub struct Checker<'a> {
    definitions: &'a HashMap<String, Definition>,
}

impl<'a> Checker<'a> {
    pub fn new(definitions: &'a HashMap<String, Definition>) -> Self {
        Self { definitions }
    }

    pub fn check(&self) -> Result<(), Error> {
        let mut names: Vec<&String> = self.definitions.keys().collect();
        names.sort_unstable();

        for name in names {
            self.definition(&self.definitions[name])?;
        }

        Ok(())
    }

    fn definition(&self, definition: &Definition) -> Result<(), Error> {
        self.known(&definition.signature, definition.span)?;

        let mut locals = Vec::new();
        let mut result = &definition.signature;

        for parameter in &definition.parameters {
            let Type::Function(from, to) = result else {
                return Err(Error::Arity {
                    span: definition.span,
                    name: definition.name.clone(),
                    wanted: definition.parameters.len() - 1,
                    found: definition.parameters.len(),
                });
            };

            self.parameter(parameter, from, definition.span, &mut locals)?;
            result = to;
        }

        self.expect(&definition.body, result, &mut locals)
    }

    fn parameter(
        &self,
        parameter: &Parameter,
        declared: &Type,
        span: Span,
        locals: &mut Vec<(String, Type)>,
    ) -> Result<(), Error> {
        let fields = match parameter {
            Parameter::Name(name) => {
                locals.push((name.clone(), declared.clone()));

                return Ok(());
            }
            Parameter::Fields(fields) => fields,
        };

        let Type::Record(declared) = declared else {
            return Err(Error::Mismatch {
                span,
                wanted: "a record".to_owned(),
                found: declared.to_string(),
            });
        };

        for field in fields {
            let Some(found) = declared.iter().find(|other| other.name == *field) else {
                return Err(Error::MissingArgument {
                    span,
                    field: field.clone(),
                });
            };

            locals.push((field.clone(), found.of.clone()));
        }

        Ok(())
    }

    fn known(&self, of: &Type, span: Span) -> Result<(), Error> {
        match of {
            Type::Name(name) if BASES.contains(&name.as_str()) => Ok(()),
            Type::Name(name) => Err(Error::UnknownType {
                span,
                name: name.clone(),
            }),
            Type::List(of) => self.known(of, span),
            Type::Function(from, to) => {
                self.known(from, span)?;

                self.known(to, span)
            }
            Type::Record(fields) => {
                for field in fields {
                    self.known(&field.of, span)?;

                    if let Some(default) = &field.default {
                        self.expect(default, &field.of, &mut Vec::new())?;
                    }
                }

                Ok(())
            }
        }
    }

    fn expect(
        &self,
        expr: &Expr,
        wanted: &Type,
        locals: &mut Vec<(String, Type)>,
    ) -> Result<(), Error> {
        match (&expr.kind, wanted) {
            (Kind::Record(given), Type::Record(declared)) => {
                self.fields(given, declared, expr.span, locals)
            }
            (Kind::List(items), Type::List(of)) => {
                for item in items {
                    self.expect(item, of, locals)?;
                }

                Ok(())
            }
            (Kind::Let { name, value, body }, _) => {
                let of = self.infer(value, locals)?;
                locals.push((name.clone(), of));
                let result = self.expect(body, wanted, locals);
                locals.pop();

                result
            }
            _ => {
                let found = self.infer(expr, locals)?;

                if found.same(wanted) {
                    return Ok(());
                }

                Err(Error::Mismatch {
                    span: expr.span,
                    wanted: wanted.to_string(),
                    found: found.to_string(),
                })
            }
        }
    }

    fn fields(
        &self,
        given: &[(String, Expr)],
        declared: &[TypeField],
        span: Span,
        locals: &mut Vec<(String, Type)>,
    ) -> Result<(), Error> {
        for (name, value) in given {
            let Some(field) = declared.iter().find(|field| field.name == *name) else {
                return Err(Error::ExtraField {
                    span: value.span,
                    field: name.clone(),
                });
            };

            self.expect(value, &field.of, locals)?;
        }

        for field in declared {
            let given = given.iter().any(|(name, _)| *name == field.name);

            if !given && field.default.is_none() {
                return Err(Error::MissingArgument {
                    span,
                    field: field.name.clone(),
                });
            }
        }

        Ok(())
    }

    fn infer(&self, expr: &Expr, locals: &mut Vec<(String, Type)>) -> Result<Type, Error> {
        match &expr.kind {
            Kind::Number(_) => Ok(named("Num")),
            Kind::Text(_) => Ok(named("Str")),
            Kind::Colour(_) => Ok(named("Color")),
            Kind::Name(name) => self.name(name, expr.span, locals),
            Kind::Record(given) => {
                let mut fields = Vec::with_capacity(given.len());

                for (name, value) in given {
                    fields.push(TypeField {
                        name: name.clone(),
                        of: self.infer(value, locals)?,
                        default: None,
                    });
                }

                Ok(Type::Record(fields))
            }
            Kind::List(items) => {
                let Some((first, rest)) = items.split_first() else {
                    return Err(Error::EmptyList { span: expr.span });
                };

                let of = self.infer(first, locals)?;

                for item in rest {
                    self.expect(item, &of, locals)?;
                }

                Ok(Type::List(Box::new(of)))
            }
            Kind::Field { record, name } => {
                let found = self.infer(record, locals)?;

                let Type::Record(fields) = &found else {
                    return Err(Error::Mismatch {
                        span: expr.span,
                        wanted: "a record".to_owned(),
                        found: found.to_string(),
                    });
                };

                match fields.iter().find(|field| field.name == *name) {
                    Some(field) => Ok(field.of.clone()),
                    None => Err(Error::MissingArgument {
                        span: expr.span,
                        field: name.clone(),
                    }),
                }
            }
            Kind::Binary { left, right, .. } => {
                self.expect(left, &named("Num"), locals)?;
                self.expect(right, &named("Num"), locals)?;

                Ok(named("Num"))
            }
            Kind::Negate(inner) => {
                self.expect(inner, &named("Num"), locals)?;

                Ok(named("Num"))
            }
            Kind::Let { name, value, body } => {
                let of = self.infer(value, locals)?;
                locals.push((name.clone(), of));
                let result = self.infer(body, locals);
                locals.pop();

                result
            }
            Kind::Apply { .. } => self.apply(expr, locals),
        }
    }

    fn name(&self, name: &str, span: Span, locals: &mut [(String, Type)]) -> Result<Type, Error> {
        if let Some((_, of)) = locals.iter().rev().find(|(bound, _)| bound == name) {
            return Ok(of.clone());
        }

        if let Some(definition) = self.definitions.get(name) {
            return Ok(definition.signature.clone());
        }

        if attributes(name).is_some() {
            return Err(Error::Arity {
                span,
                name: name.to_owned(),
                wanted: 1,
                found: 0,
            });
        }

        Err(Error::Unknown {
            span,
            name: name.to_owned(),
        })
    }

    fn apply(&self, expr: &Expr, locals: &mut Vec<(String, Type)>) -> Result<Type, Error> {
        let mut arguments = Vec::new();
        let function = spine(expr, &mut arguments);

        if let Kind::Name(name) = &function.kind {
            if let Some(element) = ELEMENTS.iter().find(|element| *element == name) {
                return self.element(element, &arguments, expr.span, locals);
            }
        }

        let mut rest = self.infer(function, locals)?;

        for argument in &arguments {
            let Type::Function(from, to) = rest else {
                return Err(Error::Mismatch {
                    span: argument.span,
                    wanted: "a function".to_owned(),
                    found: rest.to_string(),
                });
            };

            self.expect(argument, &from, locals)?;
            rest = *to;
        }

        if let Type::Function(_, _) = rest {
            return Err(Error::Arity {
                span: expr.span,
                name: name_of(function),
                wanted: arguments.len() + 1,
                found: arguments.len(),
            });
        }

        Ok(rest)
    }

    fn element(
        &self,
        element: &'static str,
        arguments: &[&Expr],
        span: Span,
        locals: &mut Vec<(String, Type)>,
    ) -> Result<Type, Error> {
        let declared = attributes(element).unwrap_or_default();
        let wanted = usize::from(takes_children(element)) + 1;

        if arguments.is_empty() || arguments.len() > wanted {
            return Err(Error::Arity {
                span,
                name: element.to_owned(),
                wanted,
                found: arguments.len(),
            });
        }

        let given = self.infer(arguments[0], locals)?;

        let Type::Record(given) = given else {
            return Err(Error::Mismatch {
                span: arguments[0].span,
                wanted: "a record".to_owned(),
                found: given.to_string(),
            });
        };

        for field in &given {
            let Some(attribute) = declared.iter().find(|other| other.name == field.name) else {
                return Err(Error::UnknownField {
                    span: arguments[0].span,
                    element,
                    field: field.name.clone(),
                });
            };

            if !field.of.same(&attribute.of) {
                return Err(Error::Mismatch {
                    span: arguments[0].span,
                    wanted: format!("{} :: {}", attribute.name, attribute.of),
                    found: format!("{} :: {}", field.name, field.of),
                });
            }
        }

        for attribute in &declared {
            if attribute.required && !given.iter().any(|field| field.name == attribute.name) {
                return Err(Error::MissingField {
                    span: arguments[0].span,
                    element,
                    field: attribute.name,
                });
            }
        }

        if let Some(children) = arguments.get(1) {
            self.expect(children, &Type::List(Box::new(named("Node"))), locals)?;
        }

        Ok(named("Node"))
    }
}

fn spine<'a>(expr: &'a Expr, arguments: &mut Vec<&'a Expr>) -> &'a Expr {
    match &expr.kind {
        Kind::Apply { function, argument } => {
            let head = spine(function, arguments);
            arguments.push(argument);

            head
        }
        _ => expr,
    }
}

fn name_of(expr: &Expr) -> String {
    match &expr.kind {
        Kind::Name(name) => name.clone(),
        _ => "this".to_owned(),
    }
}
