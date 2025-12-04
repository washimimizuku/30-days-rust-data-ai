# Day 4: Ownership Basics

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand Rust's ownership system
- Know the three ownership rules
- Understand move semantics
- Learn about the `Copy` trait
- Understand when values are dropped

---

## Theory

### What is Ownership?

Ownership is Rust's most unique feature. It enables Rust to make memory safety guarantees without needing a garbage collector.

### The Three Rules of Ownership

1. **Each value in Rust has an owner**
2. **There can only be one owner at a time**
3. **When the owner goes out of scope, the value is dropped**

### Move Semantics

```rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;  // s1 is moved to s2
    
    // println!("{}", s1);  // ❌ Error! s1 is no longer valid
    println!("{}", s2);     // ✅ OK
}
```

**What happened?**
- `String` is stored on the heap
- When `s2 = s1`, ownership moves from `s1` to `s2`
- `s1` is no longer valid
- This prevents double-free errors

### Copy Types

Some types implement the `Copy` trait and are copied instead of moved:

```rust
fn main() {
    let x = 5;
    let y = x;  // x is copied to y
    
    println!("x: {}, y: {}", x, y);  // ✅ Both valid!
}
```

**Types that implement Copy:**
- All integer types (`i32`, `u64`, etc.)
- Boolean type (`bool`)
- Floating point types (`f64`, `f32`)
- Character type (`char`)
- Tuples (if all elements are `Copy`)

### Ownership and Functions

```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s);  // s is moved into function
    
    // println!("{}", s);  // ❌ Error! s is no longer valid
    
    let x = 5;
    makes_copy(x);  // x is copied
    
    println!("{}", x);  // ✅ OK! x is still valid
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
}  // some_string is dropped here

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
}  // some_integer goes out of scope, nothing special happens
```

### Return Values and Ownership

```rust
fn main() {
    let s1 = gives_ownership();  // Function returns ownership
    
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2);  // s2 is moved, s3 gets ownership
    
    // println!("{}", s2);  // ❌ Error!
    println!("{}", s3);     // ✅ OK
}

fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string  // Ownership is moved to caller
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string  // Ownership is moved to caller
}
```

### Scope and Dropping

```rust
fn main() {
    {
        let s = String::from("hello");  // s is valid from this point
        // do stuff with s
    }  // s goes out of scope and is dropped here
    
    // println!("{}", s);  // ❌ Error! s is no longer in scope
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Understanding Move (8 min)

Demonstrate move semantics with String types.

**Goal**: Understand that String is moved, not copied.

```rust
fn exercise_1() {
    // TODO: Create a String s1 with value "Rust Ownership"
    // TODO: Move s1 to s2
    // TODO: Try to print s1 (comment it out to see the error)
    // TODO: Print s2 successfully
}
```

### Exercise 2: Copy vs Move (8 min)

Compare Copy types (integers) with Move types (String).

**Goal**: Understand the difference between stack and heap allocation.

```rust
fn exercise_2() {
    // TODO: Create an integer x = 42 and copy it to y
    // TODO: Print both x and y (both should work)
    
    // TODO: Create a String s1 = "Hello" and move it to s2
    // TODO: Try to print s1 (comment it out to see the error)
    // TODO: Print s2
}
```

### Exercise 3: Ownership and Functions (8 min)

Learn how functions take and return ownership.

**Goal**: Understand ownership transfer in function calls.

```rust
fn exercise_3() {
    // TODO: Create a String message = "Processing data"
    // TODO: Call process_string with message
    // TODO: Try to use message after (comment it out to see the error)
    
    // TODO: Create another String data = "Important data"
    // TODO: Call process_and_return with data
    // TODO: Store the returned value and print it
}

fn process_string(s: String) {
    println!("Processing: {}", s);
}

// TODO: Create process_and_return function
```

### Exercise 4: Multiple Ownership Transfers (8 min)

Chain ownership through multiple functions.

**Goal**: Build a data processing pipeline with ownership transfers.

```rust
fn exercise_4() {
    // TODO: Create a String data = "Raw data"
    // TODO: Pass it through: clean_data -> validate_data -> format_data
    // TODO: Print the final result
}

// TODO: Implement clean_data, validate_data, format_data functions
```

### Exercise 5: Data Processing Pipeline (8 min) 🤖 Data for AI

Build a realistic data processing pipeline using ownership.

**Goal**: Apply ownership concepts to a data science workflow.

**Scenario**: You're building a data preprocessing pipeline for machine learning. Each data sample needs to be loaded, transformed, and prepared for training.

```rust
fn exercise_5() {
    // TODO: Create a vector of data samples (filenames)
    // TODO: Process each sample through the pipeline:
    //   1. Load it (simulate by adding " [LOADED]")
    //   2. Transform it (add " [TRANSFORMED]")
    //   3. Store the result in a new vector
    // TODO: Print all processed samples
}

// TODO: Implement load_sample and transform_sample functions
```

**Real-world application**: In data science, you often process large datasets through multiple stages. Understanding ownership helps you write efficient pipelines that don't unnecessarily copy data.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Ownership prevents memory bugs** - No double-free, no use-after-free
2. **Move by default** - Heap data is moved, not copied
3. **Copy for simple types** - Stack data is copied
4. **Compiler enforces rules** - Errors at compile time, not runtime
5. **No garbage collector needed** - Memory is freed automatically

---

## 📚 Resources

- [The Rust Book - Ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [Rust by Example - Ownership](https://doc.rust-lang.org/rust-by-example/scope/move.html)
- [Visualizing Memory Layout](https://www.youtube.com/watch?v=VFIOSWy93H0)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Borrowing and References - Learn how to use values without taking ownership.
