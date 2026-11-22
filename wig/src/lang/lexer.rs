use crate::color::Color;
use crate::lang::error::Error;
use crate::lang::span::Span;
use crate::lang::spanned::Spanned;
use crate::lang::token::Token;

const OPEN_COMMENT: [char; 4] = ['-', '-', '[', '['];
const CLOSE_COMMENT: [char; 4] = [']', ']', '-', '-'];

pub struct Lexer {
    characters: Vec<char>,
    at: usize,
    line: usize,
    start_of_line: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            characters: source.chars().collect(),
            at: 0,
            line: 1,
            start_of_line: 0,
        }
    }

    pub fn tokens(mut self) -> Result<Vec<Spanned>, Error> {
        let mut out = Vec::new();

        while let Some(found) = self.look(0) {
            if found == '\n' {
                self.newline();
                continue;
            }

            if found.is_whitespace() {
                self.at += 1;
                continue;
            }

            if self.ahead(&OPEN_COMMENT) {
                self.block_comment()?;
                continue;
            }

            if self.ahead(&['-', '-']) {
                self.rest_of_line();
                continue;
            }

            let span = self.span();
            let token = self.token(span)?;

            out.push(Spanned { token, span });
        }

        Ok(out)
    }

    fn token(&mut self, span: Span) -> Result<Token, Error> {
        let found = self.characters[self.at];

        match found {
            '=' => Ok(self.single(Token::Equals)),
            ',' => Ok(self.single(Token::Comma)),
            '.' => Ok(self.single(Token::Dot)),
            '+' => Ok(self.single(Token::Plus)),
            '*' => Ok(self.single(Token::Star)),
            '/' => Ok(self.single(Token::Slash)),
            '(' => Ok(self.single(Token::OpenParen)),
            ')' => Ok(self.single(Token::CloseParen)),
            '[' => Ok(self.single(Token::OpenBracket)),
            ']' => Ok(self.single(Token::CloseBracket)),
            '{' => Ok(self.single(Token::OpenBrace)),
            '}' => Ok(self.single(Token::CloseBrace)),
            '-' if self.look(1) == Some('>') => {
                self.at += 2;

                Ok(Token::Arrow)
            }
            '-' => Ok(self.single(Token::Minus)),
            ':' if self.look(1) == Some(':') => {
                self.at += 2;

                Ok(Token::DoubleColon)
            }
            '"' => self.text(span),
            '#' => self.colour(span),
            found if found.is_ascii_digit() => self.number(span),
            found if found.is_alphabetic() || found == '_' => Ok(self.word()),
            found => Err(Error::UnknownCharacter { span, found }),
        }
    }

    fn text(&mut self, span: Span) -> Result<Token, Error> {
        let mut value = String::new();
        self.at += 1;

        while let Some(found) = self.look(0) {
            match found {
                '"' => {
                    self.at += 1;

                    return Ok(Token::Text(value));
                }
                '\n' => break,
                '\\' => {
                    match self.look(1) {
                        Some(escaped) => value.push(escaped),
                        None => break,
                    }

                    self.at += 2;
                }
                found => {
                    value.push(found);
                    self.at += 1;
                }
            }
        }

        Err(Error::UnterminatedText { span })
    }

    fn colour(&mut self, span: Span) -> Result<Token, Error> {
        let digits: String = self.characters[self.at + 1..]
            .iter()
            .take_while(|found| found.is_ascii_hexdigit())
            .collect();

        self.at += digits.len() + 1;

        let byte = |range: std::ops::Range<usize>| -> Result<u8, Error> {
            u8::from_str_radix(&digits[range], 16).map_err(|_| Error::BadColour {
                span,
                found: format!("#{digits}"),
            })
        };

        let colour = match digits.len() {
            3 => Color::rgb(byte(0..1)? * 17, byte(1..2)? * 17, byte(2..3)? * 17),
            6 => Color::rgb(byte(0..2)?, byte(2..4)?, byte(4..6)?),
            8 => Color::rgba(
                byte(0..2)?,
                byte(2..4)?,
                byte(4..6)?,
                f64::from(byte(6..8)?) / 255.0,
            ),
            _ => {
                return Err(Error::BadColour {
                    span,
                    found: format!("#{digits}"),
                })
            }
        };

        Ok(Token::Colour(colour))
    }

    fn number(&mut self, span: Span) -> Result<Token, Error> {
        let mut found = self.digits();

        if self.look(0) == Some('.') && self.look(1).is_some_and(|found| found.is_ascii_digit()) {
            self.at += 1;
            found.push('.');
            found.push_str(&self.digits());
        }

        match found.parse() {
            Ok(value) => Ok(Token::Number(value)),
            Err(_) => Err(Error::BadNumber { span, found }),
        }
    }

    fn digits(&mut self) -> String {
        let found: String = self.characters[self.at..]
            .iter()
            .take_while(|found| found.is_ascii_digit())
            .collect();

        self.at += found.len();

        found
    }

    fn word(&mut self) -> Token {
        let word: String = self.characters[self.at..]
            .iter()
            .take_while(|found| found.is_alphanumeric() || **found == '_')
            .collect();

        self.at += word.len();

        match word.as_str() {
            "let" => Token::Let,
            "in" => Token::In,
            _ if word.starts_with(char::is_uppercase) => Token::TypeIdentifier(word),
            _ => Token::Identifier(word),
        }
    }

    fn block_comment(&mut self) -> Result<(), Error> {
        let span = self.span();
        self.at += OPEN_COMMENT.len();

        while let Some(found) = self.look(0) {
            if self.ahead(&CLOSE_COMMENT) {
                self.at += CLOSE_COMMENT.len();

                return Ok(());
            }

            if found == '\n' {
                self.newline();
                continue;
            }

            self.at += 1;
        }

        Err(Error::UnterminatedComment { span })
    }

    fn rest_of_line(&mut self) {
        while let Some(found) = self.look(0) {
            if found == '\n' {
                return;
            }

            self.at += 1;
        }
    }

    fn newline(&mut self) {
        self.at += 1;
        self.line += 1;
        self.start_of_line = self.at;
    }

    fn single(&mut self, token: Token) -> Token {
        self.at += 1;

        token
    }

    fn look(&self, ahead: usize) -> Option<char> {
        self.characters.get(self.at + ahead).copied()
    }

    fn ahead(&self, wanted: &[char]) -> bool {
        wanted
            .iter()
            .enumerate()
            .all(|(offset, found)| self.look(offset) == Some(*found))
    }

    fn span(&self) -> Span {
        Span::new(self.line, self.at - self.start_of_line + 1)
    }
}
