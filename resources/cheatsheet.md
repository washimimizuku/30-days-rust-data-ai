# Rust Quick Reference Cheatsheet

## Variables & Mutability

```rust
// Immutable by default
let x = 5;
// x = 6;  // Error!

// Mutable
let mut y = 5;
y = 6;  // OK

// Constants
const MAX_POINTS: u32 = 100_000;

// Shadowing
let x = 5;
let x = x + 1;  // New variable, same name
```

## Data Types

```rust
// Integers
let a: i32 = 42;      // Signed 32-bit
let b: u64 = 100;     // Unsigned 64-bit

// Floats
let c: f64 = 3.14;

// Boolean
let d: bool = true;

// Character
let e: char = 'A';

// String
let s1: &str = "hello";        // String slice
let s2: String = String::from("hello");  // Owned string
```

## Ownership Rules

```rust
// 1. Each value has an owner
// 2. Only one owner at a time
// 3. When owner goes out of scope, value is dropped

let s1 = String::from("hello");
let s2 = s1;  // s1 is moved, no longer valid
// println!("{}", s1);  // Error!

// Clone to copy
let s3 = s2.clone();  // Both valid
```

## Borrowing & References

```rust
// Immutable borrow
let s = String::from("hello");
let len = calculate_length(&s);  // Borrow

fn calculate_length(s: &String) -> usize {
    s.len()
}

// Mutable borrow
let mut s = String::from("hello");
change(&mut s);

fn change(s: &mut String) {
    s.push_str(", world");
}
```

## Control Flow

```rust
// If-else
if x > 5 {
    println!("big");
} else if x > 0 {
    println!("small");
} else {
    println!("negative");
}

// Loop
loop {
    if condition {
        break;
    }
}

// While
while x < 10 {
    x += 1;
}

// For
for i in 0..5 {  // 0, 1, 2, 3, 4
    println!("{}", i);
}

for item in vec.iter() {
    println!("{}", item);
}
```

## Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon = return value
}

// Multiple returns (tuple)
fn get_stats(nums: &[i32]) -> (i32, i32) {
    (*nums.iter().min().unwrap(), *nums.iter().max().unwrap())
}
```

## Structs

```rust
struct User {
    name: String,
    age: u32,
    active: bool,
}

// Create instance
let user = User {
    name: String::from("Alice"),
    age: 25,
    active: true,
};

// Methods
impl User {
    fn new(name: String, age: u32) -> User {
        User { name, age, active: true }
    }
    
    fn greet(&self) {
        println!("Hello, {}!", self.name);
    }
}
```

## Enums

```rust
enum Status {
    Active,
    Inactive,
    Pending,
}

// With data
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

// Pattern matching
match status {
    Status::Active => println!("Active"),
    Status::Inactive => println!("Inactive"),
    Status::Pending => println!("Pending"),
}
```

## Option & Result

```rust
// Option<T> - value or None
let some_number: Option<i32> = Some(5);
let no_number: Option<i32> = None;

match some_number {
    Some(n) => println!("Number: {}", n),
    None => println!("No number"),
}

// Result<T, E> - success or error
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}
```

## Collections

```rust
// Vector
let mut vec = Vec::new();
vec.push(1);
vec.push(2);

let vec2 = vec![1, 2, 3];

// HashMap
use std::collections::HashMap;
let mut map = HashMap::new();
map.insert("key", "value");

// Access
if let Some(value) = map.get("key") {
    println!("{}", value);
}
```

## Iterators

```rust
let vec = vec![1, 2, 3, 4, 5];

// Map
let doubled: Vec<i32> = vec.iter().map(|x| x * 2).collect();

// Filter
let evens: Vec<&i32> = vec.iter().filter(|x| *x % 2 == 0).collect();

// Fold (reduce)
let sum: i32 = vec.iter().fold(0, |acc, x| acc + x);
```

## Error Handling

```rust
// Unwrap (panics on error)
let f = File::open("file.txt").unwrap();

// Expect (custom panic message)
let f = File::open("file.txt").expect("Failed to open file");

// ? operator (propagate error)
fn read_file() -> Result<String, std::io::Error> {
    let mut f = File::open("file.txt")?;
    let mut contents = String::new();
    f.read_to_string(&mut contents)?;
    Ok(contents)
}
```

## File I/O

```rust
use std::fs;
use std::io::{self, Read, Write};

// Read file
let contents = fs::read_to_string("file.txt")?;

// Write file
fs::write("file.txt", "Hello, world!")?;

// Read lines
use std::io::BufRead;
let file = File::open("file.txt")?;
for line in io::BufReader::new(file).lines() {
    println!("{}", line?);
}
```

## Closures

```rust
// Basic closure
let add_one = |x| x + 1;
let result = add_one(5);  // 6

// With type annotations
let multiply = |x: i32, y: i32| -> i32 { x * y };

// Capturing environment
let multiplier = 3;
let scale = |x| x * multiplier;  // Captures multiplier

// Mutable capture (FnMut)
let mut counter = 0;
let mut increment = || {
    counter += 1;
    counter
};

// Taking ownership (FnOnce)
let list = vec![1, 2, 3];
let consume = || drop(list);  // Takes ownership

// Force move
let data = vec![1, 2, 3];
let closure = move || println!("{:?}", data);

// As function parameter
fn apply<F>(x: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(x)
}
```

## Modules

```rust
// Define module
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    
    fn private_function() {
        // Not accessible outside module
    }
}

// Use module
use math::add;
let result = add(2, 3);

// Nested modules
mod outer {
    pub mod inner {
        pub fn function() {}
    }
}

// File-based modules
// In lib.rs or main.rs:
mod my_module;  // Looks for my_module.rs or my_module/mod.rs

// Re-export
pub use math::add;
```

## Traits & Generics

```rust
// Define trait
trait Printable {
    fn print(&self);
    
    // Default implementation
    fn print_twice(&self) {
        self.print();
        self.print();
    }
}

// Implement trait
struct Person {
    name: String,
}

impl Printable for Person {
    fn print(&self) {
        println!("{}", self.name);
    }
}

// Generic function
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

// Multiple trait bounds
fn process<T: Clone + std::fmt::Display>(item: T) {
    println!("{}", item);
}

// Where clause
fn complex<T, U>(t: T, u: U) -> i32
where
    T: std::fmt::Display + Clone,
    U: Clone + std::fmt::Debug,
{
    // ...
    42
}

// Generic struct
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}
```

## Lifetimes

```rust
// Basic lifetime annotation
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// Struct with lifetime
struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn new(text: &'a str) -> Self {
        Excerpt { text }
    }
}

// Multiple lifetimes
fn first<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x
}

// Static lifetime
let s: &'static str = "I live forever";

// Lifetime elision (compiler infers)
fn first_word(s: &str) -> &str {
    &s[..1]
}
```

## Testing

```rust
// Unit test
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn test_with_result() -> Result<(), String> {
        if 2 + 2 == 4 {
            Ok(())
        } else {
            Err(String::from("two plus two does not equal four"))
        }
    }

    #[test]
    #[should_panic]
    fn it_panics() {
        panic!("This test should panic");
    }

    #[test]
    #[ignore]
    fn expensive_test() {
        // Run with: cargo test -- --ignored
    }
}

// Assertions
assert!(condition);
assert_eq!(left, right);
assert_ne!(left, right);
```

## String Manipulation

```rust
// Create strings
let s1 = String::from("hello");
let s2 = "world".to_string();

// Concatenation
let s3 = s1 + " " + &s2;
let s4 = format!("{} {}", "hello", "world");

// Methods
let s = String::from("  hello world  ");
s.trim();                    // "hello world"
s.to_uppercase();            // "  HELLO WORLD  "
s.replace("world", "Rust");  // "  hello Rust  "
s.contains("hello");         // true
s.starts_with("  h");        // true

// Split
let parts: Vec<&str> = "a,b,c".split(',').collect();

// Parse
let num: i32 = "42".parse().unwrap();

// Chars
for c in "hello".chars() {
    println!("{}", c);
}
```

## CSV Parsing

```rust
use csv::Reader;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
struct Record {
    name: String,
    age: u32,
    city: String,
}

// Read CSV
let mut reader = Reader::from_path("data.csv")?;
for result in reader.deserialize() {
    let record: Record = result?;
    println!("{:?}", record);
}

// Write CSV
use csv::Writer;
let mut writer = Writer::from_path("output.csv")?;
writer.serialize(Record {
    name: "Alice".to_string(),
    age: 30,
    city: "NYC".to_string(),
})?;
writer.flush()?;
```

## JSON Parsing

```rust
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Debug, Deserialize, Serialize)]
struct Person {
    name: String,
    age: u32,
}

// Parse JSON
let json_str = r#"{"name": "Alice", "age": 30}"#;
let person: Person = serde_json::from_str(json_str)?;

// Serialize to JSON
let person = Person {
    name: "Bob".to_string(),
    age: 25,
};
let json = serde_json::to_string(&person)?;
let pretty_json = serde_json::to_string_pretty(&person)?;
```

## Parallel Processing (Rayon)

```rust
use rayon::prelude::*;

// Parallel iterator
let sum: i32 = (1..1000)
    .into_par_iter()
    .map(|x| x * 2)
    .sum();

// Parallel operations on collections
let mut vec = vec![1, 2, 3, 4, 5];
vec.par_iter_mut().for_each(|x| *x *= 2);

// Parallel filter and map
let results: Vec<i32> = data
    .par_iter()
    .filter(|x| **x > 0)
    .map(|x| x * 2)
    .collect();
```

## Performance Optimization

```rust
// Pre-allocate capacity
let mut vec = Vec::with_capacity(1000);
for i in 0..1000 {
    vec.push(i);
}

// Use iterators (zero-cost abstractions)
let sum: i32 = data.iter().sum();  // Better than manual loop

// String building
let capacity = strings.iter().map(|s| s.len()).sum();
let mut result = String::with_capacity(capacity);
for s in strings {
    result.push_str(s);
}

// Choose right data structure
use std::collections::HashMap;
let mut map = HashMap::new();  // O(1) lookup vs Vec O(n)

// Avoid cloning when possible
fn process(data: &[i32]) {  // Borrow instead of clone
    // ...
}
```

## Benchmarking (Criterion)

```rust
// In benches/my_benchmark.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        n => fibonacci(n-1) + fibonacci(n-2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

## Common Patterns

```rust
// Unwrap or default
let value = some_option.unwrap_or(0);
let value = some_option.unwrap_or_default();

// If let
if let Some(x) = some_option {
    println!("{}", x);
}

// While let
while let Some(x) = iterator.next() {
    println!("{}", x);
}

// Match with guard
match number {
    n if n < 0 => println!("negative"),
    n if n > 0 => println!("positive"),
    _ => println!("zero"),
}

// Turbofish operator
let numbers = vec!["1", "2", "3"];
let parsed: Vec<i32> = numbers.iter()
    .map(|s| s.parse::<i32>().unwrap())
    .collect();
```

## Cargo Commands

```bash
# Project management
cargo new project_name       # Create new project
cargo init                   # Initialize in existing directory
cargo build                  # Compile
cargo build --release        # Compile with optimizations
cargo run                    # Compile and run
cargo check                  # Check without building (faster)

# Testing & Quality
cargo test                   # Run tests
cargo test test_name         # Run specific test
cargo test -- --ignored      # Run ignored tests
cargo bench                  # Run benchmarks
cargo clippy                 # Linting
cargo fmt                    # Format code

# Documentation
cargo doc --open             # Generate and open docs

# Dependencies
cargo add serde              # Add dependency (requires cargo-edit)
cargo update                 # Update dependencies
cargo tree                   # Show dependency tree

# Cleanup
cargo clean                  # Remove build artifacts
```

## Tips & Best Practices

- Use `cargo clippy` for lints and suggestions
- Use `cargo fmt` for consistent formatting
- Read compiler errors carefully - they're very helpful!
- Use `println!("{:?}", var)` for debug printing
- Use `dbg!(var)` for quick debugging (prints file, line, and value)
- Pre-allocate collections when size is known
- Use iterators instead of manual loops
- Prefer borrowing over cloning
- Use `?` operator for error propagation
- Write tests alongside your code
- Use `--release` flag for production builds
