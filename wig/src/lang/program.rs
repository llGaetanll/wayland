use std::collections::HashMap;

use crate::lang::attributes::signature;
use crate::lang::attributes::ELEMENTS;
use crate::lang::build::element as element_from;
use crate::lang::checker::Checker;
use crate::lang::definition::Definition;
use crate::lang::error::Error;
use crate::lang::expr::Expr;
use crate::lang::expr::Kind;
use crate::lang::lexer::Lexer;
use crate::lang::operator::Operator;
use crate::lang::parameter::Parameter;
use crate::lang::parser::Parser;
use crate::lang::r#type::Type;
use crate::lang::span::Span;
use crate::lang::value::Value;
use crate::node::Node;

pub struct Program {
    definitions: HashMap<String, Definition>,
}

impl Program {
    pub fn parse(source: &str) -> Result<Self, Error> {
        let mut definitions = HashMap::new();

        for definition in Parser::new(Lexer::new(source).tokens()?).definitions()? {
            if definitions.contains_key(&definition.name) {
                return Err(Error::Duplicate {
                    span: definition.span,
                    name: definition.name,
                });
            }

            definitions.insert(definition.name.clone(), definition);
        }

        Checker::new(&definitions).check()?;

        Ok(Self { definitions })
    }

    pub fn signature(&self, name: &str) -> Option<&Type> {
        self.definitions
            .get(name)
            .map(|definition| &definition.signature)
    }

    pub fn names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.definitions.keys().map(String::as_str).collect();
        names.sort_unstable();

        names
    }

    pub fn node(&self, entry: &str) -> Result<Node, Error> {
        let Some(definition) = self.definitions.get(entry) else {
            return Err(Error::NoEntry {
                name: entry.to_owned(),
            });
        };

        let value = self.eval(
            &definition.body,
            &mut Vec::new(),
            &mut vec![entry.to_owned()],
        )?;

        match value {
            Value::Element(node) => Ok(node),
            found => Err(Error::WrongType {
                span: definition.span,
                wanted: "a node",
                found: found.name(),
            }),
        }
    }

    fn eval(
        &self,
        expr: &Expr,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        match &expr.kind {
            Kind::Number(value) => Ok(Value::Number(*value)),
            Kind::Text(value) => Ok(Value::Text(value.clone())),
            Kind::Colour(value) => Ok(Value::Colour(*value)),
            Kind::Name(name) => self.name(name, expr.span, locals, running),
            Kind::Record(fields) => {
                let mut out = Vec::with_capacity(fields.len());

                for (name, value) in fields {
                    out.push((name.clone(), self.eval(value, locals, running)?));
                }

                Ok(Value::Record(out))
            }
            Kind::List(items) => Ok(Value::List(self.each(items, locals, running)?)),
            Kind::Let { name, value, body } => {
                let value = self.eval(value, locals, running)?;
                locals.push((name.clone(), value));
                let result = self.eval(body, locals, running);
                locals.pop();

                result
            }
            Kind::Field { record, name } => self.field(record, name, expr.span, locals, running),
            Kind::Apply { .. } => {
                let mut arguments = Vec::new();
                let function = spine(expr, &mut arguments);

                self.call(function, &arguments, expr.span, locals, running)
            }
            Kind::Binary {
                operator,
                left,
                right,
            } => {
                let left = self.number(left, locals, running)?;
                let right = self.number(right, locals, running)?;

                if *operator == Operator::Divide && right == 0.0 {
                    return Err(Error::DivideByZero { span: expr.span });
                }

                Ok(Value::Number(operator.apply(left, right)))
            }
            Kind::Negate(inner) => Ok(Value::Number(-self.number(inner, locals, running)?)),
        }
    }

    fn number(
        &self,
        expr: &Expr,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<f64, Error> {
        match self.eval(expr, locals, running)? {
            Value::Number(number) => Ok(number),
            found => Err(Error::WrongType {
                span: expr.span,
                wanted: "a number",
                found: found.name(),
            }),
        }
    }

    fn each(
        &self,
        items: &[Expr],
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Vec<Value>, Error> {
        items
            .iter()
            .map(|item| self.eval(item, locals, running))
            .collect()
    }

    fn field(
        &self,
        record: &Expr,
        name: &str,
        span: Span,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let found = self.eval(record, locals, running)?;

        let Value::Record(fields) = found else {
            return Err(Error::WrongType {
                span,
                wanted: "a record",
                found: found.name(),
            });
        };

        match fields.into_iter().find(|(field, _)| field == name) {
            Some((_, value)) => Ok(value),
            None => Err(Error::MissingArgument {
                span,
                field: name.to_owned(),
            }),
        }
    }

    fn name(
        &self,
        name: &str,
        span: Span,
        locals: &mut [(String, Value)],
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        if let Some((_, value)) = locals.iter().rev().find(|(bound, _)| bound == name) {
            return Ok(value.clone());
        }

        if ELEMENTS.contains(&name) {
            return Ok(Value::Function(name.to_owned()));
        }

        let Some(definition) = self.definitions.get(name) else {
            return Err(Error::Unknown {
                span,
                name: name.to_owned(),
            });
        };

        if !definition.parameters.is_empty() {
            return Ok(Value::Function(name.to_owned()));
        }

        if running.iter().any(|started| started == name) {
            return Err(Error::Cycle {
                name: name.to_owned(),
            });
        }

        running.push(name.to_owned());
        let value = self.eval(&definition.body, &mut Vec::new(), running);
        running.pop();

        value
    }

    fn call(
        &self,
        function: &Expr,
        arguments: &[&Expr],
        span: Span,
        locals: &mut Vec<(String, Value)>,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let Value::Function(name) = self.eval(function, locals, running)? else {
            return Err(Error::NotCallable { span });
        };

        let values = arguments
            .iter()
            .map(|argument| self.eval(argument, locals, running))
            .collect::<Result<Vec<Value>, Error>>()?;

        if let Some(found) = ELEMENTS.iter().find(|element| **element == name) {
            return self.element(found, values, span, running);
        }

        let Some(definition) = self.definitions.get(&name) else {
            return Err(Error::Unknown { span, name });
        };

        if definition.parameters.len() != values.len() {
            return Err(Error::Arity {
                span,
                name,
                wanted: definition.parameters.len(),
                found: values.len(),
            });
        }

        if running.contains(&name) {
            return Err(Error::Cycle { name });
        }

        let mut inner = Vec::new();
        let declared = definition.signature.arguments();

        for (at, (parameter, value)) in definition.parameters.iter().zip(values).enumerate() {
            let value = match declared.get(at) {
                Some(of) => self.complete(value, of, running)?,
                None => value,
            };

            bind(parameter, value, span, &mut inner)?;
        }

        running.push(name);
        let value = self.eval(&definition.body, &mut inner, running);
        running.pop();

        value
    }

    fn complete(
        &self,
        value: Value,
        declared: &Type,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let Type::Record(fields) = declared else {
            return Ok(value);
        };

        let mut given = match value {
            Value::Record(given) => given,
            found => return Ok(found),
        };

        for field in fields {
            let Some(default) = &field.default else {
                continue;
            };

            if given.iter().any(|(name, _)| *name == field.name) {
                continue;
            }

            let value = self.eval(default, &mut Vec::new(), running)?;
            given.push((field.name.clone(), value));
        }

        Ok(Value::Record(given))
    }

    fn element(
        &self,
        element: &'static str,
        mut values: Vec<Value>,
        span: Span,
        running: &mut Vec<String>,
    ) -> Result<Value, Error> {
        let Some(Type::Function(attributes, _)) = signature(element) else {
            return Err(Error::Unknown {
                span,
                name: element.to_owned(),
            });
        };

        if values.is_empty() || values.len() > 2 {
            return Err(Error::Arity {
                span,
                name: element.to_owned(),
                wanted: 1,
                found: values.len(),
            });
        }

        let given = self.complete(values.remove(0), &attributes, running)?;
        let children = (!values.is_empty()).then(|| values.remove(0));

        match given {
            Value::Record(fields) => Ok(Value::Element(element_from(
                element, fields, children, span,
            )?)),
            found => Err(Error::WrongType {
                span,
                wanted: "a record",
                found: found.name(),
            }),
        }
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

fn bind(
    parameter: &Parameter,
    value: Value,
    span: Span,
    out: &mut Vec<(String, Value)>,
) -> Result<(), Error> {
    let fields = match parameter {
        Parameter::Name(name) => {
            out.push((name.clone(), value));

            return Ok(());
        }
        Parameter::Fields(fields) => fields,
    };

    let Value::Record(given) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a record",
            found: value.name(),
        });
    };

    for field in fields {
        let Some((_, value)) = given.iter().find(|(name, _)| name == field) else {
            return Err(Error::MissingArgument {
                span,
                field: field.clone(),
            });
        };

        out.push((field.clone(), value.clone()));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::element::Element;
    use crate::lang::error::Error;
    use crate::lang::program::Program;
    use crate::lang::r#type::Type;

    const UI: &str = include_str!("../../components/ui.wig");
    const DEMO: &str = include_str!("../../components/demo.wig");
    const CARD: &str = include_str!("../../examples/card.wig");

    fn parse(source: &str) -> Program {
        match Program::parse(source) {
            Ok(program) => program,
            Err(err) => panic!("{err}"),
        }
    }

    fn refuse(source: &str) -> Error {
        match Program::parse(source) {
            Ok(_) => panic!("the source was accepted"),
            Err(err) => err,
        }
    }

    #[test]
    fn builds_a_tree_from_a_signature_a_component_and_children() {
        let program = parse(
            r#"
            let accent :: Color
            let accent = #c84b31

            let swatch :: Str -> Color -> Node
            let swatch id fill =
                box { id, background = fill, width = 96, height = 64, at = { x = 4, y = 8 } } []

            let main :: Node
            let main =
                box { id = "root", width = 320, height = 200 } [
                    swatch "swatch" accent,
                    text { id = "t", content = "hi" } ]
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.id, "root");
        assert_eq!(tree.style.height, Some(200.0));
        assert_eq!(tree.children.len(), 2);
        assert_eq!(tree.children[0].id, "swatch");
        assert_eq!(tree.children[0].style.width, Some(96.0));
        assert_eq!(tree.children[0].style.position.x, 4.0);
        assert_eq!(
            tree.children[0].style.background.map(|colour| colour.r),
            Some(200)
        );
        assert_eq!(tree.children[1].element, Element::Text("hi".into()));
    }

    #[test]
    fn a_binding_holds_for_the_body_that_follows_it() {
        let program = parse(
            r#"
            let main :: Node
            let main = let name = "root" in box { id = name, width = 1, height = 1 } []
            "#,
        );

        assert_eq!(program.node("main").expect("the tree builds").id, "root");
    }

    #[test]
    fn a_field_may_be_punned_and_a_parameter_destructured() {
        let program = parse(
            r#"
            let dot :: { id :: Str, at :: { x :: Num, y :: Num } } -> Node
            let dot { id, at } = box { id, at, width = 10, height = 10 } []

            let main :: Node
            let main = dot { id = "dot", at = { x = 3, y = 4 } }
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.id, "dot");
        assert_eq!(tree.style.width, Some(10.0));
        assert_eq!(tree.style.position.y, 4.0);
    }

    #[test]
    fn a_comment_runs_across_lines() {
        let program = parse(
            r#"
            --[[ a comment
                 that keeps
                 going ]]--
            let main :: Node
            let main = box { id = "root", width = 1, height = 1 } [] -- and one that does not
            "#,
        );

        assert_eq!(program.node("main").expect("the tree builds").id, "root");
    }

    #[test]
    fn a_field_is_read_from_a_record_and_from_one_inside_it() {
        let program = parse(
            r#"
            let theme :: { ink :: { paper :: Color }, size :: Num }
            let theme = { ink = { paper = #ececf0 }, size = 32 }

            let main :: Node
            let main =
                box { id = "root", background = theme.ink.paper, width = theme.size,
                      height = 1 } []
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.style.background.map(|colour| colour.r), Some(236));
        assert_eq!(tree.style.width, Some(32.0));
    }

    #[test]
    fn a_field_binds_tighter_than_application() {
        let program = parse(
            r#"
            let wrap :: Str -> Node
            let wrap id = box { id, width = 1, height = 1 } []

            let main :: Node
            let main = wrap { name = "root" }.name
            "#,
        );

        assert_eq!(program.node("main").expect("the tree builds").id, "root");
    }

    #[test]
    fn multiplication_binds_tighter_than_addition_and_parentheses_win() {
        let program = parse(
            r#"
            let main :: Node
            let main = box { id = "root", width = 2 + 3 * 4, height = (2 + 3) * 4 } []
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.style.width, Some(14.0));
        assert_eq!(tree.style.height, Some(20.0));
    }

    #[test]
    fn subtraction_is_left_associative() {
        let program = parse(
            r#"let main :: Node let main = box { id = "x", width = 10 - 3 - 2, height = 1 } []"#,
        );

        assert_eq!(
            program.node("main").expect("the tree builds").style.width,
            Some(5.0)
        );
    }

    #[test]
    fn application_binds_tighter_than_an_operator() {
        let program = parse(
            r#"
            let half :: Num -> Num
            let half n = n / 2

            let main :: Node
            let main = box { id = "root", width = half 20 + 4, height = half 20 -1 } []
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.style.width, Some(14.0));
        assert_eq!(tree.style.height, Some(9.0));
    }

    #[test]
    fn a_minus_negates_where_a_value_is_expected() {
        let program = parse(
            r#"
            let main :: Node
            let main = box { id = "root", at = { x = -4, y = 2 - -3 }, width = 1, height = 1 } []
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.style.position.x, -4.0);
        assert_eq!(tree.style.position.y, 5.0);
    }

    #[test]
    fn a_division_by_zero_is_refused() {
        let program =
            parse(r#"let main :: Node let main = box { id = "x", width = 10 / 0, height = 1 } []"#);

        assert!(matches!(
            program.node("main"),
            Err(Error::DivideByZero { .. })
        ));
    }

    #[test]
    fn arithmetic_on_something_that_is_not_a_number_is_refused() {
        let found = refuse(
            r#"let main :: Node let main = box { id = "x", width = #c84b31 + 1, height = 1 } []"#,
        );

        assert!(matches!(found, Error::Mismatch { .. }));
    }

    #[test]
    fn a_field_a_record_does_not_have_is_refused() {
        let found = refuse(
            r#"
            let theme :: { paper :: Color }
            let theme = { paper = #ececf0 }

            let main :: Node
            let main = box { id = "root", background = theme.accent, width = 1, height = 1 } []
            "#,
        );

        assert!(matches!(found, Error::MissingArgument { .. }));
    }

    #[test]
    fn a_field_of_something_that_is_not_a_record_is_refused() {
        let found =
            refuse(r#"let main :: Node let main = box { id = "x", width = 10.x, height = 1 } []"#);

        assert!(matches!(found, Error::Mismatch { .. }));
    }

    #[test]
    fn a_position_with_a_field_it_does_not_have_is_refused() {
        let found = refuse(
            r#"let main :: Node
               let main = box { id = "x", at = { x = 1, z = 2 }, width = 1, height = 1 } []"#,
        );

        assert!(matches!(found, Error::ExtraField { .. }));
    }

    #[test]
    fn a_field_left_out_takes_the_default_its_type_declares() {
        let program = parse(
            r#"
            let paper :: Color
            let paper = #ececf0

            let tile :: { id :: Str, radius :: Num = 16, fill :: Color = paper } -> Node
            let tile { id, radius, fill } =
                box { id, radius, background = fill, width = 1, height = 1 } []

            let main :: Node
            let main = tile { id = "tile" }
            "#,
        );

        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.style.border_radius, 16.0);
        assert_eq!(tree.style.background.map(|colour| colour.r), Some(236));
    }

    #[test]
    fn a_field_that_is_given_beats_the_default() {
        let program = parse(
            r#"
            let tile :: { id :: Str, radius :: Num = 16 } -> Node
            let tile { id, radius } = box { id, radius, width = 1, height = 1 } []

            let main :: Node
            let main = tile { id = "tile", radius = 4 }
            "#,
        );

        assert_eq!(
            program
                .node("main")
                .expect("the tree builds")
                .style
                .border_radius,
            4.0
        );
    }

    #[test]
    fn a_default_reaches_a_whole_record_parameter() {
        let program = parse(
            r#"
            let tile :: { id :: Str, radius :: Num = 16 } -> Node
            let tile attrs =
                box { id = attrs.id, radius = attrs.radius, width = 1, height = 1 } []

            let main :: Node
            let main = tile { id = "tile" }
            "#,
        );

        assert_eq!(
            program
                .node("main")
                .expect("the tree builds")
                .style
                .border_radius,
            16.0
        );
    }

    #[test]
    fn a_field_with_no_default_is_still_required() {
        let found = refuse(
            r#"
            let tile :: { id :: Str, radius :: Num = 16, fill :: Color } -> Node
            let tile { id, radius, fill } =
                box { id, radius, background = fill, width = 1, height = 1 } []

            let main :: Node
            let main = tile { id = "tile" }
            "#,
        );

        assert!(matches!(found, Error::MissingArgument { .. }));
    }

    #[test]
    fn a_record_missing_a_destructured_field_is_refused() {
        let found = refuse(
            r#"
            let dot :: { id :: Str } -> Node
            let dot { id, fill } = box { id }

            let main :: Node
            let main = dot { id = "dot" }
            "#,
        );

        assert!(matches!(found, Error::MissingArgument { .. }));
    }

    #[test]
    fn a_node_without_an_id_is_refused() {
        let found = refuse("let main :: Node let main = box { width = 10, height = 1 } []");

        assert!(matches!(found, Error::MissingArgument { .. }));
    }

    #[test]
    fn children_given_to_text_are_refused() {
        let found = refuse(r#"let main :: Node let main = text { id = "t", content = "hi" } []"#);

        assert!(matches!(found, Error::Mismatch { .. }));
    }

    #[test]
    fn a_definition_without_a_signature_is_refused() {
        assert!(matches!(
            Program::parse(r#"let main = box { id = "root" }"#),
            Err(Error::NoSignature { .. })
        ));
    }

    #[test]
    fn a_signature_without_a_definition_is_refused() {
        assert!(matches!(
            Program::parse("let main :: Node let other :: Node let other = other"),
            Err(Error::NoEquation { .. })
        ));
    }

    #[test]
    fn a_signature_is_kept_for_the_definition_it_belongs_to() {
        let program = parse(
            r#"
            let half :: Num -> Num
            let half n = n / 2

            let main :: Node
            let main = box { id = "root", width = half 20, height = 1 } []
            "#,
        );

        assert_eq!(
            program.signature("half").map(Type::to_string).as_deref(),
            Some("Num -> Num")
        );
        assert_eq!(
            program.signature("main").map(Type::to_string).as_deref(),
            Some("Node")
        );
    }

    #[test]
    fn a_body_of_the_wrong_type_is_refused() {
        assert!(matches!(
            refuse("let main :: Node let main = 4"),
            Error::Mismatch { .. }
        ));
    }

    #[test]
    fn a_type_nothing_defines_is_refused() {
        assert!(matches!(
            refuse("let main :: Thing let main = 4"),
            Error::UnknownType { .. }
        ));
    }

    #[test]
    fn a_function_given_too_few_arguments_is_refused() {
        assert!(matches!(
            refuse(
                r#"
                let add :: Num -> Num -> Num
                let add a b = a + b

                let main :: Node
                let main = box { id = "root", width = add 1, height = 1 } []
                "#
            ),
            Error::Arity { .. }
        ));
    }

    #[test]
    fn applying_something_that_is_not_a_function_is_refused() {
        assert!(matches!(
            refuse(r#"let main :: Node let main = box { id = "x", width = 1 2, height = 1 } []"#),
            Error::Mismatch { .. }
        ));
    }

    #[test]
    fn more_parameters_than_the_signature_allows_is_refused() {
        assert!(matches!(
            refuse("let one :: Num let one n = n"),
            Error::Arity { .. }
        ));
    }

    #[test]
    fn an_empty_list_with_nothing_to_tell_its_type_is_refused() {
        assert!(matches!(
            refuse(r#"let main :: Node let main = box { id = "x", width = [], height = 1 } []"#),
            Error::EmptyList { .. }
        ));
    }

    #[test]
    fn an_attribute_of_the_wrong_type_is_refused() {
        assert!(matches!(
            refuse("let main :: Node let main = box { id = 4, width = 1, height = 1 } []"),
            Error::Mismatch { .. }
        ));
    }

    #[test]
    fn a_default_that_does_not_match_its_field_is_refused() {
        assert!(matches!(
            refuse(
                r#"
                let tile :: { id :: Str, radius :: Num = "big" } -> Node
                let tile { id, radius } = box { id, radius, width = 1, height = 1 } []

                let main :: Node
                let main = tile { id = "tile" }
                "#
            ),
            Error::Mismatch { .. }
        ));
    }

    #[test]
    fn a_box_without_children_is_refused() {
        assert!(matches!(
            refuse(r#"let main :: Node let main = box { id = "x", width = 1, height = 1 }"#),
            Error::Arity { .. }
        ));
    }

    #[test]
    fn an_attribute_the_element_does_not_take_is_refused() {
        assert!(matches!(
            refuse(r#"let main :: Node let main = text { id = "t", content = "hi", width = 1 }"#),
            Error::ExtraField { .. }
        ));
    }

    #[test]
    fn a_box_left_without_a_background_gets_one_that_cannot_be_seen() {
        let program =
            parse(r#"let main :: Node let main = box { id = "x", width = 1, height = 1 } []"#);
        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.style.background.map(|colour| colour.a), Some(0.0));
        assert!(!crate::svg::to_svg(&tree).contains("<rect"));
    }

    #[test]
    fn a_definition_in_terms_of_itself_is_refused() {
        let program = parse("let main :: Node let main = main");

        assert!(matches!(program.node("main"), Err(Error::Cycle { .. })));
    }

    #[test]
    fn the_component_library_builds_the_demo_screen() {
        let program = parse(&format!("{UI}\n{DEMO}"));
        let tree = program.node("main").expect("the tree builds");

        assert_eq!(tree.id, "card");
        assert_eq!(tree.children.len(), 6);
        assert_eq!(tree.children[1].element, Element::Text("wig".into()));
    }

    #[test]
    fn the_card_example_builds() {
        let program = parse(CARD);
        let tree = program.node("card").expect("the tree builds");

        assert_eq!(tree.id, "card");
        assert_eq!(tree.children.len(), 2);
    }
}
