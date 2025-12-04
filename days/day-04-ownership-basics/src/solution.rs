// Day 4: Ownership Basics - Complete Solution
// This file contains complete implementations of all exercises

fn main() {
    println!("🦀 Day 4: Ownership Basics - Complete Solution\n");

    // Exercise 1: Understanding Move
    println!("📝 Exercise 1: Understanding Move");
    exercise_1();

    // Exercise 2: Copy vs Move
    println!("\n📝 Exercise 2: Copy vs Move");
    exercise_2();

    // Exercise 3: Ownership and Functions
    println!("\n📝 Exercise 3: Ownership and Functions");
    exercise_3();

    // Exercise 4: Multiple Ownership Transfers
    println!("\n📝 Exercise 4: Multiple Ownership Transfers");
    exercise_4();

    // Exercise 5: Data Processing Pipeline (Data for AI)
    println!("\n📝 Exercise 5: Data Processing Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Understanding Move (8 minutes)
// Demonstrates move semantics with String
fn exercise_1() {
    let s1 = String::from("Rust Ownership");
    let s2 = s1; // s1 is moved to s2
    
    // println!("{}", s1); // ❌ This would cause a compile error!
    println!("  s2 = '{}'", s2); // ✅ s2 owns the string now
    
    // Explanation: String is stored on the heap, so it's moved not copied
    // This prevents double-free errors
}

// Exercise 2: Copy vs Move (8 minutes)
// Demonstrates the difference between Copy and Move types
fn exercise_2() {
    // Copy types (stack-allocated)
    let x = 42;
    let y = x; // x is copied to y
    println!("  x = {}, y = {}", x, y); // ✅ Both are valid
    
    // Move types (heap-allocated)
    let s1 = String::from("Hello");
    let s2 = s1; // s1 is moved to s2
    // println!("{}", s1); // ❌ This would cause a compile error!
    println!("  s2 = '{}'", s2); // ✅ Only s2 is valid
    
    // Key difference: integers are Copy, Strings are Move
}

// Exercise 3: Ownership and Functions (8 minutes)
// Demonstrates ownership transfer with functions
fn exercise_3() {
    // Example 1: Function takes ownership
    let message = String::from("Processing data");
    process_string(message);
    // println!("{}", message); // ❌ message is no longer valid
    
    // Example 2: Function takes and returns ownership
    let data = String::from("Important data");
    let returned_data = process_and_return(data);
    println!("  Returned: {}", returned_data); // ✅ We got ownership back
}

// Helper function that takes ownership
fn process_string(s: String) {
    println!("  Processing: {}", s);
    // s is dropped here when function ends
}

// Function that takes ownership and returns it
fn process_and_return(s: String) -> String {
    println!("  Processing: {}", s);
    s // Return ownership to caller
}

// Exercise 4: Multiple Ownership Transfers (8 minutes)
// Pass a String through multiple functions
fn exercise_4() {
    let data = String::from("Raw data");
    
    // Chain ownership transfers through multiple functions
    let cleaned = clean_data(data);
    let validated = validate_data(cleaned);
    let formatted = format_data(validated);
    
    println!("  Final data: {}", formatted);
}

// Data cleaning function
fn clean_data(data: String) -> String {
    format!("{} [CLEANED]", data.to_uppercase())
}

// Data validation function
fn validate_data(data: String) -> String {
    format!("{} [VALIDATED]", data)
}

// Data formatting function
fn format_data(data: String) -> String {
    format!("{} [FORMATTED]", data)
}

// Exercise 5: Data Processing Pipeline (8 minutes)
// Data for AI: Build a data processing pipeline with ownership
fn exercise_5() {
    // Create a vector of data samples
    let samples = vec![
        String::from("sample1.csv"),
        String::from("sample2.csv"),
        String::from("sample3.csv"),
    ];
    
    // Process each sample through the pipeline
    let mut processed_samples = Vec::new();
    
    for sample in samples {
        // Each sample is moved through the pipeline
        let loaded = load_sample(sample);
        let transformed = transform_sample(loaded);
        processed_samples.push(transformed);
    }
    
    // Print all processed samples
    println!("  Processed {} samples:", processed_samples.len());
    for (i, sample) in processed_samples.iter().enumerate() {
        println!("    {}. {}", i + 1, sample);
    }
}

// Load sample function (simulates loading data)
fn load_sample(filename: String) -> String {
    format!("{} [LOADED]", filename)
}

// Transform sample function (simulates data transformation)
fn transform_sample(data: String) -> String {
    format!("{} [TRANSFORMED]", data)
}

// ============================================================================
// Additional Examples: Advanced Ownership Patterns
// ============================================================================

#[allow(dead_code)]
fn advanced_examples() {
    // Example 1: Ownership with tuples
    ownership_with_tuples();
    
    // Example 2: Ownership with vectors
    ownership_with_vectors();
    
    // Example 3: Cloning to keep ownership
    cloning_example();
}

// Ownership with tuples
fn ownership_with_tuples() {
    let s = String::from("hello");
    let (s, len) = calculate_length(s);
    println!("The length of '{}' is {}.", s, len);
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length) // Return both the string and its length
}

// Ownership with vectors
fn ownership_with_vectors() {
    let data = vec![1, 2, 3, 4, 5];
    
    // This takes ownership of the vector
    let sum = sum_vector(data);
    println!("Sum: {}", sum);
    
    // data is no longer valid here
    // println!("{:?}", data); // ❌ Error!
    
    // If we want to keep using data, we need to return it
    let data2 = vec![10, 20, 30];
    let (returned_data, avg) = average_vector(data2);
    println!("Average: {}, Data: {:?}", avg, returned_data);
}

fn sum_vector(v: Vec<i32>) -> i32 {
    v.iter().sum()
}

fn average_vector(v: Vec<i32>) -> (Vec<i32>, f64) {
    let sum: i32 = v.iter().sum();
    let avg = sum as f64 / v.len() as f64;
    (v, avg) // Return ownership
}

// Cloning to keep ownership
fn cloning_example() {
    let s1 = String::from("hello");
    let s2 = s1.clone(); // Explicitly clone the data
    
    println!("s1 = {}, s2 = {}", s1, s2); // ✅ Both are valid
    
    // Note: clone() creates a deep copy, which can be expensive
    // Use it when you really need two independent copies
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_semantics() {
        let s1 = String::from("test");
        let s2 = s1;
        // s1 is no longer valid
        assert_eq!(s2, "test");
    }

    #[test]
    fn test_copy_types() {
        let x = 42;
        let y = x;
        assert_eq!(x, 42);
        assert_eq!(y, 42);
    }

    #[test]
    fn test_ownership_transfer() {
        fn takes_ownership(s: String) -> String {
            s
        }
        
        let s1 = String::from("hello");
        let s2 = takes_ownership(s1);
        assert_eq!(s2, "hello");
    }

    #[test]
    fn test_pipeline() {
        let data = String::from("input");
        let result = load_sample(data);
        assert!(result.contains("LOADED"));
    }

    #[test]
    fn test_clean_data() {
        let data = String::from("test data");
        let cleaned = clean_data(data);
        assert_eq!(cleaned, "TEST DATA [CLEANED]");
    }

    #[test]
    fn test_validate_data() {
        let data = String::from("test");
        let validated = validate_data(data);
        assert_eq!(validated, "test [VALIDATED]");
    }

    #[test]
    fn test_format_data() {
        let data = String::from("test");
        let formatted = format_data(data);
        assert_eq!(formatted, "test [FORMATTED]");
    }

    #[test]
    fn test_full_pipeline() {
        let data = String::from("raw");
        let result = format_data(validate_data(clean_data(data)));
        assert_eq!(result, "RAW [CLEANED] [VALIDATED] [FORMATTED]");
    }
}
