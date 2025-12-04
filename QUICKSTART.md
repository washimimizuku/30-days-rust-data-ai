# 🚀 Quick Start Guide

## Prerequisites

- **Time commitment**: 1 hour per day for 30 days
- **Prior knowledge**: Basic programming concepts helpful but not required
- **System**: macOS, Linux, or Windows

---

## Installation

### 1. Install Rust

```bash
# macOS/Linux
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow the prompts, then restart your terminal

# Verify installation
rustc --version
cargo --version
```

### 2. Install VS Code (Recommended)

Download from [code.visualstudio.com](https://code.visualstudio.com/)

**Essential Extensions:**
- rust-analyzer (Rust language support)
- CodeLLDB (Debugging)
- Even Better TOML (Cargo.toml syntax)
- Error Lens (Inline errors)

### 3. Clone or Download This Repository

```bash
cd ~/Code
git clone <your-repo-url>
cd 30-days-rust-data-ai
```

---

## Daily Workflow

### Step 1: Read the Lesson (15 min)

```bash
cd days/day-01-setup-cargo-hello-world
cat README.md  # or open in VS Code
```

### Step 2: Complete Exercises (40 min)

```bash
# Edit src/main.rs
code src/main.rs

# Run your code
cargo run

# Run tests
cargo test

# Check for errors without building
cargo check
```

### Step 3: Check Solution (5 min)

```bash
# Compare with solution
cat src/solution.rs

# Run solution
cargo run --bin solution  # if configured
```

### Step 4: Take Quiz (5 min)

```bash
cat quiz.md
```

---

## Folder Structure

```
30-days-rust-data-ai/
├── README.md              # Overview
├── CURRICULUM.md          # Full curriculum
├── QUICKSTART.md          # This file
├── resources/
│   ├── SETUP.md          # Detailed setup
│   └── cheatsheet.md     # Rust quick reference
└── days/
    ├── day-01-setup-cargo-hello-world/
    │   ├── README.md     # Lesson
    │   ├── Cargo.toml    # Project config
    │   ├── src/
    │   │   ├── main.rs   # Your exercises
    │   │   └── solution.rs  # Solutions
    │   └── quiz.md       # Quiz
    ├── day-02-variables-mutability/
    └── ...
```

---

## Common Commands

```bash
# Create new project
cargo new my-project

# Build project
cargo build

# Build and run
cargo run

# Run tests
cargo test

# Check code (faster than build)
cargo check

# Build optimized release
cargo build --release

# Format code
cargo fmt

# Lint code
cargo clippy

# Generate documentation
cargo doc --open
```

---

## Tips for Success

### 1. Don't Fight the Compiler

The Rust compiler is your friend! Error messages are detailed and helpful.

```rust
// ❌ This won't compile
let s1 = String::from("hello");
let s2 = s1;
println!("{}", s1);  // Error: value borrowed after move

// ✅ The compiler tells you exactly what's wrong and how to fix it
```

### 2. Use `cargo check` Frequently

It's faster than `cargo build` and catches errors quickly.

### 3. Read Error Messages Carefully

Rust error messages often include suggestions:

```
error[E0382]: borrow of moved value: `s1`
  --> src/main.rs:4:20
   |
2  |     let s1 = String::from("hello");
   |         -- move occurs because `s1` has type `String`
3  |     let s2 = s1;
   |              -- value moved here
4  |     println!("{}", s1);
   |                    ^^ value borrowed here after move
   |
help: consider cloning the value if the performance cost is acceptable
   |
3  |     let s2 = s1.clone();
   |                ++++++++
```

### 4. Use `println!` for Debugging

```rust
// Debug print
println!("{:?}", my_variable);

// Pretty debug print
println!("{:#?}", my_struct);
```

### 5. Experiment in the Rust Playground

[play.rust-lang.org](https://play.rust-lang.org/) - Test code snippets online

---

## Troubleshooting

### "cargo: command not found"

Restart your terminal or run:
```bash
source $HOME/.cargo/env
```

### Slow Compilation

First build is slow. Subsequent builds are faster. Use `cargo check` for quick feedback.

### "error: linker 'cc' not found"

Install build tools:
```bash
# macOS
xcode-select --install

# Ubuntu/Debian
sudo apt install build-essential

# Fedora
sudo dnf install gcc
```

---

## Learning Resources

### Official

- [The Rust Book](https://doc.rust-lang.org/book/) - Comprehensive guide
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Learn by doing
- [Rustlings](https://github.com/rust-lang/rustlings) - Small exercises

### Community

- [Rust Users Forum](https://users.rust-lang.org/)
- [r/rust](https://reddit.com/r/rust)
- [Rust Discord](https://discord.gg/rust-lang)

### Practice

- [Exercism Rust Track](https://exercism.org/tracks/rust)
- [Advent of Code](https://adventofcode.com/) in Rust
- [LeetCode](https://leetcode.com/) - Solve in Rust

---

## Week-by-Week Overview

### Week 1: Fundamentals
Learn Rust basics, ownership, and control flow

### Week 2: Intermediate
Structs, enums, error handling, collections

### Week 3: Data Processing
File I/O, CSV/JSON parsing, traits

### Week 4: Performance & Integration
Arrow, parallel processing, PyO3, capstone project

---

## Getting Help

1. **Read the error message** - Rust errors are very helpful
2. **Check the lesson README** - Examples and explanations
3. **Look at the solution** - Compare your approach
4. **Search the Rust Book** - Comprehensive resource
5. **Ask the community** - Rust community is friendly!

---

## Ready to Start?

```bash
cd days/day-01-setup-cargo-hello-world
cargo run
```

**Let's learn Rust! 🦀**
