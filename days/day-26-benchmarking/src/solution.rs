// Day 26: Benchmarking with Criterion - Complete Solution

use std::collections::HashMap;

fn main() {
    println!("🦀 Day 26: Benchmarking with Criterion - Complete Solution\n");
    
    println!("📝 Exercise 1: Basic Benchmark Setup");
    let mut arr = vec![5, 2, 8, 1, 9];
    bubble_sort(&mut arr);
    println!("  ✓ Sorted array: {:?}", arr);
    
    println!("\n📝 Exercise 2: Compare Implementations");
    let data: Vec<i32> = (1..=100).collect();
    let sum1 = sum_loop(&data);
    let sum2 = sum_iterator(&data);
    println!("  ✓ Sum (loop): {}", sum1);
    println!("  ✓ Sum (iterator): {}", sum2);
    
    println!("\n📝 Exercise 3: Data Structure Benchmarks");
    let vec_data: Vec<i32> = (1..=1000).collect();
    let mut map_data = HashMap::new();
    for i in 1..=1000 {
        map_data.insert(i, true);
    }
    println!("  ✓ Vec lookup: {}", vec_lookup(&vec_data, 500));
    println!("  ✓ HashMap lookup: {}", hashmap_lookup(&map_data, 500));
    
    println!("\n📝 Exercise 4: String Processing");
    let strings = vec!["Hello", " ", "World", "!"];
    let result1 = concat_with_push_str(&strings);
    let result2 = concat_with_format(&strings);
    println!("  ✓ Concatenated (push_str): {}", result1);
    println!("  ✓ Concatenated (format): {}", result2);
    
    println!("\n📝 Exercise 5: Data Processing Pipeline");
    let data: Vec<f64> = vec![1.0, -2.0, 3.0, -4.0, 5.0, 6.0];
    let result1 = preprocess_simple(&data);
    let result2 = preprocess_optimized(&data);
    println!("  ✓ Preprocessed (simple): {:?}", result1);
    println!("  ✓ Preprocessed (optimized): {:?}", result2);
    
    println!("\n✅ All exercises complete!");
    println!("\n🔬 Benchmarking Tips:");
    println!("  • Run benchmarks with: cargo bench");
    println!("  • Benchmarks are in benches/ directory");
    println!("  • Always use --release mode");
    println!("  • Use black_box() to prevent over-optimization");
    println!("  • Compare multiple implementations");
}

// Exercise 1: Basic Benchmark Setup (8 min)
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

fn quick_sort(arr: &mut [i32]) {
    if arr.len() <= 1 {
        return;
    }
    
    let pivot = arr.len() / 2;
    arr.swap(pivot, arr.len() - 1);
    
    let mut i = 0;
    for j in 0..arr.len() - 1 {
        if arr[j] < arr[arr.len() - 1] {
            arr.swap(i, j);
            i += 1;
        }
    }
    
    arr.swap(i, arr.len() - 1);
    
    let (left, right) = arr.split_at_mut(i);
    quick_sort(left);
    if right.len() > 1 {
        quick_sort(&mut right[1..]);
    }
}

// Exercise 2: Compare Implementations (8 min)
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

fn sum_fold(data: &[i32]) -> i32 {
    data.iter().fold(0, |acc, &x| acc + x)
}

// Exercise 3: Data Structure Benchmarks (8 min)
fn vec_lookup(data: &[i32], target: i32) -> bool {
    data.contains(&target)
}

fn vec_binary_search(data: &[i32], target: i32) -> bool {
    data.binary_search(&target).is_ok()
}

fn hashmap_lookup(data: &HashMap<i32, bool>, target: i32) -> bool {
    data.contains_key(&target)
}

// Exercise 4: String Processing (8 min)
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

fn concat_with_capacity(strings: &[&str]) -> String {
    let capacity: usize = strings.iter().map(|s| s.len()).sum();
    let mut result = String::with_capacity(capacity);
    for s in strings {
        result.push_str(s);
    }
    result
}

fn concat_with_format(strings: &[&str]) -> String {
    strings.join("")
}

// Exercise 5: Data Processing Pipeline (8 min)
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

fn preprocess_parallel(data: &[f64]) -> Vec<f64> {
    // Note: This would use rayon in a real implementation
    // For now, just use the optimized version
    preprocess_optimized(data)
}

// Bonus: Create benchmark functions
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
    fn test_quick_sort() {
        let mut arr = vec![3, 1, 4, 1, 5, 9, 2, 6];
        quick_sort(&mut arr);
        assert_eq!(arr, vec![1, 1, 2, 3, 4, 5, 6, 9]);
    }

    #[test]
    fn test_sum_functions() {
        let data = vec![1, 2, 3, 4, 5];
        assert_eq!(sum_loop(&data), 15);
        assert_eq!(sum_iterator(&data), 15);
        assert_eq!(sum_fold(&data), 15);
    }

    #[test]
    fn test_vec_lookup() {
        let data = vec![1, 2, 3, 4, 5];
        assert!(vec_lookup(&data, 3));
        assert!(!vec_lookup(&data, 10));
    }

    #[test]
    fn test_vec_binary_search() {
        let data = vec![1, 2, 3, 4, 5];
        assert!(vec_binary_search(&data, 3));
        assert!(!vec_binary_search(&data, 10));
    }

    #[test]
    fn test_hashmap_lookup() {
        let mut data = HashMap::new();
        data.insert(1, true);
        data.insert(2, true);
        data.insert(3, true);
        assert!(hashmap_lookup(&data, 2));
        assert!(!hashmap_lookup(&data, 10));
    }

    #[test]
    fn test_string_concat() {
        let strings = vec!["Hello", " ", "World"];
        assert_eq!(concat_with_plus(&strings), "Hello World");
        assert_eq!(concat_with_push_str(&strings), "Hello World");
        assert_eq!(concat_with_capacity(&strings), "Hello World");
        assert_eq!(concat_with_format(&strings), "Hello World");
    }

    #[test]
    fn test_preprocess() {
        let data = vec![1.0, -2.0, 3.0, -4.0, 5.0];
        let result1 = preprocess_simple(&data);
        let result2 = preprocess_optimized(&data);
        let result3 = preprocess_parallel(&data);
        
        assert_eq!(result1, vec![2.0, 6.0, 10.0]);
        assert_eq!(result2, vec![2.0, 6.0, 10.0]);
        assert_eq!(result3, vec![2.0, 6.0, 10.0]);
    }

    #[test]
    fn test_preprocess_empty() {
        let data = vec![];
        assert_eq!(preprocess_simple(&data), vec![]);
        assert_eq!(preprocess_optimized(&data), vec![]);
    }

    #[test]
    fn test_preprocess_all_negative() {
        let data = vec![-1.0, -2.0, -3.0];
        assert_eq!(preprocess_simple(&data), vec![]);
        assert_eq!(preprocess_optimized(&data), vec![]);
    }
}
