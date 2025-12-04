/*
Day 1: Setup, Cargo, and Hello World - Solution
This file contains complete solutions to all exercises
*/

fn main() {
    println!("Day 1: Setup, Cargo, and Hello World - Solutions\n");
    
    // Exercise 1: Hello World
    println!("Exercise 1:");
    println!("Hello, Alice!");
    println!();
    
    // Exercise 2: Multiple Print Statements
    println!("Exercise 2:");
    println!("Welcome to Rust!");
    println!("Day 1: Setup and Hello World");
    println!("Let's learn Rust for Data and AI");
    println!();
    
    // Exercise 3: Basic Calculations
    println!("Exercise 3:");
    let num1 = 10;
    let num2 = 5;
    
    let sum = num1 + num2;
    let difference = num1 - num2;
    let product = num1 * num2;
    
    println!("Sum: {}", sum);
    println!("Difference: {}", difference);
    println!("Product: {}", product);
    println!();
    
    // Exercise 4: String Formatting
    println!("Exercise 4:");
    println!("{} + {} = {}", num1, num2, sum);
    println!("{} - {} = {}", num1, num2, difference);
    println!("{} * {} = {}", num1, num2, product);
    println!();
    
    // Exercise 5: Data for AI
    println!("Exercise 5:");
    let dataset_name = "sensor_readings";
    let record_count = 1000;
    let avg_temperature = 25.5;
    let is_validated = true;
    
    // Method 1: Simple concatenation
    println!("Dataset '{}' contains {} records with average temperature {}°C (validated: {})", 
             dataset_name, record_count, avg_temperature, is_validated);
    
    // Method 2: More detailed output
    println!("\nDataset Summary:");
    println!("  Name: {}", dataset_name);
    println!("  Records: {}", record_count);
    println!("  Avg Temperature: {:.1}°C", avg_temperature);
    println!("  Validated: {}", is_validated);
    println!();
    
    // Bonus: Calculate derived values
    let records_per_hour = record_count / 24;
    println!("Records per hour: {}", records_per_hour);
}

// Exercise 6: Comments (Bonus)

// This is a single-line comment
// It's useful for brief explanations

/*
 * This is a multi-line comment
 * It can span multiple lines
 * Useful for longer explanations
 */

/// This is a documentation comment
/// It's used to document functions, structs, modules, etc.
/// These comments appear in generated documentation
/// 
/// # Example
/// ```
/// example_function();
/// ```
#[allow(dead_code)]
fn example_function() {
    println!("This function is documented!");
}

/// Calculate the average of two numbers
/// 
/// # Arguments
/// * `a` - First number
/// * `b` - Second number
/// 
/// # Returns
/// The average as a floating point number
#[allow(dead_code)]
fn calculate_average(a: i32, b: i32) -> f64 {
    (a + b) as f64 / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_basic_arithmetic() {
        let num1 = 10;
        let num2 = 5;
        assert_eq!(num1 + num2, 15);
        assert_eq!(num1 - num2, 5);
        assert_eq!(num1 * num2, 50);
    }
    
    #[test]
    fn test_string_formatting() {
        let name = "Rust";
        let message = format!("Hello, {}!", name);
        assert_eq!(message, "Hello, Rust!");
    }
    
    #[test]
    fn test_calculate_average() {
        assert_eq!(calculate_average(10, 20), 15.0);
        assert_eq!(calculate_average(0, 100), 50.0);
    }
}
