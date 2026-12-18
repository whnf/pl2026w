#![allow(dead_code)]

mod lab01;
mod lab02;
mod lab03;
mod lab04;
mod lab05;
mod lab06;
mod lab07;
mod lab08;
mod lab09;
mod lab12;

use lab08::{Expr, Token, tokenize};
use std::iter::Peekable;
use std::vec::IntoIter;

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

    // atom = NUMBER | "(" sum ")"
    fn atom(&mut self) -> Result<Expr, ParseError> {
        todo!()
    }

    // product = atom { ("*" | "/") atom }
    fn product(&mut self) -> Result<Expr, ParseError> {
        todo!()
    }

    // sum = product { ("+" | "-") product }
    fn sum(&mut self) -> Result<Expr, ParseError> {
        todo!()
    }
}

fn unexpected(t: Option<Token>) -> ParseError {
    match t {
        Some(t) => ParseError::UnexpectedToken(t),
        None => ParseError::UnexpectedEnd,
    }
}

fn parse(tokens: Vec<Token>) -> Result<Expr, ParseError> {
    todo!()
}

fn main() {
    for src in [
        "42",
        "1 + 2 * 3",
        "(1 + 2) * 3",
        "8 - 4 - 2",
        "1 + * 2",
        "(1 + 2",
        "1 2",
    ] {
        println!("{src}: {:?}", parse(tokenize(src).unwrap()));
    }
}
