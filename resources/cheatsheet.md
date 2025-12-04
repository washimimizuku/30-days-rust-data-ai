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

## Common Patterns

```rust
// Unwrap or default
let value = some_option.unwrap_or(0);

// If let
if let Some(x) = some_option {
    println!("{}", x);
}

// Match with guard
match number {
    n if n < 0 => println!("negative"),
    n if n > 0 => println!("positive"),
    _ => println!("zero"),
}
```

## Cargo Commands

```bash
cargo new project_name    # Create new project
cargo build              # Compile
cargo run                # Compile and run
cargo check              # Check without building
cargo test               # Run tests
cargo doc --open         # Generate and open docs
cargo clean              # Remove build artifacts
```

## Tips

- Use `cargo clippy` for lints
- Use `cargo fmt` for formatting
- Read compiler errors carefully - they're helpful!
- Use `println!("{:?}", var)` for debug printing
- Use `dbg!(var)` for quick debugging
