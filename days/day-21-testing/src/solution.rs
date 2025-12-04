// Day 21: Testing - Complete Solution

fn main() {
    println!("🦀 Day 21: Testing in Rust - Complete Solution\n");
    println!("Run tests with: cargo test --bin solution\n");
    
    println!("📝 Exercise 1: Basic Unit Tests");
    println!("  is_even(4) = {}", is_even(4));
    println!("  is_even(5) = {}", is_even(5));
    
    println!("\n📝 Exercise 2: Testing with Assertions");
    let numbers = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    println!("  Average of {:?} = {:?}", numbers, calculate_average(&numbers));
    
    println!("\n📝 Exercise 3: Testing Errors");
    println!("  parse_positive('42') = {:?}", parse_positive("42"));
    println!("  parse_positive('-5') = {:?}", parse_positive("-5"));
    
    println!("\n📝 Exercise 4: Testing Panics");
    let vec = vec![1, 2, 3];
    println!("  get_element([1,2,3], 1) = {}", get_element(&vec, 1));
    
    println!("\n📝 Exercise 5: Data Validation Tests");
    println!("  validate_data_point(5.0, 0.0, 10.0) = {:?}", validate_data_point(5.0, 0.0, 10.0));
    println!("  validate_data_point(15.0, 0.0, 10.0) = {:?}", validate_data_point(15.0, 0.0, 10.0));
    
    println!("\n✅ All exercises complete!");
    println!("Run 'cargo test --bin solution' to see all tests pass!");
}

// Exercise 1: Basic Unit Tests
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

// Exercise 2: Testing with Assertions
fn calculate_average(numbers: &[f64]) -> Option<f64> {
    if numbers.is_empty() {
        None
    } else {
        let sum: f64 = numbers.iter().sum();
        Some(sum / numbers.len() as f64)
    }
}

// Exercise 3: Testing Errors
fn parse_positive(s: &str) -> Result<u32, String> {
    match s.parse::<i32>() {
        Ok(n) if n >= 0 => Ok(n as u32),
        Ok(n) => Err(format!("{} is negative", n)),
        Err(_) => Err(format!("'{}' is not a valid number", s)),
    }
}

// Exercise 4: Testing Panics
fn get_element(vec: &[i32], index: usize) -> i32 {
    vec[index]
}

// Exercise 5: Data Validation Tests
fn validate_data_point(value: f64, min: f64, max: f64) -> Result<f64, String> {
    if value.is_nan() {
        return Err("Value is NaN".to_string());
    }
    
    if value.is_infinite() {
        return Err("Value is infinite".to_string());
    }
    
    if value < min {
        return Err(format!("Value {} is below minimum {}", value, min));
    }
    
    if value > max {
        return Err(format!("Value {} is above maximum {}", value, max));
    }
    
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Exercise 1 Tests
    #[test]
    fn test_is_even_with_even_number() {
        assert!(is_even(4));
        assert!(is_even(0));
        assert!(is_even(-2));
    }

    #[test]
    fn test_is_even_with_odd_number() {
        assert!(!is_even(3));
        assert!(!is_even(1));
        assert!(!is_even(-1));
    }

    // Exercise 2 Tests
    #[test]
    fn test_calculate_average_normal() {
        let numbers = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        assert_eq!(calculate_average(&numbers), Some(3.0));
    }

    #[test]
    fn test_calculate_average_empty() {
        let numbers: Vec<f64> = vec![];
        assert_eq!(calculate_average(&numbers), None);
    }

    #[test]
    fn test_calculate_average_single() {
        let numbers = vec![42.0];
        assert_eq!(calculate_average(&numbers), Some(42.0));
    }

    // Exercise 3 Tests
    #[test]
    fn test_parse_positive_valid() {
        assert_eq!(parse_positive("42"), Ok(42));
        assert_eq!(parse_positive("0"), Ok(0));
    }

    #[test]
    fn test_parse_positive_invalid() {
        assert!(parse_positive("abc").is_err());
    }

    #[test]
    fn test_parse_positive_negative() {
        assert!(parse_positive("-5").is_err());
    }

    // Exercise 4 Tests
    #[test]
    fn test_get_element_valid() {
        let vec = vec![1, 2, 3];
        assert_eq!(get_element(&vec, 0), 1);
        assert_eq!(get_element(&vec, 2), 3);
    }

    #[test]
    #[should_panic]
    fn test_get_element_out_of_bounds() {
        let vec = vec![1, 2, 3];
        get_element(&vec, 10);
    }

    // Exercise 5 Tests
    #[test]
    fn test_validate_data_point_valid() {
        assert_eq!(validate_data_point(5.0, 0.0, 10.0), Ok(5.0));
    }

    #[test]
    fn test_validate_data_point_below_min() {
        assert!(validate_data_point(-1.0, 0.0, 10.0).is_err());
    }

    #[test]
    fn test_validate_data_point_above_max() {
        assert!(validate_data_point(15.0, 0.0, 10.0).is_err());
    }

    #[test]
    fn test_validate_data_point_edge_cases() {
        assert_eq!(validate_data_point(0.0, 0.0, 10.0), Ok(0.0));
        assert_eq!(validate_data_point(10.0, 0.0, 10.0), Ok(10.0));
    }

    #[test]
    fn test_validate_data_point_nan() {
        assert!(validate_data_point(f64::NAN, 0.0, 10.0).is_err());
    }

    #[test]
    fn test_validate_data_point_infinity() {
        assert!(validate_data_point(f64::INFINITY, 0.0, 10.0).is_err());
        assert!(validate_data_point(f64::NEG_INFINITY, 0.0, 10.0).is_err());
    }
}
