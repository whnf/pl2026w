//! Lab 7 — Grammars and syntax trees (exercises/lab07-grammars-ast.md)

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
    println!("--- Task 5 ---");
    task5();
}

// Exercises from the slides (on paper)
//
// 1. `7` and `007` are numbers. `4 2` is not (the grammar has no spaces),
// `-1` is not (no minus), and the empty text is not (a number has at least
// one digit).
//
// 2.
//   <number> → <digit> <number> → 2 <number> → 2 <digit> <number>
//            → 20 <number> → 20 <digit> <number> → 202 <number>
//            → 202 <digit> → 2026
//
// 3.
//   <nonzero> ::= "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
//   <digits>  ::= <digit> | <digit> <digits>
//   <number>  ::= "0" | <nonzero> | <nonzero> <digits>
//
// 4. BNF (with <letter> listing "a" to "z" and "A" to "Z"):
//   <first> ::= <letter> | "_"
//   <rest>  ::= <letter> | <digit> | "_"
//   <name>  ::= <first> | <name> <rest>
// EBNF:
//   <name>  ::= ( <letter> | "_" ) { <letter> | <digit> | "_" }
//
// 5. "", "()", "()()", "(())". These are the balanced parentheses: every
// "(" is closed by a ")" after it.

/// Task 1 — Peano numbers
fn task1() {
    // 1.1: `Succ(Nat)` is rejected with error[E0072]: recursive type `Nat` has
    // infinite size. A `Nat` would hold a whole `Nat` inside, which holds
    // another one, and so on, so the compiler cannot compute its size. A
    // `Box` is a pointer of a fixed size, and the inner `Nat` lives on the heap.
    #[derive(Debug, Clone, PartialEq)]
    enum Nat {
        Zero,
        Succ(Box<Nat>),
    }

    impl Nat {
        // 1.2
        fn from_u32(n: u32) -> Nat {
            match n {
                0 => Nat::Zero,
                n => Nat::Succ(Box::new(Nat::from_u32(n - 1))),
            }
        }

        fn to_u32(&self) -> u32 {
            match self {
                Nat::Zero => 0,
                Nat::Succ(n) => 1 + n.to_u32(),
            }
        }

        // 1.4
        fn add(&self, other: &Nat) -> Nat {
            match self {
                Nat::Zero => other.clone(),
                Nat::Succ(n) => Nat::Succ(Box::new(n.add(other))),
            }
        }

        fn mul(&self, other: &Nat) -> Nat {
            match self {
                Nat::Zero => Nat::Zero,
                Nat::Succ(n) => other.add(&n.mul(other)),
            }
        }
    }

    // 1.3
    impl fmt::Display for Nat {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                Nat::Zero => write!(f, "Z"),
                Nat::Succ(n) => write!(f, "S({n})"),
            }
        }
    }

    let two = Nat::from_u32(2);
    let three = Nat::from_u32(3);
    println!("{}", Nat::from_u32(3).to_u32()); // 3
    println!("{two}"); // S(S(Z))
    println!("{}", two.add(&three).to_u32()); // 5
    println!("{}", two.mul(&three).to_u32()); // 6
    println!("{}", Nat::Zero.mul(&Nat::from_u32(5)).to_u32()); // 0

    // Question: the program crashes with "thread 'main' has overflowed its
    // stack". `from_u32` calls itself a million times before any call returns,
    // and each call takes some stack space. (Dropping such a value is also
    // recursive.) A million boxes on the heap would fit easily.
    // Nat::from_u32(1_000_000);
}

/// Task 2 — Linked lists
fn task2() {
    // 2.1: the same shape as `Nat`, with a value in every link.
    #[derive(Debug, Clone, PartialEq)]
    enum List {
        Nil,
        Cons(i32, Box<List>),
    }

    impl List {
        fn from_slice(values: &[i32]) -> List {
            match values {
                [] => List::Nil,
                [first, rest @ ..] => List::Cons(*first, Box::new(List::from_slice(rest))),
            }
        }

        // 2.2
        fn len(&self) -> usize {
            match self {
                List::Nil => 0,
                List::Cons(_, rest) => 1 + rest.len(),
            }
        }

        fn sum(&self) -> i32 {
            match self {
                List::Nil => 0,
                List::Cons(x, rest) => x + rest.sum(),
            }
        }

        // 2.3: every recursive call needs `f` again. With a reference, all
        // calls share the same closure, and `map` has a single type
        // parameter. With `f: impl Fn(i32) -> i32` and `rest.map(&f)`, each
        // level would be called with a new type (`&F`, `&&F`, ...), and the
        // compiler stops with "reached the recursion limit while
        // instantiating". (Moving `f` into the recursive call, `rest.map(f)`,
        // would also work here, because it is not used after that.)
        fn map(&self, f: &impl Fn(i32) -> i32) -> List {
            match self {
                List::Nil => List::Nil,
                List::Cons(x, rest) => List::Cons(f(*x), Box::new(rest.map(f))),
            }
        }

        // 2.4
        fn reverse(self) -> List {
            let mut reversed = List::Nil;
            let mut rest = self;
            while let List::Cons(x, tail) = rest {
                reversed = List::Cons(x, Box::new(reversed));
                rest = *tail;
            }
            reversed
        }
    }

    impl fmt::Display for List {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                List::Nil => write!(f, "[]"),
                List::Cons(x, rest) => write!(f, "{x}:{rest}"),
            }
        }
    }

    let list = List::from_slice(&[1, 2, 3]);
    println!("{list}"); // 1:2:3:[]
    println!("{}", List::from_slice(&[])); // []
    println!("{} {}", list.len(), list.sum()); // 3 6
    println!("{}", list.map(&|x| x * 10)); // 10:20:30:[]
    println!("{}", list.reverse()); // 3:2:1:[]

    // Questions
    // - A Peano number is a list with nothing in its links: `Z` is `[]` and
    //   `S(n)` is "one more link". The number is the length of the list.
    // - Adding at the front: one new link, the same time for any length.
    //   At the end, and reading the 1000th value: walk through all the links
    //   before it, so the time grows with the length. A `Vec` is the other way
    //   round: `push` at the end and indexing are fast, inserting at the front
    //   moves every element. A `Vec` also keeps its values next to each other
    //   in memory, while every link of a `List` is a separate heap allocation.
}

/// Task 3 — Binary trees
fn task3() {
    // 3.1
    #[derive(Debug, Clone, PartialEq)]
    enum Tree {
        Empty,
        Node(Box<Tree>, i32, Box<Tree>),
    }

    fn node(left: Tree, value: i32, right: Tree) -> Tree {
        Tree::Node(Box::new(left), value, Box::new(right))
    }

    impl Tree {
        // 3.2
        fn size(&self) -> usize {
            match self {
                Tree::Empty => 0,
                Tree::Node(left, _, right) => left.size() + 1 + right.size(),
            }
        }

        fn depth(&self) -> usize {
            match self {
                Tree::Empty => 0,
                Tree::Node(left, _, right) => 1 + left.depth().max(right.depth()),
            }
        }

        fn sum(&self) -> i32 {
            match self {
                Tree::Empty => 0,
                Tree::Node(left, value, right) => left.sum() + value + right.sum(),
            }
        }

        // 3.3
        fn insert(self, x: i32) -> Tree {
            match self {
                Tree::Empty => node(Tree::Empty, x, Tree::Empty),
                Tree::Node(left, value, right) if x < value => {
                    Tree::Node(Box::new(left.insert(x)), value, right)
                }
                Tree::Node(left, value, right) if x > value => {
                    Tree::Node(left, value, Box::new(right.insert(x)))
                }
                tree => tree,
            }
        }

        fn contains(&self, x: i32) -> bool {
            match self {
                Tree::Empty => false,
                Tree::Node(left, value, _) if x < *value => left.contains(x),
                Tree::Node(_, value, right) if x > *value => right.contains(x),
                Tree::Node(..) => true,
            }
        }

        // 3.4: everything to the left of a node is smaller than it, and
        // everything to the right is larger, so left, node, right is in order.
        fn to_vec(&self) -> Vec<i32> {
            match self {
                Tree::Empty => vec![],
                Tree::Node(left, value, right) => {
                    let mut values = left.to_vec();
                    values.push(*value);
                    values.extend(right.to_vec());
                    values
                }
            }
        }
    }

    impl fmt::Display for Tree {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                Tree::Empty => write!(f, "."),
                Tree::Node(left, value, right) => write!(f, "({left} {value} {right})"),
            }
        }
    }

    let tree = node(
        node(Tree::Empty, 1, Tree::Empty),
        2,
        node(Tree::Empty, 3, Tree::Empty),
    );
    println!("{tree}"); // ((. 1 .) 2 (. 3 .))
    println!("{} {} {}", tree.size(), tree.depth(), tree.sum()); // 3 2 6

    let bst = [5, 3, 8, 1, 4]
        .iter()
        .fold(Tree::Empty, |t, &x| t.insert(x));
    println!("{bst}"); // (((. 1 .) 3 (. 4 .)) 5 (. 8 .))
    println!("{} {}", bst.contains(4), bst.contains(7)); // true false
    println!("{:?}", bst.to_vec()); // [1, 3, 4, 5, 8]

    // Question: every value is larger than all before it, so it always goes
    // to the right. The tree is a list leaning right, with depth 5.
    // `contains` walks one path from the root, so it takes as many steps as
    // the depth: here it checks every value, like in a list. A balanced tree
    // of n values has depth about log2(n).
    let line = (1..=5).fold(Tree::Empty, |t, x| t.insert(x));
    println!("{line}"); // (. 1 (. 2 (. 3 (. 4 (. 5 .)))))
    println!("{}", line.depth()); // 5
}

/// Task 4 — JSON
fn task4() {
    // 4.1: arrays and objects hold any number of values, so they are `Vec`s.
    // A `Vec` already keeps its elements on the heap and has a fixed size, so
    // `Json` needs no `Box`.
    #[derive(Debug, Clone, PartialEq)]
    enum Json {
        Null,
        Bool(bool),
        Number(f64),
        Str(String),
        Array(Vec<Json>),
        Object(Vec<(String, Json)>),
    }

    // 4.2
    impl fmt::Display for Json {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match self {
                Json::Null => write!(f, "null"),
                Json::Bool(b) => write!(f, "{b}"),
                Json::Number(n) => write!(f, "{n}"),
                Json::Str(s) => write!(f, "\"{s}\""),
                Json::Array(items) => {
                    let parts: Vec<String> = items.iter().map(|item| item.to_string()).collect();
                    write!(f, "[{}]", parts.join(","))
                }
                Json::Object(members) => {
                    let parts: Vec<String> = members
                        .iter()
                        .map(|(key, value)| format!("\"{key}\":{value}"))
                        .collect();
                    write!(f, "{{{}}}", parts.join(","))
                }
            }
        }
    }

    impl Json {
        // 4.3
        fn depth(&self) -> usize {
            match self {
                Json::Array(items) => 1 + items.iter().map(|item| item.depth()).max().unwrap_or(0),
                Json::Object(members) => {
                    1 + members
                        .iter()
                        .map(|(_, value)| value.depth())
                        .max()
                        .unwrap_or(0)
                }
                _ => 0,
            }
        }

        // 4.4
        fn get(&self, key: &str) -> Option<&Json> {
            match self {
                Json::Object(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
                _ => None,
            }
        }

        fn index(&self, i: usize) -> Option<&Json> {
            match self {
                Json::Array(items) => items.get(i),
                _ => None,
            }
        }
    }

    let value = Json::Object(vec![
        ("name".to_string(), Json::Str("Ada".to_string())),
        (
            "langs".to_string(),
            Json::Array(vec![
                Json::Str("Rust".to_string()),
                Json::Str("Haskell".to_string()),
            ]),
        ),
        ("born".to_string(), Json::Number(1815.0)),
        ("alive".to_string(), Json::Bool(false)),
    ]);
    println!("{value}"); // {"name":"Ada","langs":["Rust","Haskell"],"born":1815,"alive":false}
    println!("{} {}", value.depth(), Json::Array(vec![]).depth()); // 2 1
    println!("{:?}", value.get("langs").and_then(|langs| langs.index(1))); // Some(Str("Haskell"))
    println!("{:?}", value.get("born").and_then(|born| born.index(0))); // None

    // Question: a `Vec` of pairs keeps the members in their order, so the text
    // is printed back exactly as it was, and allows the same key twice. Looking
    // up a key walks through all members. A `HashMap` finds a key quickly and
    // keeps every key once, but its order is random: `Display` could print the
    // members in a different order every run.
}

// Task 5 — The calculator's syntax tree
//
// At module level, because Labs 8 and 9 build on these types.

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

#[derive(Debug, Clone, PartialEq)]
enum Expr {
    Num(f64),
    Neg(Box<Expr>),
    Binary {
        op: Op,
        left: Box<Expr>,
        right: Box<Expr>,
    },
}

// 5.3
#[derive(Debug, PartialEq)]
enum EvalError {
    DivisionByZero,
}

impl Op {
    // 5.1
    fn symbol(self) -> char {
        match self {
            Op::Add => '+',
            Op::Sub => '-',
            Op::Mul => '*',
            Op::Div => '/',
            Op::Pow => '^',
        }
    }

    fn apply(self, a: f64, b: f64) -> Option<f64> {
        match self {
            Op::Add => Some(a + b),
            Op::Sub => Some(a - b),
            Op::Mul => Some(a * b),
            Op::Div if b == 0.0 => None,
            Op::Div => Some(a / b),
            Op::Pow => Some(a.powf(b)),
        }
    }

    // 5.5: unary minus sits between `*` `/` (2) and `^` (4), at level 3.
    fn precedence(self) -> u8 {
        match self {
            Op::Add | Op::Sub => 1,
            Op::Mul | Op::Div => 2,
            Op::Pow => 4,
        }
    }
}

impl Expr {
    // 5.2
    fn num(n: f64) -> Expr {
        Expr::Num(n)
    }

    fn neg(e: Expr) -> Expr {
        Expr::Neg(Box::new(e))
    }

    fn binary(op: Op, left: Expr, right: Expr) -> Expr {
        Expr::Binary {
            op,
            left: Box::new(left),
            right: Box::new(right),
        }
    }

    // 5.3
    fn eval(&self) -> Result<f64, EvalError> {
        match self {
            Expr::Num(n) => Ok(*n),
            Expr::Neg(e) => Ok(-e.eval()?),
            Expr::Binary { op, left, right } => op
                .apply(left.eval()?, right.eval()?)
                .ok_or(EvalError::DivisionByZero),
        }
    }

    // 5.5
    fn precedence(&self) -> u8 {
        match self {
            Expr::Num(_) => 5,
            Expr::Neg(_) => 3,
            Expr::Binary { op, .. } => op.precedence(),
        }
    }

    fn to_pretty(&self) -> String {
        fn wrap(e: &Expr, parens: bool) -> String {
            if parens {
                format!("({})", e.to_pretty())
            } else {
                e.to_pretty()
            }
        }

        match self {
            Expr::Num(n) => n.to_string(),
            Expr::Neg(e) => format!("-{}", wrap(e, e.precedence() < 3)),
            Expr::Binary { op, left, right } => {
                let p = op.precedence();
                // `^` groups to the right, the others to the left. A child
                // with the same level needs parentheses on the other side.
                let groups_right = *op == Op::Pow;
                let l = wrap(
                    left,
                    left.precedence() < p || (left.precedence() == p && groups_right),
                );
                let r = wrap(
                    right,
                    right.precedence() < p || (right.precedence() == p && !groups_right),
                );
                format!("{l} {} {r}", op.symbol())
            }
        }
    }
}

// 5.4
impl fmt::Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Expr::Num(n) => write!(f, "{n}"),
            Expr::Neg(e) => write!(f, "-{e}"),
            Expr::Binary { op, left, right } => write!(f, "({left} {} {right})", op.symbol()),
        }
    }
}

fn task5() {
    use Expr as E;

    // 5.2
    // 1 + 2 * 3
    let e1 = E::binary(
        Op::Add,
        E::num(1.0),
        E::binary(Op::Mul, E::num(2.0), E::num(3.0)),
    );
    // (1 + 2) * 3
    let e2 = E::binary(
        Op::Mul,
        E::binary(Op::Add, E::num(1.0), E::num(2.0)),
        E::num(3.0),
    );
    // 8 - 4 - 2 = (8 - 4) - 2
    let e3 = E::binary(
        Op::Sub,
        E::binary(Op::Sub, E::num(8.0), E::num(4.0)),
        E::num(2.0),
    );
    // -2 ^ 2 = -(2 ^ 2)
    let e4 = E::neg(E::binary(Op::Pow, E::num(2.0), E::num(2.0)));

    // 5.3
    for e in [&e1, &e2, &e3, &e4] {
        println!("{:?}", e.eval()); // Ok(7.0), Ok(9.0), Ok(2.0), Ok(-4.0)
    }
    let zero = E::binary(
        Op::Div,
        E::num(1.0),
        E::binary(Op::Sub, E::num(2.0), E::num(2.0)),
    );
    println!("{:?}", zero.eval()); // Err(DivisionByZero)

    // 5.4
    println!("{e1}"); // (1 + (2 * 3))
    println!("{e3}"); // ((8 - 4) - 2)
    println!("{e4}"); // -(2 ^ 2)

    // 5.5
    let e5 = E::binary(
        Op::Sub,
        E::num(8.0),
        E::binary(Op::Sub, E::num(4.0), E::num(2.0)),
    );
    let e6 = E::binary(
        Op::Pow,
        E::num(2.0),
        E::binary(Op::Pow, E::num(3.0), E::num(2.0)),
    );
    let e7 = E::neg(E::binary(Op::Add, E::num(1.0), E::num(2.0)));
    for e in [&e1, &e2, &e3, &e5, &e6, &e4, &e7] {
        println!("{}", e.to_pretty());
    }
    // 1 + 2 * 3
    // (1 + 2) * 3
    // 8 - 4 - 2
    // 8 - (4 - 2)
    // 2 ^ 3 ^ 2
    // -2 ^ 2
    // -(1 + 2)

    // Question: parentheses only tell the parser how to group the text. In
    // the tree the grouping is the shape itself: in `(1 + 2) * 3` the `+` node
    // is the left child of the `*` node. Once the tree is built, the
    // parentheses carry no more information.
}
