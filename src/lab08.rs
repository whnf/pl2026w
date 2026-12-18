//! Lab 8 — The calculator: syntax tree and lexer (slides/lab08-calc-lexer.md)

use std::fmt;

pub fn run() {
    println!("--- Task 1 ---");
    task1();
    println!("--- Task 2 ---");
    task2();
    println!("--- Task 3 ---");
    task3();
    println!("--- Task 4 ---");
    task4();
}

/// Task 1 — `Peekable`
fn task1() {
    let mut chars = "123+4".chars().peekable();
    println!("{:?}", chars.peek()); // Some('1')
    println!("{:?}", chars.peek()); // Some('1')

    let mut digits = String::new();
    while let Some(d) = chars.next_if(|c| c.is_ascii_digit()) {
        digits.push(d);
    }
    println!("{digits} {:?}", chars.next()); // 123 Some('+')

    // Question: `next()` takes the character before we can check it, so the
    // `+` after the digits would be lost.
}

/// Task 2 — The syntax tree
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}

impl Expr {
    pub(crate) fn add(left: Expr, right: Expr) -> Expr {
        Expr::Add(Box::new(left), Box::new(right))
    }

    pub(crate) fn sub(left: Expr, right: Expr) -> Expr {
        Expr::Sub(Box::new(left), Box::new(right))
    }

    pub(crate) fn mul(left: Expr, right: Expr) -> Expr {
        Expr::Mul(Box::new(left), Box::new(right))
    }

    pub(crate) fn div(left: Expr, right: Expr) -> Expr {
        Expr::Div(Box::new(left), Box::new(right))
    }
}

fn task2() {
    let e = Expr::add(Expr::Num(1.0), Expr::mul(Expr::Num(2.0), Expr::Num(3.0)));
    println!("{e:?}"); // Add(Num(1.0), Mul(Num(2.0), Num(3.0)))

    let e = Expr::mul(Expr::add(Expr::Num(1.0), Expr::Num(2.0)), Expr::Num(3.0));
    println!("{e:?}"); // Mul(Add(Num(1.0), Num(2.0)), Num(3.0))
}

/// Task 3 — The lexer
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Token {
    Num(f64),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
}

#[derive(Debug, PartialEq)]
pub(crate) enum LexError {
    UnexpectedChar { ch: char, pos: usize },
    InvalidNumber { text: String, pos: usize },
}

pub(crate) fn tokenize(src: &str) -> Result<Vec<Token>, LexError> {
    let mut chars = src.char_indices().peekable();
    let mut tokens = Vec::new();

    while let Some((pos, c)) = chars.next() {
        let token = match c {
            c if c.is_whitespace() => continue,
            '+' => Token::Plus,
            '-' => Token::Minus,
            '*' => Token::Star,
            '/' => Token::Slash,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '0'..='9' => {
                let mut text = c.to_string();
                while let Some((_, d)) = chars.next_if(|&(_, d)| d.is_ascii_digit() || d == '.') {
                    text.push(d);
                }
                match text.parse() {
                    Ok(n) => Token::Num(n),
                    Err(_) => return Err(LexError::InvalidNumber { text, pos }),
                }
            }
            _ => return Err(LexError::UnexpectedChar { ch: c, pos }),
        };
        tokens.push(token);
    }

    Ok(tokens)
}

fn task3() {
    println!("{:?}", tokenize("2 * (3.5 + 1)")); // Ok([Num(2.0), Star, LParen, Num(3.5), Plus, Num(1.0), RParen])
    println!("{:?}", tokenize("1 + $")); // Err(UnexpectedChar { ch: '$', pos: 4 })

    // Question: the lexer only groups characters into tokens. Whether the
    // tokens are in a valid order is the parser's job.
}

/// Task 4 — Error messages
impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LexError::UnexpectedChar { ch, pos } => {
                write!(f, "unexpected character '{ch}' at {pos}")
            }
            LexError::InvalidNumber { text, pos } => write!(f, "invalid number '{text}' at {pos}"),
        }
    }
}

// `Error` only requires `Debug` and `Display`; its methods have defaults.
impl std::error::Error for LexError {}

fn task4() {
    for src in ["1 + $", "1.2.3"] {
        if let Err(e) = tokenize(src) {
            println!("error: {e}");
        }
    }
    // error: unexpected character '$' at 4
    // error: invalid number '1.2.3' at 0
}

#[cfg(test)]
mod tests {
    use super::Token::*;
    use super::*;

    #[test]
    fn tokenize_works() {
        assert_eq!(tokenize(""), Ok(vec![]));
        assert_eq!(
            tokenize("2 * (3.5 + 1)"),
            Ok(vec![
                Num(2.0),
                Star,
                LParen,
                Num(3.5),
                Plus,
                Num(1.0),
                RParen
            ])
        );
        assert_eq!(
            tokenize("1 + $"),
            Err(LexError::UnexpectedChar { ch: '$', pos: 4 })
        );
        assert_eq!(tokenize("12 3"), Ok(vec![Num(12.0), Num(3.0)]));
        assert_eq!(
            tokenize("1-2/3"),
            Ok(vec![Num(1.0), Minus, Num(2.0), Slash, Num(3.0)])
        );
        assert_eq!(
            tokenize("1.2.3"),
            Err(LexError::InvalidNumber {
                text: "1.2.3".to_string(),
                pos: 0
            })
        );
    }
}
