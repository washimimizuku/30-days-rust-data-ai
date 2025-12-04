/*
Day 27: PyO3 - Python Bindings Basics - Solution
Complete implementation of Python bindings in Rust

To use this solution:
1. Rename this file to lib.rs (backup the original first)
2. Run: maturin develop
3. Test in Python:
   import day_27
   print(day_27.multiply(5, 3))
   print(day_27.greet("Alice"))
*/

use pyo3::prelude::*;
use pyo3::exceptions::PyValueError;

// Exercise 1: Simple Functions
#[pyfunction]
fn multiply(a: f64, b: f64) -> f64 {
    a * b
}

#[pyfunction]
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Rust + Python!", name)
}

#[pyfunction]
fn add(a: i64, b: i64) -> i64 {
    a + b
}

// Exercise 2: Working with Lists
#[pyfunction]
fn sum_list(numbers: Vec<i64>) -> i64 {
    numbers.iter().sum()
}

#[pyfunction]
fn filter_positive(numbers: Vec<i64>) -> Vec<i64> {
    numbers.into_iter().filter(|&x| x > 0).collect()
}

#[pyfunction]
fn filter_range(numbers: Vec<i64>, min: i64, max: i64) -> Vec<i64> {
    numbers.into_iter().filter(|&x| x >= min && x <= max).collect()
}

// Exercise 3: Return Multiple Values (Tuples)
#[pyfunction]
fn stats(numbers: Vec<f64>) -> PyResult<(f64, f64, f64)> {
    if numbers.is_empty() {
        return Err(PyValueError::new_err("Cannot calculate stats of empty list"));
    }
    
    let sum: f64 = numbers.iter().sum();
    let mean = sum / numbers.len() as f64;
    let max = numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    Ok((sum, mean, max))
}

#[pyfunction]
fn min_max(numbers: Vec<f64>) -> PyResult<(f64, f64)> {
    if numbers.is_empty() {
        return Err(PyValueError::new_err("Cannot find min/max of empty list"));
    }
    
    let min = numbers.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = numbers.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    Ok((min, max))
}

// Exercise 4: Error Handling
#[pyfunction]
fn divide(a: f64, b: f64) -> PyResult<f64> {
    if b == 0.0 {
        Err(PyValueError::new_err("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

#[pyfunction]
fn safe_sqrt(x: f64) -> PyResult<f64> {
    if x < 0.0 {
        Err(PyValueError::new_err("Cannot take square root of negative number"))
    } else {
        Ok(x.sqrt())
    }
}

// Exercise 5: Data for AI - Process Sales Data
#[pyfunction]
fn process_sales(amounts: Vec<f64>, tax_rate: f64) -> Vec<f64> {
    amounts.iter().map(|&amount| amount * (1.0 + tax_rate)).collect()
}

#[pyfunction]
fn calculate_revenue(amounts: Vec<f64>, quantities: Vec<i32>) -> PyResult<f64> {
    if amounts.len() != quantities.len() {
        return Err(PyValueError::new_err(
            "Amounts and quantities must have same length"
        ));
    }
    
    let revenue: f64 = amounts
        .iter()
        .zip(quantities.iter())
        .map(|(&amount, &qty)| amount * qty as f64)
        .sum();
    
    Ok(revenue)
}

#[pyfunction]
fn apply_discount(amounts: Vec<f64>, discount_percent: f64) -> PyResult<Vec<f64>> {
    if discount_percent < 0.0 || discount_percent > 100.0 {
        return Err(PyValueError::new_err("Discount must be between 0 and 100"));
    }
    
    let multiplier = 1.0 - (discount_percent / 100.0);
    Ok(amounts.iter().map(|&amount| amount * multiplier).collect())
}

// Bonus: Working with structs
#[pyclass]
struct DataPoint {
    #[pyo3(get, set)]
    x: f64,
    #[pyo3(get, set)]
    y: f64,
}

#[pymethods]
impl DataPoint {
    #[new]
    fn new(x: f64, y: f64) -> Self {
        DataPoint { x, y }
    }
    
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    
    fn __repr__(&self) -> String {
        format!("DataPoint(x={}, y={})", self.x, self.y)
    }
}

// Bonus: Performance comparison function
#[pyfunction]
fn sum_of_squares(n: i64) -> i64 {
    (0..n).map(|i| i * i).sum()
}

// Module definition
#[pymodule]
fn day_27(_py: Python, m: &PyModule) -> PyResult<()> {
    // Exercise 1
    m.add_function(wrap_pyfunction!(add, m)?)?;
    m.add_function(wrap_pyfunction!(multiply, m)?)?;
    m.add_function(wrap_pyfunction!(greet, m)?)?;
    
    // Exercise 2
    m.add_function(wrap_pyfunction!(sum_list, m)?)?;
    m.add_function(wrap_pyfunction!(filter_positive, m)?)?;
    m.add_function(wrap_pyfunction!(filter_range, m)?)?;
    
    // Exercise 3
    m.add_function(wrap_pyfunction!(stats, m)?)?;
    m.add_function(wrap_pyfunction!(min_max, m)?)?;
    
    // Exercise 4
    m.add_function(wrap_pyfunction!(divide, m)?)?;
    m.add_function(wrap_pyfunction!(safe_sqrt, m)?)?;
    
    // Exercise 5
    m.add_function(wrap_pyfunction!(process_sales, m)?)?;
    m.add_function(wrap_pyfunction!(calculate_revenue, m)?)?;
    m.add_function(wrap_pyfunction!(apply_discount, m)?)?;
    
    // Bonus
    m.add_class::<DataPoint>()?;
    m.add_function(wrap_pyfunction!(sum_of_squares, m)?)?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_multiply() {
        assert_eq!(multiply(2.5, 4.0), 10.0);
    }

    #[test]
    fn test_sum_list() {
        assert_eq!(sum_list(vec![1, 2, 3, 4, 5]), 15);
    }

    #[test]
    fn test_filter_positive() {
        let result = filter_positive(vec![-2, -1, 0, 1, 2]);
        assert_eq!(result, vec![1, 2]);
    }

    #[test]
    fn test_stats() {
        let result = stats(vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
        assert_eq!(result.0, 15.0); // sum
        assert_eq!(result.1, 3.0);  // mean
        assert_eq!(result.2, 5.0);  // max
    }

    #[test]
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0).unwrap(), 5.0);
        assert!(divide(10.0, 0.0).is_err());
    }

    #[test]
    fn test_process_sales() {
        let result = process_sales(vec![100.0, 200.0], 0.1);
        assert_eq!(result, vec![110.0, 220.0]);
    }

    #[test]
    fn test_calculate_revenue() {
        let result = calculate_revenue(vec![10.0, 20.0], vec![2, 3]).unwrap();
        assert_eq!(result, 80.0); // (10*2) + (20*3)
    }

    #[test]
    fn test_data_point() {
        let point = DataPoint::new(3.0, 4.0);
        assert_eq!(point.distance_from_origin(), 5.0);
    }
}
