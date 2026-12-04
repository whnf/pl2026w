//! Lab 12 — Macros (exercises/lab12-macros.md)

pub fn run() {
    println!("--- Task 1 ---");
    task1();
    println!("--- Task 2 ---");
    task2();
    println!("--- Task 3 ---");
    task3();
    println!("--- Task 4 ---");
    task4();
    println!("--- Task 5 ---");
    task5();
}

/// Task 1 — Macros you already know
fn task1() {
    // 1.1: `dbg!` prints the file, line, expression and value to stderr, and
    // returns the value, so it can be put in the middle of an expression.
    let x = dbg!(2 + 3) * 10; // [src/lab12.rs:24:13] 2 + 3 = 5
    println!("{x}"); // 50

    // 1.2
    println!("{}", matches!('q', 'a'..='z')); // true
    println!("{}", matches!(Some(3), Some(n) if n > 5)); // false

    // 1.3: both are filled in when the program is compiled.
    println!("{} {}", file!(), line!()); // src/lab12.rs 32
    println!("{}", concat!("a", 1, 2.5, true)); // a12.5true
    println!("{}", stringify!(1 + 2 * 3)); // 1 + 2 * 3

    // 1.4: `todo!()` has any type, so the function compiles. Calling it
    // panics with "not yet implemented".
    fn later() -> i32 {
        todo!()
    }
    let _ = later; // not called

    // 1.5: error: 2 positional arguments in format string, but there is 1
    // argument. A function cannot check this: it would only see a string. A
    // macro reads the format string when the program is compiled. A function
    // also cannot take any number of arguments of any types.
    // println!("{} {}", 1);
}

/// Task 2 — First macros
fn task2() {
    // 2.1
    macro_rules! hello {
        () => {
            println!("Hello!")
        };
        ($name:expr) => {
            println!("Hello, {}!", $name)
        };
    }

    hello!(); // Hello!
    hello!("Ada"); // Hello, Ada!

    // 2.2: C's preprocessor replaces text: SQUARE(1 + 2) becomes 1 + 2 * 1 + 2.
    // A Rust macro works on syntax: `$x:expr` is one parsed expression, so it
    // stays together, as if it were in parentheses: (1 + 2) * (1 + 2).
    macro_rules! square {
        ($x:expr) => {
            $x * $x
        };
    }

    println!("{} {}", square!(3), square!(1 + 2)); // 9 9

    // 2.3: the expression is pasted in twice, so it also runs twice: n is 1
    // the first time and 2 the second time, and 1 * 2 = 2. With `let`, the
    // expression runs once.
    let mut n = 0;
    println!(
        "{}",
        square!({
            n += 1;
            n
        })
    ); // 2

    macro_rules! square_once {
        ($x:expr) => {{
            let v = $x;
            v * v
        }};
    }

    let mut n = 0;
    println!(
        "{}",
        square_once!({
            n += 1;
            n
        })
    ); // 1

    // 2.4
    macro_rules! show {
        ($e:expr) => {
            println!("{} = {:?}", stringify!($e), $e)
        };
    }

    show!(1 + 2 * 3); // 1 + 2 * 3 = 7
    show!(square_once!(4)); // square_once!(4) = 16
}

/// Task 3 — Several rules
fn task3() {
    // 3.1: the rule for three arguments uses the rule for two, twice.
    macro_rules! max {
        ($a:expr) => {
            $a
        };
        ($a:expr, $b:expr) => {{
            let a = $a;
            let b = $b;
            if a > b { a } else { b }
        }};
        ($a:expr, $b:expr, $c:expr) => {
            max!(max!($a, $b), $c)
        };
    }

    println!("{} {} {}", max!(3), max!(3, 7), max!(3, 7, 2)); // 3 7 7
    println!("{}", max!(1.5, 0.5)); // 1.5

    // Question: "error: unexpected end of macro invocation" for `max!()`,
    // "no rules expected `,`" for four arguments. Both are found when
    // the program is compiled, not when it runs.

    // 3.2: words in the pattern must appear exactly like that.
    macro_rules! log {
        (info, $msg:expr) => {
            println!("[INFO] {}", $msg)
        };
        (error, $msg:expr) => {
            println!("[ERROR] {}", $msg)
        };
    }

    log!(info, "server started"); // [INFO] server started
    log!(error, "disk full"); // [ERROR] disk full
    // log!(warning, "x"); // error: no rules expected `warning`

    // 3.3
    macro_rules! distance {
        ($n:literal km) => {
            $n as f64 * 1000.0
        };
        ($n:literal m) => {
            $n as f64
        };
        ($n:literal cm) => {
            $n as f64 / 100.0
        };
    }

    println!("{}", distance!(3 km) + distance!(250 m)); // 3250
    println!("{}", distance!(2.5 km) + distance!(50 cm)); // 2500.5
}

/// Task 4 — Repetition
fn task4() {
    use std::collections::HashMap;

    // 4.1: `$( ... ),*` matches the pairs, and `$( ... )*` in the expansion
    // writes one `insert` for each pair.
    macro_rules! hashmap {
        ($($key:expr => $value:expr),*) => {{
            let mut m = HashMap::new();
            $(m.insert($key, $value);)*
            m
        }};
    }

    let m = hashmap! { "one" => 1, "two" => 2 };
    println!("{} {}", m["two"], m.len()); // 2 2

    // 4.2: with a wrong expected value the program panics with
    // "assertion `left == right` failed", showing both values.
    macro_rules! check {
        ($f:ident, $($input:expr => $output:expr),*) => {
            $(assert_eq!($f($input), $output);)*
        };
    }

    fn sq(x: i32) -> i32 {
        x * x
    }

    check!(sq, 2 => 4, 3 => 9, -1 => 1);
    println!("all checks passed");
}

/// Task 5 — Hygiene
fn task5() {
    // 6.1: C pastes text, so SWAP(tmp, other) becomes
    // { int tmp = tmp; tmp = other; other = tmp; }: the macro's `tmp` hides
    // ours, and our variables are never swapped. In Rust, a name made by the
    // macro never clashes with the caller's names, even if it is spelled the
    // same: this is called **hygiene**.
    macro_rules! swap {
        ($a:expr, $b:expr) => {{
            let tmp = $a;
            $a = $b;
            $b = tmp;
        }};
    }

    let mut tmp = 1;
    let mut other = 2;
    swap!(tmp, other);
    println!("{tmp} {other}"); // 2 1

    // 6.2: error[E0425]: cannot find value `n` in this scope. Hygiene works
    // the other way too: the `n` in the macro is not the caller's `n`. Pass
    // it in as an argument instead.
    macro_rules! add_n {
        ($x:expr, $n:expr) => {
            $x + $n
        };
    }

    let n = 1;
    println!("{}", add_n!(2, n)); // 3
}
