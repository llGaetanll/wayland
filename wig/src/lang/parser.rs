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
            out.push(self.definition()?);
        }

        Ok(out)
    }

    fn definition(&mut self) -> Result<Definition, Error> {
        let span = self.span();
        let function = match self.take("def or fn")? {
            Token::Def => false,
            Token::Fn => true,
            found => {
                return Err(Error::Unexpected {
                    span,
                    wanted: "def or fn".into(),
                    found: found.to_string(),
                })
            }
        };

        let name = self.name()?;

        if self.eat(&Token::Colon) {
            self.skip_type()?;
        }

        self.expect(&Token::Equals)?;

        let parameters = if function {
            let parameters = self.parameters()?;
            self.expect(&Token::FatArrow)?;
            parameters
        } else {
            Vec::new()
        };

        Ok(Definition {
            name,
            parameters,
            body: self.expression()?,
            span,
        })
    }

    fn parameters(&mut self) -> Result<Vec<Parameter>, Error> {
        let mut out = vec![self.parameter()?];

        while self.eat(&Token::Comma) {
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

    fn skip_type(&mut self) -> Result<(), Error> {
        loop {
            match self.peek() {
                Some(Token::Equals) | None => return Ok(()),
                _ => self.at += 1,
            }
        }
    }

    fn expression(&mut self) -> Result<Expr, Error> {
        let mut left = self.applied()?;

        while self.eat(&Token::Arrow) {
            let right = self.applied()?;
            let span = right.span;

            left = match right.kind {
                Kind::Call {
                    function,
                    mut arguments,
                } => {
                    arguments.insert(0, left);
                    Expr {
                        kind: Kind::Call {
                            function,
                            arguments,
                        },
                        span,
                    }
                }
                _ => Expr {
                    kind: Kind::Call {
                        function: Box::new(right),
                        arguments: vec![left],
                    },
                    span,
                },
            };
        }

        Ok(left)
    }

    fn applied(&mut self) -> Result<Expr, Error> {
        let mut left = self.atom()?;

        loop {
            match self.peek() {
                Some(Token::OpenParen) => {
                    let span = self.span();
                    self.at += 1;
                    let mut arguments = Vec::new();

                    while !self.eat(&Token::CloseParen) {
                        arguments.push(self.expression()?);

                        if !self.eat(&Token::Comma) {
                            self.expect(&Token::CloseParen)?;
                            break;
                        }
                    }

                    left = Expr {
                        kind: Kind::Call {
                            function: Box::new(left),
                            arguments,
                        },
                        span,
                    };
                }
                Some(Token::OpenBrace) if matches!(left.kind, Kind::Name(_)) => {
                    let argument = self.record()?;
                    let span = argument.span;

                    left = Expr {
                        kind: Kind::Call {
                            function: Box::new(left),
                            arguments: vec![argument],
                        },
                        span,
                    };
                }
                _ => return Ok(left),
            }
        }
    }

    fn atom(&mut self) -> Result<Expr, Error> {
        let span = self.span();

        match self.peek() {
            Some(Token::OpenBrace) => self.record(),
            Some(Token::OpenBracket) => self.list(),
            Some(Token::OpenParen) => self.grouped(),
            Some(Token::Let) => self.binding(),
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
