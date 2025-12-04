# Day 27: PyO3 - Python Bindings Basics

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand what PyO3 is and why it's powerful
- Create Rust functions callable from Python
- Convert between Rust and Python types
- Build a simple Python module in Rust
- Understand the performance benefits
- Set up a PyO3 project

---

## Theory

### What is PyO3?

PyO3 is a Rust library that allows you to:
- Write Python modules in Rust
- Call Python from Rust
- Achieve 10-100x speedups for CPU-intensive tasks
- Keep Python's ease of use with Rust's performance

**Use cases:**
- Speed up Python data processing
- Create high-performance libraries
- Extend existing Python applications
- Build data engineering tools

### Why PyO3 for Data & AI?

Python is great for data science, but slow for:
- Large-scale data processing
- Numerical computations
- ETL pipelines
- Real-time processing

**Solution**: Write performance-critical parts in Rust, use from Python!

### Basic PyO3 Function

```rust
use pyo3::prelude::*;

#[pyfunction]
fn add(a: i64, b: i64) -> i64 {
    a + b
}

#[pymodule]
fn mymodule(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(add, m)?)?;
    Ok(())
}
```

Use in Python:
```python
import mymodule
result = mymodule.add(5, 3)  # Returns 8
```

### Type Conversions

PyO3 automatically converts between Rust and Python types:

| Rust Type | Python Type |
|-----------|-------------|
| `i32`, `i64` | `int` |
| `f32`, `f64` | `float` |
| `bool` | `bool` |
| `String`, `&str` | `str` |
| `Vec<T>` | `list` |
| `HashMap<K,V>` | `dict` |
| `Option<T>` | `None` or value |
| `Result<T,E>` | value or exception |

### Project Setup

```toml
[package]
name = "mymodule"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]

[dependencies]
pyo3 = { version = "0.20", features = ["extension-module"] }
```

Build and install:
```bash
pip install maturin
maturin develop
```

---

## 💻 Exercises (40 min)

### Exercise 1: Simple Functions (8 min)
Create `multiply` and `greet` functions with `#[pyfunction]`.

### Exercise 2: Working with Lists (8 min)
Create `sum_list` and `filter_positive` functions that work with Vec.

### Exercise 3: Return Multiple Values (8 min)
Create `stats` function that returns a tuple `(sum, mean, max)`.

### Exercise 4: Error Handling (8 min)
Create `divide` function with proper error handling using `PyResult`.

### Exercise 5: Data for AI - Apply Tax (8 min)
Create `apply_tax` function that processes sales amounts with a tax rate.

---

## 🎯 Practice

Complete the exercises in `src/lib.rs` (note: PyO3 uses lib.rs, not main.rs).

Build and test:
```bash
maturin develop
python -c "import day_27; print(day_27.add(5, 3))"
```

---

## 📊 Performance Example

Python (slow):
```python
def sum_squares(n):
    return sum(i * i for i in range(n))

# Takes ~5 seconds for n=100_000_000
```

Rust with PyO3 (fast):
```rust
#[pyfunction]
fn sum_squares(n: i64) -> i64 {
    (0..n).map(|i| i * i).sum()
}

# Takes ~0.1 seconds for n=100_000_000
# 50x faster!
```

---

## 🔧 Setup Instructions

1. Install maturin:
```bash
pip install maturin
```

2. Create PyO3 project:
```bash
maturin init
```

3. Develop (build and install locally):
```bash
maturin develop
```

4. Build wheel:
```bash
maturin build --release
```

---

## 📚 Resources

- [PyO3 Documentation](https://pyo3.rs/)
- [PyO3 Guide](https://pyo3.rs/latest/guide)
- [Maturin Documentation](https://www.maturin.rs/)
- [PyO3 Examples](https://github.com/PyO3/pyo3/tree/main/examples)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: PyO3 - Building Python Modules - Learn to create complete, production-ready Python packages in Rust.
