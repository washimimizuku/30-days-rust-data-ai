// Day 5: Borrowing and References - Exercises
// Learn to use values without taking ownership

fn main() {
    println!("🦀 Day 5: Borrowing and References - Exercises\n");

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
// TODO: Use references to read data without moving it
fn exercise_1() {
    // TODO: Create a String with "Rust Programming"
    // TODO: Call calculate_length with a reference (&s)
    // TODO: Print both the string and its length
    // TODO: Verify the string is still usable after borrowing
    
    println!("  Expected: String 'Rust Programming' has length 16");
}

// TODO: Implement calculate_length that borrows a String
// fn calculate_length(s: &String) -> usize {
//     s.len()
// }

// Exercise 2: Mutable References (8 minutes)
// TODO: Modify values through mutable references
fn exercise_2() {
    // TODO: Create a mutable String with "Hello"
    // TODO: Call append_world with a mutable reference (&mut s)
    // TODO: Print the modified string
    
    println!("  Expected: 'Hello, world!'");
}

// TODO: Implement append_world that takes &mut String
// fn append_world(s: &mut String) {
//     s.push_str(", world!");
// }

// Exercise 3: Multiple Borrows (8 minutes)
// TODO: Understand the borrowing rules
fn exercise_3() {
    // TODO: Create a mutable vector with [1, 2, 3]
    // TODO: Create two immutable references (r1, r2) and print them
    // TODO: After they're done being used, create a mutable reference
    // TODO: Modify the vector through the mutable reference (push 4)
    // TODO: Print the modified vector
    
    println!("  Expected: [1, 2, 3] then [1, 2, 3, 4]");
}

// Exercise 4: Borrowing in Functions (8 minutes)
// TODO: Build a data processing pipeline using references
fn exercise_4() {
    // TODO: Create a String with "raw data"
    // TODO: Call validate_data with a reference
    // TODO: Call clean_data with a reference
    // TODO: Call format_data with a reference
    // TODO: Print the original string (still valid!) and all results
    
    println!("  Expected: Original data still accessible after all operations");
}

// TODO: Implement these functions that borrow instead of taking ownership
// fn validate_data(s: &String) -> bool {
//     !s.is_empty()
// }

// fn clean_data(s: &String) -> String {
//     s.trim().to_uppercase()
// }

// fn format_data(s: &String) -> String {
//     format!("[DATA: {}]", s)
// }

// Exercise 5: Data Analysis Pipeline (8 minutes)
// Data for AI: Analyze sensor data using borrowing
fn exercise_5() {
    // TODO: Create a vector of temperature readings: [20.5, 21.0, 19.8, 22.3, 20.1]
    // TODO: Calculate mean using calculate_mean(&readings)
    // TODO: Calculate max using find_max(&readings)
    // TODO: Calculate min using find_min(&readings)
    // TODO: Print all statistics AND the original data (still valid!)
    
    println!("  Expected: Mean, Max, Min calculated without consuming data");
}

// TODO: Implement these analysis functions that borrow the data
// fn calculate_mean(data: &Vec<f64>) -> f64 {
//     let sum: f64 = data.iter().sum();
//     sum / data.len() as f64
// }

// fn find_max(data: &Vec<f64>) -> f64 {
//     *data.iter().max_by(|a, b| a.partial_cmp(b).unwrap()).unwrap()
// }

// fn find_min(data: &Vec<f64>) -> f64 {
//     *data.iter().min_by(|a, b| a.partial_cmp(b).unwrap()).unwrap()
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_immutable_borrow() {
        fn calculate_length(s: &String) -> usize {
            s.len()
        }
        
        let s = String::from("test");
        let len = calculate_length(&s);
        assert_eq!(len, 4);
        assert_eq!(s, "test"); // s is still valid
    }

    #[test]
    fn test_mutable_borrow() {
        fn append_text(s: &mut String) {
            s.push_str(" world");
        }
        
        let mut s = String::from("hello");
        append_text(&mut s);
        assert_eq!(s, "hello world");
    }

    #[test]
    fn test_multiple_immutable_borrows() {
        let s = String::from("test");
        let r1 = &s;
        let r2 = &s;
        assert_eq!(r1, r2);
    }

    #[test]
    fn test_data_analysis() {
        fn calculate_mean(data: &Vec<f64>) -> f64 {
            let sum: f64 = data.iter().sum();
            sum / data.len() as f64
        }
        
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let mean = calculate_mean(&data);
        assert_eq!(mean, 3.0);
        assert_eq!(data.len(), 5); // data is still valid
    }
}
