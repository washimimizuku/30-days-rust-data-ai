// Day 25: Performance Optimization - Exercises

fn main() {
    println!("🦀 Day 25: Performance Optimization - Exercises\n");
    
    println!("📝 Exercise 1: Memory Pre-allocation");
    println!("TODO: Implement build_vector_optimized() with capacity pre-allocation\n");
    
    println!("📝 Exercise 2: Iterator Optimization");
    println!("TODO: Convert loop to iterator chain in process_numbers()\n");
    
    println!("📝 Exercise 3: String Building");
    println!("TODO: Optimize string concatenation in build_report()\n");
    
    println!("📝 Exercise 4: Data Structure Selection");
    println!("TODO: Implement efficient lookup structure in find_duplicates()\n");
    
    println!("📝 Exercise 5: Data Processing Pipeline");
    println!("TODO: Build optimized data preprocessing pipeline\n");
    
    println!("Run solution: cargo run --bin solution");
    println!("Run tests: cargo test");
}

// Exercise 1: Memory Pre-allocation (8 min)
// TODO: Optimize this function by pre-allocating the vector
fn build_vector_optimized(n: usize) -> Vec<i32> {
    let mut result = Vec::new(); // Hint: Use with_capacity()
    for i in 0..n {
        result.push(i as i32);
    }
    result
}

// Exercise 2: Iterator Optimization (8 min)
// TODO: Convert this to use iterator methods
fn process_numbers(data: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for &num in data {
        if num % 2 == 0 {
            result.push(num * num);
        }
    }
    result
}

// Exercise 3: String Building (8 min)
// TODO: Optimize string concatenation
fn build_report(items: &[&str]) -> String {
    let mut report = String::new(); // Hint: Consider capacity
    for item in items {
        report.push_str(item);
        report.push('\n');
    }
    report
}

// Exercise 4: Data Structure Selection (8 min)
// TODO: Find duplicates efficiently
fn find_duplicates(data: &[i32]) -> Vec<i32> {
    let mut duplicates = Vec::new();
    // Hint: Use HashSet for O(1) lookups
    duplicates
}

// Exercise 5: Data Processing Pipeline (8 min)
// TODO: Create an optimized pipeline for data preprocessing
struct DataPoint {
    value: f64,
    label: String,
}

fn preprocess_data(data: Vec<DataPoint>) -> Vec<f64> {
    // TODO: Filter, normalize, and extract values efficiently
    // Keep only positive values, normalize to 0-1 range
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_vector() {
        let vec = build_vector_optimized(100);
        assert_eq!(vec.len(), 100);
        assert_eq!(vec[0], 0);
        assert_eq!(vec[99], 99);
    }

    #[test]
    fn test_process_numbers() {
        let data = vec![1, 2, 3, 4, 5, 6];
        let result = process_numbers(&data);
        assert_eq!(result, vec![4, 16, 36]);
    }

    #[test]
    fn test_build_report() {
        let items = vec!["Line 1", "Line 2", "Line 3"];
        let report = build_report(&items);
        assert!(report.contains("Line 1"));
        assert!(report.contains("Line 2"));
    }
}
