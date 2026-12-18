# Lab 9 — The calculator: parser

---

The **parser** turns the tokens from Lab 8 into the syntax tree from Lab 8. Use `Token`, `tokenize`, `LexError` and `Expr` (with `add`, `sub`, `mul` and `div`) from your Lab 8 code.

The grammar of the calculator has one rule for each **precedence level**, from the loosest to the tightest:

```
sum     = product { ("+" | "-") product } ;
product = atom { ("*" | "/") atom } ;
atom    = NUMBER | "(" sum ")" ;
```

_(Textbooks often call these three rules `expr`, `term` and `factor`.)_

---

## Task 1 — Trees by hand

Before the parser builds trees for us, build a few ourselves. Write each expression as an `Expr`, using the helpers from Lab 8 (`Expr::add`, `Expr::mul`, …), and print it with `{:?}`:

1. `1 + 2 * 3`
2. `(1 + 2) * 3`
3. `8 - 4 - 2`
4. `8 / (4 / 2)`
5. `2 * 3 + 4 * 5`

Where did the parentheses go? Which of the three rules of the grammar reads each part of expression 5?

---

## Task 2 — The parser

Each rule of the grammar becomes one function. The parser walks through the tokens with `Peekable`, as the lexer walked through the characters in Lab 8:

```rust
#[derive(Debug, PartialEq)]
enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEnd,
}

struct Parser {
    tokens: Peekable<IntoIter<Token>>,   // std::iter::Peekable, std::vec::IntoIter
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Parser {
        Parser { tokens: tokens.into_iter().peekable() }
    }
}
```

Whenever a token does not fit, the error depends on whether there was a token at all. This helper turns `next()`'s result into the error:

```rust
fn unexpected(t: Option<Token>) -> ParseError {
    match t {
        Some(t) => ParseError::UnexpectedToken(t),
        None => ParseError::UnexpectedEnd,
    }
}
```

1. `fn atom(&mut self) -> Result<Expr, ParseError>`: a number, or `(`, an expression, and `)`. _(Hint: `atom` calls `sum`.)_
2. `fn product(&mut self) -> Result<Expr, ParseError>`: read an atom, then, while the next token is `*` or `/`, read another atom and combine the two. _(Hint: the same `while let Some(...) = next_if(...)` loop as for the digits of a number in Lab 8.)_
3. `fn sum(&mut self) -> Result<Expr, ParseError>`: the same, with products, `+` and `-`.
4. `fn parse(tokens: Vec<Token>) -> Result<Expr, ParseError>` parses an expression, and checks that no tokens are left. What would go wrong for `"1 2"` without this check?

---

## Task 3 — Tests

Write a test with `assert_eq!` for each row. A helper makes them short: `fn p(src: &str) -> Result<Expr, ParseError> { parse(tokenize(src).unwrap()) }`.

| Input           | Result                                              |
| --------------- | --------------------------------------------------- |
| `"42"`          | `Ok(Num(42.0))`                                     |
| `"1 + 2 * 3"`   | `Ok(Add(Num(1.0), Mul(Num(2.0), Num(3.0))))`        |
| `"(1 + 2) * 3"` | `Ok(Mul(Add(Num(1.0), Num(2.0)), Num(3.0)))`        |
| `"8 - 4 - 2"`   | `Ok(Sub(Sub(Num(8.0), Num(4.0)), Num(2.0)))`        |
| `"8 / (4 / 2)"` | `Ok(Div(Num(8.0), Div(Num(4.0), Num(2.0))))`        |
| `"((42))"`      | `Ok(Num(42.0))`                                     |
| `""`            | `Err(UnexpectedEnd)`                                |
| `"1 +"`         | `Err(UnexpectedEnd)`                                |
| `"(1 + 2"`      | `Err(UnexpectedEnd)`                                |
| `"1 + * 2"`     | `Err(UnexpectedToken(Star))`                        |
| `"1 2"`         | `Err(UnexpectedToken(Num(2.0)))`                    |
| `"1 + 2)"`      | `Err(UnexpectedToken(RParen))`                      |
| `"-1"`          | `Err(UnexpectedToken(Minus))`                       |

**Question:** `-1` is an error. What would you need to add to the grammar, and to `Expr`, to allow it?

---

## Task 4 — Error messages

1. `impl Display for Token`: `+`, `(`, … for the symbols, and the number itself for `Num`.
2. `impl Display for ParseError`: `unexpected '*'` and `unexpected end of input`.
3. Text can fail in the lexer or in the parser. Make one error type for both:
   ```rust
   #[derive(Debug, PartialEq)]
   enum CalcError {
       Lex(LexError),
       Parse(ParseError),
   }
   ```
   Implement `From<LexError>` and `From<ParseError>` for it, and `Display`, which prints the inner error.

---

## Task 5 — The calculator

1. `fn eval(e: &Expr) -> f64`, one case for each variant.
2. `fn calc(src: &str) -> Result<f64, CalcError>`: text in, number out. Use `?` for `tokenize` and for `parse`: `From` converts each error into a `CalcError`.
   `calc("2 * (3.5 + 1)") == Ok(9.0)`, `calc("8 - 4 - 2") == Ok(2.0)`. What is `calc("1 / 0")`?
3. Print the result or the error for each input:
   ```
   2 * (3.5 + 1) = 9
   1 + $: error: unexpected character '$' at 4
   1 + * 2: error: unexpected '*'
   (1 + 2: error: unexpected end of input
   ```
