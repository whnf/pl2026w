# Lab 12 — Macros

---

A **macro** is code that writes code. `println!`, `vec!` and `assert_eq!` are macros: the compiler **expands** them into ordinary Rust before it compiles the program. `macro_rules!` defines a macro by **pattern matching on code**: each rule has a pattern, and the code it expands to.

```rust
macro_rules! hello {
    () => { println!("Hello!") };
    ($name:expr) => { println!("Hello, {}!", $name) };
}
```

`$name:expr` matches any expression and calls it `$name`. Other **fragment types**:

| Fragment  | Matches             | Example           |
| --------- | ------------------- | ----------------- |
| `expr`    | an expression       | `1 + 2`, `f(x)`   |
| `ident`   | a name              | `x`, `sq`         |
| `literal` | a number, string, … | `3`, `"hi"`       |

---

## Task 1 — Macros you already know

Predict the result first, then run it.

1. `let x = dbg!(2 + 3) * 10;` What does `dbg!` print, and what is `x`?
2. `matches!` checks a value against a pattern: `matches!('q', 'a'..='z')` and `matches!(Some(3), Some(n) if n > 5)`.
3. `file!()`, `line!()`, `concat!("a", 1, 2.5, true)` and `stringify!(1 + 2 * 3)`. When are these values computed?
4. Write `fn later() -> i32 { todo!() }`. Why does it compile without returning an `i32`? What happens if you call it?
5. Try `println!("{} {}", 1);`. What does the compiler say? Why could `println!` not be an ordinary function?

---

## Task 2 — First macros

1. Copy `hello!` from above and call it both ways: `hello!()` and `hello!("Ada")`.
2. `square!(x)` expands to `x * x`. `square!(3) == 9` and `square!(1 + 2) == 9`.
   In C, `#define SQUARE(x) x * x` gives `SQUARE(1 + 2) == 5`. Why does Rust give 9?
3. Try `let mut n = 0; square!({ n += 1; n })`. The result is 2, not 1. Why? Write `square_once!`, which gives 1. _(Hint: a block with a `let` inside.)_
4. `show!(e)` prints an expression and its value: `show!(1 + 2 * 3)` prints `1 + 2 * 3 = 7`. _(Hint: `stringify!`.)_ What does `show!(square_once!(4))` print?

---

## Task 3 — Several rules

A macro can have several rules: the first one that matches is used.

1. `max!` with one, two or three arguments. The rule for three can use the rule for two: `max!(max!(a, b), c)`.
   `max!(3) == 3`, `max!(3, 7) == 7`, `max!(3, 7, 2) == 7`, `max!(1.5, 0.5) == 1.5`.
2. A word in the pattern must appear exactly like that. Write `log!`, with one rule for `info` and one for `error`:
   ```rust
   log!(info, "server started");   // [INFO] server started
   log!(error, "disk full");       // [ERROR] disk full
   ```
3. `distance!` turns a length with a unit into meters (an `f64`). The units are `km`, `m` and `cm`:
   `distance!(3 km) + distance!(250 m) == 3250.0`, `distance!(2.5 km) + distance!(50 cm) == 2500.5`.

**Question:** what does the compiler say about `max!()`, `max!(1, 2, 3, 4)` and `log!(warning, "x")`? Is it an error when the program runs, or when it compiles?

---

## Task 4 — Repetition

`$( ... ),*` matches a list separated by commas, zero or more times. In the expansion, `$( ... )*` writes the code inside once for each element of the list.

1. `hashmap!` builds a `HashMap`:
   ```rust
   let m = hashmap!{ "one" => 1, "two" => 2 };
   ```
   `m["two"] == 2`, `m.len() == 2`. _(Hint: the pattern is `$($key:expr => $value:expr),*`.)_
2. `check!` turns a table of examples into tests. With `fn sq(x: i32) -> i32 { x * x }`:
   ```rust
   check!(sq, 2 => 4, 3 => 9, -1 => 1);
   ```
   expands to one `assert_eq!(sq(...), ...)` for each pair. Change one expected value and see what happens.

---

## Task 5 — Hygiene

1. `swap!(a, b)` swaps the values of two variables, using a variable `tmp` inside the macro. Test it on variables called `tmp` and `other`:
   ```rust
   let mut tmp = 1;
   let mut other = 2;
   swap!(tmp, other);   // tmp == 2, other == 1
   ```
   The same macro in C, `#define SWAP(a, b) { int tmp = a; a = b; b = tmp; }`, breaks for `SWAP(tmp, other)`. Why? Why does the Rust version work?
2. This macro uses a variable `n` that it does not get as an argument:
   ```rust
   macro_rules! add_n {
       ($x:expr) => { $x + n };
   }

   let n = 1;
   println!("{}", add_n!(2));
   ```
   What does the compiler say? Change `add_n!` so that it works.
