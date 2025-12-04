# Day 1: Setup, Cargo, and Hello World

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Install Rust and set up your development environment
- Understand what Cargo is and how to use it
- Create and run your first Rust program
- Understand basic Rust syntax and the `main` function

---

## Theory

### Installing Rust

Rust is installed via `rustup`, the Rust toolchain installer.

```bash
# Install Rust (macOS/Linux)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verify installation
rustc --version
cargo --version
```

### What is Cargo?

Cargo is Rust's build system and package manager. It handles:
- Building your code
- Downloading dependencies
- Running tests
- Creating documentation

### Project Structure

```
my-project/
├── Cargo.toml    # Project configuration
├── src/
│   └── main.rs   # Main source file
└── target/       # Build output (generated)
```

### Hello World

```rust
fn main() {
    println!("Hello, world!");
}
```

**Key points:**
- `fn` declares a function
- `main` is the entry point
- `println!` is a macro (note the `!`)
- Statements end with semicolons

### Cargo Commands

```bash
# Create new project
cargo new my-project

# Build project
cargo build

# Build and run
cargo run

# Run tests
cargo test

# Check code without building
cargo check
```

---

## 💻 Exercises (40 min)

Complete the exercises in `src/main.rs`. Run with:

```bash
cargo run
```

### Exercise 1: Hello World
Print a personalized greeting with your name.

### Exercise 2: Multiple Print Statements
Print three welcome messages about the bootcamp.

### Exercise 3: Basic Calculations
Declare two numbers and calculate their sum, difference, and product.

### Exercise 4: String Formatting
Use `println!` with `{}` placeholders to format output nicely.

### Exercise 5: Data for AI
Create variables representing a dataset record:
- Dataset name (string)
- Record count (integer)
- Average temperature (float)
- Validation status (boolean)

Print a formatted summary of the dataset.

### Exercise 6: Comments (Bonus)
Add different types of comments to your code:
- Single-line comments with `//`
- Multi-line comments with `/* */`
- Documentation comments with `///`

---

## 🎯 Practice

After completing the exercises:

```bash
# Run your code
cargo run

# Run tests
cargo test

# Check your solution
cat src/solution.rs
```

---

## 🎯 Key Takeaways

- Rust is installed via `rustup` and managed with `cargo`
- `cargo new` creates projects, `cargo run` builds and executes
- `main()` is the entry point of every Rust program
- `println!` is a macro (note the `!`) for printing output
- Use `{}` placeholders for string formatting
- Variables store data and will be explored more in Day 2

---

## 📚 Resources

- [The Rust Book - Getting Started](https://doc.rust-lang.org/book/ch01-00-getting-started.html)
- [Cargo Book](https://doc.rust-lang.org/cargo/)
- [Rust by Example - Hello World](https://doc.rust-lang.org/rust-by-example/hello.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Variables and Mutability - Learn about Rust's unique approach to mutable and immutable variables.
