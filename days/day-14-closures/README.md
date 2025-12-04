# Day 14: Closures

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand closures and anonymous functions
- Capture variables from the environment
- Use closures with iterators
- Understand Fn, FnMut, and FnOnce traits
- Apply closures to functional programming patterns

---

## Theory

### What are Closures?

Closures are anonymous functions that can capture their environment.

```rust
fn main() {
    // Regular function
    fn add_one(x: i32) -> i32 {
        x + 1
    }
    
    // Closure (anonymous function)
    let add_two = |x| x + 2;
    
    println!("{}", add_one(5));  // 6
    println!("{}", add_two(5));  // 7
}
```

### Closure Syntax

```rust
// With type annotations
let add = |x: i32, y: i32| -> i32 { x + y };

// Type inference
let add = |x, y| x + y;

// Single expression (no braces needed)
let double = |x| x * 2;

// Multiple statements (braces required)
let complex = |x| {
    let y = x + 1;
    y * 2
};
```

### Capturing Environment

Closures can capture variables from their surrounding scope:

```rust
fn main() {
    let multiplier = 3;
    
    // Closure captures 'multiplier'
    let multiply = |x| x * multiplier;
    
    println!("{}", multiply(5));  // 15
}
```

### Three Ways to Capture

1. **Borrowing immutably** (Fn)
```rust
let list = vec![1, 2, 3];
let print_list = || println!("{:?}", list);
print_list();
println!("{:?}", list);  // ✅ list still valid
```

2. **Borrowing mutably** (FnMut)
```rust
let mut list = vec![1, 2, 3];
let mut add_item = || list.push(4);
add_item();
println!("{:?}", list);  // [1, 2, 3, 4]
```

3. **Taking ownership** (FnOnce)
```rust
let list = vec![1, 2, 3];
let consume = || drop(list);
consume();
// println!("{:?}", list);  // ❌ list moved
```

### Closures with Iterators

Closures are commonly used with iterator methods:

```rust
let numbers = vec![1, 2, 3, 4, 5];

// map with closure
let doubled: Vec<i32> = numbers.iter()
    .map(|x| x * 2)
    .collect();

// filter with closure
let evens: Vec<&i32> = numbers.iter()
    .filter(|x| *x % 2 == 0)
    .collect();

// Custom logic
let threshold = 3;
let above_threshold: Vec<&i32> = numbers.iter()
    .filter(|x| **x > threshold)
    .collect();
```

### Function Parameters

Functions can accept closures as parameters:

```rust
fn apply_operation<F>(x: i32, op: F) -> i32
where
    F: Fn(i32) -> i32,
{
    op(x)
}

fn main() {
    let result = apply_operation(5, |x| x * 2);
    println!("{}", result);  // 10
}
```

### The move Keyword

Force closure to take ownership:

```rust
use std::thread;

fn main() {
    let list = vec![1, 2, 3];
    
    // move forces ownership transfer
    thread::spawn(move || {
        println!("{:?}", list);
    }).join().unwrap();
    
    // println!("{:?}", list);  // ❌ list moved
}
```

### Returning Closures

Use trait objects or impl Trait:

```rust
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn main() {
    let add_5 = make_adder(5);
    println!("{}", add_5(10));  // 15
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Basic Closures (8 min)

Create and use simple closures.

**Goal**: Master closure syntax.

```rust
fn exercise_1() {
    // TODO: Create closure that squares a number
    // TODO: Create closure that checks if number is even
    // TODO: Create closure that formats a string with prefix
    
    // TODO: Test all closures
}
```

### Exercise 2: Capturing Environment (8 min)

Use closures that capture variables.

**Goal**: Understand environment capture.

```rust
fn exercise_2() {
    // TODO: Create a closure that uses a captured variable
    // let multiplier = 3;
    // let multiply = |x| x * multiplier;
    
    // TODO: Create a closure that modifies a captured variable
    // let mut counter = 0;
    // let mut increment = || { counter += 1; counter };
    
    // TODO: Test both closures
}
```

### Exercise 3: Closures with Iterators (8 min)

Combine closures and iterators.

**Goal**: Use closures for data transformation.

```rust
fn exercise_3() {
    // TODO: Create function filter_and_transform(numbers: &[i32], threshold: i32) -> Vec<i32>
    // Filter numbers > threshold, then square them
    
    // TODO: Test with [1, 2, 3, 4, 5, 6] and threshold 3
}
```

### Exercise 4: Higher-Order Functions (8 min)

Create functions that accept closures.

**Goal**: Build reusable functional patterns.

```rust
fn exercise_4() {
    // TODO: Create function apply_twice<F>(x: i32, f: F) -> i32
    // where F: Fn(i32) -> i32
    // Applies function f twice to x
    
    // TODO: Test with different closures
}
```

### Exercise 5: Data Processing Pipeline (8 min) 🤖 Data for AI

Build a configurable data processing pipeline using closures.

**Goal**: Apply closures to a realistic data science scenario.

**Scenario**: You're building a flexible data transformation system where users can provide custom transformation functions.

```rust
fn exercise_5() {
    // TODO: Create function process_dataset<F>(
    //     data: &[f64],
    //     transform: F
    // ) -> Vec<f64>
    // where F: Fn(f64) -> f64
    
    // TODO: Test with different transformations:
    //   - Square root
    //   - Log transform
    //   - Standardization (x - mean) / std_dev
}
```

**Real-world application**: In ML pipelines, closures allow users to provide custom preprocessing functions without modifying the core pipeline code.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Closures are anonymous functions** - Can be stored in variables
2. **Capture environment** - Access variables from surrounding scope
3. **Three capture modes** - Fn (immutable), FnMut (mutable), FnOnce (ownership)
4. **Perfect for iterators** - Clean, functional data processing
5. **Type inference** - Compiler infers types from usage

---

## 📚 Resources

- [The Rust Book - Closures](https://doc.rust-lang.org/book/ch13-01-closures.html)
- [Closure Documentation](https://doc.rust-lang.org/std/ops/trait.Fn.html)
- [Fn Traits](https://doc.rust-lang.org/book/ch13-01-closures.html#closure-type-inference-and-annotation)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: File I/O - Learn how to read and write files in Rust.
