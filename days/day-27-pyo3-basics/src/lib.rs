/*
Day 27: PyO3 - Python Bindings Basics - Exercises
Build Python modules in Rust for high-performance data processing

To build and test:
1. Install maturin: pip install maturin
2. Build: maturin develop
3. Test: python -c "import day_27; print(day_27.add(5, 3))"
*/

use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;

// Exercise 1: Simple Functions
// TODO: Create a multiply function
// #[pyfunction]
// fn multiply(a: f64, b: f64) -> f64 {
//     a * b
// }

// TODO: Create a greet function
// #[pyfunction]
// fn greet(name: &str) -> String {
//     format!("Hello, {}!", name)
// }

// Exercise 2: Working with Lists
// TODO: Create a sum_list function
// #[pyfunction]
// fn sum_list(numbers: Vec<i64>) -> i64 {
//     numbers.iter().sum()
// }

// TODO: Create a filter_positive function
// #[pyfunction]
// fn filter_positive(numbers: Vec<i64>) -> Vec<i64> {
//     numbers.into_iter().filter(|&x| x > 0).collect()
// }

// Exercise 3: Return Multiple Values (Tuples)
// TODO: Create a stats function that returns (sum, mean, max)
// #[pyfunction]
// fn stats(numbers: Vec<f64>) -> PyResult<(f64, f64, f64)> {
//     if numbers.is_empty() {
//         return Err(PyValueError::new_err("Cannot calculate stats of empty list"));
//     }
//     let sum: f64 = numbers.iter().sum();
//     let mean = sum / numbers.len() as f64;
//     let max = numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
//     Ok((sum, mean, max))
// }

// Exercise 4: Error Handling
// TODO: Create a divide function with error handling
// #[pyfunction]
// fn divide(a: f64, b: f64) -> PyResult<f64> {
//     if b == 0.0 {
//         Err(PyValueError::new_err("Cannot divide by zero"))
//     } else {
//         Ok(a / b)
//     }
// }

// Exercise 5: Data for AI - Process Sales Data
// TODO: Create a function that applies tax to sales amounts
// #[pyfunction]
// fn apply_tax(amounts: Vec<f64>, tax_rate: f64) -> Vec<f64> {
//     amounts.iter().map(|&amount| amount * (1.0 + tax_rate)).collect()
// }
// Example: apply_tax([100.0, 200.0], 0.1) -> [110.0, 220.0]

// Example function (already implemented)
#[pyfunction]
fn add(a: i64, b: i64) -> i64 {
    a + b
}

// Module definition
#[pymodule]
fn day_27(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(add, m)?)?;
    
    // TODO: Add your functions here
    // m.add_function(wrap_pyfunction!(multiply, m)?)?;
    // m.add_function(wrap_pyfunction!(greet, m)?)?;
    // m.add_function(wrap_pyfunction!(sum_list, m)?)?;
    // m.add_function(wrap_pyfunction!(filter_positive, m)?)?;
    // m.add_function(wrap_pyfunction!(stats, m)?)?;
    // m.add_function(wrap_pyfunction!(divide, m)?)?;
    // m.add_function(wrap_pyfunction!(apply_tax, m)?)?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    // TODO: Add tests for your functions
}
