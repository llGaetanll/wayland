use crate::color::Color;
use crate::lang::error::Error;
use crate::lang::place::Place;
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

            let start = self.place();

            let token = if self.ahead(&OPEN_COMMENT) {
                self.block_comment(start)?
            } else if self.ahead(&['-', '-']) {
                self.line_comment()
            } else {
                self.token(start)?
            };

            let span = Span::new(start, self.place());

            out.push(Spanned { token, span });
        }

        Ok(out)
    }

    fn token(&mut self, start: Place) -> Result<Token, Error> {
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
            '"' => self.text(start),
            '#' => self.colour(start),
            found if found.is_ascii_digit() => self.number(start),
            found if found.is_alphabetic() || found == '_' => Ok(self.word()),
            found => Err(Error::UnknownCharacter {
                span: Span::new(start, Place::new(start.line, start.column + 1)),
                found,
            }),
        }
    }

    fn text(&mut self, start: Place) -> Result<Token, Error> {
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

        Err(Error::UnterminatedText {
            span: Span::new(start, self.place()),
        })
    }

    fn colour(&mut self, start: Place) -> Result<Token, Error> {
        let digits: String = self.characters[self.at + 1..]
            .iter()
            .take_while(|found| found.is_ascii_hexdigit())
            .collect();

        self.at += digits.len() + 1;

        let span = Span::new(start, self.place());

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

    fn number(&mut self, start: Place) -> Result<Token, Error> {
        let mut found = self.digits();

        if self.look(0) == Some('.') && self.look(1).is_some_and(|found| found.is_ascii_digit()) {
            self.at += 1;
            found.push('.');
            found.push_str(&self.digits());
        }

        match found.parse() {
            Ok(value) => Ok(Token::Number(value)),
            Err(_) => Err(Error::BadNumber {
                span: Span::new(start, self.place()),
                found,
            }),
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

    fn block_comment(&mut self, start: Place) -> Result<Token, Error> {
        self.at += OPEN_COMMENT.len();
        let mut text = String::new();

        while let Some(found) = self.look(0) {
            if self.ahead(&CLOSE_COMMENT) {
                self.at += CLOSE_COMMENT.len();

                return Ok(Token::BlockComment(text));
            }

            text.push(found);

            if found == '\n' {
                self.newline();
                continue;
            }

            self.at += 1;
        }

        Err(Error::UnterminatedComment {
            span: Span::new(start, self.place()),
        })
    }

    fn line_comment(&mut self) -> Token {
        self.at += 2;
        let mut text = String::new();

        while let Some(found) = self.look(0) {
            if found == '\n' {
                break;
            }

            text.push(found);
            self.at += 1;
        }

        Token::Comment(text)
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

    fn place(&self) -> Place {
        Place::new(self.line, self.at - self.start_of_line + 1)
    }
}

#[cfg(test)]
mod tests {
    use crate::lang::lexer::Lexer;
    use crate::lang::spanned::Spanned;
    use crate::lang::token::Token;

    fn comments(source: &str) -> Vec<Spanned> {
        Lexer::new(source)
            .tokens()
            .expect("the source lexes")
            .into_iter()
            .filter(|spanned| spanned.token.is_comment())
            .collect()
    }

    #[test]
    fn a_comment_is_a_token_that_keeps_its_text_and_its_range() {
        let found = comments("let main = 1 -- trailing\n--[[ two\nlines ]]--\n");

        assert_eq!(found.len(), 2);
        assert_eq!(found[0].token, Token::Comment(" trailing".into()));
        assert_eq!(
            (found[0].span.start.line, found[0].span.start.column),
            (1, 14)
        );
        assert_eq!(found[1].token, Token::BlockComment(" two\nlines ".into()));
        assert_eq!(found[1].span.start.line, 2);
        assert_eq!(found[1].span.end.line, 3);
    }

    #[test]
    fn a_comment_spells_itself_again() {
        let found = comments("-- one\n--[[ two ]]--\n");

        assert_eq!(found[0].token.to_string(), "-- one");
        assert_eq!(found[1].token.to_string(), "--[[ two ]]--");
    }
}
