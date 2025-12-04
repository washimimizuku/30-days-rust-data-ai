// Day 25: Performance Optimization - Complete Solution

use std::collections::{HashMap, HashSet};

fn main() {
    println!("🦀 Day 25: Performance Optimization - Complete Solution\n");
    
    println!("📝 Exercise 1: Memory Pre-allocation");
    let vec = build_vector_optimized(1000);
    println!("  ✓ Built vector with {} elements (pre-allocated)", vec.len());
    
    println!("\n📝 Exercise 2: Iterator Optimization");
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let processed = process_numbers(&data);
    println!("  ✓ Processed {} numbers: {:?}", processed.len(), processed);
    
    println!("\n📝 Exercise 3: String Building");
    let items = vec!["Header", "Data 1", "Data 2", "Footer"];
    let report = build_report(&items);
    println!("  ✓ Built report with {} characters", report.len());
    
    println!("\n📝 Exercise 4: Data Structure Selection");
    let data = vec![1, 2, 3, 2, 4, 3, 5, 1];
    let duplicates = find_duplicates(&data);
    println!("  ✓ Found duplicates: {:?}", duplicates);
    
    println!("\n📝 Exercise 5: Data Processing Pipeline");
    let data = vec![
        DataPoint { value: 10.0, label: "A".to_string() },
        DataPoint { value: -5.0, label: "B".to_string() },
        DataPoint { value: 20.0, label: "C".to_string() },
        DataPoint { value: 15.0, label: "D".to_string() },
    ];
    let processed = preprocess_data(data);
    println!("  ✓ Preprocessed {} data points", processed.len());
    println!("  ✓ Normalized values: {:?}", processed);
    
    println!("\n✅ All exercises complete!");
    
    // Performance comparison
    println!("\n🚀 Performance Tips:");
    println!("  • Pre-allocate vectors when size is known");
    println!("  • Use iterators for zero-cost abstractions");
    println!("  • Choose appropriate data structures (HashSet for lookups)");
    println!("  • Avoid unnecessary cloning");
    println!("  • Use --release builds for production");
}

// Exercise 1: Memory Pre-allocation (8 min)
// Optimized version with capacity pre-allocation
fn build_vector_optimized(n: usize) -> Vec<i32> {
    let mut result = Vec::with_capacity(n); // Pre-allocate exact capacity
    for i in 0..n {
        result.push(i as i32);
    }
    result
}

// Alternative: Even more optimized using collect
fn build_vector_iterator(n: usize) -> Vec<i32> {
    (0..n as i32).collect()
}

// Exercise 2: Iterator Optimization (8 min)
// Optimized using iterator chain
fn process_numbers(data: &[i32]) -> Vec<i32> {
    data.iter()
        .filter(|&&num| num % 2 == 0)
        .map(|&num| num * num)
        .collect()
}

// Exercise 3: String Building (8 min)
// Optimized with capacity estimation
fn build_report(items: &[&str]) -> String {
    // Estimate capacity: sum of all string lengths + newlines
    let capacity = items.iter().map(|s| s.len() + 1).sum();
    let mut report = String::with_capacity(capacity);
    
    for item in items {
        report.push_str(item);
        report.push('\n');
    }
    report
}

// Alternative: Using join (even cleaner)
fn build_report_join(items: &[&str]) -> String {
    items.join("\n") + "\n"
}

// Exercise 4: Data Structure Selection (8 min)
// Efficient duplicate detection using HashSet
fn find_duplicates(data: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut duplicates = HashSet::new();
    
    for &item in data {
        if !seen.insert(item) {
            duplicates.insert(item);
        }
    }
    
    duplicates.into_iter().collect()
}

// Alternative: Using HashMap to count occurrences
fn find_duplicates_with_counts(data: &[i32]) -> HashMap<i32, usize> {
    let mut counts = HashMap::new();
    
    for &item in data {
        *counts.entry(item).or_insert(0) += 1;
    }
    
    counts.into_iter()
        .filter(|(_, count)| *count > 1)
        .collect()
}

// Exercise 5: Data Processing Pipeline (8 min)
// Optimized data preprocessing for AI/ML
#[derive(Debug, Clone)]
struct DataPoint {
    value: f64,
    label: String,
}

fn preprocess_data(data: Vec<DataPoint>) -> Vec<f64> {
    // Filter positive values
    let positive: Vec<f64> = data.iter()
        .map(|dp| dp.value)
        .filter(|&v| v > 0.0)
        .collect();
    
    // Find min and max for normalization
    if positive.is_empty() {
        return Vec::new();
    }
    
    let min = positive.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = positive.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = max - min;
    
    // Normalize to 0-1 range
    if range == 0.0 {
        return vec![0.5; positive.len()];
    }
    
    positive.iter()
        .map(|&v| (v - min) / range)
        .collect()
}

// Advanced: Streaming pipeline with iterator
fn preprocess_data_streaming(data: impl Iterator<Item = DataPoint>) -> Vec<f64> {
    let positive: Vec<f64> = data
        .map(|dp| dp.value)
        .filter(|&v| v > 0.0)
        .collect();
    
    if positive.is_empty() {
        return Vec::new();
    }
    
    let min = positive.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = positive.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let range = max - min;
    
    if range == 0.0 {
        return vec![0.5; positive.len()];
    }
    
    positive.iter()
        .map(|&v| (v - min) / range)
        .collect()
}

// Bonus: Batch processing for large datasets
fn process_in_batches<T, F>(data: Vec<T>, batch_size: usize, mut process: F) -> Vec<T>
where
    F: FnMut(&[T]) -> Vec<T>,
{
    data.chunks(batch_size)
        .flat_map(|chunk| process(chunk))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_vector_optimized() {
        let vec = build_vector_optimized(100);
        assert_eq!(vec.len(), 100);
        assert_eq!(vec[0], 0);
        assert_eq!(vec[99], 99);
    }

    #[test]
    fn test_build_vector_iterator() {
        let vec = build_vector_iterator(50);
        assert_eq!(vec.len(), 50);
        assert_eq!(vec[0], 0);
        assert_eq!(vec[49], 49);
    }

    #[test]
    fn test_process_numbers() {
        let data = vec![1, 2, 3, 4, 5, 6];
        let result = process_numbers(&data);
        assert_eq!(result, vec![4, 16, 36]);
    }

    #[test]
    fn test_process_numbers_empty() {
        let data = vec![];
        let result = process_numbers(&data);
        assert_eq!(result, vec![]);
    }

    #[test]
    fn test_build_report() {
        let items = vec!["Line 1", "Line 2", "Line 3"];
        let report = build_report(&items);
        assert!(report.contains("Line 1"));
        assert!(report.contains("Line 2"));
        assert!(report.contains("Line 3"));
    }

    #[test]
    fn test_build_report_join() {
        let items = vec!["A", "B", "C"];
        let report = build_report_join(&items);
        assert_eq!(report, "A\nB\nC\n");
    }

    #[test]
    fn test_find_duplicates() {
        let data = vec![1, 2, 3, 2, 4, 3, 5, 1];
        let mut duplicates = find_duplicates(&data);
        duplicates.sort();
        assert_eq!(duplicates, vec![1, 2, 3]);
    }

    #[test]
    fn test_find_duplicates_none() {
        let data = vec![1, 2, 3, 4, 5];
        let duplicates = find_duplicates(&data);
        assert_eq!(duplicates.len(), 0);
    }

    #[test]
    fn test_preprocess_data() {
        let data = vec![
            DataPoint { value: 10.0, label: "A".to_string() },
            DataPoint { value: -5.0, label: "B".to_string() },
            DataPoint { value: 20.0, label: "C".to_string() },
            DataPoint { value: 15.0, label: "D".to_string() },
        ];
        
        let result = preprocess_data(data);
        assert_eq!(result.len(), 3); // Only positive values
        
        // Check normalization (values should be between 0 and 1)
        for &val in &result {
            assert!(val >= 0.0 && val <= 1.0);
        }
        
        // Check specific normalized values
        assert!((result[0] - 0.0).abs() < 0.001); // 10 -> 0
        assert!((result[1] - 1.0).abs() < 0.001); // 20 -> 1
        assert!((result[2] - 0.5).abs() < 0.001); // 15 -> 0.5
    }

    #[test]
    fn test_preprocess_data_empty() {
        let data = vec![];
        let result = preprocess_data(data);
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_preprocess_data_all_negative() {
        let data = vec![
            DataPoint { value: -10.0, label: "A".to_string() },
            DataPoint { value: -5.0, label: "B".to_string() },
        ];
        let result = preprocess_data(data);
        assert_eq!(result.len(), 0);
    }
}
