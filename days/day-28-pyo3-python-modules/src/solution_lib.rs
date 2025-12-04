/*
Day 28: PyO3 - Building Python Modules - Solution
Complete implementation of Python classes in Rust
*/

use pyo3::prelude::*;

// Exercise 1 & 2: Counter class with methods
#[pyclass]
struct Counter {
    #[pyo3(get, set)]
    count: i32,
}

#[pymethods]
impl Counter {
    #[new]
    fn new() -> Self {
        Counter { count: 0 }
    }
    
    fn increment(&mut self) {
        self.count += 1;
    }
    
    fn reset(&mut self) {
        self.count = 0;
    }
    
    fn get_value(&self) -> i32 {
        self.count
    }
    
    fn add(&mut self, n: i32) {
        self.count += n;
    }
    
    fn __repr__(&self) -> String {
        format!("Counter(count={})", self.count)
    }
}

// Exercise 3: Point class with properties
#[pyclass]
struct Point {
    #[pyo3(get, set)]
    x: f64,
    #[pyo3(get, set)]
    y: f64,
}

#[pymethods]
impl Point {
    #[new]
    fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
    
    fn distance_from_origin(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
    
    fn distance_to(&self, other: &Point) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
    
    fn __repr__(&self) -> String {
        format!("Point({}, {})", self.x, self.y)
    }
    
    fn __str__(&self) -> String {
        format!("({}, {})", self.x, self.y)
    }
}

// Exercise 4: Temperature class
#[pyclass]
struct Temperature {
    celsius: f64,
}

#[pymethods]
impl Temperature {
    #[new]
    fn new(celsius: f64) -> Self {
        Temperature { celsius }
    }
    
    #[getter]
    fn celsius(&self) -> f64 {
        self.celsius
    }
    
    fn to_fahrenheit(&self) -> f64 {
        self.celsius * 9.0 / 5.0 + 32.0
    }
    
    fn to_kelvin(&self) -> f64 {
        self.celsius + 273.15
    }
    
    fn __repr__(&self) -> String {
        format!("Temperature({}°C)", self.celsius)
    }
}

// Exercise 5: DataProcessor class
#[pyclass]
struct DataProcessor {
    #[pyo3(get)]
    data: Vec<f64>,
}

#[pymethods]
impl DataProcessor {
    #[new]
    fn new() -> Self {
        DataProcessor { data: Vec::new() }
    }
    
    fn add(&mut self, value: f64) {
        self.data.push(value);
    }
    
    fn add_many(&mut self, values: Vec<f64>) {
        self.data.extend(values);
    }
    
    fn mean(&self) -> Option<f64> {
        if self.data.is_empty() {
            None
        } else {
            Some(self.data.iter().sum::<f64>() / self.data.len() as f64)
        }
    }
    
    fn count(&self) -> usize {
        self.data.len()
    }
    
    fn clear(&mut self) {
        self.data.clear();
    }
    
    fn min(&self) -> Option<f64> {
        self.data.iter().cloned().fold(None, |acc, x| {
            Some(acc.map_or(x, |a| a.min(x)))
        })
    }
    
    fn max(&self) -> Option<f64> {
        self.data.iter().cloned().fold(None, |acc, x| {
            Some(acc.map_or(x, |a| a.max(x)))
        })
    }
    
    fn __repr__(&self) -> String {
        format!("DataProcessor({} values)", self.data.len())
    }
    
    fn __len__(&self) -> usize {
        self.data.len()
    }
}

// Module definition
#[pymodule]
fn day_28(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<Counter>()?;
    m.add_class::<Point>()?;
    m.add_class::<Temperature>()?;
    m.add_class::<DataProcessor>()?;
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter() {
        let mut counter = Counter::new();
        assert_eq!(counter.count, 0);
        
        counter.increment();
        assert_eq!(counter.count, 1);
        
        counter.add(5);
        assert_eq!(counter.count, 6);
        
        counter.reset();
        assert_eq!(counter.count, 0);
    }

    #[test]
    fn test_point() {
        let point = Point::new(3.0, 4.0);
        assert_eq!(point.x, 3.0);
        assert_eq!(point.y, 4.0);
        assert_eq!(point.distance_from_origin(), 5.0);
        
        let other = Point::new(0.0, 0.0);
        assert_eq!(point.distance_to(&other), 5.0);
    }

    #[test]
    fn test_temperature() {
        let temp = Temperature::new(0.0);
        assert_eq!(temp.to_fahrenheit(), 32.0);
        assert_eq!(temp.to_kelvin(), 273.15);
        
        let temp2 = Temperature::new(100.0);
        assert_eq!(temp2.to_fahrenheit(), 212.0);
    }

    #[test]
    fn test_data_processor() {
        let mut processor = DataProcessor::new();
        assert_eq!(processor.count(), 0);
        assert_eq!(processor.mean(), None);
        
        processor.add(10.0);
        processor.add(20.0);
        processor.add(30.0);
        
        assert_eq!(processor.count(), 3);
        assert_eq!(processor.mean(), Some(20.0));
        assert_eq!(processor.min(), Some(10.0));
        assert_eq!(processor.max(), Some(30.0));
        
        processor.clear();
        assert_eq!(processor.count(), 0);
    }
}
