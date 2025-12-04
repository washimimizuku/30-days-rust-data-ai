// Day 6: Control Flow - if/else, loops
// Learn to control program flow with conditionals and loops

fn main() {
    println!("🦀 Day 6: Control Flow - Exercises\n");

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
// TODO: Use if/else to classify temperatures
fn exercise_1() {
    // TODO: Create a function classify_temperature(temp: f64) -> &'static str
    // Returns: "freezing" if < 0, "cold" if < 15, "mild" if < 25, "hot" otherwise
    
    // TODO: Test with temperatures: -5.0, 10.0, 20.0, 30.0
    // TODO: Print each temperature and its classification
    
    println!("  Expected: -5.0°C is freezing, 10.0°C is cold, etc.");
}

// TODO: Implement classify_temperature function
// fn classify_temperature(temp: f64) -> &'static str {
//     if temp < 0.0 {
//         "freezing"
//     } else if temp < 15.0 {
//         "cold"
//     } else if temp < 25.0 {
//         "mild"
//     } else {
//         "hot"
//     }
// }

// Exercise 2: Sum with While Loop (8 minutes)
// TODO: Calculate sum using a while loop
fn exercise_2() {
    // TODO: Create a function sum_to_n(n: i32) -> i32
    // Use a while loop to calculate 1 + 2 + 3 + ... + n
    
    // TODO: Test with n = 10 (should return 55)
    // TODO: Test with n = 100 (should return 5050)
    
    println!("  Expected: sum_to_n(10) = 55, sum_to_n(100) = 5050");
}

// TODO: Implement sum_to_n function
// fn sum_to_n(n: i32) -> i32 {
//     let mut sum = 0;
//     let mut i = 1;
//     while i <= n {
//         sum += i;
//         i += 1;
//     }
//     sum
// }

// Exercise 3: Filtering with For Loop (8 minutes)
// TODO: Filter numbers using a for loop
fn exercise_3() {
    // TODO: Create a function print_even_numbers(numbers: &[i32])
    // Use a for loop and continue to skip odd numbers
    
    // TODO: Test with [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    // Should print only: 2, 4, 6, 8, 10
    
    println!("  Expected: 2, 4, 6, 8, 10");
}

// TODO: Implement print_even_numbers function
// fn print_even_numbers(numbers: &[i32]) {
//     for &num in numbers {
//         if num % 2 != 0 {
//             continue;  // Skip odd numbers
//         }
//         print!("{} ", num);
//     }
//     println!();
// }

// Exercise 4: Finding Values (8 minutes)
// TODO: Search for a value in a collection
fn exercise_4() {
    // TODO: Create a function find_first_negative(numbers: &[i32]) -> Option<i32>
    // Use a for loop to find the first negative number
    // Return Some(number) if found, None if not found
    
    // TODO: Test with [5, 3, -2, 8, -1] (should return Some(-2))
    // TODO: Test with [1, 2, 3] (should return None)
    
    println!("  Expected: Some(-2) and None");
}

// TODO: Implement find_first_negative function
// fn find_first_negative(numbers: &[i32]) -> Option<i32> {
//     for &num in numbers {
//         if num < 0 {
//             return Some(num);
//         }
//     }
//     None
// }

// Exercise 5: Data Validation Pipeline (8 minutes)
// Data for AI: Validate and process data samples
fn exercise_5() {
    // TODO: Define struct DataStats { valid_count: usize, invalid_count: usize, sum: f64 }
    
    // TODO: Create a function process_dataset(data: &[f64]) -> DataStats
    // Validation rules:
    // - Skip NaN values (use value.is_nan())
    // - Skip infinite values (use value.is_infinite())
    // - Skip negative values
    
    // TODO: Test with data: [1.5, -2.0, 3.7, f64::NAN, 5.2, f64::INFINITY, 4.1]
    // Should return: valid_count=4, invalid_count=3, sum=14.5
    
    println!("  Expected: valid=4, invalid=3, sum=14.5");
}

// TODO: Define DataStats struct
// struct DataStats {
//     valid_count: usize,
//     invalid_count: usize,
//     sum: f64,
// }

// TODO: Implement process_dataset function
// fn process_dataset(data: &[f64]) -> DataStats {
//     let mut stats = DataStats {
//         valid_count: 0,
//         invalid_count: 0,
//         sum: 0.0,
//     };
//     
//     for &value in data {
//         if value.is_nan() || value.is_infinite() || value < 0.0 {
//             stats.invalid_count += 1;
//             continue;
//         }
//         
//         stats.valid_count += 1;
//         stats.sum += value;
//     }
//     
//     stats
// }

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn test_while_loop() {
        let mut sum = 0;
        let mut i = 1;
        while i <= 5 {
            sum += i;
            i += 1;
        }
        assert_eq!(sum, 15);
    }

    #[test]
    fn test_for_loop() {
        let mut sum = 0;
        for i in 1..=5 {
            sum += i;
        }
        assert_eq!(sum, 15);
    }
}
