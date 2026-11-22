use crate::color::Color;
use crate::lang::error::Error;
use crate::lang::span::Span;
use crate::lang::spanned::Spanned;
use crate::lang::token::Token;

pub fn tokens(source: &str) -> Result<Vec<Spanned>, Error> {
    let mut out = Vec::new();

    for (index, text) in source.lines().enumerate() {
        line(text, index + 1, &mut out)?;
    }

    Ok(out)
}

fn line(text: &str, at_line: usize, out: &mut Vec<Spanned>) -> Result<(), Error> {
    let characters: Vec<char> = text.chars().collect();
    let mut at = 0;

    while at < characters.len() {
        let span = Span::new(at_line, at + 1);
        let found = characters[at];

        if found.is_whitespace() {
            at += 1;
            continue;
        }

        if found == '-' && characters.get(at + 1) == Some(&'-') {
            return Ok(());
        }

        let token = match found {
            '=' if characters.get(at + 1) == Some(&'>') => {
                at += 1;
                Token::FatArrow
            }
            '=' => Token::Equals,
            '-' if characters.get(at + 1) == Some(&'>') => {
                at += 1;
                Token::Arrow
            }
            ':' => Token::Colon,
            ',' => Token::Comma,
            '(' => Token::OpenParen,
            ')' => Token::CloseParen,
            '[' => Token::OpenBracket,
            ']' => Token::CloseBracket,
            '{' => Token::OpenBrace,
            '}' => Token::CloseBrace,
            '"' => {
                let (token, width) = text_literal(&characters, at, span)?;
                at += width - 1;
                token
            }
            '#' => {
                let (token, width) = colour(&characters, at, span)?;
                at += width - 1;
                token
            }
            found if found.is_ascii_digit() => {
                let (token, width) = digits(&characters, at, span)?;
                at += width - 1;
                token
            }
            found if found.is_alphabetic() || found == '_' => {
                let (token, width) = word(&characters, at);
                at += width - 1;
                token
            }
            found => return Err(Error::UnknownCharacter { span, found }),
        };

        out.push(Spanned { token, span });
        at += 1;
    }

    Ok(())
}

fn text_literal(characters: &[char], at: usize, span: Span) -> Result<(Token, usize), Error> {
    let mut value = String::new();
    let mut index = at + 1;

    while index < characters.len() {
        match characters[index] {
            '"' => return Ok((Token::Text(value), index - at + 1)),
            '\\' if index + 1 < characters.len() => {
                value.push(characters[index + 1]);
                index += 2;
            }
            found => {
                value.push(found);
                index += 1;
            }
        }
    }

    Err(Error::UnterminatedText { span })
}

fn colour(characters: &[char], at: usize, span: Span) -> Result<(Token, usize), Error> {
    let digits: String = characters[at + 1..]
        .iter()
        .take_while(|found| found.is_ascii_hexdigit())
        .collect();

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

    Ok((Token::Colour(colour), digits.len() + 1))
}

fn digits(characters: &[char], at: usize, span: Span) -> Result<(Token, usize), Error> {
    let found: String = characters[at..]
        .iter()
        .take_while(|character| character.is_ascii_digit() || **character == '.')
        .collect();

    match found.parse() {
        Ok(value) => Ok((Token::Number(value), found.len())),
        Err(_) => Err(Error::BadNumber { span, found }),
    }
}

fn word(characters: &[char], at: usize) -> (Token, usize) {
    let word: String = characters[at..]
        .iter()
        .take_while(|found| found.is_alphanumeric() || **found == '_')
        .collect();

    let width = word.len();
    let token = match word.as_str() {
        "def" => Token::Def,
        "fn" => Token::Fn,
        "let" => Token::Let,
        "in" => Token::In,
        _ if word.starts_with(char::is_uppercase) => Token::TypeIdentifier(word),
        _ => Token::Identifier(word),
    };

    (token, width)
}
