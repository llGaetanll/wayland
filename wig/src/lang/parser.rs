use crate::lang::definition::Definition;
use crate::lang::error::Error;
use crate::lang::expr::Expr;
use crate::lang::expr::Kind;
use crate::lang::operator::Operator;
use crate::lang::parameter::Parameter;
use crate::lang::r#type::Type;
use crate::lang::span::Span;
use crate::lang::spanned::Spanned;
use crate::lang::token::Token;
use crate::lang::type_field::TypeField;

pub struct Parser {
    tokens: Vec<Spanned>,
    at: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Spanned>) -> Self {
        Self { tokens, at: 0 }
    }

    pub fn definitions(&mut self) -> Result<Vec<Definition>, Error> {
        let mut out = Vec::new();
        let mut declared: Option<(String, Type, Span)> = None;

        while self.peek().is_some() {
            let span = self.span();
            self.expect(&Token::Let)?;
            let name = self.name()?;

            if self.eat(&Token::DoubleColon) {
                let signature = self.type_expression()?;

                if let Some((earlier, _, span)) = declared {
                    return Err(Error::NoEquation {
                        span,
                        name: earlier,
                    });
                }

                declared = Some((name, signature, span));
                continue;
            }

            let parameters = self.parameters()?;
            self.expect(&Token::Equals)?;
            let body = self.expression()?;

            match declared.take() {
                Some((earlier, signature, span)) if earlier == name => out.push(Definition {
                    name,
                    signature,
                    parameters,
                    body,
                    span,
                }),
                Some((earlier, _, span)) => {
                    return Err(Error::NoEquation {
                        span,
                        name: earlier,
                    })
                }
                None => return Err(Error::NoSignature { span, name }),
            }
        }

        if let Some((name, _, span)) = declared {
            return Err(Error::NoEquation { span, name });
        }

        Ok(out)
    }

    fn type_expression(&mut self) -> Result<Type, Error> {
        let left = self.type_atom()?;

        if self.eat(&Token::Arrow) {
            let right = self.type_expression()?;

            return Ok(Type::Function(Box::new(left), Box::new(right)));
        }

        Ok(left)
    }

    fn type_atom(&mut self) -> Result<Type, Error> {
        let span = self.span();

        match self.peek() {
            Some(Token::OpenBracket) => {
                self.at += 1;
                let of = self.type_expression()?;
                self.expect(&Token::CloseBracket)?;

                Ok(Type::List(Box::new(of)))
            }
            Some(Token::OpenParen) => {
                self.at += 1;
                let inner = self.type_expression()?;
                self.expect(&Token::CloseParen)?;

                Ok(inner)
            }
            Some(Token::OpenBrace) => self.record_type(),
            _ => match self.take("a type")? {
                Token::TypeIdentifier(name) => Ok(Type::Name(name)),
                found => Err(Error::Unexpected {
                    span,
                    wanted: "a type".into(),
                    found: found.to_string(),
                }),
            },
        }
    }

    fn record_type(&mut self) -> Result<Type, Error> {
        self.expect(&Token::OpenBrace)?;
        let mut fields = Vec::new();

        while !self.eat(&Token::CloseBrace) {
            let name = self.name()?;
            self.expect(&Token::DoubleColon)?;
            let of = self.type_expression()?;

            let default = if self.eat(&Token::Equals) {
                Some(self.expression()?)
            } else {
                None
            };

            fields.push(TypeField { name, of, default });

            if !self.eat(&Token::Comma) {
                self.expect(&Token::CloseBrace)?;
                break;
            }
        }

        Ok(Type::Record(fields))
    }

    fn parameters(&mut self) -> Result<Vec<Parameter>, Error> {
        let mut out = Vec::new();

        while matches!(self.peek(), Some(Token::Identifier(_) | Token::OpenBrace)) {
            out.push(self.parameter()?);
        }

        Ok(out)
    }

    fn parameter(&mut self) -> Result<Parameter, Error> {
        if !self.eat(&Token::OpenBrace) {
            return Ok(Parameter::Name(self.name()?));
        }

        let mut fields = vec![self.name()?];

        while self.eat(&Token::Comma) {
            if self.peek() == Some(&Token::CloseBrace) {
                break;
            }

            fields.push(self.name()?);
        }

        self.expect(&Token::CloseBrace)?;

        Ok(Parameter::Fields(fields))
    }

    fn expression(&mut self) -> Result<Expr, Error> {
        if self.peek() == Some(&Token::Let) {
            return self.binding();
        }

        self.sum()
    }

    fn sum(&mut self) -> Result<Expr, Error> {
        let mut left = self.product()?;

        loop {
            let operator = match self.peek() {
                Some(Token::Plus) => Operator::Add,
                Some(Token::Minus) => Operator::Subtract,
                _ => return Ok(left),
            };

            let span = self.span();
            self.at += 1;
            left = binary(operator, left, self.product()?, span);
        }
    }

    fn product(&mut self) -> Result<Expr, Error> {
        let mut left = self.negated()?;

        loop {
            let operator = match self.peek() {
                Some(Token::Star) => Operator::Multiply,
                Some(Token::Slash) => Operator::Divide,
                _ => return Ok(left),
            };

            let span = self.span();
            self.at += 1;
            left = binary(operator, left, self.negated()?, span);
        }
    }

    fn negated(&mut self) -> Result<Expr, Error> {
        let span = self.span();

        if self.eat(&Token::Minus) {
            return Ok(Expr {
                kind: Kind::Negate(Box::new(self.negated()?)),
                span,
            });
        }

        self.applied()
    }

    fn applied(&mut self) -> Result<Expr, Error> {
        let mut left = self.atom()?;

        while self.starts_atom() {
            let span = self.span();
            let argument = self.atom()?;

            left = Expr {
                kind: Kind::Apply {
                    function: Box::new(left),
                    argument: Box::new(argument),
                },
                span,
            };
        }

        Ok(left)
    }

    fn starts_atom(&self) -> bool {
        matches!(
            self.peek(),
            Some(
                Token::Identifier(_)
                    | Token::Number(_)
                    | Token::Text(_)
                    | Token::Colour(_)
                    | Token::OpenBrace
                    | Token::OpenBracket
                    | Token::OpenParen
            )
        )
    }

    fn atom(&mut self) -> Result<Expr, Error> {
        let mut left = self.simple()?;

        while self.eat(&Token::Dot) {
            let span = self.span();
            let name = self.name()?;

            left = Expr {
                kind: Kind::Field {
                    record: Box::new(left),
                    name,
                },
                span,
            };
        }

        Ok(left)
    }

    fn simple(&mut self) -> Result<Expr, Error> {
        let span = self.span();

        match self.peek() {
            Some(Token::OpenBrace) => self.record(),
            Some(Token::OpenBracket) => self.list(),
            Some(Token::OpenParen) => self.grouped(),
            _ => {
                let kind = match self.take("an expression")? {
                    Token::Number(value) => Kind::Number(value),
                    Token::Text(value) => Kind::Text(value),
                    Token::Colour(value) => Kind::Colour(value),
                    Token::Identifier(name) => Kind::Name(name),
                    found => {
                        return Err(Error::Unexpected {
                            span,
                            wanted: "an expression".into(),
                            found: found.to_string(),
                        })
                    }
                };

                Ok(Expr { kind, span })
            }
        }
    }

    fn record(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        self.expect(&Token::OpenBrace)?;
        let mut fields = Vec::new();

        while !self.eat(&Token::CloseBrace) {
            let span = self.span();
            let name = self.name()?;

            let value = if self.eat(&Token::Equals) {
                self.expression()?
            } else {
                Expr {
                    kind: Kind::Name(name.clone()),
                    span,
                }
            };

            fields.push((name, value));

            if !self.eat(&Token::Comma) {
                self.expect(&Token::CloseBrace)?;
                break;
            }
        }

        Ok(Expr {
            kind: Kind::Record(fields),
            span,
        })
    }

    fn list(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        self.expect(&Token::OpenBracket)?;
        let mut items = Vec::new();

        while !self.eat(&Token::CloseBracket) {
            items.push(self.expression()?);

            if !self.eat(&Token::Comma) {
                self.expect(&Token::CloseBracket)?;
                break;
            }
        }

        Ok(Expr {
            kind: Kind::List(items),
            span,
        })
    }

    fn grouped(&mut self) -> Result<Expr, Error> {
        self.expect(&Token::OpenParen)?;
        let inner = self.expression()?;
        self.expect(&Token::CloseParen)?;

        Ok(inner)
    }

    fn binding(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        self.expect(&Token::Let)?;
        let name = self.name()?;
        self.expect(&Token::Equals)?;
        let value = Box::new(self.expression()?);
        self.expect(&Token::In)?;

        Ok(Expr {
            kind: Kind::Let {
                name,
                value,
                body: Box::new(self.expression()?),
            },
            span,
        })
    }

    fn name(&mut self) -> Result<String, Error> {
        let span = self.span();

        match self.take("a name")? {
            Token::Identifier(name) => Ok(name),
            found => Err(Error::Unexpected {
                span,
                wanted: "a name".into(),
                found: found.to_string(),
            }),
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at).map(|spanned| &spanned.token)
    }

    fn span(&self) -> Span {
        self.tokens
            .get(self.at)
            .or_else(|| self.tokens.last())
            .map(|spanned| spanned.span)
            .unwrap_or_default()
    }

    fn take(&mut self, wanted: &str) -> Result<Token, Error> {
        match self.tokens.get(self.at) {
            Some(spanned) => {
                self.at += 1;

                Ok(spanned.token.clone())
            }
            None => Err(Error::UnexpectedEnd {
                wanted: wanted.to_owned(),
            }),
        }
    }

    fn eat(&mut self, token: &Token) -> bool {
        if self.peek() == Some(token) {
            self.at += 1;

            return true;
        }

        false
    }

    fn expect(&mut self, token: &Token) -> Result<(), Error> {
        let span = self.span();

        if self.eat(token) {
            return Ok(());
        }

        Err(Error::Unexpected {
            span,
            wanted: token.to_string(),
            found: self
                .peek()
                .map_or_else(|| "the end of the file".to_owned(), Token::to_string),
        })
    }
}

fn binary(operator: Operator, left: Expr, right: Expr, span: Span) -> Expr {
    Expr {
        kind: Kind::Binary {
            operator,
            left: Box::new(left),
            right: Box::new(right),
        },
        span,
    }
}
