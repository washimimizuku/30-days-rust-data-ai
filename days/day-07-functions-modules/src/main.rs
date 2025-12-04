// Day 7: Functions and Modules - Exercises
// Learn to organize code with functions and modules

fn main() {
    println!("🦀 Day 7: Functions and Modules - Exercises\n");

    // Exercise 1: Basic Functions
    println!("📝 Exercise 1: Basic Functions");
    exercise_1();

    // Exercise 2: Multiple Return Values
    println!("\n📝 Exercise 2: Multiple Return Values");
    exercise_2();

    // Exercise 3: Expression-based Functions
    println!("\n📝 Exercise 3: Expression-based Functions");
    exercise_3();

    // Exercise 4: Modules for Organization
    println!("\n📝 Exercise 4: Modules for Organization");
    exercise_4();

    // Exercise 5: Data Processing Module (Data for AI)
    println!("\n📝 Exercise 5: Data Processing Module");
    exercise_5();

    println!("\n✅ All exercises complete!");
    println!("\n🎉 Congratulations! You've completed Week 1!");
}

// Exercise 1: Basic Functions (8 minutes)
// TODO: Create functions with different signatures
fn exercise_1() {
    // TODO: Create function calculate_area(width: f64, height: f64) -> f64
    // Returns width * height
    
    // TODO: Create function format_name(first: &str, last: &str) -> String
    // Returns "Last, First" format
    
    // TODO: Test both functions
    // let area = calculate_area(5.0, 3.0);
    // let name = format_name("John", "Doe");
    
    println!("  Expected: area=15.0, name='Doe, John'");
}

// TODO: Implement calculate_area
// fn calculate_area(width: f64, height: f64) -> f64 {
//     width * height
// }

// TODO: Implement format_name
// fn format_name(first: &str, last: &str) -> String {
//     format!("{}, {}", last, first)
// }

// Exercise 2: Multiple Return Values (8 minutes)
// TODO: Use tuples to return multiple values
fn exercise_2() {
    // TODO: Create function stats(numbers: &[i32]) -> (i32, i32, f64)
    // Returns (min, max, mean)
    
    // TODO: Test with [1, 5, 3, 9, 2]
    // let (min, max, mean) = stats(&[1, 5, 3, 9, 2]);
    
    println!("  Expected: min=1, max=9, mean=4.0");
}

// TODO: Implement stats function
// fn stats(numbers: &[i32]) -> (i32, i32, f64) {
//     let min = *numbers.iter().min().unwrap();
//     let max = *numbers.iter().max().unwrap();
//     let sum: i32 = numbers.iter().sum();
//     let mean = sum as f64 / numbers.len() as f64;
//     (min, max, mean)
// }

// Exercise 3: Expression-based Functions (8 minutes)
// TODO: Write functions using expressions
fn exercise_3() {
    // TODO: Create function categorize_age(age: u32) -> &'static str
    // Use if expression to return:
    // "child" if < 13, "teen" if < 20, "adult" if < 65, "senior" otherwise
    
    // TODO: Test with ages: 10, 16, 30, 70
    
    println!("  Expected: child, teen, adult, senior");
}

// TODO: Implement categorize_age
// fn categorize_age(age: u32) -> &'static str {
//     if age < 13 {
//         "child"
//     } else if age < 20 {
//         "teen"
//     } else if age < 65 {
//         "adult"
//     } else {
//         "senior"
//     }
// }

// Exercise 4: Modules for Organization (8 minutes)
// TODO: Organize related functions into modules
fn exercise_4() {
    // TODO: Create a module called `string_utils` with:
    //   - pub fn to_uppercase(s: &str) -> String
    //   - pub fn to_lowercase(s: &str) -> String
    //   - pub fn reverse(s: &str) -> String
    
    // TODO: Use the module functions to transform "Hello World"
    
    println!("  Expected: HELLO WORLD, hello world, dlroW olleH");
}

// TODO: Implement string_utils module
// mod string_utils {
//     pub fn to_uppercase(s: &str) -> String {
//         s.to_uppercase()
//     }
//     
//     pub fn to_lowercase(s: &str) -> String {
//         s.to_lowercase()
//     }
//     
//     pub fn reverse(s: &str) -> String {
//         s.chars().rev().collect()
//     }
// }

// Exercise 5: Data Processing Module (8 minutes)
// Data for AI: Build a data preprocessing module
fn exercise_5() {
    // TODO: Create a module called `data_prep` with:
    //   - pub fn normalize(values: &[f64]) -> Vec<f64>
    //   - pub fn remove_outliers(values: &[f64], threshold: f64) -> Vec<f64>
    //   - pub fn fill_missing(values: &[Option<f64>]) -> Vec<f64>
    
    // TODO: Test with sample data
    
    println!("  Expected: normalized data, outliers removed, missing filled");
}

// TODO: Implement data_prep module
// mod data_prep {
//     pub fn normalize(values: &[f64]) -> Vec<f64> {
//         let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
//         let variance: f64 = values.iter()
//             .map(|v| (v - mean).powi(2))
//             .sum::<f64>() / values.len() as f64;
//         let std_dev = variance.sqrt();
//         
//         values.iter()
//             .map(|v| (v - mean) / std_dev)
//             .collect()
//     }
//     
//     pub fn remove_outliers(values: &[f64], threshold: f64) -> Vec<f64> {
//         let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
//         let variance: f64 = values.iter()
//             .map(|v| (v - mean).powi(2))
//             .sum::<f64>() / values.len() as f64;
//         let std_dev = variance.sqrt();
//         
//         values.iter()
//             .filter(|&&v| ((v - mean) / std_dev).abs() <= threshold)
//             .copied()
//             .collect()
//     }
//     
//     pub fn fill_missing(values: &[Option<f64>]) -> Vec<f64> {
//         let sum: f64 = values.iter()
//             .filter_map(|&v| v)
//             .sum();
//         let count = values.iter().filter(|v| v.is_some()).count();
//         let mean = sum / count as f64;
//         
//         values.iter()
//             .map(|&v| v.unwrap_or(mean))
//             .collect()
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_basics() {
        fn add(a: i32, b: i32) -> i32 {
            a + b
        }
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_tuple_return() {
        fn swap(a: i32, b: i32) -> (i32, i32) {
            (b, a)
        }
        assert_eq!(swap(1, 2), (2, 1));
    }

    #[test]
    fn test_expression() {
        fn is_even(n: i32) -> bool {
            n % 2 == 0
        }
        assert!(is_even(4));
        assert!(!is_even(3));
    }
}
