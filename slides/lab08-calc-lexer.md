---
marp: true
theme: default
size: 4:3
paginate: false
---

# Programming Languages

### Lab 8 — The calculator: syntax tree and lexer

Kacper Grabczak
[kgrabczak@swps.edu.pl](mailto:kgrabczak@swps.edu.pl)
GitHub:
[github.com/whnf](https://github.com/whnf)

---

# The plan

```
"2 * (3.5 + 1)"                  text
       |
       |  lexer
       |
       ▼
[Num(2.0), Star, LParen, …]      tokens
       |
       |  parser
       |
       ▼
Mul(Num(2.0), Add(…))            syntax tree
```

Every compiler and interpreter starts like this.

---

# `Peekable`

Some iterators need to **look ahead**: is the number finished?

```rust
let mut it = [1, 2, 3].into_iter().peekable();

it.peek();               // Some(&1) — still there
it.next();               // Some(1)
it.next_if(|&x| x > 5);  // None — 2 stays
it.next_if_eq(&2);       // Some(2)
```

`next_if` takes the next element **only if** it matches.

---

# The syntax tree

```rust
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}
```

`(1 + 2) * 3` is `Mul(Add(Num(1.0), Num(2.0)), Num(3.0))`

- no parentheses: the **shape** of the tree groups things
- writing trees by hand is tedious: that is what the parser is for

---

# The lexer

The parser should not care about characters. The **lexer** groups them into **tokens**:

```
"  2*( 3.5+1 )"
[Num(2.0), Star, LParen, Num(3.5), Plus, Num(1.0), RParen]
```

- spaces are dropped
- `3.5` is **three** characters but **one** token
- the order is not checked: `"12 3"` is fine for the lexer
- errors remember **where**: `"1 + $"` fails at 4

---

# Maximal munch

A token is always **as long as possible**:

- `"123"` is one number, not `1`, `2`, `3`
- in Rust, `>>=` is one token, not `>` `>=`
- in Rust, `letter` is a name, not the keyword `let` + `ter`

---

# `Display` and `Error`

- `{:?}` (`Debug`) is for programmers: `UnexpectedChar { ch: '$', pos: 4 }`
- `{}` (`Display`) is for users: `unexpected character '$' at 4`

A type that implements `Debug` and `Display` can also implement `std::error::Error`, and then work with `?` and `Box<dyn Error>`.
