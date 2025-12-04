# Day 28 Quiz: PyO3 - Building Python Modules

## Questions

### 1. What attribute is used to create a Python class in Rust?
   - A) `#[pyfunction]`
   - B) `#[pyclass]`
   - C) `#[python_class]`
   - D) `#[class]`

### 2. How do you create properties that can be accessed from Python?
   - A) Use `pub` keyword
   - B) Use `#[property]`
   - C) Use `#[pyo3(get, set)]` on struct fields
   - D) Properties are automatic

### 3. What attribute is used to define methods for a Python class?
   - A) `#[methods]`
   - B) `#[pymethods]`
   - C) `#[impl]`
   - D) `#[python_methods]`

### 4. How do you implement Python magic methods like `__repr__`?
   - A) Use `#[magic]` attribute
   - B) Define methods with exact Python magic method names in `#[pymethods]` block
   - C) They are automatically generated
   - D) Use `#[repr]` attribute

### 5. What's the difference between a function and a class in PyO3?
   - A) No difference, they're the same
   - B) Functions use `#[pyfunction]` (standalone), classes use `#[pyclass]` (can maintain state)
   - C) Classes are faster
   - D) Functions cannot return values

---

## Answers

1. **B** - `#[pyclass]` marks a Rust struct as a Python class, generating necessary bindings
2. **C** - Use `#[pyo3(get, set)]` on struct fields. `get` for reading, `set` for modifying
3. **B** - `#[pymethods]` on impl block defines methods available in Python. `#[new]` creates constructor
4. **B** - Define methods with exact Python magic method names (like `__repr__`, `__str__`) in `#[pymethods]` block
5. **B** - Functions use `#[pyfunction]` and are standalone. Classes use `#[pyclass]` with `#[pymethods]` and maintain state

---

## Score Yourself

- **5/5**: Excellent! You understand PyO3 classes. Move to Day 29.
- **3-4/5**: Good! Review the concepts you missed in README.md.
- **0-2/5**: Review today's lesson and try the exercises again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 29 - Memory Management and Lifetimes
- ⚠️ If you scored 0-3: Review `README.md` and complete exercises again
