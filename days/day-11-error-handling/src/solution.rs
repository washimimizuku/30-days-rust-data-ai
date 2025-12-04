// Day 11: Error Handling - Complete Solution

fn main() {
    println!("🦀 Day 11: Error Handling - Complete Solution\n");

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

// Exercise 1: Basic Result Handling
fn exercise_1() {
    match safe_divide(10.0, 2.0) {
        Ok(result) => println!("  10.0 / 2.0 = {}", result),
        Err(e) => println!("  Error: {}", e),
    }
    
    match safe_divide(10.0, 0.0) {
        Ok(result) => println!("  10.0 / 0.0 = {}", result),
        Err(e) => println!("  Error: {}", e),
    }
}

fn safe_divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}

// Exercise 2: The ? Operator
fn exercise_2() {
    match parse_and_double("42") {
        Ok(result) => println!("  '42' -> {}", result),
        Err(e) => println!("  Error: {}", e),
    }
    
    match parse_and_double("invalid") {
        Ok(result) => println!("  'invalid' -> {}", result),
        Err(e) => println!("  Error: {}", e),
    }
}

fn parse_and_double(s: &str) -> Result<i32, String> {
    let num = s.parse::<i32>()
        .map_err(|e| format!("Parse error: {}", e))?;
    Ok(num * 2)
}

// Exercise 3: Option Handling
fn exercise_3() {
    let numbers = [1, 2, 3];
    let empty: [i32; 0] = [];
    
    println!("  First of {:?}: {:?}", numbers, get_first(&numbers));
    println!("  Last of {:?}: {:?}", numbers, get_last(&numbers));
    println!("  First of empty: {:?}", get_first(&empty));
    println!("  Last of empty: {:?}", get_last(&empty));
}

fn get_first(numbers: &[i32]) -> Option<i32> {
    numbers.first().copied()
}

fn get_last(numbers: &[i32]) -> Option<i32> {
    numbers.last().copied()
}

// Exercise 4: Combining Results
fn exercise_4() {
    let test_cases = ["42", "", "invalid", "-5"];
    
    for input in test_cases {
        match process_input(input) {
            Ok(result) => println!("  '{}' -> {}", input, result),
            Err(e) => println!("  '{}' -> Error: {}", input, e),
        }
    }
}

fn process_input(s: &str) -> Result<i32, String> {
    // Check if empty
    if s.is_empty() {
        return Err(String::from("Input is empty"));
    }
    
    // Parse to i32
    let num = s.parse::<i32>()
        .map_err(|_| format!("'{}' is not a valid number", s))?;
    
    // Check if positive
    if num < 0 {
        return Err(format!("{} is negative", num));
    }
    
    // Return doubled value
    Ok(num * 2)
}

// Exercise 5: Data Validation Pipeline
fn exercise_5() {
    let valid_data = vec![10.0, 20.0, 30.0, 40.0, 50.0];
    let empty_data: Vec<f64> = vec![];
    let out_of_range = vec![10.0, 150.0, 30.0];
    let with_nan = vec![10.0, f64::NAN, 30.0];
    
    println!("  Valid data: {:?}", validate_dataset(&valid_data));
    println!("  Empty data: {:?}", validate_dataset(&empty_data));
    println!("  Out of range: {:?}", validate_dataset(&out_of_range));
    println!("  With NaN: {:?}", validate_dataset(&with_nan));
}

#[derive(Debug, PartialEq)]
enum ValidationError {
    EmptyDataset,
    InvalidRange(String),
    MissingValues,
}

fn validate_dataset(data: &[f64]) -> Result<(), ValidationError> {
    // Check if empty
    if data.is_empty() {
        return Err(ValidationError::EmptyDataset);
    }
    
    // Check for NaN or infinite values
    for &value in data {
        if value.is_nan() || value.is_infinite() {
            return Err(ValidationError::MissingValues);
        }
    }
    
    // Check range [0.0, 100.0]
    for &value in data {
        if value < 0.0 || value > 100.0 {
            return Err(ValidationError::InvalidRange(
                format!("Value {} is out of range [0.0, 100.0]", value)
            ));
        }
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_divide() {
        assert_eq!(safe_divide(10.0, 2.0), Ok(5.0));
        assert!(safe_divide(10.0, 0.0).is_err());
    }

    #[test]
    fn test_parse_and_double() {
        assert_eq!(parse_and_double("42"), Ok(84));
        assert!(parse_and_double("invalid").is_err());
    }

    #[test]
    fn test_get_first() {
        assert_eq!(get_first(&[1, 2, 3]), Some(1));
        assert_eq!(get_first(&[]), None);
    }

    #[test]
    fn test_get_last() {
        assert_eq!(get_last(&[1, 2, 3]), Some(3));
        assert_eq!(get_last(&[]), None);
    }

    #[test]
    fn test_process_input() {
        assert_eq!(process_input("42"), Ok(84));
        assert!(process_input("").is_err());
        assert!(process_input("invalid").is_err());
        assert!(process_input("-5").is_err());
    }

    #[test]
    fn test_validate_dataset() {
        assert_eq!(validate_dataset(&[10.0, 20.0, 30.0]), Ok(()));
        assert_eq!(validate_dataset(&[]), Err(ValidationError::EmptyDataset));
        assert!(matches!(
            validate_dataset(&[150.0]),
            Err(ValidationError::InvalidRange(_))
        ));
        assert_eq!(
            validate_dataset(&[f64::NAN]),
            Err(ValidationError::MissingValues)
        );
    }
}
