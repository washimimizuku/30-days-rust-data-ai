// Day 26: Benchmarking with Criterion - Exercises

fn main() {
    println!("🦀 Day 26: Benchmarking with Criterion - Exercises\n");
    
    println!("📝 Exercise 1: Basic Benchmark Setup");
    println!("TODO: Create a benchmark for sorting algorithms\n");
    
    println!("📝 Exercise 2: Compare Implementations");
    println!("TODO: Benchmark two different sum implementations\n");
    
    println!("📝 Exercise 3: Data Structure Benchmarks");
    println!("TODO: Compare Vec vs HashMap performance\n");
    
    println!("📝 Exercise 4: String Processing");
    println!("TODO: Benchmark string concatenation methods\n");
    
    println!("📝 Exercise 5: Data Processing Pipeline");
    println!("TODO: Benchmark data preprocessing for AI/ML\n");
    
    println!("Run solution: cargo run --bin solution");
    println!("Run benchmarks: cargo bench");
    println!("Note: Benchmarks are in benches/ directory");
}

// Exercise 1: Basic Benchmark Setup (8 min)
// TODO: Implement a function to benchmark
fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}

// Exercise 2: Compare Implementations (8 min)
// TODO: Implement two versions to compare
fn sum_loop(data: &[i32]) -> i32 {
    let mut sum = 0;
    for &item in data {
        sum += item;
    }
    sum
}

fn sum_iterator(data: &[i32]) -> i32 {
    data.iter().sum()
}

// Exercise 3: Data Structure Benchmarks (8 min)
// TODO: Implement lookup functions
fn vec_lookup(data: &[i32], target: i32) -> bool {
    data.contains(&target)
}

use std::collections::HashMap;

fn hashmap_lookup(data: &HashMap<i32, bool>, target: i32) -> bool {
    data.contains_key(&target)
}

// Exercise 4: String Processing (8 min)
// TODO: Implement different string building methods
fn concat_with_plus(strings: &[&str]) -> String {
    let mut result = String::new();
    for s in strings {
        result = result + s;
    }
    result
}

fn concat_with_push_str(strings: &[&str]) -> String {
    let mut result = String::new();
    for s in strings {
        result.push_str(s);
    }
    result
}

// Exercise 5: Data Processing Pipeline (8 min)
// TODO: Implement data preprocessing
fn preprocess_simple(data: &[f64]) -> Vec<f64> {
    data.iter()
        .filter(|&&x| x > 0.0)
        .map(|&x| x * 2.0)
        .collect()
}

fn preprocess_optimized(data: &[f64]) -> Vec<f64> {
    let mut result = Vec::with_capacity(data.len());
    for &x in data {
        if x > 0.0 {
            result.push(x * 2.0);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bubble_sort() {
        let mut arr = vec![3, 1, 4, 1, 5, 9, 2, 6];
        bubble_sort(&mut arr);
        assert_eq!(arr, vec![1, 1, 2, 3, 4, 5, 6, 9]);
    }

    #[test]
    fn test_sum_functions() {
        let data = vec![1, 2, 3, 4, 5];
        assert_eq!(sum_loop(&data), 15);
        assert_eq!(sum_iterator(&data), 15);
    }

    #[test]
    fn test_preprocess() {
        let data = vec![1.0, -2.0, 3.0, -4.0, 5.0];
        let result1 = preprocess_simple(&data);
        let result2 = preprocess_optimized(&data);
        assert_eq!(result1, result2);
        assert_eq!(result1, vec![2.0, 6.0, 10.0]);
    }
}
