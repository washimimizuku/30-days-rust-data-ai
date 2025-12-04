# Day 29: Memory Management and Lifetimes

## Learning Objectives
- Master Rust's lifetime system
- Understand advanced memory management
- Learn lifetime annotations and bounds
- Apply lifetimes to real-world data structures

## Theory (15 minutes)

### Memory Management and Lifetimes

Lifetimes are Rust's way of ensuring that references are always valid, preventing dangling pointers and use-after-free bugs.

#### Key Concepts

**1. Lifetime Basics**
- Every reference has a lifetime
- Lifetimes are usually inferred
- Sometimes you need explicit annotations
- Lifetimes prevent dangling references

**2. Lifetime Annotations**
```rust
// Function with lifetime annotation
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// Struct with lifetime
struct DataSlice<'a> {
    data: &'a [i32],
}
```

**3. Lifetime Rules**
- Each parameter gets its own lifetime
- If one input lifetime, output gets that lifetime
- If multiple input lifetimes, you must specify relationships

**4. Common Patterns**

**Static Lifetime**: Lives for entire program
```rust
let s: &'static str = "I live forever";
```

**Lifetime Elision**: Compiler infers lifetimes
```rust
fn first_word(s: &str) -> &str {
    // Compiler infers: fn first_word<'a>(s: &'a str) -> &'a str
    &s[..1]
}
```

**Multiple Lifetimes**:
```rust
fn compare<'a, 'b>(x: &'a str, y: &'b str) -> &'a str {
    x // Return value tied to 'a, not 'b
}
```

### Memory Management

**Stack vs Heap**
- Stack: Fast, fixed size, automatic cleanup
- Heap: Flexible size, manual management (via ownership)

**Smart Pointers**
- `Box<T>`: Heap allocation
- `Rc<T>`: Reference counting
- `Arc<T>`: Atomic reference counting (thread-safe)
- `RefCell<T>`: Interior mutability

### Example
```rust
struct DataProcessor<'a> {
    data: &'a [f64],
    name: &'a str,
}

impl<'a> DataProcessor<'a> {
    fn new(data: &'a [f64], name: &'a str) -> Self {
        DataProcessor { data, name }
    }
    
    fn process(&self) -> f64 {
        self.data.iter().sum::<f64>() / self.data.len() as f64
    }
}
```

## Exercises (40 minutes)

Complete the exercises in `src/main.rs`:

### Exercise 1: Basic Lifetime Annotations (8 min)
Implement a function that returns the longest of two string slices.

### Exercise 2: Struct with Lifetimes (8 min)
Create a struct that holds references with proper lifetime annotations.

### Exercise 3: Multiple Lifetimes (8 min)
Work with functions that have multiple lifetime parameters.

### Exercise 4: Lifetime Bounds (8 min)
Implement generic functions with lifetime bounds.

### Exercise 5: Data Processing with Lifetimes (8 min)
Build a data processing pipeline that uses lifetimes for zero-copy operations.

## Key Takeaways
- Lifetimes ensure reference validity at compile time
- Most lifetimes are inferred automatically
- Explicit annotations needed when relationships are ambiguous
- Lifetimes enable zero-copy data processing
- Understanding lifetimes is key to advanced Rust

## Resources
- [The Rust Book - Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Rust by Example - Lifetimes](https://doc.rust-lang.org/rust-by-example/scope/lifetime.html)
- [Lifetime Misconceptions](https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md)

## Next Steps
- Complete the exercises
- Check your solution against `src/solution.rs`
- Take the quiz in `quiz.md`
- Move to Day 30: Capstone Project
