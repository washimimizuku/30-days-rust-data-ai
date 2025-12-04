# 🦀 30 Days of Rust for Data and AI

A focused 30-day program (1 hour/day) to learn Rust specifically for Data Engineering and AI projects, with emphasis on performance and Python integration.

## 🎯 Why Rust for Data and AI?

- **Performance**: 10-50x faster than Python for data processing
- **Memory Safety**: No segfaults, no data races
- **Concurrency**: Fearless parallel processing
- **Python Integration**: Build fast Python modules with PyO3
- **Growing Ecosystem**: Polars, Arrow, DataFusion

---

## 📚 What You'll Learn

### Week 1: Rust Fundamentals (Days 1-7)
- Setup, Cargo, and Hello World
- Variables and mutability
- Data types and operators
- **Ownership** - Rust's killer feature
- Borrowing and references
- Control flow
- Functions and modules

### Week 2: Intermediate Rust (Days 8-14)
- Structs and methods
- Enums and pattern matching
- **Mini Project**: File parser
- Error handling (Result, Option)
- Collections (Vec, HashMap)
- Iterators
- Closures

### Week 3: Data Processing (Days 15-21)
- File I/O
- CSV parsing with serde
- JSON parsing with serde_json
- String manipulation
- Traits and generics
- **Mini Project**: CSV processor
- Testing in Rust

### Week 4: Performance & Integration (Days 22-30)
- Cargo and dependencies
- Arrow and Parquet (arrow-rs)
- Parallel processing with rayon
- Performance optimization
- Benchmarking with criterion
- **PyO3**: Python bindings basics
- **PyO3**: Building Python modules
- Memory management and lifetimes
- **Capstone**: High-performance data transformer

---

## 🚀 Quick Start

### Prerequisites

- **Time**: 1 hour per day for 30 days
- **Experience**: Basic programming knowledge helpful
- **System**: macOS, Linux, or Windows

### Installation

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Verify installation
rustc --version
cargo --version

# Check setup
./tools/check_setup.sh
```

### Start Learning

```bash
# Day 1
cd days/day-01-setup-cargo-hello-world
cargo run

# Read the lesson
cat README.md

# Complete exercises in src/main.rs
# Check solution in src/solution.rs
# Take quiz in quiz.md
```

---

## 📁 Folder Structure

```
30-days-rust-data-ai/
├── README.md                    # This file
├── CURRICULUM.md                # Detailed curriculum
├── QUICKSTART.md                # Quick start guide
├── resources/
│   ├── SETUP.md                # Detailed setup instructions
│   └── cheatsheet.md           # Rust quick reference
├── tools/
│   └── check_setup.sh          # Verify installation
└── days/
    ├── day-01-setup-cargo-hello-world/
    │   ├── README.md           # Lesson (15 min)
    │   ├── Cargo.toml          # Project config
    │   ├── src/
    │   │   ├── main.rs         # Exercises (40 min)
    │   │   └── solution.rs     # Solutions
    │   └── quiz.md             # Quiz (5 min)
    ├── day-02-variables-mutability/
    ├── ...
    └── day-30-capstone-data-transformer/
```

---

## 💡 Daily Structure

Each day follows the same pattern:

1. **📖 Read** the lesson (15 min) - `README.md`
2. **💻 Code** exercises (40 min) - `src/main.rs`
3. **✅ Check** solution - `src/solution.rs`
4. **🧠 Quiz** (5 min) - `quiz.md`

**Total: 1 hour per day**

---

## 🎓 Learning Approach

### Hands-On Learning

Every day includes:
- Clear learning objectives
- Theory with examples
- Practical exercises
- Working solutions
- Knowledge quiz

### Compiler-Driven Development

The Rust compiler is your teacher:
- Detailed error messages
- Helpful suggestions
- Catches bugs at compile time
- Guides you to correct solutions

### Progressive Difficulty

- **Week 1**: Fundamentals and ownership
- **Week 2**: Intermediate concepts
- **Week 3**: Real-world data processing
- **Week 4**: Performance and Python integration

---

## 🛠️ Tools & Setup

### Required

- **Rust** (rustc, cargo) - Install via rustup
- **Text Editor** - VS Code recommended

### Recommended VS Code Extensions

- **rust-analyzer** - Language support
- **CodeLLDB** - Debugging
- **Even Better TOML** - Cargo.toml syntax
- **Error Lens** - Inline errors

### Optional Tools

- **cargo-watch** - Auto-rebuild on save
- **cargo-edit** - Manage dependencies
- **cargo-expand** - See macro expansions

```bash
# Install optional tools
cargo install cargo-watch cargo-edit cargo-expand
```

---

## 📊 Key Concepts

### Ownership (Days 4-5)

Rust's most unique feature - memory safety without garbage collection:

```rust
let s1 = String::from("hello");
let s2 = s1;  // s1 is moved to s2
// println!("{}", s1);  // ❌ Error!
println!("{}", s2);     // ✅ OK
```

### Error Handling (Day 11)

Explicit error handling with `Result` and `Option`:

```rust
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}
```

### Performance (Days 24-26)

Rust's zero-cost abstractions and parallel processing:

```rust
use rayon::prelude::*;

let sum: i32 = (1..1000000)
    .into_par_iter()
    .map(|x| x * 2)
    .sum();
```

### Python Integration (Days 27-28)

Build fast Python modules with PyO3:

```rust
use pyo3::prelude::*;

#[pyfunction]
fn process_data(data: Vec<f64>) -> f64 {
    data.iter().sum()
}
```

---

## 🎯 Projects

### Mini Projects

- **Day 10**: File Parser - Parse and process text files
- **Day 20**: CSV Processor - Read, transform, write CSV data

### Capstone Project (Day 30)

**High-Performance Data Transformer**
- Read large CSV/Parquet files
- Transform data in parallel
- Write to multiple formats
- Benchmark against Python
- Create Python bindings

---

## 📚 Resources

### Official Documentation

- [The Rust Book](https://doc.rust-lang.org/book/) - Comprehensive guide
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/) - Learn by doing
- [Cargo Book](https://doc.rust-lang.org/cargo/) - Package manager
- [Rustlings](https://github.com/rust-lang/rustlings) - Small exercises

### Data & AI Specific

- [Polars](https://pola.rs/) - Fast DataFrame library
- [Arrow](https://arrow.apache.org/rust/) - Columnar data format
- [PyO3](https://pyo3.rs/) - Python bindings
- [Rayon](https://github.com/rayon-rs/rayon) - Data parallelism

### Community

- [Rust Users Forum](https://users.rust-lang.org/)
- [r/rust](https://reddit.com/r/rust)
- [Rust Discord](https://discord.gg/rust-lang)

---

## 💪 Tips for Success

### 1. Embrace the Compiler

Don't fight it - learn from it. Error messages are detailed and helpful.

### 2. Practice Daily

Consistency beats intensity. 1 hour daily is better than 7 hours on Sunday.

### 3. Type Everything

Don't copy-paste. Typing helps muscle memory and understanding.

### 4. Read Error Messages

Rust errors often include the solution. Read them carefully.

### 5. Experiment

Use the [Rust Playground](https://play.rust-lang.org/) to test ideas quickly.

### 6. Join the Community

Rust community is welcoming. Ask questions, share progress.

---

## 🎓 After Completion

### Next Steps

1. **Build Projects** - Apply Rust to real problems
2. **Contribute to Open Source** - Polars, Arrow, etc.
3. **Optimize Python Code** - Rewrite bottlenecks in Rust
4. **Learn Advanced Topics** - Async, macros, unsafe

### Career Opportunities

- **Data Engineer** - High-performance pipelines
- **ML Engineer** - Fast inference systems
- **Systems Programmer** - Low-level optimization
- **Python Developer** - Build fast extensions

---

## 📈 Progress Tracking

Track your progress in `PROGRESS.md`:

- [ ] Week 1: Fundamentals (Days 1-7)
- [ ] Week 2: Intermediate (Days 8-14)
- [ ] Week 3: Data Processing (Days 15-21)
- [ ] Week 4: Performance & Integration (Days 22-30)

---

## 🤝 Contributing

Found an issue or want to improve a lesson?

1. Open an issue
2. Submit a pull request
3. Share feedback

---

## 📄 License

This curriculum is open source. See LICENSE file for details.

---

## 🚀 Ready to Start?

```bash
cd days/day-01-setup-cargo-hello-world
cargo run
```

**Let's learn Rust for Data and AI! 🦀**

---

**Created**: December 2025  
**Status**: ✅ Complete  
**Time to Complete**: 30 hours (1 hour/day)  
**Level**: Beginner to Intermediate
