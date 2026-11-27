# Lab 8 — The calculator: syntax tree and lexer

---

## Task 1 — `Peekable`

`.peekable()` turns an iterator into one that can look at the next element without taking it: `peek()` looks, `next_if(f)` takes the next element only if `f` returns `true` for it.

1. Make `"123+4".chars().peekable()`. Print `peek()` twice: you get `Some('1')` both times.
2. With `next_if` in a `while let` loop, read the digits at the start into a `String`: `"123"`. Then `next()` gives `Some('+')`.

**Question:** what would go wrong with `next()` and an `if` inside the loop instead of `next_if`?

---

## Task 2 — The syntax tree

```rust
#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}
```

1. Write `fn add(left: Expr, right: Expr) -> Expr` on `Expr`, which hides the `Box`es, and `sub`, `mul` and `div` the same way.
2. Build the trees of `1 + 2 * 3` and `(1 + 2) * 3` with them, and print them with `{:?}`:
   - `Add(Num(1.0), Mul(Num(2.0), Num(3.0)))`
   - `Mul(Add(Num(1.0), Num(2.0)), Num(3.0))`

---

## Task 3 — The lexer

The **lexer** turns text into **tokens**, and skips the spaces:

```rust
#[derive(Debug, Clone, PartialEq)]
enum Token { Num(f64), Plus, Minus, Star, Slash, LParen, RParen }

#[derive(Debug, PartialEq)]
enum LexError {
    UnexpectedChar { ch: char, pos: usize },
    InvalidNumber { text: String, pos: usize },
}
```

1. Write `fn tokenize(src: &str) -> Result<Vec<Token>, LexError>`. Walk through `src.char_indices().peekable()`, which also gives the position of each character:
   - skip whitespace
   - `+ - * / ( )` → the matching token
   - a digit → a number: take the digits and `.`s that follow with `next_if`, then `parse` the text. If it does not parse, return `InvalidNumber`.
   - anything else → `UnexpectedChar`
2. Write a test with `assert_eq!` for each row:

| Input             | Result                                                           |
| ----------------- | ---------------------------------------------------------------- |
| `""`              | `Ok([])`                                                         |
| `"1-2/3"`         | `Ok([Num(1.0), Minus, Num(2.0), Slash, Num(3.0)])`               |
| `"2 * (3.5 + 1)"` | `Ok([Num(2.0), Star, LParen, Num(3.5), Plus, Num(1.0), RParen])` |
| `"12 3"`          | `Ok([Num(12.0), Num(3.0)])`                                      |
| `"1 + $"`         | `Err(UnexpectedChar { ch: '$', pos: 4 })`                        |
| `"1.2.3"`         | `Err(InvalidNumber { text: "1.2.3", pos: 0 })`                   |

**Question:** `"12 3"` is not a valid expression. Why does the lexer accept it?

---

## Task 4 — Error messages

1. `impl Display for LexError`, so that `println!("error: {e}")` prints:
   ```
   error: unexpected character '$' at 4
   error: invalid number '1.2.3' at 0
   ```
2. `impl std::error::Error for LexError {}`. Why is the body empty?
