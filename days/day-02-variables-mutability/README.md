# Day 2: Variables and Mutability

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand Rust's variable binding with `let`
- Learn the difference between immutable and mutable variables
- Use the `mut` keyword to create mutable variables
- Understand variable shadowing
- Work with constants using `const`
- Apply mutability in practical scenarios

---

## Theory

### Variables in Rust

In Rust, variables are **immutable by default**. This is a key safety feature that prevents accidental changes.

```rust
let x = 5;
// x = 6; // ❌ Error! Cannot assign twice to immutable variable
```

### Mutable Variables

Use `mut` to make a variable mutable:

```rust
let mut x = 5;
println!("x = {}", x);
x = 6; // ✅ OK! Variable is mutable
println!("x = {}", x);
```

### Why Immutability by Default?

- **Safety**: Prevents accidental modifications
- **Concurrency**: Easier to reason about in parallel code
- **Clarity**: Explicit `mut` shows intent to modify

### Variable Shadowing

You can declare a new variable with the same name:

```rust
let x = 5;
let x = x + 1; // Shadows the previous x
let x = x * 2; // Shadows again
println!("x = {}", x); // 12
```

Shadowing vs Mutability:
- Shadowing creates a **new variable** (can change type)
- Mutability modifies the **same variable** (type stays same)

```rust
// Shadowing - can change type
let spaces = "   ";
let spaces = spaces.len(); // ✅ OK

// Mutability - cannot change type
let mut spaces = "   ";
// spaces = spaces.len(); // ❌ Error! Type mismatch
```

### Constants

Constants are always immutable and must have a type annotation:

```rust
const MAX_POINTS: u32 = 100_000;
const PI: f64 = 3.14159;
```

Differences from variables:
- Cannot use `mut` with constants
- Must be set to a constant expression (not runtime value)
- Use SCREAMING_SNAKE_CASE naming
- Can be declared in any scope, including global

---

## 💻 Exercises (40 min)

Complete the exercises in `src/main.rs`. Run with:

```bash
cargo run
```

### Exercise 1: Immutable Variables (8 min)
Create immutable variables and understand why they can't be changed.

### Exercise 2: Mutable Variables (8 min)
Use `mut` to create variables that can be modified.

### Exercise 3: Variable Shadowing (8 min)
Practice shadowing variables and changing their types.

### Exercise 4: Constants (8 min)
Define and use constants in your program.

### Exercise 5: Data for AI - Sensor Configuration (8 min)
Create a configuration system for sensor data using immutable and mutable variables.

---

## 🎯 Key Takeaways

- Variables are **immutable by default** in Rust
- Use `mut` keyword to make variables mutable
- **Shadowing** creates a new variable with the same name
- Shadowing can change type, mutability cannot
- **Constants** use `const` and are always immutable
- Immutability helps prevent bugs and makes code safer

---

## 📚 Resources

- [The Rust Book - Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [Rust by Example - Variable Bindings](https://doc.rust-lang.org/rust-by-example/variable_bindings.html)
- [Rust Documentation - Keywords](https://doc.rust-lang.org/std/keyword.let.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Data Types and Operators - Learn about Rust's type system and how to work with different data types.
