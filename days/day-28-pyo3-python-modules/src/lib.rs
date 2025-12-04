/*
Day 28: PyO3 - Building Python Modules - Exercises
Learn to create Python classes and complete modules in Rust

To build and test:
1. maturin develop
2. python test_module.py
*/

use pyo3::prelude::*;

// Exercise 1: Create a Simple Class (8 min)
// TODO: Create a Counter class with a count field
// #[pyclass]
// struct Counter {
//     #[pyo3(get, set)]
//     count: i32,
// }
//
// #[pymethods]
// impl Counter {
//     #[new]
//     fn new() -> Self {
//         Counter { count: 0 }
//     }
//     
//     fn increment(&mut self) {
//         self.count += 1;
//     }
// }

// Exercise 2: Add Methods (8 min)
// TODO: Add these methods to Counter:
// - reset() -> sets count to 0
// - get_value() -> returns current count
// - add(n: i32) -> adds n to count

// Exercise 3: Add Properties and __repr__ (8 min)
// TODO: Create a Point class with x, y coordinates
// #[pyclass]
// struct Point {
//     #[pyo3(get, set)]
//     x: f64,
//     #[pyo3(get, set)]
//     y: f64,
// }
//
// #[pymethods]
// impl Point {
//     #[new]
//     fn new(x: f64, y: f64) -> Self {
//         Point { x, y }
//     }
//     
//     fn distance_from_origin(&self) -> f64 {
//         (self.x * self.x + self.y * self.y).sqrt()
//     }
//     
//     fn __repr__(&self) -> String {
//         format!("Point({}, {})", self.x, self.y)
//     }
// }

// Exercise 4: Class with Multiple Methods (8 min)
// TODO: Create a Temperature class
// #[pyclass]
// struct Temperature {
//     celsius: f64,
// }
//
// #[pymethods]
// impl Temperature {
//     #[new]
//     fn new(celsius: f64) -> Self {
//         Temperature { celsius }
//     }
//     
//     fn to_fahrenheit(&self) -> f64 {
//         self.celsius * 9.0 / 5.0 + 32.0
//     }
//     
//     fn to_kelvin(&self) -> f64 {
//         self.celsius + 273.15
//     }
// }

// Exercise 5: Data for AI - DataProcessor Class (8 min)
// TODO: Create a DataProcessor class that stores and processes numbers
// #[pyclass]
// struct DataProcessor {
//     #[pyo3(get)]
//     data: Vec<f64>,
// }
//
// #[pymethods]
// impl DataProcessor {
//     #[new]
//     fn new() -> Self {
//         DataProcessor { data: Vec::new() }
//     }
//     
//     fn add(&mut self, value: f64) {
//         self.data.push(value);
//     }
//     
//     fn mean(&self) -> Option<f64> {
//         if self.data.is_empty() {
//             None
//         } else {
//             Some(self.data.iter().sum::<f64>() / self.data.len() as f64)
//         }
//     }
//     
//     fn count(&self) -> usize {
//         self.data.len()
//     }
// }

// Module definition
#[pymodule]
fn day_28(_py: Python, m: &PyModule) -> PyResult<()> {
    // TODO: Add your classes here
    // m.add_class::<Counter>()?;
    // m.add_class::<Point>()?;
    // m.add_class::<Temperature>()?;
    // m.add_class::<DataProcessor>()?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: Add tests for your classes
}
