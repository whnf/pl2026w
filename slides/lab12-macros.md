---
marp: true
theme: default
size: 4:3
paginate: false
---

# Programming Languages

### Lab 12 — Macros

Kacper Grabczak
[kgrabczak@swps.edu.pl](mailto:kgrabczak@swps.edu.pl)
GitHub:
[github.com/whnf](https://github.com/whnf)

---

# Macros

A **macro** is code that writes code.

```rust
println!("{} + {} = {}", a, b, a + b);
let v = vec![1, 2, 3];
assert_eq!(v.len(), 3);
```

- the `!` marks a macro call
- the compiler **expands** macros into ordinary Rust **before** it compiles the program
- errors in a macro call are found when compiling, not when running

---

# `macro_rules!`

A macro is defined by **pattern matching on code**:

```rust
macro_rules! hello {
    () => { println!("Hello!") };
    ($name:expr) => { println!("Hello, {}!", $name) };
}

hello!();        // Hello!
hello!("Ada");   // Hello, Ada!
```

- each rule: a pattern `=>` the code it expands to
- the first rule that matches is used

---

# Fragments

`$name:expr` matches an expression and calls it `$name`.

| Fragment  | Matches             | Example         |
| --------- | ------------------- | --------------- |
| `expr`    | an expression       | `1 + 2`, `f(x)` |
| `ident`   | a name              | `x`, `sq`       |
| `literal` | a number, string, … | `3`, `"hi"`     |
| `pat`     | a pattern           | `Some(n)`, `_`  |

Words and symbols in a pattern must appear exactly like that.

---

# `todo!`

```rust
macro_rules! todo {
    () => { panic!("not yet implemented") };
}
```

```rust
fn later() -> i32 {
    todo!()
}
```

A macro is replaced by its code: `todo!()` **is** a `panic!`.

_(The definitions on these slides are simplified versions of the real ones.)_

---

# `matches!`

```rust
macro_rules! matches {
    ($value:expr, $pattern:pat) => {
        match $value {
            $pattern => true,
            _ => false,
        }
    };
}
```

```rust
matches!(c, 'a'..='z')   // is c a lowercase letter?
```

A function could not do this: a **pattern** is not a value.

---

# `assert_eq!`

```rust
macro_rules! assert_eq {
    ($left:expr, $right:expr) => {
        match (&$left, &$right) {
            (l, r) => {
                if !(*l == *r) {
                    panic!("assertion failed: {:?} != {:?}", l, r)
                }
            }
        }
    };
}
```

`&$left`, `&$right`: the values are only **borrowed**, so `assert_eq!(a, b)` does not move `a` or `b`.

---

# Repetition: `vec!`

```rust
macro_rules! vec {
    () => { Vec::new() };
    ($($x:expr),*) => { <[_]>::into_vec(Box::new([$($x),*])) };
}
```

- `$( ... ),*` in the pattern: a list separated by commas, zero or more times
- `$( ... )*` in the code: written once for each element

`vec![1, 2, 3]` → `<[_]>::into_vec(Box::new([1, 2, 3]))`
