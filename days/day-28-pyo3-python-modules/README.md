# Day 28: PyO3 - Building Python Modules

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Build complete Python packages with Rust
- Work with Python classes using `#[pyclass]`
- Handle complex data structures
- Create production-ready Python modules
- Package and distribute your modules
- Integrate with existing Python ecosystems

---

## Theory

### Building Complete Python Modules

Yesterday you learned PyO3 basics. Today, you'll build production-ready Python modules with:
- Classes and methods
- Properties and attributes
- Module organization
- Documentation
- Packaging with maturin

### Python Classes in Rust

```rust
use pyo3::prelude::*;

#[pyclass]
struct DataProcessor {
    #[pyo3(get, set)]
    name: String,
    data: Vec<f64>,
}

#[pymethods]
impl DataProcessor {
    #[new]
    fn new(name: String) -> Self {
        DataProcessor {
            name,
            data: Vec::new(),
        }
    }
    
    fn add_data(&mut self, value: f64) {
        self.data.push(value);
    }
    
    fn mean(&self) -> Option<f64> {
        if self.data.is_empty() {
            None
        } else {
            Some(self.data.iter().sum::<f64>() / self.data.len() as f64)
        }
    }
    
    fn __repr__(&self) -> String {
        format!("DataProcessor(name='{}', {} points)", self.name, self.data.len())
    }
}
```

Use in Python:
```python
from my_module import DataProcessor

processor = DataProcessor("sensor_1")
processor.add_data(10.5)
processor.add_data(20.3)
print(processor.mean())  # 15.4
print(processor)  # DataProcessor(name='sensor_1', 2 points)
```

### Module Organization

```rust
#[pymodule]
fn my_module(_py: Python, m: &PyModule) -> PyResult<()> {
    // Add functions
    m.add_function(wrap_pyfunction!(process_data, m)?)?;
    
    // Add classes
    m.add_class::<DataProcessor>()?;
    
    // Add submodules
    let submodule = PyModule::new(_py, "utils")?;
    submodule.add_function(wrap_pyfunction!(helper, m)?)?;
    m.add_submodule(submodule)?;
    
    Ok(())
}
```

### Packaging with Maturin

```toml
[package]
name = "my_data_module"
version = "0.1.0"
edition = "2021"

[lib]
name = "my_data_module"
crate-type = ["cdylib"]

[dependencies]
pyo3 = { version = "0.20", features = ["extension-module"] }
```

Build and publish:
```bash
# Development
maturin develop

# Build wheel
maturin build --release

# Publish to PyPI
maturin publish
```

---

## 💻 Exercises (40 min)

### Exercise 1: Create a DataPoint Class

Build a class representing a data point with x, y coordinates and metadata.

### Exercise 2: Create a Dataset Class

Build a class that manages multiple DataPoints with methods to:
- Add points
- Calculate statistics
- Filter points
- Export to dict/list

### Exercise 3: CSV Processor Module

Create a complete module that:
- Reads CSV files
- Processes data
- Writes results
- Handles errors

### Exercise 4: Integration with Pandas

Create functions that work with pandas DataFrames using PyO3.

### Exercise 5: Production Package

Build a complete, documented Python package ready for distribution.

---

## 🎯 Practice

Complete the exercises in `src/lib.rs`. Build with:

```bash
maturin develop
python test_module.py
```

---

## 🎯 Key Takeaways

- Use `#[pyclass]` for Python classes, `#[pymethods]` for methods
- `#[new]` creates the constructor (`__init__`)
- `#[pyo3(get, set)]` creates properties
- `__repr__`, `__str__` work like Python magic methods
- Maturin handles building and packaging
- Your Rust code becomes a normal Python package

---

## 📚 Resources

- [PyO3 Class Documentation](https://pyo3.rs/latest/class.html)
- [Maturin Guide](https://www.maturin.rs/)
- [PyO3 Examples](https://github.com/PyO3/pyo3/tree/main/examples)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Memory Management and Lifetimes - Deep dive into Rust's memory model for advanced scenarios.
