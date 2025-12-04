// Day 5: Borrowing and References - Complete Solution
// This file contains complete implementations of all exercises

fn main() {
    println!("🦀 Day 5: Borrowing and References - Complete Solution\n");

    // Exercise 1: Immutable References
    println!("📝 Exercise 1: Immutable References");
    exercise_1();

    // Exercise 2: Mutable References
    println!("\n📝 Exercise 2: Mutable References");
    exercise_2();

    // Exercise 3: Multiple Borrows
    println!("\n📝 Exercise 3: Multiple Borrows");
    exercise_3();

    // Exercise 4: Borrowing in Functions
    println!("\n📝 Exercise 4: Borrowing in Functions");
    exercise_4();

    // Exercise 5: Data Analysis Pipeline (Data for AI)
    println!("\n📝 Exercise 5: Data Analysis Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Immutable References (8 minutes)
// Use references to read data without moving it
fn exercise_1() {
    let s = String::from("Rust Programming");
    let len = calculate_length(&s); // Borrow s
    
    println!("  The string '{}' has length {}", s, len);
    println!("  String is still valid: {}", s); // ✅ s is still usable!
}

// Function that borrows a String
fn calculate_length(s: &String) -> usize {
    s.len()
} // s goes out of scope, but doesn't drop the data (it doesn't own it)

// Exercise 2: Mutable References (8 minutes)
// Modify values through mutable references
fn exercise_2() {
    let mut s = String::from("Hello");
    println!("  Before: {}", s);
    
    append_world(&mut s); // Borrow s mutably
    
    println!("  After: {}", s);
}

// Function that takes a mutable reference
fn append_world(s: &mut String) {
    s.push_str(", world!");
}

// Exercise 3: Multiple Borrows (8 minutes)
// Understand the borrowing rules
fn exercise_3() {
    let mut numbers = vec![1, 2, 3];
    
    // Multiple immutable borrows are OK
    let r1 = &numbers;
    let r2 = &numbers;
    println!("  Immutable borrows: {:?} and {:?}", r1, r2);
    // r1 and r2 are no longer used after this point
    
    // Now we can have a mutable borrow
    let r3 = &mut numbers;
    r3.push(4);
    println!("  After mutable borrow: {:?}", r3);
}

// Exercise 4: Borrowing in Functions (8 minutes)
// Build a data processing pipeline using references
fn exercise_4() {
    let data = String::from("raw data");
    
    // All functions borrow, so data remains valid
    let is_valid = validate_data(&data);
    let cleaned = clean_data(&data);
    let formatted = format_data(&data);
    
    println!("  Original: {}", data); // ✅ Still valid!
    println!("  Valid: {}", is_valid);
    println!("  Cleaned: {}", cleaned);
    println!("  Formatted: {}", formatted);
}

// Functions that borrow instead of taking ownership
fn validate_data(s: &String) -> bool {
    !s.is_empty()
}

fn clean_data(s: &String) -> String {
    s.trim().to_uppercase()
}

fn format_data(s: &String) -> String {
    format!("[DATA: {}]", s)
}

// Exercise 5: Data Analysis Pipeline (8 minutes)
// Data for AI: Analyze sensor data using borrowing
fn exercise_5() {
    let readings = vec![20.5, 21.0, 19.8, 22.3, 20.1];
    
    // All analysis functions borrow the data
    let mean = calculate_mean(&readings);
    let max = find_max(&readings);
    let min = find_min(&readings);
    
    // Original data is still valid!
    println!("  Temperature readings: {:?}", readings);
    println!("  Mean: {:.2}°C", mean);
    println!("  Max: {:.2}°C", max);
    println!("  Min: {:.2}°C", min);
    println!("  Range: {:.2}°C", max - min);
}

// Analysis functions that borrow the data
fn calculate_mean(data: &Vec<f64>) -> f64 {
    let sum: f64 = data.iter().sum();
    sum / data.len() as f64
}

fn find_max(data: &Vec<f64>) -> f64 {
    *data.iter()
        .max_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap()
}

fn find_min(data: &Vec<f64>) -> f64 {
    *data.iter()
        .min_by(|a, b| a.partial_cmp(b).unwrap())
        .unwrap()
}

// ============================================================================
// Additional Examples: Advanced Borrowing Patterns
// ============================================================================

#[allow(dead_code)]
fn advanced_examples() {
    // Example 1: Borrowing with structs
    borrowing_with_structs();
    
    // Example 2: Returning references
    returning_references();
    
    // Example 3: Method borrowing
    method_borrowing();
}

// Borrowing with structs
fn borrowing_with_structs() {
    struct DataPoint {
        x: f64,
        y: f64,
    }
    
    fn distance_from_origin(point: &DataPoint) -> f64 {
        (point.x * point.x + point.y * point.y).sqrt()
    }
    
    let point = DataPoint { x: 3.0, y: 4.0 };
    let dist = distance_from_origin(&point);
    println!("Distance: {}", dist);
    println!("Point still valid: ({}, {})", point.x, point.y);
}

// Returning references (with lifetimes)
fn returning_references() {
    fn first_word(s: &String) -> &str {
        let bytes = s.as_bytes();
        
        for (i, &item) in bytes.iter().enumerate() {
            if item == b' ' {
                return &s[0..i];
            }
        }
        
        &s[..]
    }
    
    let sentence = String::from("hello world");
    let word = first_word(&sentence);
    println!("First word: {}", word);
}

// Method borrowing
fn method_borrowing() {
    struct Dataset {
        values: Vec<f64>,
    }
    
    impl Dataset {
        // Method that borrows self immutably
        fn mean(&self) -> f64 {
            let sum: f64 = self.values.iter().sum();
            sum / self.values.len() as f64
        }
        
        // Method that borrows self mutably
        fn normalize(&mut self) {
            let mean = self.mean();
            for value in &mut self.values {
                *value -= mean;
            }
        }
    }
    
    let mut dataset = Dataset {
        values: vec![1.0, 2.0, 3.0, 4.0, 5.0],
    };
    
    println!("Mean: {}", dataset.mean());
    dataset.normalize();
    println!("Normalized: {:?}", dataset.values);
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immutable_borrow() {
        let s = String::from("test");
        let len = calculate_length(&s);
        assert_eq!(len, 4);
        assert_eq!(s, "test"); // s is still valid
    }

    #[test]
    fn test_mutable_borrow() {
        let mut s = String::from("hello");
        append_world(&mut s);
        assert_eq!(s, "hello, world!");
    }

    #[test]
    fn test_multiple_immutable_borrows() {
        let s = String::from("test");
        let r1 = &s;
        let r2 = &s;
        assert_eq!(r1, r2);
        assert_eq!(s, "test"); // s is still valid
    }

    #[test]
    fn test_validate_data() {
        let data = String::from("test");
        assert!(validate_data(&data));
        assert_eq!(data, "test"); // data is still valid
    }

    #[test]
    fn test_clean_data() {
        let data = String::from("  test  ");
        let cleaned = clean_data(&data);
        assert_eq!(cleaned, "TEST");
        assert_eq!(data, "  test  "); // data is still valid
    }

    #[test]
    fn test_calculate_mean() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mean = calculate_mean(&data);
        assert_eq!(mean, 3.0);
        assert_eq!(data.len(), 5); // data is still valid
    }

    #[test]
    fn test_find_max() {
        let data = vec![1.0, 5.0, 3.0, 2.0, 4.0];
        let max = find_max(&data);
        assert_eq!(max, 5.0);
    }

    #[test]
    fn test_find_min() {
        let data = vec![5.0, 1.0, 3.0, 2.0, 4.0];
        let min = find_min(&data);
        assert_eq!(min, 1.0);
    }
}
