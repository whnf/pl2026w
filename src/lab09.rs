//! Lab 9 — The calculator: parser (exercises/lab09-calc-parser.md)

use crate::lab08::{Expr, LexError, Token, tokenize};
use std::fmt;
use std::iter::Peekable;
use std::vec::IntoIter;

pub fn run() {
    println!("--- Task 1 ---");
    task1();
    println!("--- Task 2 ---");
    task2();
    println!("--- Task 5 ---");
    task5();
}

/// Task 1 — Trees by hand
fn task1() {
    use Expr::Num;
    let e1 = Expr::add(Num(1.0), Expr::mul(Num(2.0), Num(3.0)));
    let e2 = Expr::mul(Expr::add(Num(1.0), Num(2.0)), Num(3.0));
    let e3 = Expr::sub(Expr::sub(Num(8.0), Num(4.0)), Num(2.0));
    let e4 = Expr::div(Num(8.0), Expr::div(Num(4.0), Num(2.0)));
    let e5 = Expr::add(Expr::mul(Num(2.0), Num(3.0)), Expr::mul(Num(4.0), Num(5.0)));
    for e in [e1, e2, e3, e4, e5] {
        println!("{e:?}");
    }
}

// The parentheses are gone: the shape of the tree says what goes together.
// In 2 * 3 + 4 * 5, `sum` reads the whole thing, `product` reads `2 * 3` and
// `4 * 5`, and `atom` reads each number.

/// Task 2 — The parser
#[derive(Debug, PartialEq)]
enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEnd,
}

struct Parser {
    tokens: Peekable<IntoIter<Token>>,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Parser {
        Parser {
            tokens: tokens.into_iter().peekable(),
        }
    }

    // 2.1: atom = NUMBER | "(" sum ")"
    fn atom(&mut self) -> Result<Expr, ParseError> {
        match self.tokens.next() {
            Some(Token::Num(n)) => Ok(Expr::Num(n)),
            Some(Token::LParen) => {
                let e = self.sum()?;
                match self.tokens.next() {
                    Some(Token::RParen) => Ok(e),
                    t => Err(unexpected(t)),
                }
            }
            t => Err(unexpected(t)),
        }
    }

    // 2.2: product = atom { ("*" | "/") atom }
    fn product(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.atom()?;
        let ops = [Token::Star, Token::Slash];
        while let Some(op) = self.tokens.next_if(|t| ops.contains(t)) {
            let right = self.atom()?;
            left = match op {
                Token::Star => Expr::mul(left, right),
                _ => Expr::div(left, right),
            };
        }
        Ok(left)
    }

    // 2.3: sum = product { ("+" | "-") product }
    fn sum(&mut self) -> Result<Expr, ParseError> {
        let mut left = self.product()?;
        let ops = [Token::Plus, Token::Minus];
        while let Some(op) = self.tokens.next_if(|t| ops.contains(t)) {
            let right = self.product()?;
            left = match op {
                Token::Plus => Expr::add(left, right),
                _ => Expr::sub(left, right),
            };
        }
        Ok(left)
    }
}

/// The error for a token that does not fit, or for no token at all.
fn unexpected(t: Option<Token>) -> ParseError {
    match t {
        Some(t) => ParseError::UnexpectedToken(t),
        None => ParseError::UnexpectedEnd,
    }
}

// 2.4: without the check at the end, "1 2" would give Num(1.0) and the 2
// would be silently ignored.
fn parse(tokens: Vec<Token>) -> Result<Expr, ParseError> {
    let mut parser = Parser::new(tokens);
    let e = parser.sum()?;
    match parser.tokens.next() {
        None => Ok(e),
        t => Err(unexpected(t)),
    }
}

fn task2() {
    println!("{:?}", parse(tokenize("1 + 2 * 3").unwrap())); // Ok(Add(Num(1.0), Mul(Num(2.0), Num(3.0))))
    println!("{:?}", parse(tokenize("8 - 4 - 2").unwrap())); // Ok(Sub(Sub(Num(8.0), Num(4.0)), Num(2.0)))
}

// Task 3 — Tests: see `mod tests` at the end.
//
// Question: `-1` starts with `Minus`, and no rule starts with `-`. We would
// need a new rule, e.g. atom = NUMBER | "(" sum ")" | "-" atom, and a
// new variant in `Expr` for negation.

/// Task 4 — Error messages
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Num(n) => write!(f, "{n}"),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::UnexpectedToken(t) => write!(f, "unexpected '{t}'"),
            ParseError::UnexpectedEnd => write!(f, "unexpected end of input"),
        }
    }
}

#[derive(Debug, PartialEq)]
enum CalcError {
    Lex(LexError),
    Parse(ParseError),
}

impl From<LexError> for CalcError {
    fn from(e: LexError) -> CalcError {
        CalcError::Lex(e)
    }
}

impl From<ParseError> for CalcError {
    fn from(e: ParseError) -> CalcError {
        CalcError::Parse(e)
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CalcError::Lex(e) => write!(f, "{e}"),
            CalcError::Parse(e) => write!(f, "{e}"),
        }
    }
}

/// Task 5 — The calculator
fn eval(e: &Expr) -> f64 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add(a, b) => eval(a) + eval(b),
        Expr::Sub(a, b) => eval(a) - eval(b),
        Expr::Mul(a, b) => eval(a) * eval(b),
        Expr::Div(a, b) => eval(a) / eval(b),
    }
}

// `?` converts each error into a `CalcError` with `From`.
fn calc(src: &str) -> Result<f64, CalcError> {
    let tokens = tokenize(src)?;
    let e = parse(tokens)?;
    Ok(eval(&e))
}

fn task5() {
    for src in [
        "2 * (3.5 + 1)",
        "8 - 4 - 2",
        "1 / 0",
        "1 + $",
        "1 + * 2",
        "(1 + 2",
    ] {
        match calc(src) {
            Ok(v) => println!("{src} = {v}"),
            Err(e) => println!("{src}: error: {e}"),
        }
    }
    // 2 * (3.5 + 1) = 9
    // 8 - 4 - 2 = 2
    // 1 / 0 = inf
    // 1 + $: error: unexpected character '$' at 4
    // 1 + * 2: error: unexpected '*'
    // (1 + 2: error: unexpected end of input
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(src: &str) -> Result<Expr, ParseError> {
        parse(tokenize(src).unwrap())
    }

    fn n(x: f64) -> Expr {
        Expr::Num(x)
    }

    #[test]
    fn trees() {
        assert_eq!(p("42"), Ok(n(42.0)));
        assert_eq!(
            p("1 + 2 * 3"),
            Ok(Expr::add(n(1.0), Expr::mul(n(2.0), n(3.0))))
        );
        assert_eq!(
            p("(1 + 2) * 3"),
            Ok(Expr::mul(Expr::add(n(1.0), n(2.0)), n(3.0)))
        );
        assert_eq!(
            p("8 - 4 - 2"),
            Ok(Expr::sub(Expr::sub(n(8.0), n(4.0)), n(2.0)))
        );
        assert_eq!(
            p("8 / (4 / 2)"),
            Ok(Expr::div(n(8.0), Expr::div(n(4.0), n(2.0))))
        );
        assert_eq!(p("((42))"), Ok(n(42.0)));
    }

    #[test]
    fn errors() {
        assert_eq!(p(""), Err(ParseError::UnexpectedEnd));
        assert_eq!(p("1 +"), Err(ParseError::UnexpectedEnd));
        assert_eq!(p("(1 + 2"), Err(ParseError::UnexpectedEnd));
        assert_eq!(p("1 + * 2"), Err(ParseError::UnexpectedToken(Token::Star)));
        assert_eq!(p("1 2"), Err(ParseError::UnexpectedToken(Token::Num(2.0))));
        assert_eq!(p("1 + 2)"), Err(ParseError::UnexpectedToken(Token::RParen)));
        assert_eq!(p("-1"), Err(ParseError::UnexpectedToken(Token::Minus)));
    }

    #[test]
    fn calculator() {
        assert_eq!(calc("2 * (3.5 + 1)"), Ok(9.0));
        assert_eq!(calc("8 - 4 - 2"), Ok(2.0));
        assert_eq!(
            calc("1 + $"),
            Err(CalcError::Lex(LexError::UnexpectedChar { ch: '$', pos: 4 }))
        );
        assert_eq!(
            calc("1 +"),
            Err(CalcError::Parse(ParseError::UnexpectedEnd))
        );
    }
}
