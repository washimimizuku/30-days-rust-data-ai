# Day 27 Quiz: PyO3 - Python Bindings Basics

## Questions

### 1. What is PyO3 used for?
   - A) Writing Python code in Rust syntax
   - B) Writing Python modules in Rust for high performance
   - C) Converting Python to Rust automatically
   - D) Debugging Python programs

### 2. What does the `#[pyfunction]` attribute do?
   - A) Makes a function run faster
   - B) Marks a Rust function to be exposed to Python
   - C) Converts Python functions to Rust
   - D) Creates a Python interpreter

### 3. How do you handle errors in PyO3 functions?
   - A) Use `panic!`
   - B) Return `Result<T, E>`
   - C) Return `PyResult<T>` and use `PyValueError::new_err()`
   - D) Errors are not supported

### 4. What tool is used to build PyO3 modules?
   - A) cargo build
   - B) pip install
   - C) maturin
   - D) rustc

### 5. What is the typical performance improvement when using Rust instead of Python?
   - A) 2x faster
   - B) Same speed
   - C) 10-100x faster for CPU-intensive operations
   - D) Slower but safer

---

## Answers

1. **B** - PyO3 allows writing Python modules in Rust for high-performance Python libraries
2. **B** - `#[pyfunction]` marks a Rust function to be exposed to Python, generating necessary bindings
3. **C** - Return `PyResult<T>` and use `Err(PyValueError::new_err("message"))`. PyO3 converts to Python exceptions
4. **C** - Maturin is the recommended tool. Use `maturin develop` to build and install locally
5. **C** - Typically 10-100x faster for CPU-intensive operations like numerical computations and data processing

---

## Score Yourself

- **5/5**: Excellent! You understand PyO3 basics. Move to Day 28.
- **3-4/5**: Good! Review the concepts you missed in README.md.
- **0-2/5**: Review today's lesson and try the exercises again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 28 - PyO3 Building Python Modules
- ⚠️ If you scored 0-3: Review `README.md` and complete exercises again
