use super::exercise::*;

pub fn all_exercises() -> Vec<Exercise> {
    let mut exercises = Vec::new();

    // ═══════════════════════════════════════════════════════════
    // FOUNDATIONS
    // ═══════════════════════════════════════════════════════════

    // --- Ownership ---

    exercises.push(Exercise {
        id: "own_01_move".into(),
        title: "The Move".into(),
        topic: Topic::Ownership,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Fix this code so both variables can be used after the assignment.".into(),
        why: "Rust's ownership system prevents double-free bugs at compile time. When you assign a \
              heap-allocated value to another variable, ownership *moves* — the original is gone. \
              This is the foundation of Rust's memory safety."
            .into(),
        code_template: r#"// Fix this code so it compiles and prints both strings.
// The key question: how do you keep a value after giving it away?

fn main() {
    let s1 = String::from("hello");
    let s2 = s1;
    println!("{} {}", s1, s2);
}
"#
        .into(),
        solution: r#"fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();
    println!("{} {}", s1, s2);
}
"#
        .into(),
        hints: vec![
            "After `let s2 = s1;`, s1 is no longer valid. How can you create an independent copy?".into(),
            "Look up the `.clone()` method — it performs a deep copy.".into(),
            "Change `let s2 = s1;` to `let s2 = s1.clone();`".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("hello hello".into()) },
        ],
        tags: vec!["ownership".into(), "move".into(), "clone".into()],
        xp_reward: 20,
    });

    exercises.push(Exercise {
        id: "own_02_function".into(),
        title: "Ownership Across Functions".into(),
        topic: Topic::Ownership,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Fix this code: the string is consumed by the function, but we need it after.".into(),
        why: "Passing a value to a function moves ownership, just like assignment. Understanding \
              this is critical — it's why Rust has borrowing."
            .into(),
        code_template: r#"// The function takes ownership of the string and it can't be used after.
// Fix this WITHOUT changing the function signature.

fn print_length(s: String) {
    println!("Length of '{}' is {}", s, s.len());
}

fn main() {
    let my_string = String::from("rustforge");
    print_length(my_string);
    println!("My string is: {}", my_string);
}
"#
        .into(),
        solution: r#"fn print_length(s: String) {
    println!("Length of '{}' is {}", s, s.len());
}

fn main() {
    let my_string = String::from("rustforge");
    print_length(my_string.clone());
    println!("My string is: {}", my_string);
}
"#
        .into(),
        hints: vec![
            "The function consumes the String. You need to either clone it or restructure.".into(),
            "Since the constraint says don't change the signature, clone before passing.".into(),
            "Call `print_length(my_string.clone())` to keep ownership of the original.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("My string is: rustforge".into()) },
        ],
        tags: vec!["ownership".into(), "functions".into()],
        xp_reward: 25,
    });

    // --- Borrowing ---

    exercises.push(Exercise {
        id: "borrow_01_ref".into(),
        title: "Borrowing Basics".into(),
        topic: Topic::Borrowing,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Rewrite using references so the function borrows instead of taking ownership.".into(),
        why: "Borrowing lets you use a value without taking ownership. This is how Rust avoids \
              cloning everything — references are cheap, copies are not."
            .into(),
        code_template: r#"// Rewrite this function to borrow the string instead of owning it.
// Change BOTH the function signature AND the call site.

fn calculate_length(s: String) -> usize {
    s.len()
}

fn main() {
    let s = String::from("hello");
    let len = calculate_length(s);
    println!("The length of '{}' is {}.", s, len);
}
"#
        .into(),
        solution: r#"fn calculate_length(s: &String) -> usize {
    s.len()
}

fn main() {
    let s = String::from("hello");
    let len = calculate_length(&s);
    println!("The length of '{}' is {}.", s, len);
}
"#
        .into(),
        hints: vec![
            "A reference lets you refer to a value without owning it. Use `&`.".into(),
            "Change the parameter to `s: &String` and pass `&s` at the call site.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("The length of 'hello' is 5".into()) },
        ],
        tags: vec!["borrowing".into(), "references".into()],
        xp_reward: 25,
    });

    exercises.push(Exercise {
        id: "borrow_02_mut".into(),
        title: "Mutable References".into(),
        topic: Topic::Borrowing,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Fix this code to allow mutation through a reference.".into(),
        why: "Rust allows only ONE mutable reference at a time — no data races at compile time. \
              This is the key rule that makes fearless concurrency possible."
            .into(),
        code_template: r#"// Fix this function so it can modify the string through a reference.
// You'll need to change multiple things.

fn add_world(s: &String) {
    s.push_str(", world!");
}

fn main() {
    let s = String::from("hello");
    add_world(&s);
    println!("{}", s);
}
"#
        .into(),
        solution: r#"fn add_world(s: &mut String) {
    s.push_str(", world!");
}

fn main() {
    let mut s = String::from("hello");
    add_world(&mut s);
    println!("{}", s);
}
"#
        .into(),
        hints: vec![
            "To mutate through a reference, you need a *mutable* reference: `&mut`.".into(),
            "Three changes: (1) `let mut s`, (2) `&mut s`, (3) `s: &mut String`.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("hello, world!".into()) },
        ],
        tags: vec!["borrowing".into(), "mutable-references".into()],
        xp_reward: 30,
    });

    // --- Lifetimes ---

    exercises.push(Exercise {
        id: "life_01_annotate".into(),
        title: "Lifetime Annotations".into(),
        topic: Topic::Lifetimes,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Learn,
        description: "Add lifetime annotations so the compiler knows how long references live.".into(),
        why: "Lifetimes tell the compiler how references relate to each other. When you return a \
              reference, the compiler needs to know it won't outlive the data it points to."
            .into(),
        code_template: r#"// TODO: Add lifetime annotations to make this compile.
// The function returns a reference, so the compiler needs to know
// which input the return value borrows from.

fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let result;
    let string1 = String::from("long string");
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("Longest: {}", result);
    }

    println!("First word: {}", first_word("hello world"));
}
"#
        .into(),
        solution: r#"fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let result;
    let string1 = String::from("long string");
    {
        let string2 = String::from("xyz");
        result = longest(string1.as_str(), string2.as_str());
        println!("Longest: {}", result);
    }

    println!("First word: {}", first_word("hello world"));
}
"#
        .into(),
        hints: vec![
            "When a function returns a reference, you must tell Rust which input it borrows from.".into(),
            "Add a lifetime parameter: `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`".into(),
            "first_word only has one input reference — Rust can elide the lifetime (no annotation needed).".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "longest".into(), test_type: TestType::OutputContains("Longest: long string".into()) },
            TestCase { name: "first".into(), test_type: TestType::OutputContains("First word: hello".into()) },
        ],
        tags: vec!["lifetimes".into(), "annotations".into()],
        xp_reward: 40,
    });

    // --- Pattern Matching ---

    exercises.push(Exercise {
        id: "pattern_01_match".into(),
        title: "Match Expressions".into(),
        topic: Topic::PatternMatching,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Complete the match expression to handle all variants.".into(),
        why: "Pattern matching in Rust is exhaustive — the compiler forces you to handle every \
              case. This eliminates entire classes of bugs caused by unhandled states."
            .into(),
        code_template: r#"enum Direction {
    North,
    South,
    East,
    West,
}

fn describe(dir: Direction) -> &'static str {
    // TODO: Complete this match expression.
    // Return "up" for North, "down" for South, "right" for East, "left" for West.
    match dir {
        // Fill in the arms
    }
}

fn main() {
    println!("{}", describe(Direction::North));
    println!("{}", describe(Direction::East));
}
"#
        .into(),
        solution: r#"enum Direction {
    North,
    South,
    East,
    West,
}

fn describe(dir: Direction) -> &'static str {
    match dir {
        Direction::North => "up",
        Direction::South => "down",
        Direction::East => "right",
        Direction::West => "left",
    }
}

fn main() {
    println!("{}", describe(Direction::North));
    println!("{}", describe(Direction::East));
}
"#
        .into(),
        hints: vec![
            "Each match arm is: `Pattern => expression,`".into(),
            "Use `Direction::North => \"up\",` for each variant.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "north".into(), test_type: TestType::OutputContains("up".into()) },
            TestCase { name: "east".into(), test_type: TestType::OutputContains("right".into()) },
        ],
        tags: vec!["pattern-matching".into(), "enums".into()],
        xp_reward: 20,
    });

    // --- Structs ---

    exercises.push(Exercise {
        id: "struct_01_methods".into(),
        title: "Struct Methods".into(),
        topic: Topic::Structs,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Add methods to the Rectangle struct.".into(),
        why: "impl blocks give structs behavior. Methods take &self (borrow), &mut self (mutate), \
              or self (consume). This is how you build encapsulated types in Rust."
            .into(),
        code_template: r#"#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

// TODO: Add an impl block for Rectangle with:
// 1. `new(width: f64, height: f64) -> Self` — constructor
// 2. `area(&self) -> f64` — returns width * height
// 3. `is_square(&self) -> bool` — true if width == height
// 4. `scale(&mut self, factor: f64)` — multiply both dimensions

fn main() {
    let mut rect = Rectangle::new(10.0, 5.0);
    println!("Area: {}", rect.area());
    println!("Square? {}", rect.is_square());
    rect.scale(2.0);
    println!("After scale: {:?}", rect);
    println!("New area: {}", rect.area());
}
"#
        .into(),
        solution: r#"#[derive(Debug)]
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn new(width: f64, height: f64) -> Self {
        Rectangle { width, height }
    }

    fn area(&self) -> f64 {
        self.width * self.height
    }

    fn is_square(&self) -> bool {
        (self.width - self.height).abs() < f64::EPSILON
    }

    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
}

fn main() {
    let mut rect = Rectangle::new(10.0, 5.0);
    println!("Area: {}", rect.area());
    println!("Square? {}", rect.is_square());
    rect.scale(2.0);
    println!("After scale: {:?}", rect);
    println!("New area: {}", rect.area());
}
"#
        .into(),
        hints: vec![
            "Start with `impl Rectangle { ... }` and add each method inside.".into(),
            "`new` is an associated function (no self), the others are methods (&self or &mut self).".into(),
            "For is_square, compare floats with (a - b).abs() < f64::EPSILON.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "area".into(), test_type: TestType::OutputContains("Area: 50".into()) },
            TestCase { name: "not_square".into(), test_type: TestType::OutputContains("Square? false".into()) },
            TestCase { name: "scaled".into(), test_type: TestType::OutputContains("New area: 200".into()) },
        ],
        tags: vec!["structs".into(), "methods".into(), "impl".into()],
        xp_reward: 30,
    });

    // --- Enums with Data ---

    exercises.push(Exercise {
        id: "enum_01_data".into(),
        title: "Enums with Data".into(),
        topic: Topic::Enums,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Create an enum where each variant holds different data.".into(),
        why: "Rust enums are algebraic data types — each variant can hold different types. \
              Combined with match, they replace class hierarchies elegantly."
            .into(),
        code_template: r#"// TODO: Define an enum `Shape` with these variants:
// - Circle(f64)           — radius
// - Rectangle(f64, f64)   — width, height
// - Triangle(f64, f64, f64) — three sides
//
// Then implement a method `area(&self) -> f64` for Shape.
// For Triangle, use Heron's formula: sqrt(s*(s-a)*(s-b)*(s-c)) where s = (a+b+c)/2

fn main() {
    let shapes: Vec<Shape> = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
        Shape::Triangle(3.0, 4.0, 5.0),
    ];

    for shape in &shapes {
        println!("Area: {:.2}", shape.area());
    }
}
"#
        .into(),
        solution: r#"enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

fn main() {
    let shapes: Vec<Shape> = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
        Shape::Triangle(3.0, 4.0, 5.0),
    ];

    for shape in &shapes {
        println!("Area: {:.2}", shape.area());
    }
}
"#
        .into(),
        hints: vec![
            "Define the enum variants with their associated data types.".into(),
            "Use `match self` in the area method to handle each variant.".into(),
            "For Circle: PI * r^2. For Triangle, Heron's formula with sqrt.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "circle".into(), test_type: TestType::OutputContains("78.5".into()) },
            TestCase { name: "rectangle".into(), test_type: TestType::OutputContains("24.00".into()) },
            TestCase { name: "triangle".into(), test_type: TestType::OutputContains("6.00".into()) },
        ],
        tags: vec!["enums".into(), "data-variants".into(), "match".into()],
        xp_reward: 30,
    });

    // --- Error Handling ---

    exercises.push(Exercise {
        id: "err_01_result".into(),
        title: "Result and the ? Operator".into(),
        topic: Topic::ErrorHandling,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Rewrite this function to use Result and the ? operator instead of unwrap().".into(),
        why: "unwrap() panics on failure — it's a ticking time bomb in production. The ? operator \
              propagates errors elegantly, making error handling composable."
            .into(),
        code_template: r#"use std::num::ParseIntError;

// TODO: Change the return type to Result<i32, ParseIntError>
// and use ? instead of unwrap().
fn parse_and_double(s: &str) -> i32 {
    let n = s.parse::<i32>().unwrap();
    n * 2
}

fn main() {
    match parse_and_double("21") {
        Ok(val) => println!("Result: {}", val),
        Err(e) => println!("Error: {}", e),
    }
}
"#
        .into(),
        solution: r#"use std::num::ParseIntError;

fn parse_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n = s.parse::<i32>()?;
    Ok(n * 2)
}

fn main() {
    match parse_and_double("21") {
        Ok(val) => println!("Result: {}", val),
        Err(e) => println!("Error: {}", e),
    }
}
"#
        .into(),
        hints: vec![
            "Change the return type to `Result<i32, ParseIntError>`.".into(),
            "Replace `.unwrap()` with `?` and wrap the final value in `Ok(...)`.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("Result: 42".into()) },
        ],
        tags: vec!["error-handling".into(), "result".into(), "question-mark".into()],
        xp_reward: 30,
    });

    // ═══════════════════════════════════════════════════════════
    // INTERMEDIATE — Challenges
    // ═══════════════════════════════════════════════════════════

    exercises.push(Exercise {
        id: "err_02_option".into(),
        title: "Option Combinators".into(),
        topic: Topic::ErrorHandling,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Challenge,
        description: "Rewrite the nested match into a chain of Option combinators.".into(),
        why: "Nested match on Option is verbose. Combinators like map, and_then, \
              unwrap_or make Option handling concise — essential for idiomatic Rust."
            .into(),
        code_template: r#"// Rewrite this function using Option combinators (map, and_then, unwrap_or, etc.)
// instead of nested match expressions. The behavior must be identical.

fn get_first_even_doubled(numbers: &[i32]) -> String {
    match numbers.iter().find(|&&x| x % 2 == 0) {
        Some(val) => {
            let doubled = val * 2;
            match doubled > 10 {
                true => format!("Big: {}", doubled),
                false => format!("Small: {}", doubled),
            }
        }
        None => String::from("No even numbers"),
    }
}

fn main() {
    println!("{}", get_first_even_doubled(&[1, 4, 3, 7]));
    println!("{}", get_first_even_doubled(&[1, 3, 7]));
    println!("{}", get_first_even_doubled(&[1, 8, 3]));
}
"#
        .into(),
        solution: r#"fn get_first_even_doubled(numbers: &[i32]) -> String {
    numbers
        .iter()
        .find(|&&x| x % 2 == 0)
        .map(|val| {
            let doubled = val * 2;
            if doubled > 10 {
                format!("Big: {}", doubled)
            } else {
                format!("Small: {}", doubled)
            }
        })
        .unwrap_or_else(|| String::from("No even numbers"))
}

fn main() {
    println!("{}", get_first_even_doubled(&[1, 4, 3, 7]));
    println!("{}", get_first_even_doubled(&[1, 3, 7]));
    println!("{}", get_first_even_doubled(&[1, 8, 3]));
}
"#
        .into(),
        hints: vec![
            "Start with .find(), then chain .map() to transform the Some value.".into(),
            "Use .unwrap_or_else(|| ...) for the None case.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "small".into(), test_type: TestType::OutputContains("Small: 8".into()) },
            TestCase { name: "none".into(), test_type: TestType::OutputContains("No even numbers".into()) },
            TestCase { name: "big".into(), test_type: TestType::OutputContains("Big: 16".into()) },
        ],
        tags: vec!["error-handling".into(), "option".into(), "combinators".into()],
        xp_reward: 40,
    });

    // --- Traits ---

    exercises.push(Exercise {
        id: "trait_01_impl".into(),
        title: "Implement a Trait".into(),
        topic: Topic::Traits,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Learn,
        description: "Implement the Summary trait for both NewsArticle and Tweet.".into(),
        why: "Traits are Rust's core abstraction mechanism — like interfaces, but more powerful. \
              They enable polymorphism, operator overloading, and are the foundation of generics."
            .into(),
        code_template: r#"trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        let s = self.summarize();
        let end = 20.min(s.len());
        format!("{}...", &s[..end])
    }
}

struct NewsArticle {
    title: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
}

// TODO: Implement Summary for NewsArticle
// summarize should return: "{title}, by {author}"

// TODO: Implement Summary for Tweet
// summarize should return: "@{username}: {content}"

fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}

fn main() {
    let article = NewsArticle {
        title: String::from("Rust 2024 Released"),
        author: String::from("Ferris"),
        content: String::from("Big changes..."),
    };

    let tweet = Tweet {
        username: String::from("rustlang"),
        content: String::from("Rust is awesome!"),
    };

    print_summary(&article);
    print_summary(&tweet);
}
"#
        .into(),
        solution: r#"trait Summary {
    fn summarize(&self) -> String;

    fn preview(&self) -> String {
        let s = self.summarize();
        let end = 20.min(s.len());
        format!("{}...", &s[..end])
    }
}

struct NewsArticle {
    title: String,
    author: String,
    content: String,
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {}", self.title, self.author)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

fn print_summary(item: &impl Summary) {
    println!("{}", item.summarize());
}

fn main() {
    let article = NewsArticle {
        title: String::from("Rust 2024 Released"),
        author: String::from("Ferris"),
        content: String::from("Big changes..."),
    };

    let tweet = Tweet {
        username: String::from("rustlang"),
        content: String::from("Rust is awesome!"),
    };

    print_summary(&article);
    print_summary(&tweet);
}
"#
        .into(),
        hints: vec![
            "Use `impl TraitName for StructName { ... }` syntax.".into(),
            "`impl Summary for NewsArticle { fn summarize(&self) -> String { format!(...) } }`".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "article".into(), test_type: TestType::OutputContains("Rust 2024 Released, by Ferris".into()) },
            TestCase { name: "tweet".into(), test_type: TestType::OutputContains("@rustlang: Rust is awesome!".into()) },
        ],
        tags: vec!["traits".into(), "impl".into()],
        xp_reward: 35,
    });

    // --- Generics ---

    exercises.push(Exercise {
        id: "generic_01_fn".into(),
        title: "Generic Functions".into(),
        topic: Topic::Generics,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Challenge,
        description: "Write a generic `largest` function that works for any comparable type.".into(),
        why: "Generics let you write code once that works for many types — with zero runtime cost \
              (monomorphization). Combined with trait bounds, they eliminate code duplication."
            .into(),
        code_template: r#"// TODO: Write a generic function `largest` that:
// - Takes a slice of T
// - Returns a reference to the largest element
// - Works for any type that can be compared

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));
}
"#
        .into(),
        solution: r#"fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in &list[1..] {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));
}
"#
        .into(),
        hints: vec![
            "The function needs a generic type parameter with a trait bound for comparison.".into(),
            "Use `fn largest<T: PartialOrd>(list: &[T]) -> &T`".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "numbers".into(), test_type: TestType::OutputContains("Largest number: 100".into()) },
            TestCase { name: "chars".into(), test_type: TestType::OutputContains("Largest char: y".into()) },
        ],
        tags: vec!["generics".into(), "trait-bounds".into()],
        xp_reward: 40,
    });

    // --- Iterators ---

    exercises.push(Exercise {
        id: "iter_01_chain".into(),
        title: "Iterator Chains".into(),
        topic: Topic::Iterators,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Challenge,
        description: "Rewrite the imperative loop as an iterator chain.".into(),
        why: "Iterator chains are zero-cost abstractions — the compiler optimizes them into the \
              same machine code as hand-written loops. More composable, less error-prone."
            .into(),
        code_template: r#"// Rewrite this imperative code as an iterator chain.
// The result must be identical.

fn process_scores(scores: &[i32]) -> Vec<String> {
    let mut result = Vec::new();
    for score in scores {
        if *score >= 60 {
            let grade = if *score >= 90 {
                format!("{}: A", score)
            } else if *score >= 80 {
                format!("{}: B", score)
            } else if *score >= 70 {
                format!("{}: C", score)
            } else {
                format!("{}: D", score)
            };
            result.push(grade);
        }
    }
    result
}

fn main() {
    let scores = vec![95, 42, 88, 73, 55, 61, 100];
    for grade in process_scores(&scores) {
        println!("{}", grade);
    }
}
"#
        .into(),
        solution: r#"fn process_scores(scores: &[i32]) -> Vec<String> {
    scores
        .iter()
        .filter(|&&s| s >= 60)
        .map(|s| {
            let grade = match s {
                90..=i32::MAX => "A",
                80..=89 => "B",
                70..=79 => "C",
                _ => "D",
            };
            format!("{}: {}", s, grade)
        })
        .collect()
}

fn main() {
    let scores = vec![95, 42, 88, 73, 55, 61, 100];
    for grade in process_scores(&scores) {
        println!("{}", grade);
    }
}
"#
        .into(),
        hints: vec![
            "Start with `scores.iter()`, then `.filter()`, then `.map()`, then `.collect()`.".into(),
            "In filter: `|&&s| s >= 60` (double deref because iter gives &&i32).".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "a_grade".into(), test_type: TestType::OutputContains("95: A".into()) },
            TestCase { name: "b_grade".into(), test_type: TestType::OutputContains("88: B".into()) },
            TestCase { name: "d_grade".into(), test_type: TestType::OutputContains("61: D".into()) },
        ],
        tags: vec!["iterators".into(), "functional".into()],
        xp_reward: 40,
    });

    // --- Closures ---

    exercises.push(Exercise {
        id: "closure_01_capture".into(),
        title: "Closure Capture".into(),
        topic: Topic::Closures,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Learn,
        description: "Fix the closure to correctly capture and use its environment.".into(),
        why: "Closures capture variables from their enclosing scope. Rust infers whether to \
              borrow, mutably borrow, or move — understanding this is key for threads and iterators."
            .into(),
        code_template: r#"fn main() {
    let mut numbers = vec![1, 2, 3, 4, 5];

    // TODO: Fix this. The closure mutates `numbers`.
    let add_element = || {
        numbers.push(6);
    };

    add_element();
    add_element();

    println!("Numbers: {:?}", numbers);
    // Expected: Numbers: [1, 2, 3, 4, 5, 6, 6]
}
"#
        .into(),
        solution: r#"fn main() {
    let mut numbers = vec![1, 2, 3, 4, 5];

    let mut add_element = || {
        numbers.push(6);
    };

    add_element();
    add_element();

    println!("Numbers: {:?}", numbers);
}
"#
        .into(),
        hints: vec![
            "A closure that mutates its captures needs to be declared `mut`.".into(),
            "Change `let add_element` to `let mut add_element`.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("[1, 2, 3, 4, 5, 6, 6]".into()) },
        ],
        tags: vec!["closures".into(), "capture".into()],
        xp_reward: 30,
    });

    // --- Smart Pointers ---

    exercises.push(Exercise {
        id: "smart_01_box".into(),
        title: "Box and Recursive Types".into(),
        topic: Topic::SmartPointers,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Learn,
        description: "Use Box to create a recursive linked list type.".into(),
        why: "Recursive types have unknown size at compile time. Box<T> puts data on the heap with \
              a known-size pointer on the stack, making recursion possible."
            .into(),
        code_template: r#"// TODO: Fix the List enum so it compiles.
// Hint: Rust needs to know the size of types at compile time.

enum List {
    Cons(i32, List),
    Nil,
}

impl List {
    fn to_vec(&self) -> Vec<i32> {
        match self {
            List::Cons(val, rest) => {
                let mut v = vec![*val];
                v.extend(rest.to_vec());
                v
            }
            List::Nil => vec![],
        }
    }
}

fn main() {
    let list = List::Cons(1, List::Cons(2, List::Cons(3, List::Nil)));
    println!("{:?}", list.to_vec());
}
"#
        .into(),
        solution: r#"enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn to_vec(&self) -> Vec<i32> {
        match self {
            List::Cons(val, rest) => {
                let mut v = vec![*val];
                v.extend(rest.to_vec());
                v
            }
            List::Nil => vec![],
        }
    }
}

fn main() {
    let list = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))));
    println!("{:?}", list.to_vec());
}
"#
        .into(),
        hints: vec![
            "The compiler can't compute the size of a recursive type — it's infinite.".into(),
            "Wrap the recursive field in Box<> to put it on the heap.".into(),
            "Change `Cons(i32, List)` to `Cons(i32, Box<List>)`.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("[1, 2, 3]".into()) },
        ],
        tags: vec!["smart-pointers".into(), "box".into(), "recursive".into()],
        xp_reward: 40,
    });

    // ═══════════════════════════════════════════════════════════
    // ADVANCED
    // ═══════════════════════════════════════════════════════════

    // --- Concurrency ---

    exercises.push(Exercise {
        id: "conc_01_threads".into(),
        title: "Threads and Move".into(),
        topic: Topic::Concurrency,
        difficulty: Difficulty::Advanced,
        mode: Mode::Challenge,
        description: "Fix this multithreaded code to share data safely between threads.".into(),
        why: "Rust's type system prevents data races at compile time. Arc<Mutex<T>> enables \
              safe shared mutable state across threads."
            .into(),
        code_template: r#"use std::thread;

// TODO: Fix this code so it compiles and runs correctly.
// You'll need Arc and Mutex from std::sync.

fn main() {
    let counter = 0;
    let mut handles = vec![];

    for _ in 0..10 {
        let handle = thread::spawn(|| {
            counter += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", counter);
}
"#
        .into(),
        solution: r#"use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", *counter.lock().unwrap());
}
"#
        .into(),
        hints: vec![
            "You need shared ownership (Arc) and interior mutability (Mutex).".into(),
            "Wrap: `Arc::new(Mutex::new(0))`. Clone Arc for each thread.".into(),
            "Use `move` in the closure, `counter.lock().unwrap()` to access.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("Final count: 10".into()) },
        ],
        tags: vec!["concurrency".into(), "threads".into(), "arc".into(), "mutex".into()],
        xp_reward: 50,
    });

    // --- Macros ---

    exercises.push(Exercise {
        id: "macro_01_decl".into(),
        title: "Declarative Macros".into(),
        topic: Topic::Macros,
        difficulty: Difficulty::Advanced,
        mode: Mode::Learn,
        description: "Write a macro that creates a HashMap from key-value pairs.".into(),
        why: "Macros reduce boilerplate by generating code at compile time. The hashmap!{} pattern \
              is one of the most common custom macros in Rust codebases."
            .into(),
        code_template: r#"use std::collections::HashMap;

// TODO: Write a macro `hashmap!` that creates a HashMap from key => value pairs.
// Usage: hashmap! { "key1" => "val1", "key2" => "val2" }

fn main() {
    let scores = hashmap! {
        "Alice" => 95,
        "Bob" => 87,
        "Charlie" => 92
    };

    for (name, score) in &scores {
        println!("{}: {}", name, score);
    }
    println!("Total entries: {}", scores.len());
}
"#
        .into(),
        solution: r#"use std::collections::HashMap;

macro_rules! hashmap {
    ( $( $key:expr => $val:expr ),* $(,)? ) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $val); )*
        map
    }};
}

fn main() {
    let scores = hashmap! {
        "Alice" => 95,
        "Bob" => 87,
        "Charlie" => 92
    };

    for (name, score) in &scores {
        println!("{}: {}", name, score);
    }
    println!("Total entries: {}", scores.len());
}
"#
        .into(),
        hints: vec![
            "Use `macro_rules!` with a repetition pattern: `$( $key:expr => $val:expr ),*`".into(),
            "Inside the macro body, create a HashMap and insert each pair.".into(),
            "Add `$(,)?` to allow a trailing comma.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "count".into(), test_type: TestType::OutputContains("Total entries: 3".into()) },
        ],
        tags: vec!["macros".into(), "declarative".into()],
        xp_reward: 50,
    });

    // --- Testing ---

    exercises.push(Exercise {
        id: "test_01_write".into(),
        title: "Write Tests".into(),
        topic: Topic::Testing,
        difficulty: Difficulty::Beginner,
        mode: Mode::Learn,
        description: "Write unit tests for the given functions.".into(),
        why: "Rust has first-class testing built in. #[test], assert!, assert_eq! are tools \
              you'll use every day."
            .into(),
        code_template: r#"fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}

fn is_palindrome(s: &str) -> bool {
    let cleaned: String = s.chars().filter(|c| c.is_alphanumeric()).collect();
    let lower = cleaned.to_lowercase();
    lower == lower.chars().rev().collect::<String>()
}

// TODO: Write tests in a #[cfg(test)] module:
// 1. test_add: verify add(2, 3) == 5
// 2. test_add_negative: verify add(-1, 1) == 0
// 3. test_divide_ok: verify divide(10.0, 2.0) == Ok(5.0)
// 4. test_divide_by_zero: verify divide(10.0, 0.0) is Err
// 5. test_palindrome: verify "racecar" is a palindrome
// 6. test_not_palindrome: verify "hello" is not

fn main() {
    println!("add(2, 3) = {}", add(2, 3));
    println!("divide(10, 2) = {:?}", divide(10.0, 2.0));
    println!("palindrome(racecar) = {}", is_palindrome("racecar"));
}
"#
        .into(),
        solution: r#"fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("division by zero"))
    } else {
        Ok(a / b)
    }
}

fn is_palindrome(s: &str) -> bool {
    let cleaned: String = s.chars().filter(|c| c.is_alphanumeric()).collect();
    let lower = cleaned.to_lowercase();
    lower == lower.chars().rev().collect::<String>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_add_negative() {
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_divide_ok() {
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
    }

    #[test]
    fn test_divide_by_zero() {
        assert!(divide(10.0, 0.0).is_err());
    }

    #[test]
    fn test_palindrome() {
        assert!(is_palindrome("racecar"));
    }

    #[test]
    fn test_not_palindrome() {
        assert!(!is_palindrome("hello"));
    }
}

fn main() {
    println!("add(2, 3) = {}", add(2, 3));
    println!("divide(10, 2) = {:?}", divide(10.0, 2.0));
    println!("palindrome(racecar) = {}", is_palindrome("racecar"));
}
"#
        .into(),
        hints: vec![
            "Create a `#[cfg(test)] mod tests { use super::*; ... }` block.".into(),
            "Each test is a function annotated with `#[test]`.".into(),
            "Use assert_eq! for equality, assert! for booleans.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "tests_pass".into(), test_type: TestType::CustomTest(String::new()) },
            TestCase { name: "output".into(), test_type: TestType::OutputContains("add(2, 3) = 5".into()) },
        ],
        tags: vec!["testing".into(), "unit-tests".into()],
        xp_reward: 35,
    });

    // ═══════════════════════════════════════════════════════════
    // DEBUG MODE
    // ═══════════════════════════════════════════════════════════

    exercises.push(Exercise {
        id: "debug_01_borrow".into(),
        title: "The Borrow Checker Fight".into(),
        topic: Topic::Borrowing,
        difficulty: Difficulty::Beginner,
        mode: Mode::Debug,
        description: "This code has a classic borrow checker error. Find and fix it.".into(),
        why: "You WILL fight the borrow checker. Learning to read its errors and fix them quickly \
              is probably the most important Rust skill."
            .into(),
        code_template: r#"// This code has a borrow checker error. Fix it.
// Don't change the logic — just fix the ownership/borrowing issue.

fn main() {
    let mut data = vec![1, 2, 3, 4, 5];

    let first = &data[0];

    data.push(6);

    println!("First element: {}", first);
    println!("All data: {:?}", data);
}
"#
        .into(),
        solution: r#"fn main() {
    let mut data = vec![1, 2, 3, 4, 5];

    let first = data[0];

    data.push(6);

    println!("First element: {}", first);
    println!("All data: {:?}", data);
}
"#
        .into(),
        hints: vec![
            "You can't hold an immutable reference while mutating the vec.".into(),
            "Since i32 is Copy, you can copy the value instead of borrowing it.".into(),
            "Change `let first = &data[0]` to `let first = data[0]`.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "first".into(), test_type: TestType::OutputContains("First element: 1".into()) },
            TestCase { name: "all".into(), test_type: TestType::OutputContains("[1, 2, 3, 4, 5, 6]".into()) },
        ],
        tags: vec!["debug".into(), "borrowing".into()],
        xp_reward: 30,
    });

    exercises.push(Exercise {
        id: "debug_02_lifetime".into(),
        title: "Dangling Reference".into(),
        topic: Topic::Lifetimes,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Debug,
        description: "This function returns a dangling reference. Fix it.".into(),
        why: "Dangling references are use-after-free bugs. Rust catches them at compile time."
            .into(),
        code_template: r#"// Fix both functions so the code compiles and runs.

fn longest_word(words: &[String]) -> &str {
    let mut longest = "";
    for word in words {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

fn get_greeting() -> &str {
    let greeting = String::from("Hello, Rustacean!");
    &greeting
}

fn main() {
    let words = vec![
        String::from("rust"),
        String::from("ownership"),
        String::from("borrow"),
    ];
    println!("Longest: {}", longest_word(&words));
    println!("{}", get_greeting());
}
"#
        .into(),
        solution: r#"fn longest_word<'a>(words: &'a [String]) -> &'a str {
    let mut longest: &str = "";
    for word in words {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

fn get_greeting() -> String {
    String::from("Hello, Rustacean!")
}

fn main() {
    let words = vec![
        String::from("rust"),
        String::from("ownership"),
        String::from("borrow"),
    ];
    println!("Longest: {}", longest_word(&words));
    println!("{}", get_greeting());
}
"#
        .into(),
        hints: vec![
            "get_greeting returns a reference to a local — it's dropped at function end.".into(),
            "For get_greeting: return the String itself, not a reference.".into(),
            "For longest_word: add lifetime annotations to connect input and output.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "longest".into(), test_type: TestType::OutputContains("Longest: ownership".into()) },
            TestCase { name: "greeting".into(), test_type: TestType::OutputContains("Hello, Rustacean!".into()) },
        ],
        tags: vec!["debug".into(), "lifetimes".into()],
        xp_reward: 45,
    });

    // ═══════════════════════════════════════════════════════════
    // BUILD MODE — Mini Projects
    // ═══════════════════════════════════════════════════════════

    exercises.push(Exercise {
        id: "build_01_grep".into(),
        title: "Mini Grep".into(),
        topic: Topic::Collections,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Build,
        description: "Build a simple grep: search for a pattern in text and print matching lines.".into(),
        why: "This is a real tool you'd actually use. It exercises string processing, iterators, \
              error handling, and program structure."
            .into(),
        code_template: r#"// Build a mini grep tool!
// 1. Take a search query and text content
// 2. Return all lines containing the query (case-insensitive)
// 3. Print results with line numbers

// TODO: Implement the `search` function
fn search<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    // Return vec of (line_number, line) for matching lines
    // Line numbers start at 1, case-insensitive
    todo!()
}

fn main() {
    let contents = "\
Rust is a systems programming language.
It provides memory safety without garbage collection.
rust is fast and reliable.
Many developers love Rust for its safety guarantees.
The borrow checker is Rust's key innovation.";

    let query = "rust";
    let results = search(query, contents);

    println!("Searching for: \"{}\"", query);
    println!("---");
    for (line_num, line) in results {
        println!("{:>3} | {}", line_num, line);
    }
}
"#
        .into(),
        solution: r#"fn search<'a>(query: &str, contents: &'a str) -> Vec<(usize, &'a str)> {
    let query_lower = query.to_lowercase();
    contents
        .lines()
        .enumerate()
        .filter(|(_, line)| line.to_lowercase().contains(&query_lower))
        .map(|(i, line)| (i + 1, line))
        .collect()
}

fn main() {
    let contents = "\
Rust is a systems programming language.
It provides memory safety without garbage collection.
rust is fast and reliable.
Many developers love Rust for its safety guarantees.
The borrow checker is Rust's key innovation.";

    let query = "rust";
    let results = search(query, contents);

    println!("Searching for: \"{}\"", query);
    println!("---");
    for (line_num, line) in results {
        println!("{:>3} | {}", line_num, line);
    }
}
"#
        .into(),
        hints: vec![
            "Use .lines() to iterate, .enumerate() for indices.".into(),
            "Convert both to lowercase for case-insensitive matching.".into(),
            ".lines().enumerate().filter(...).map(|(i, l)| (i+1, l)).collect()".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "finds".into(), test_type: TestType::OutputContains("Rust is a systems".into()) },
            TestCase { name: "case".into(), test_type: TestType::OutputContains("rust is fast".into()) },
        ],
        tags: vec!["build".into(), "grep".into(), "iterators".into()],
        xp_reward: 60,
    });

    // ═══════════════════════════════════════════════════════════
    // REVIEW MODE
    // ═══════════════════════════════════════════════════════════

    exercises.push(Exercise {
        id: "review_01_idiomatic".into(),
        title: "Make It Idiomatic".into(),
        topic: Topic::Iterators,
        difficulty: Difficulty::Intermediate,
        mode: Mode::Review,
        description: "This code works but is not idiomatic Rust. Rewrite it.".into(),
        why: "Recognizing non-idiomatic patterns and knowing the Rust way is what separates \
              beginners from proficient developers."
            .into(),
        code_template: r#"// This code works but is written in a non-Rust style.
// Rewrite it to be idiomatic. The output must stay the same.

fn count_words(text: String) -> i32 {
    let mut count: i32 = 0;
    let words: Vec<String> = text.split(' ').map(|s| s.to_string()).collect();
    let mut i = 0;
    while i < words.len() {
        if words[i].len() > 0 {
            count = count + 1;
        }
        i = i + 1;
    }
    return count;
}

fn find_longest(words: Vec<String>) -> String {
    let mut longest = String::from("");
    for i in 0..words.len() {
        if words[i].len() > longest.len() {
            longest = words[i].clone();
        }
    }
    return longest;
}

fn main() {
    let text = String::from("the quick brown fox jumps over the lazy dog");
    let count = count_words(text.clone());
    println!("Word count: {}", count);

    let words: Vec<String> = text.split(' ').map(|s| s.to_string()).collect();
    let longest = find_longest(words);
    println!("Longest word: {}", longest);
}
"#
        .into(),
        solution: r#"fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

fn find_longest<'a>(words: &[&'a str]) -> &'a str {
    words.iter().max_by_key(|w| w.len()).unwrap_or(&"")
}

fn main() {
    let text = "the quick brown fox jumps over the lazy dog";
    let count = count_words(text);
    println!("Word count: {}", count);

    let words: Vec<&str> = text.split_whitespace().collect();
    let longest = find_longest(&words);
    println!("Longest word: {}", longest);
}
"#
        .into(),
        hints: vec![
            "Take &str instead of String to avoid unnecessary cloning.".into(),
            "Use split_whitespace() instead of split(' ').".into(),
            "Replace while loops with iterator chains. Drop explicit return.".into(),
        ],
        tests: vec![
            TestCase { name: "compiles".into(), test_type: TestType::MustCompile },
            TestCase { name: "count".into(), test_type: TestType::OutputContains("Word count: 9".into()) },
            TestCase { name: "longest".into(), test_type: TestType::OutputContains("Longest word: jumps".into()) },
        ],
        tags: vec!["review".into(), "idiomatic".into()],
        xp_reward: 45,
    });

    // Sort by topic order then difficulty
    exercises.sort_by(|a, b| {
        a.topic.order().cmp(&b.topic.order())
            .then(a.difficulty.cmp(&b.difficulty))
    });

    exercises
}
