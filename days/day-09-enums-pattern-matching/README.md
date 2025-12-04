# Day 9: Enums and Pattern Matching

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Define enums to represent data with multiple variants
- Use pattern matching with `match` expressions
- Understand Option and Result enums
- Handle different cases exhaustively
- Apply enums to model real-world scenarios

---

## Theory

### What are Enums?

Enums (enumerations) let you define a type by enumerating its possible variants.

```rust
enum Direction {
    North,
    South,
    East,
    West,
}

fn main() {
    let dir = Direction::North;
}
```

### Enums with Data

Variants can hold data:

```rust
enum Message {
    Quit,                       // No data
    Move { x: i32, y: i32 },   // Named fields
    Write(String),              // Single value
    ChangeColor(u8, u8, u8),   // Multiple values
}

fn main() {
    let msg1 = Message::Quit;
    let msg2 = Message::Move { x: 10, y: 20 };
    let msg3 = Message::Write(String::from("Hello"));
    let msg4 = Message::ChangeColor(255, 0, 0);
}
```

### Pattern Matching with `match`

The `match` expression lets you handle each variant:

```rust
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter,
}

fn value_in_cents(coin: Coin) -> u32 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}
```

**Key point**: `match` is exhaustive - you must handle all variants!

### Matching with Data

Extract data from enum variants:

```rust
enum Message {
    Move { x: i32, y: i32 },
    Write(String),
}

fn process(msg: Message) {
    match msg {
        Message::Move { x, y } => {
            println!("Move to ({}, {})", x, y);
        }
        Message::Write(text) => {
            println!("Write: {}", text);
        }
    }
}
```

### The Option Enum

Rust doesn't have null. Instead, use `Option<T>`:

```rust
enum Option<T> {
    Some(T),
    None,
}

fn find_user(id: u32) -> Option<String> {
    if id == 1 {
        Some(String::from("Alice"))
    } else {
        None
    }
}

fn main() {
    match find_user(1) {
        Some(name) => println!("Found: {}", name),
        None => println!("Not found"),
    }
}
```

### The Result Enum

For operations that can fail:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    match divide(10.0, 2.0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
```

### if let - Concise Pattern Matching

When you only care about one variant:

```rust
let some_value = Some(5);

// Instead of:
match some_value {
    Some(x) => println!("Value: {}", x),
    None => {}
}

// Use if let:
if let Some(x) = some_value {
    println!("Value: {}", x);
}
```

### Methods on Enums

Enums can have methods too:

```rust
enum Status {
    Active,
    Inactive,
}

impl Status {
    fn is_active(&self) -> bool {
        matches!(self, Status::Active)
    }
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Basic Enum (8 min)

Define and use a simple enum.

**Goal**: Practice enum definition and matching.

```rust
fn exercise_1() {
    // TODO: Define enum TrafficLight { Red, Yellow, Green }
    // TODO: Create a function duration(light: TrafficLight) -> u32
    //       Returns: Red=60, Yellow=5, Green=45
    // TODO: Test with all variants
}
```

### Exercise 2: Enum with Data (8 min)

Create enums that hold data.

**Goal**: Learn to store data in enum variants.

```rust
fn exercise_2() {
    // TODO: Define enum Shape {
    //   Circle(f64),              // radius
    //   Rectangle(f64, f64),      // width, height
    //   Triangle(f64, f64, f64),  // three sides
    // }
    
    // TODO: Create a function area(shape: Shape) -> f64
    // TODO: Test with different shapes
}
```

### Exercise 3: Option Enum (8 min)

Use Option to handle optional values.

**Goal**: Practice with Option<T>.

```rust
fn exercise_3() {
    // TODO: Create function find_max(numbers: &[i32]) -> Option<i32>
    //       Returns Some(max) if not empty, None if empty
    
    // TODO: Test with [1, 5, 3, 9, 2] and []
}
```

### Exercise 4: Result Enum (8 min)

Use Result for error handling.

**Goal**: Practice with Result<T, E>.

```rust
fn exercise_4() {
    // TODO: Create function parse_age(s: &str) -> Result<u32, String>
    //       Returns Ok(age) if valid, Err(message) if invalid
    
    // TODO: Test with "25" and "invalid"
}
```

### Exercise 5: Data Classification (8 min) 🤖 Data for AI

Model data types for a machine learning pipeline.

**Goal**: Apply enums to a realistic data science scenario.

**Scenario**: You're building a data pipeline that handles different types of data. Each type needs different preprocessing.

```rust
fn exercise_5() {
    // TODO: Define enum DataType {
    //   Numerical(f64),
    //   Categorical(String),
    //   Text(String),
    //   Missing,
    // }
    
    // TODO: Implement method preprocess(&self) -> String
    //   - Numerical: format as "{:.2}"
    //   - Categorical: uppercase
    //   - Text: first 50 chars
    //   - Missing: "N/A"
    
    // TODO: Test with different data types
}
```

**Real-world application**: In ML pipelines, data comes in different types. Enums help you model this and ensure each type is handled correctly.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Enums represent variants** - One value can be one of several types
2. **match is exhaustive** - Must handle all variants
3. **Variants can hold data** - Store different types in each variant
4. **Option replaces null** - Use Some(T) or None
5. **Result for errors** - Use Ok(T) or Err(E)

---

## 📚 Resources

- [The Rust Book - Enums](https://doc.rust-lang.org/book/ch06-00-enums.html)
- [The Rust Book - Pattern Matching](https://doc.rust-lang.org/book/ch06-02-match.html)
- [Rust by Example - Enums](https://doc.rust-lang.org/rust-by-example/custom_types/enum.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Mini Project - File Parser. You'll apply everything you've learned so far to build a complete project!

**🎉 Congratulations!** You've completed the fundamentals of Rust. Tomorrow you'll put it all together in a mini project.
