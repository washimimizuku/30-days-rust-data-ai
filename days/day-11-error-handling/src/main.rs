// Day 11: Error Handling - Exercises

fn main() {
    println!("🦀 Day 11: Error Handling - Exercises\n");

    println!("📝 Exercise 1: Basic Result Handling");
    exercise_1();

    println!("\n📝 Exercise 2: The ? Operator");
    exercise_2();

    println!("\n📝 Exercise 3: Option Handling");
    exercise_3();

    println!("\n📝 Exercise 4: Combining Results");
    exercise_4();

    println!("\n📝 Exercise 5: Data Validation Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Basic Result Handling (8 minutes)
fn exercise_1() {
    // TODO: Create function safe_divide(a: f64, b: f64) -> Result<f64, String>
    // TODO: Test with (10.0, 2.0) and (10.0, 0.0)
    
    println!("  Expected: Ok(5.0) and Err(message)");
}

// Exercise 2: The ? Operator (8 minutes)
fn exercise_2() {
    // TODO: Create function parse_and_double(s: &str) -> Result<i32, String>
    // TODO: Test with "42" and "invalid"
    
    println!("  Expected: Ok(84) and Err(message)");
}

// Exercise 3: Option Handling (8 minutes)
fn exercise_3() {
    // TODO: Create function get_first(numbers: &[i32]) -> Option<i32>
    // TODO: Create function get_last(numbers: &[i32]) -> Option<i32>
    // TODO: Test with [1, 2, 3] and []
    
    println!("  Expected: Some(1), Some(3), None, None");
}

// Exercise 4: Combining Results (8 minutes)
fn exercise_4() {
    // TODO: Create function process_input(s: &str) -> Result<i32, String>
    // TODO: Test with "42", "", "invalid", "-5"
    
    println!("  Expected: Ok(84), Err, Err, Err");
}

// Exercise 5: Data Validation Pipeline (8 minutes)
fn exercise_5() {
    // TODO: Define enum ValidationError
    // TODO: Create function validate_dataset(data: &[f64]) -> Result<(), ValidationError>
    // TODO: Test with valid and invalid datasets
    
    println!("  Expected: Ok(()), various Err variants");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_result() {
        fn safe_op(x: i32) -> Result<i32, String> {
            if x >= 0 {
                Ok(x * 2)
            } else {
                Err("Negative".to_string())
            }
        }
        
        assert_eq!(safe_op(5), Ok(10));
        assert!(safe_op(-1).is_err());
    }
}
