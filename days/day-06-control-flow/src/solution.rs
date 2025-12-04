// Day 6: Control Flow - Complete Solution
// This file contains complete implementations of all exercises

fn main() {
    println!("🦀 Day 6: Control Flow - Complete Solution\n");

    // Exercise 1: Temperature Classifier
    println!("📝 Exercise 1: Temperature Classifier");
    exercise_1();

    // Exercise 2: Sum with While Loop
    println!("\n📝 Exercise 2: Sum with While Loop");
    exercise_2();

    // Exercise 3: Filtering with For Loop
    println!("\n📝 Exercise 3: Filtering with For Loop");
    exercise_3();

    // Exercise 4: Finding Values
    println!("\n📝 Exercise 4: Finding Values");
    exercise_4();

    // Exercise 5: Data Validation Pipeline (Data for AI)
    println!("\n📝 Exercise 5: Data Validation Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Temperature Classifier (8 minutes)
// Use if/else to classify temperatures
fn exercise_1() {
    let temperatures = [-5.0, 10.0, 20.0, 30.0];
    
    for temp in temperatures {
        let classification = classify_temperature(temp);
        println!("  {:.1}°C is {}", temp, classification);
    }
}

fn classify_temperature(temp: f64) -> &'static str {
    if temp < 0.0 {
        "freezing"
    } else if temp < 15.0 {
        "cold"
    } else if temp < 25.0 {
        "mild"
    } else {
        "hot"
    }
}

// Exercise 2: Sum with While Loop (8 minutes)
// Calculate sum using a while loop
fn exercise_2() {
    let result1 = sum_to_n(10);
    println!("  sum_to_n(10) = {}", result1);
    
    let result2 = sum_to_n(100);
    println!("  sum_to_n(100) = {}", result2);
}

fn sum_to_n(n: i32) -> i32 {
    let mut sum = 0;
    let mut i = 1;
    
    while i <= n {
        sum += i;
        i += 1;
    }
    
    sum
}

// Exercise 3: Filtering with For Loop (8 minutes)
// Filter numbers using a for loop
fn exercise_3() {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    print!("  Even numbers: ");
    print_even_numbers(&numbers);
}

fn print_even_numbers(numbers: &[i32]) {
    for &num in numbers {
        if num % 2 != 0 {
            continue; // Skip odd numbers
        }
        print!("{} ", num);
    }
    println!();
}

// Exercise 4: Finding Values (8 minutes)
// Search for a value in a collection
fn exercise_4() {
    let data1 = [5, 3, -2, 8, -1];
    let result1 = find_first_negative(&data1);
    println!("  find_first_negative({:?}) = {:?}", data1, result1);
    
    let data2 = [1, 2, 3];
    let result2 = find_first_negative(&data2);
    println!("  find_first_negative({:?}) = {:?}", data2, result2);
}

fn find_first_negative(numbers: &[i32]) -> Option<i32> {
    for &num in numbers {
        if num < 0 {
            return Some(num);
        }
    }
    None
}

// Exercise 5: Data Validation Pipeline (8 minutes)
// Data for AI: Validate and process data samples
fn exercise_5() {
    let data = [1.5, -2.0, 3.7, f64::NAN, 5.2, f64::INFINITY, 4.1];
    
    println!("  Processing dataset: {:?}", data);
    let stats = process_dataset(&data);
    
    println!("  Valid samples: {}", stats.valid_count);
    println!("  Invalid samples: {}", stats.invalid_count);
    println!("  Sum of valid samples: {:.1}", stats.sum);
    println!("  Mean of valid samples: {:.2}", stats.sum / stats.valid_count as f64);
}

struct DataStats {
    valid_count: usize,
    invalid_count: usize,
    sum: f64,
}

fn process_dataset(data: &[f64]) -> DataStats {
    let mut stats = DataStats {
        valid_count: 0,
        invalid_count: 0,
        sum: 0.0,
    };
    
    for &value in data {
        // Validation rules
        if value.is_nan() || value.is_infinite() || value < 0.0 {
            stats.invalid_count += 1;
            continue;
        }
        
        // Valid data point
        stats.valid_count += 1;
        stats.sum += value;
    }
    
    stats
}

// ============================================================================
// Additional Examples: Advanced Control Flow Patterns
// ============================================================================

#[allow(dead_code)]
fn advanced_examples() {
    // Example 1: Nested loops with labels
    nested_loops_example();
    
    // Example 2: Loop with multiple conditions
    complex_loop_example();
    
    // Example 3: Early return pattern
    early_return_example();
}

// Nested loops with labels
fn nested_loops_example() {
    println!("\nNested loops with labels:");
    
    'outer: for x in 0..3 {
        for y in 0..3 {
            if x == 1 && y == 1 {
                println!("  Breaking outer loop at ({}, {})", x, y);
                break 'outer;
            }
            println!("  ({}, {})", x, y);
        }
    }
}

// Loop with multiple conditions
fn complex_loop_example() {
    println!("\nComplex loop conditions:");
    
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let mut sum = 0;
    let mut count = 0;
    
    for &num in &data {
        // Skip odd numbers
        if num % 2 != 0 {
            continue;
        }
        
        // Stop if sum exceeds 20
        if sum + num > 20 {
            break;
        }
        
        sum += num;
        count += 1;
    }
    
    println!("  Sum: {}, Count: {}", sum, count);
}

// Early return pattern
fn early_return_example() {
    println!("\nEarly return pattern:");
    
    fn validate_and_process(value: i32) -> Result<i32, String> {
        // Early returns for validation
        if value < 0 {
            return Err("Value must be non-negative".to_string());
        }
        
        if value > 100 {
            return Err("Value must be <= 100".to_string());
        }
        
        // Process valid value
        Ok(value * 2)
    }
    
    let test_values = [-5, 50, 150];
    for value in test_values {
        match validate_and_process(value) {
            Ok(result) => println!("  {} -> {}", value, result),
            Err(e) => println!("  {} -> Error: {}", value, e),
        }
    }
}

// ============================================================================
// Real-world Example: Data Processing Pipeline
// ============================================================================

#[allow(dead_code)]
fn data_processing_pipeline() {
    println!("\nData Processing Pipeline:");
    
    // Simulate sensor readings
    let readings = vec![
        (1, 20.5),
        (2, -999.0), // Error value
        (3, 21.2),
        (4, f64::NAN), // Sensor failure
        (5, 19.8),
        (6, 150.0), // Out of range
        (7, 20.1),
    ];
    
    let mut valid_readings = Vec::new();
    let mut error_count = 0;
    
    for (id, value) in readings {
        // Validation pipeline
        if value.is_nan() {
            println!("  Sensor {} failed (NaN)", id);
            error_count += 1;
            continue;
        }
        
        if value < -50.0 || value > 50.0 {
            println!("  Sensor {} out of range: {}", id, value);
            error_count += 1;
            continue;
        }
        
        // Valid reading
        valid_readings.push((id, value));
    }
    
    println!("\n  Valid readings: {}", valid_readings.len());
    println!("  Errors: {}", error_count);
    
    if !valid_readings.is_empty() {
        let sum: f64 = valid_readings.iter().map(|(_, v)| v).sum();
        let mean = sum / valid_readings.len() as f64;
        println!("  Mean temperature: {:.2}°C", mean);
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_temperature() {
        assert_eq!(classify_temperature(-5.0), "freezing");
        assert_eq!(classify_temperature(10.0), "cold");
        assert_eq!(classify_temperature(20.0), "mild");
        assert_eq!(classify_temperature(30.0), "hot");
    }

    #[test]
    fn test_sum_to_n() {
        assert_eq!(sum_to_n(10), 55);
        assert_eq!(sum_to_n(100), 5050);
        assert_eq!(sum_to_n(1), 1);
    }

    #[test]
    fn test_find_first_negative() {
        assert_eq!(find_first_negative(&[5, 3, -2, 8, -1]), Some(-2));
        assert_eq!(find_first_negative(&[1, 2, 3]), None);
        assert_eq!(find_first_negative(&[-1, 2, 3]), Some(-1));
    }

    #[test]
    fn test_process_dataset() {
        let data = [1.5, -2.0, 3.7, f64::NAN, 5.2, f64::INFINITY, 4.1];
        let stats = process_dataset(&data);
        
        assert_eq!(stats.valid_count, 4);
        assert_eq!(stats.invalid_count, 3);
        assert!((stats.sum - 14.5).abs() < 0.01);
    }

    #[test]
    fn test_if_expression() {
        let number = 7;
        let result = if number > 5 { "big" } else { "small" };
        assert_eq!(result, "big");
    }

    #[test]
    fn test_loop_with_break() {
        let mut counter = 0;
        let result = loop {
            counter += 1;
            if counter == 10 {
                break counter * 2;
            }
        };
        assert_eq!(result, 20);
    }
}
