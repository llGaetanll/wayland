use crate::lang::definition::Definition;
use crate::lang::error::Error;
use crate::lang::expr::Expr;
use crate::lang::expr::Kind;
use crate::lang::parameter::Parameter;
use crate::lang::span::Span;
use crate::lang::spanned::Spanned;
use crate::lang::token::Token;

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

        while self.peek().is_some() {
            if let Some(definition) = self.declaration()? {
                out.push(definition);
            }
        }

        Ok(out)
    }

    fn declaration(&mut self) -> Result<Option<Definition>, Error> {
        let span = self.span();
        self.expect(&Token::Let)?;
        let name = self.name()?;

        if self.eat(&Token::DoubleColon) {
            self.type_expression()?;

            return Ok(None);
        }

        let parameters = self.parameters()?;
        self.expect(&Token::Equals)?;

        Ok(Some(Definition {
            name,
            parameters,
            body: self.expression()?,
            span,
        }))
    }

    fn type_expression(&mut self) -> Result<(), Error> {
        self.type_atom()?;

        if self.eat(&Token::Arrow) {
            self.type_expression()?;
        }

        Ok(())
    }

    fn type_atom(&mut self) -> Result<(), Error> {
        let span = self.span();

        match self.peek() {
            Some(Token::OpenBracket) => {
                self.at += 1;
                self.type_expression()?;

                self.expect(&Token::CloseBracket)
            }
            Some(Token::OpenParen) => {
                self.at += 1;
                self.type_expression()?;

                while self.eat(&Token::Comma) {
                    self.type_expression()?;
                }

                self.expect(&Token::CloseParen)
            }
            Some(Token::OpenBrace) => self.record_type(),
            _ => match self.take("a type")? {
                Token::TypeIdentifier(_) => Ok(()),
                found => Err(Error::Unexpected {
                    span,
                    wanted: "a type".into(),
                    found: found.to_string(),
                }),
            },
        }
    }

    fn record_type(&mut self) -> Result<(), Error> {
        self.expect(&Token::OpenBrace)?;

        while !self.eat(&Token::CloseBrace) {
            self.name()?;
            self.expect(&Token::DoubleColon)?;
            self.type_expression()?;

            if !self.eat(&Token::Comma) {
                return self.expect(&Token::CloseBrace);
            }
        }

        Ok(())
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

        self.applied()
    }

    fn applied(&mut self) -> Result<Expr, Error> {
        let span = self.span();
        let function = self.atom()?;
        let mut arguments = Vec::new();

        while self.starts_atom() {
            arguments.push(self.atom()?);
        }

        if arguments.is_empty() {
            return Ok(function);
        }

        Ok(Expr {
            kind: Kind::Call {
                function: Box::new(function),
                arguments,
            },
            span,
        })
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
        let span = self.span();
        self.expect(&Token::OpenParen)?;
        let first = self.expression()?;

        if self.eat(&Token::CloseParen) {
            return Ok(first);
        }

        let mut items = vec![first];

        while self.eat(&Token::Comma) {
            if self.peek() == Some(&Token::CloseParen) {
                break;
            }

            items.push(self.expression()?);
        }

        self.expect(&Token::CloseParen)?;

        Ok(Expr {
            kind: Kind::Tuple(items),
            span,
        })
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
