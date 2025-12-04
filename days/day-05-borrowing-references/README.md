# Day 5: Borrowing and References

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand borrowing and references in Rust
- Learn the difference between immutable and mutable references
- Master the borrowing rules
- Use references to avoid unnecessary ownership transfers
- Apply borrowing to real-world data processing scenarios

---

## Theory

### What is Borrowing?

Yesterday you learned about ownership. Today, you'll learn how to use values without taking ownership - this is called **borrowing**.

### References

A **reference** allows you to refer to a value without taking ownership of it.

```rust
fn main() {
    let s1 = String::from("hello");
    let len = calculate_length(&s1);  // Borrow s1
    
    println!("The length of '{}' is {}.", s1, len);  // ✅ s1 is still valid!
}

fn calculate_length(s: &String) -> usize {
    s.len()
}  // s goes out of scope, but doesn't drop the data (it doesn't own it)
```

**Key point**: The `&` symbol creates a reference. We say that `s` is a reference to `s1`.

### Immutable References

By default, references are immutable:

```rust
fn main() {
    let s = String::from("hello");
    change(&s);  // Pass an immutable reference
}

fn change(s: &String) {
    // s.push_str(", world");  // ❌ Error! Can't modify through immutable reference
}
```

### Mutable References

You can create a mutable reference with `&mut`:

```rust
fn main() {
    let mut s = String::from("hello");
    change(&mut s);  // Pass a mutable reference
    println!("{}", s);  // Prints "hello, world"
}

fn change(s: &mut String) {
    s.push_str(", world");  // ✅ OK! We can modify through mutable reference
}
```

**Important**: The original variable must be declared as `mut` too!

### The Borrowing Rules

Rust enforces these rules at compile time:

1. **You can have either:**
   - One mutable reference, OR
   - Any number of immutable references

2. **References must always be valid** (no dangling references)

```rust
fn main() {
    let mut s = String::from("hello");
    
    let r1 = &s;      // ✅ OK
    let r2 = &s;      // ✅ OK (multiple immutable references)
    println!("{} and {}", r1, r2);
    
    let r3 = &mut s;  // ✅ OK (r1 and r2 are no longer used)
    r3.push_str("!");
}
```

But this won't compile:

```rust
fn main() {
    let mut s = String::from("hello");
    
    let r1 = &s;      // Immutable borrow
    let r2 = &mut s;  // ❌ Error! Can't have mutable borrow while immutable exists
    
    println!("{}", r1);
}
```

### Why These Rules?

These rules prevent **data races** at compile time:
- No simultaneous read and write
- No simultaneous writes
- No use-after-free

### Borrowing vs Ownership

```rust
fn main() {
    let s = String::from("hello");
    
    // Takes ownership - s is no longer valid
    let len1 = takes_ownership(s);
    // println!("{}", s);  // ❌ Error!
    
    let s2 = String::from("world");
    
    // Borrows - s2 is still valid
    let len2 = borrows(&s2);
    println!("{}", s2);  // ✅ OK!
}

fn takes_ownership(s: String) -> usize {
    s.len()
}

fn borrows(s: &String) -> usize {
    s.len()
}
```

### Slices: A Special Kind of Reference

Slices let you reference a contiguous sequence of elements:

```rust
fn main() {
    let s = String::from("hello world");
    
    let hello = &s[0..5];   // Slice of first 5 chars
    let world = &s[6..11];  // Slice from index 6 to 11
    
    println!("{} {}", hello, world);
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Immutable References (8 min)

Learn to borrow values without taking ownership.

**Goal**: Use references to read data without moving it.

```rust
fn exercise_1() {
    // TODO: Create a String with "Rust Programming"
    // TODO: Call calculate_length with a reference
    // TODO: Print both the string and its length
    // TODO: Verify the string is still usable
}

// TODO: Implement calculate_length that borrows a String
```

### Exercise 2: Mutable References (8 min)

Learn to modify values through mutable references.

**Goal**: Understand mutable borrowing.

```rust
fn exercise_2() {
    // TODO: Create a mutable String with "Hello"
    // TODO: Call append_world with a mutable reference
    // TODO: Print the modified string
}

// TODO: Implement append_world that takes &mut String
```

### Exercise 3: Multiple Borrows (8 min)

Understand the borrowing rules.

**Goal**: Learn when you can and can't have multiple references.

```rust
fn exercise_3() {
    // TODO: Create a mutable vector with [1, 2, 3]
    // TODO: Create two immutable references and print them
    // TODO: After they're done, create a mutable reference
    // TODO: Modify the vector through the mutable reference
}
```

### Exercise 4: Borrowing in Functions (8 min)

Build a data processing pipeline using references.

**Goal**: Avoid unnecessary ownership transfers.

```rust
fn exercise_4() {
    // TODO: Create a String with "raw data"
    // TODO: Pass it through: validate -> clean -> format
    // TODO: Each function should borrow, not take ownership
    // TODO: Print the original and all results
}

// TODO: Implement validate, clean, format functions with &String
```

### Exercise 5: Data Analysis Pipeline (8 min) 🤖 Data for AI

Build a data analysis pipeline using borrowing.

**Goal**: Apply borrowing to a realistic data science scenario.

**Scenario**: You're analyzing sensor data from multiple sources. You need to calculate statistics without consuming the original data (you'll need it for other analyses).

```rust
fn exercise_5() {
    // TODO: Create a vector of temperature readings: [20.5, 21.0, 19.8, 22.3, 20.1]
    // TODO: Calculate mean using a reference
    // TODO: Calculate max using a reference
    // TODO: Calculate min using a reference
    // TODO: Print all statistics AND the original data
}

// TODO: Implement calculate_mean, find_max, find_min with &Vec<f64>
```

**Real-world application**: In data science, you often need to perform multiple analyses on the same dataset. Borrowing allows you to do this efficiently without copying large datasets.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **References let you use values without taking ownership** - Use `&` for immutable, `&mut` for mutable
2. **Borrowing rules prevent data races** - One mutable OR many immutable references
3. **References must always be valid** - No dangling references
4. **Borrowing is more efficient** - No unnecessary copying or moving
5. **The compiler enforces safety** - Borrow checker catches errors at compile time

---

## 📚 Resources

- [The Rust Book - References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Rust by Example - Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)
- [Understanding the Borrow Checker](https://blog.logrocket.com/introducing-the-rust-borrow-checker/)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Control Flow - Learn about if/else statements and loops in Rust.
