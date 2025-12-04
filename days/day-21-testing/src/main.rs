// Day 21: Testing - Exercises

fn main() {
    println!("🦀 Day 21: Testing in Rust - Exercises\n");
    println!("Complete the exercises in this file.");
    println!("Run with: cargo run");
    println!("Test with: cargo test");
    println!("See solution: cargo run --bin solution\n");
}

// Exercise 1: Basic Unit Tests (8 minutes)
// TODO: Implement is_even and write tests

// Exercise 2: Testing with Assertions (8 minutes)
// TODO: Implement calculate_average and write tests

// Exercise 3: Testing Errors (8 minutes)
// TODO: Implement parse_positive and write tests

// Exercise 4: Testing Panics (8 minutes)
// TODO: Implement get_element and write panic test

// Exercise 5: Data Validation Tests (8 minutes) - Data for AI
// TODO: Implement validate_data_point and comprehensive tests

#[cfg(test)]
mod tests {
    #[test]
    fn test_placeholder() {
        assert_eq!(2 + 2, 4);
    }
}
