---
marp: true
theme: default
size: 4:3
paginate: false
---

# Programming Languages

### Lab 9 — The calculator: parser

Kacper Grabczak
[kgrabczak@swps.edu.pl](mailto:kgrabczak@swps.edu.pl)
GitHub:
[github.com/whnf](https://github.com/whnf)

---

# The plan

```
"2 * (3.5 + 1)"                  text
       |
       |  lexer        (Lab 8)
       |
       ▼
[Num(2.0), Star, LParen, …]      tokens
       |
       |  parser       (today)
       |
       ▼
Mul(Num(2.0), Add(…))            syntax tree
```

The lexer did not check the order of the tokens. The parser does.

---

# The grammar

One rule for each **precedence level**, from the loosest to the tightest:

```
sum     = product { ("+" | "-") product } ;
product = atom { ("*" | "/") atom } ;
atom    = NUMBER | "(" sum ")" ;
```

- a `sum` is products joined by `+` and `-`
- a `product` is atoms joined by `*` and `/`
- an `atom` is a number, or a whole `sum` in parentheses

---

# Three sizes of expression

| Rule      | What it is                      | Examples                   |
| --------- | ------------------------------- | -------------------------- |
| `atom`    | a number, or `( … )`            | `3`, `(1 + 2)`             |
| `product` | atoms joined by `*` and `/`     | `2 * 3`, `8 / 4 * 2`, `3`  |
| `sum`     | products joined by `+` and `-`  | `1 + 2 * 3`, `8 - 4 - 2`   |

`1 + 2 * 3 - (4 - 5)` is a sum of three products:

```
1    +    2 * 3    -    (4 - 5)
───       ─────         ───────
product   product       product (one atom)
```

---

# Recursive descent

Each rule becomes **one function**, which reads exactly what its rule describes.

| In the grammar         | In the parser                |
| ---------------------- | ---------------------------- |
| a rule                 | a function                   |
| another rule's name    | a call to its function       |
| `"("`, `")"`, …        | take that token, or an error |
| `a \| b`               | look at the next token       |
| `{ ... }`              | a loop                       |

The functions call each other, and `atom` calls `sum` again: the parser is **recursive**, like the tree it builds.

---

# Following the calls

`2 * 3 + 4`:

```
sum
├── product
│   ├── atom → 2
│   ├── sees *
│   ├── atom → 3
│   └── no more * or /  →  Mul(2, 3)
├── sees +
└── product
    └── atom → 4
→ Add(Mul(2, 3), 4)
```

The parser only ever looks at **the next token**: `Peekable` again.

---

# Errors

Two ways for the tokens to be wrong:

| Input     | Problem                                 |
| --------- | --------------------------------------- |
| `1 + * 2` | a token that does not fit: `*`          |
| `(1 + 2`  | the tokens end too early                |

And one more check at the very end: **no tokens may be left**.

---

# One error type for two steps

```
text  ──lexer──▶  tokens  ──parser──▶  tree
        LexError           ParseError
```

An enum with one variant for each kind of error, and `From` for each:

```rust
impl From<ParseIntError> for MyError {
    fn from(e: ParseIntError) -> MyError { MyError::BadNumber(e) }
}
```

Then `?` converts the error automatically.

---

# What is missing?

- `-1`: unary minus
- `2 ^ 10`: powers, which group to the **right**
- `x + 1`: variables
- `max(1, 2)`: functions

Each one: a change in the grammar, then in the parser.
