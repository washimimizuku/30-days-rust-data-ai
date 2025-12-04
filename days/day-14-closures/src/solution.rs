// Day 14: Closures - Complete Solution

fn main() {
    println!("🦀 Day 14: Closures - Complete Solution\n");

    println!("📝 Exercise 1: Basic Closures");
    exercise_1();

    println!("\n📝 Exercise 2: Capturing Environment");
    exercise_2();

    println!("\n📝 Exercise 3: Closures with Iterators");
    exercise_3();

    println!("\n📝 Exercise 4: Higher-Order Functions");
    exercise_4();

    println!("\n📝 Exercise 5: Data Processing Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Basic Closures
fn exercise_1() {
    // Closure that squares a number
    let square = |x: i32| x * x;
    println!("  square(5) = {}", square(5));
    
    // Closure that checks if number is even
    let is_even = |x: i32| x % 2 == 0;
    println!("  is_even(4) = {}", is_even(4));
    println!("  is_even(5) = {}", is_even(5));
    
    // Closure that formats a string with prefix
    let add_prefix = |s: &str| format!("Data: {}", s);
    println!("  add_prefix('test') = {}", add_prefix("test"));
}

// Exercise 2: Capturing Environment
fn exercise_2() {
    // Closure that uses a captured variable
    let multiplier = 3;
    let multiply = |x| x * multiplier;
    println!("  multiply(5) with multiplier={} = {}", multiplier, multiply(5));
    
    // Closure that modifies a captured variable
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        counter
    };
    
    println!("  Counter increments:");
    println!("    {}", increment());
    println!("    {}", increment());
    println!("    {}", increment());
    println!("  Final counter: {}", counter);
}

// Exercise 3: Closures with Iterators
fn exercise_3() {
    let numbers = [1, 2, 3, 4, 5, 6];
    let threshold = 3;
    
    let result = filter_and_transform(&numbers, threshold);
    println!("  Numbers: {:?}", numbers);
    println!("  Threshold: {}", threshold);
    println!("  Result: {:?}", result);
}

fn filter_and_transform(numbers: &[i32], threshold: i32) -> Vec<i32> {
    numbers.iter()
        .filter(|&&x| x > threshold)
        .map(|x| x * x)
        .collect()
}

// Exercise 4: Higher-Order Functions
fn exercise_4() {
    let add_one = |x| x + 1;
    let double = |x| x * 2;
    
    println!("  apply_twice(5, add_one) = {}", apply_twice(5, add_one));
    println!("  apply_twice(5, double) = {}", apply_twice(5, double));
    
    // Inline closure
    let result = apply_twice(10, |x| x - 3);
    println!("  apply_twice(10, |x| x - 3) = {}", result);
}

fn apply_twice<F>(x: i32, f: F) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x))
}

// Exercise 5: Data Processing Pipeline
fn exercise_5() {
    let data = vec![1.0, 4.0, 9.0, 16.0, 25.0];
    
    println!("  Original data: {:?}", data);
    
    // Square root transformation
    let sqrt_data = process_dataset(&data, |x| x.sqrt());
    println!("  Square root: {:?}", sqrt_data);
    
    // Log transformation
    let log_data = process_dataset(&data, |x| x.ln());
    println!("  Natural log: {:?}", log_data.iter().map(|x| format!("{:.2}", x)).collect::<Vec<_>>());
    
    // Standardization
    let mean: f64 = data.iter().sum::<f64>() / data.len() as f64;
    let variance: f64 = data.iter()
        .map(|x| (x - mean).powi(2))
        .sum::<f64>() / data.len() as f64;
    let std_dev = variance.sqrt();
    
    let standardized = process_dataset(&data, |x| (x - mean) / std_dev);
    println!("  Standardized: {:?}", standardized.iter().map(|x| format!("{:.2}", x)).collect::<Vec<_>>());
}

fn process_dataset<F>(data: &[f64], transform: F) -> Vec<f64>
where
    F: Fn(f64) -> f64,
{
    data.iter().map(|&x| transform(x)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_and_transform() {
        let numbers = [1, 2, 3, 4, 5, 6];
        let result = filter_and_transform(&numbers, 3);
        assert_eq!(result, vec![16, 25, 36]);
    }

    #[test]
    fn test_apply_twice() {
        let add_one = |x| x + 1;
        assert_eq!(apply_twice(5, add_one), 7);
        
        let double = |x| x * 2;
        assert_eq!(apply_twice(5, double), 20);
    }

    #[test]
    fn test_process_dataset() {
        let data = vec![1.0, 4.0, 9.0];
        let result = process_dataset(&data, |x| x.sqrt());
        assert_eq!(result, vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn test_closure_capture() {
        let multiplier = 3;
        let multiply = |x| x * multiplier;
        assert_eq!(multiply(5), 15);
    }

    #[test]
    fn test_mutable_capture() {
        let mut counter = 0;
        let mut increment = || {
            counter += 1;
            counter
        };
        
        assert_eq!(increment(), 1);
        assert_eq!(increment(), 2);
        assert_eq!(counter, 2);
    }
}
