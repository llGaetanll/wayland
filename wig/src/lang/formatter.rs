use crate::lang::definition::Definition;
use crate::lang::error::Error;
use crate::lang::expr::Expr;
use crate::lang::expr::Kind;
use crate::lang::lexer::Lexer;
use crate::lang::operator::Operator;
use crate::lang::parameter::Parameter;
use crate::lang::parser::Parser;
use crate::lang::room::Room;
use crate::lang::settings::Settings;
use crate::lang::spanned::Spanned;
use crate::lang::token::Token;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum Level {
    Atom,
    Apply,
    Negate,
    Product,
    Sum,
    Binding,
}

pub struct Formatter {
    settings: Settings,
}

impl Formatter {
    pub fn new(settings: Settings) -> Self {
        Self { settings }
    }

    pub fn format(&self, source: &str) -> Result<String, Error> {
        let tokens = Lexer::new(source).tokens()?;

        let comments: Vec<Spanned> = tokens
            .iter()
            .filter(|spanned| spanned.token.is_comment())
            .cloned()
            .collect();

        let definitions = Parser::new(tokens).definitions()?;
        let mut out: Vec<String> = Vec::new();
        let mut at = 0;

        for definition in &definitions {
            if !out.is_empty() {
                out.push(String::new());
            }

            while let Some(comment) = comments.get(at) {
                if comment.span.start.line >= definition.span.start.line {
                    break;
                }

                let next = comments
                    .get(at + 1)
                    .map_or(definition.span.start.line, |later| {
                        later.span.start.line.min(definition.span.start.line)
                    });

                out.push(comment.token.to_string());
                at += 1;

                if next > comment.span.end.line + 1 {
                    out.push(String::new());
                }
            }

            out.extend(self.definition(definition));

            if let Some(comment) = comments.get(at) {
                let trailing = comment.span.start.line == definition.span.end.line
                    && matches!(comment.token, Token::Comment(_));

                if trailing {
                    if let Some(last) = out.last_mut() {
                        last.push(' ');
                        last.push_str(&comment.token.to_string());
                    }

                    at += 1;
                }
            }
        }

        for comment in &comments[at..] {
            if !out.is_empty() {
                out.push(String::new());
            }

            out.push(comment.token.to_string());
        }

        out.push(String::new());

        Ok(out.join("\n"))
    }

    fn definition(&self, definition: &Definition) -> Vec<String> {
        let mut out = vec![format!(
            "let {} :: {}",
            definition.name, definition.signature
        )];

        let mut opening = format!("let {}", definition.name);

        for parameter in &definition.parameters {
            opening.push(' ');
            opening.push_str(&pattern(parameter));
        }

        opening.push_str(" =");

        let body = single(&definition.body);
        let whole = format!("{opening} {body}");

        if self.settings.fits(Room::at(0), &whole) {
            out.push(whole);

            return out;
        }

        out.push(opening);
        out.extend(self.placed(&definition.body, Room::at(1)));

        out
    }

    fn placed(&self, expr: &Expr, room: Room) -> Vec<String> {
        let mut block = self.block(expr, room);
        block[0] = format!("{}{}", self.settings.pad(room.depth), block[0]);

        block
    }

    fn block(&self, expr: &Expr, room: Room) -> Vec<String> {
        let line = single(expr);

        if self.settings.fits(room, &line) {
            return vec![line];
        }

        match &expr.kind {
            Kind::Record(fields) => {
                let written: Vec<Vec<String>> = fields
                    .iter()
                    .enumerate()
                    .map(|(at, (name, value))| {
                        let room = self.item(room, at + 1 == fields.len());

                        if punned(name, value) {
                            return vec![name.clone()];
                        }

                        let opening = format!("{name} = ");
                        let mut block = self.block(value, room.after(opening.len()));
                        block[0] = format!("{opening}{}", block[0]);

                        block
                    })
                    .collect();

                self.wrapped("{", "}", written, room.depth)
            }
            Kind::List(items) => {
                let written: Vec<Vec<String>> = items
                    .iter()
                    .enumerate()
                    .map(|(at, item)| self.block(item, self.item(room, at + 1 == items.len())))
                    .collect();

                self.wrapped("[", "]", written, room.depth)
            }
            Kind::Apply { .. } => {
                let mut arguments = Vec::new();
                let function = spine(expr, &mut arguments);
                let pad = self.settings.pad(room.depth).len();
                let mut out = Vec::new();
                let mut tail = wrap(function, Level::Apply);
                let mut column = pad + room.used + tail.len();

                for (at, argument) in arguments.iter().enumerate() {
                    let written = wrap(argument, Level::Atom);
                    let last = at + 1 == arguments.len();
                    let reserved = if last { room.reserved } else { 0 };

                    if column + 1 + written.len() + reserved <= self.settings.width {
                        tail = format!("{tail} {written}");
                        column += 1 + written.len();
                        continue;
                    }

                    let inner = Room::at(room.depth)
                        .after(column + 1 - pad)
                        .before(reserved);
                    let block = self.block(argument, inner);
                    out.push(format!("{tail} {}", block[0]));
                    out.extend(block[1..].iter().cloned());
                    tail = out.pop().unwrap_or_default();
                    column = tail.len();
                }

                out.push(tail);

                out
            }
            Kind::Let { name, value, body } => {
                let mut out = vec![format!("let {name} = {} in", single(value))];
                out.extend(self.placed(body, Room::at(room.depth).before(room.reserved)));

                out
            }
            _ => vec![line],
        }
    }

    fn item(&self, room: Room, last: bool) -> Room {
        match last {
            true => room.inside(),
            false => room.inside().before(1),
        }
    }

    fn wrapped(
        &self,
        open: &str,
        close: &str,
        written: Vec<Vec<String>>,
        depth: usize,
    ) -> Vec<String> {
        let mut out = vec![open.to_owned()];
        let pad = self.settings.pad(depth + 1);
        let last = written.len();

        for (at, block) in written.into_iter().enumerate() {
            let comma = if at + 1 == last { "" } else { "," };

            for (line, text) in block.iter().enumerate() {
                match line {
                    0 => out.push(format!("{pad}{text}")),
                    _ => out.push(text.clone()),
                }
            }

            if let Some(line) = out.last_mut() {
                line.push_str(comma);
            }
        }

        out.push(format!("{}{close}", self.settings.pad(depth)));

        out
    }
}

pub fn single(expr: &Expr) -> String {
    match &expr.kind {
        Kind::Number(value) => format!("{value}"),
        Kind::Text(value) => format!("\"{value}\""),
        Kind::Colour(value) => value.to_string(),
        Kind::Name(name) => name.clone(),
        Kind::Record(fields) if fields.is_empty() => "{}".to_owned(),
        Kind::Record(fields) => {
            let written: Vec<String> = fields
                .iter()
                .map(|(name, value)| match punned(name, value) {
                    true => name.clone(),
                    false => format!("{name} = {}", single(value)),
                })
                .collect();

            format!("{{ {} }}", written.join(", "))
        }
        Kind::List(items) => {
            let written: Vec<String> = items.iter().map(single).collect();

            format!("[{}]", written.join(", "))
        }
        Kind::Field { record, name } => format!("{}.{name}", wrap(record, Level::Atom)),
        Kind::Apply { function, argument } => format!(
            "{} {}",
            wrap(function, Level::Apply),
            wrap(argument, Level::Atom)
        ),
        Kind::Negate(inner) => format!("-{}", wrap(inner, Level::Apply)),
        Kind::Binary {
            operator,
            left,
            right,
        } => {
            let own = level_of(*operator);

            format!(
                "{} {operator} {}",
                wrap(left, own),
                wrap(right, tighter(own))
            )
        }
        Kind::Let { name, value, body } => {
            format!("let {name} = {} in {}", single(value), single(body))
        }
    }
}

fn pattern(parameter: &Parameter) -> String {
    match parameter {
        Parameter::Name(name) => name.clone(),
        Parameter::Fields(fields) => format!("{{ {} }}", fields.join(", ")),
    }
}

fn punned(name: &str, value: &Expr) -> bool {
    matches!(&value.kind, Kind::Name(found) if found == name)
}

fn wrap(expr: &Expr, most: Level) -> String {
    let written = single(expr);

    match level(expr) > most {
        true => format!("({written})"),
        false => written,
    }
}

fn level(expr: &Expr) -> Level {
    match &expr.kind {
        Kind::Apply { .. } => Level::Apply,
        Kind::Negate(_) => Level::Negate,
        Kind::Binary { operator, .. } => level_of(*operator),
        Kind::Let { .. } => Level::Binding,
        _ => Level::Atom,
    }
}

fn level_of(operator: Operator) -> Level {
    match operator {
        Operator::Multiply | Operator::Divide => Level::Product,
        Operator::Add | Operator::Subtract => Level::Sum,
    }
}

fn tighter(level: Level) -> Level {
    match level {
        Level::Sum => Level::Product,
        Level::Product => Level::Negate,
        found => found,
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

#[cfg(test)]
mod tests {
    use crate::lang::formatter::Formatter;
    use crate::lang::program::Program;
    use crate::lang::settings::Settings;

    const UI: &str = include_str!("../../components/ui.wig");
    const DEMO: &str = include_str!("../../components/demo.wig");
    const CARD: &str = include_str!("../../examples/card.wig");

    fn format(source: &str) -> String {
        formatted(Settings::default(), source)
    }

    fn formatted(settings: Settings, source: &str) -> String {
        match Formatter::new(settings).format(source) {
            Ok(formatted) => formatted,
            Err(err) => panic!("{err}"),
        }
    }

    #[test]
    fn every_wig_file_in_the_repo_is_already_formatted() {
        for source in [UI, DEMO, CARD] {
            assert_eq!(format(source), source);
        }
    }

    #[test]
    fn formatting_is_idempotent() {
        let once = format(&format!("{UI}\n{DEMO}"));

        assert_eq!(format(&once), once);
    }

    #[test]
    fn formatting_does_not_change_the_tree() {
        let source = format!("{UI}\n{DEMO}");
        let before = Program::parse(&source).expect("it parses");
        let after = Program::parse(&format(&source)).expect("it parses");

        assert_eq!(
            before.node("main").expect("the tree builds"),
            after.node("main").expect("the tree builds")
        );
    }

    #[test]
    fn parentheses_the_meaning_depends_on_are_kept() {
        assert!(format("let main :: Num\nlet main = (2 + 3) * 4\n").contains("(2 + 3) * 4"));
        assert!(format("let main :: Num\nlet main = 10 - (3 - 2)\n").contains("10 - (3 - 2)"));
        assert!(format("let main :: Num\nlet main = half (half 8)\n").contains("half (half 8)"));
    }

    #[test]
    fn parentheses_that_change_nothing_are_dropped() {
        assert!(format("let main :: Num\nlet main = (2 + 3)\n").contains("= 2 + 3\n"));
        assert!(format("let main :: Num\nlet main = 2 + (3 * 4)\n").contains("= 2 + 3 * 4\n"));
    }

    #[test]
    fn a_field_is_written_punned_either_way_it_came_in() {
        let source = "let main :: Node\nlet main = box { id = id, width }\n";

        assert!(format(source).contains("box { id, width }"));
    }

    #[test]
    fn a_record_too_long_for_one_line_takes_one_field_per_line() {
        let source = concat!(
            "let main :: Node\n",
            "let main = box { id = \"a_rather_long_identifier_indeed\", ",
            "width = 320, height = 200, radius = 16 } []\n"
        );

        assert_eq!(
            format(source).lines().collect::<Vec<&str>>(),
            vec![
                "let main :: Node",
                "let main =",
                "    box {",
                "        id = \"a_rather_long_identifier_indeed\",",
                "        width = 320,",
                "        height = 200,",
                "        radius = 16",
                "    } []",
            ]
        );
    }

    #[test]
    fn a_comment_keeps_its_place() {
        let source = "-- leading\nlet main :: Num\nlet main = 1 -- trailing\n";

        assert_eq!(format(source), source);
    }

    #[test]
    fn a_signature_is_never_broken_across_lines() {
        let source = concat!(
            "let tile :: { id :: Str, width :: Num, height :: Num, radius :: Num = 16 } -> Node\n",
            "let tile { id, width, height, radius } = text { id, content = id }\n"
        );

        assert_eq!(format(source), source);
    }

    #[test]
    fn the_settings_say_how_wide_and_how_deep() {
        let source = "let main :: Node\nlet main = box { id = \"root\", width = 1 } []\n";

        let narrow = Settings {
            indent: 2,
            tabs: false,
            width: 30,
        };

        assert!(formatted(narrow, source).contains("\n    id = \"root\","));

        let tabbed = Settings {
            indent: 4,
            tabs: true,
            width: 30,
        };

        assert!(formatted(tabbed, source).contains("\n\t\tid = \"root\","));
    }
}
