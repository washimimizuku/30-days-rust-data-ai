// Day 7: Functions and Modules - Complete Solution
// This file contains complete implementations of all exercises

fn main() {
    println!("🦀 Day 7: Functions and Modules - Complete Solution\n");

    // Exercise 1: Basic Functions
    println!("📝 Exercise 1: Basic Functions");
    exercise_1();

    // Exercise 2: Multiple Return Values
    println!("\n📝 Exercise 2: Multiple Return Values");
    exercise_2();

    // Exercise 3: Expression-based Functions
    println!("\n📝 Exercise 3: Expression-based Functions");
    exercise_3();

    // Exercise 4: Modules for Organization
    println!("\n📝 Exercise 4: Modules for Organization");
    exercise_4();

    // Exercise 5: Data Processing Module (Data for AI)
    println!("\n📝 Exercise 5: Data Processing Module");
    exercise_5();

    println!("\n✅ All exercises complete!");
    println!("\n🎉 Congratulations! You've completed Week 1!");
}

// Exercise 1: Basic Functions (8 minutes)
// Create functions with different signatures
fn exercise_1() {
    let area = calculate_area(5.0, 3.0);
    println!("  Area of 5.0 x 3.0 = {}", area);
    
    let name = format_name("John", "Doe");
    println!("  Formatted name: {}", name);
}

fn calculate_area(width: f64, height: f64) -> f64 {
    width * height
}

fn format_name(first: &str, last: &str) -> String {
    format!("{}, {}", last, first)
}

// Exercise 2: Multiple Return Values (8 minutes)
// Use tuples to return multiple values
fn exercise_2() {
    let numbers = [1, 5, 3, 9, 2];
    let (min, max, mean) = stats(&numbers);
    
    println!("  Numbers: {:?}", numbers);
    println!("  Min: {}, Max: {}, Mean: {:.1}", min, max, mean);
}

fn stats(numbers: &[i32]) -> (i32, i32, f64) {
    let min = *numbers.iter().min().unwrap();
    let max = *numbers.iter().max().unwrap();
    let sum: i32 = numbers.iter().sum();
    let mean = sum as f64 / numbers.len() as f64;
    (min, max, mean)
}

// Exercise 3: Expression-based Functions (8 minutes)
// Write functions using expressions
fn exercise_3() {
    let ages = [10, 16, 30, 70];
    
    for age in ages {
        let category = categorize_age(age);
        println!("  Age {} is {}", age, category);
    }
}

fn categorize_age(age: u32) -> &'static str {
    if age < 13 {
        "child"
    } else if age < 20 {
        "teen"
    } else if age < 65 {
        "adult"
    } else {
        "senior"
    }
}

// Exercise 4: Modules for Organization (8 minutes)
// Organize related functions into modules
fn exercise_4() {
    let text = "Hello World";
    
    let upper = string_utils::to_uppercase(text);
    let lower = string_utils::to_lowercase(text);
    let reversed = string_utils::reverse(text);
    
    println!("  Original: {}", text);
    println!("  Uppercase: {}", upper);
    println!("  Lowercase: {}", lower);
    println!("  Reversed: {}", reversed);
}

mod string_utils {
    pub fn to_uppercase(s: &str) -> String {
        s.to_uppercase()
    }
    
    pub fn to_lowercase(s: &str) -> String {
        s.to_lowercase()
    }
    
    pub fn reverse(s: &str) -> String {
        s.chars().rev().collect()
    }
}

// Exercise 5: Data Processing Module (8 minutes)
// Data for AI: Build a data preprocessing module
fn exercise_5() {
    // Test normalization
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    let normalized = data_prep::normalize(&data);
    println!("  Original data: {:?}", data);
    println!("  Normalized: {:?}", normalized.iter().map(|v| format!("{:.2}", v)).collect::<Vec<_>>());
    
    // Test outlier removal
    let data_with_outliers = vec![1.0, 2.0, 3.0, 100.0, 4.0, 5.0];
    let cleaned = data_prep::remove_outliers(&data_with_outliers, 2.0);
    println!("\n  Data with outliers: {:?}", data_with_outliers);
    println!("  After removing outliers: {:?}", cleaned);
    
    // Test missing value filling
    let data_with_missing = vec![Some(1.0), None, Some(3.0), None, Some(5.0)];
    let filled = data_prep::fill_missing(&data_with_missing);
    println!("\n  Data with missing: {:?}", data_with_missing);
    println!("  After filling: {:?}", filled);
}

mod data_prep {
    pub fn normalize(values: &[f64]) -> Vec<f64> {
        let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
        let variance: f64 = values.iter()
            .map(|v| (v - mean).powi(2))
            .sum::<f64>() / values.len() as f64;
        let std_dev = variance.sqrt();
        
        if std_dev == 0.0 {
            return values.to_vec();
        }
        
        values.iter()
            .map(|v| (v - mean) / std_dev)
            .collect()
    }
    
    pub fn remove_outliers(values: &[f64], threshold: f64) -> Vec<f64> {
        let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
        let variance: f64 = values.iter()
            .map(|v| (v - mean).powi(2))
            .sum::<f64>() / values.len() as f64;
        let std_dev = variance.sqrt();
        
        if std_dev == 0.0 {
            return values.to_vec();
        }
        
        values.iter()
            .filter(|&&v| ((v - mean) / std_dev).abs() <= threshold)
            .copied()
            .collect()
    }
    
    pub fn fill_missing(values: &[Option<f64>]) -> Vec<f64> {
        let sum: f64 = values.iter()
            .filter_map(|&v| v)
            .sum();
        let count = values.iter().filter(|v| v.is_some()).count();
        
        if count == 0 {
            return vec![0.0; values.len()];
        }
        
        let mean = sum / count as f64;
        
        values.iter()
            .map(|&v| v.unwrap_or(mean))
            .collect()
    }
}

// ============================================================================
// Additional Examples: Advanced Function and Module Patterns
// ============================================================================

#[allow(dead_code)]
fn advanced_examples() {
    // Example 1: Higher-order functions
    higher_order_functions();
    
    // Example 2: Method-like functions
    method_like_functions();
    
    // Example 3: Nested modules
    nested_modules_example();
}

// Higher-order functions (functions that take functions as parameters)
fn higher_order_functions() {
    println!("\nHigher-order functions:");
    
    fn apply_operation(x: i32, y: i32, op: fn(i32, i32) -> i32) -> i32 {
        op(x, y)
    }
    
    fn add(a: i32, b: i32) -> i32 { a + b }
    fn multiply(a: i32, b: i32) -> i32 { a * b }
    
    println!("  5 + 3 = {}", apply_operation(5, 3, add));
    println!("  5 * 3 = {}", apply_operation(5, 3, multiply));
}

// Method-like functions (associated with a type)
fn method_like_functions() {
    println!("\nMethod-like functions:");
    
    struct Point {
        x: f64,
        y: f64,
    }
    
    impl Point {
        fn new(x: f64, y: f64) -> Point {
            Point { x, y }
        }
        
        fn distance_from_origin(&self) -> f64 {
            (self.x * self.x + self.y * self.y).sqrt()
        }
    }
    
    let p = Point::new(3.0, 4.0);
    println!("  Distance from origin: {:.2}", p.distance_from_origin());
}

// Nested modules
fn nested_modules_example() {
    println!("\nNested modules:");
    
    mod math {
        pub mod basic {
            pub fn add(a: i32, b: i32) -> i32 { a + b }
            pub fn sub(a: i32, b: i32) -> i32 { a - b }
        }
        
        pub mod advanced {
            pub fn power(base: i32, exp: u32) -> i32 {
                base.pow(exp)
            }
        }
    }
    
    println!("  5 + 3 = {}", math::basic::add(5, 3));
    println!("  2^8 = {}", math::advanced::power(2, 8));
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculate_area() {
        assert_eq!(calculate_area(5.0, 3.0), 15.0);
        assert_eq!(calculate_area(2.5, 4.0), 10.0);
    }

    #[test]
    fn test_format_name() {
        assert_eq!(format_name("John", "Doe"), "Doe, John");
        assert_eq!(format_name("Jane", "Smith"), "Smith, Jane");
    }

    #[test]
    fn test_stats() {
        let (min, max, mean) = stats(&[1, 5, 3, 9, 2]);
        assert_eq!(min, 1);
        assert_eq!(max, 9);
        assert_eq!(mean, 4.0);
    }

    #[test]
    fn test_categorize_age() {
        assert_eq!(categorize_age(10), "child");
        assert_eq!(categorize_age(16), "teen");
        assert_eq!(categorize_age(30), "adult");
        assert_eq!(categorize_age(70), "senior");
    }

    #[test]
    fn test_string_utils() {
        assert_eq!(string_utils::to_uppercase("hello"), "HELLO");
        assert_eq!(string_utils::to_lowercase("WORLD"), "world");
        assert_eq!(string_utils::reverse("abc"), "cba");
    }

    #[test]
    fn test_normalize() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let normalized = data_prep::normalize(&data);
        
        // Mean should be close to 0
        let mean: f64 = normalized.iter().sum::<f64>() / normalized.len() as f64;
        assert!((mean).abs() < 0.0001);
    }

    #[test]
    fn test_remove_outliers() {
        let data = vec![1.0, 2.0, 3.0, 100.0, 4.0, 5.0];
        let cleaned = data_prep::remove_outliers(&data, 2.0);
        
        // Should remove the outlier (100.0)
        assert!(!cleaned.contains(&100.0));
        assert!(cleaned.len() < data.len());
    }

    #[test]
    fn test_fill_missing() {
        let data = vec![Some(1.0), None, Some(3.0), None, Some(5.0)];
        let filled = data_prep::fill_missing(&data);
        
        assert_eq!(filled.len(), 5);
        assert!(filled.iter().all(|&v| !v.is_nan()));
    }
}
