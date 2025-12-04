// Day 4: Ownership Basics - Exercises
// Learn Rust's ownership system through hands-on practice

fn main() {
    println!("🦀 Day 4: Ownership Basics - Exercises\n");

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
// TODO: Demonstrate move semantics with String
fn exercise_1() {
    // TODO: Create a String s1 with value "Rust Ownership"
    // TODO: Move s1 to s2
    // TODO: Try to print s1 (comment it out to see the error)
    // TODO: Print s2 successfully
    
    println!("  Expected: s2 = 'Rust Ownership'");
}

// Exercise 2: Copy vs Move (8 minutes)
// TODO: Demonstrate the difference between Copy and Move types
fn exercise_2() {
    // TODO: Create an integer x = 42 and copy it to y
    // TODO: Print both x and y (both should work)
    
    // TODO: Create a String s1 = "Hello" and move it to s2
    // TODO: Try to print s1 (comment it out to see the error)
    // TODO: Print s2
    
    println!("  Expected: x=42, y=42, s2='Hello'");
}

// Exercise 3: Ownership and Functions (8 minutes)
// TODO: Demonstrate ownership transfer with functions
fn exercise_3() {
    // TODO: Create a String message = "Processing data"
    // TODO: Call process_string with message
    // TODO: Try to use message after (comment it out to see the error)
    
    // TODO: Create another String data = "Important data"
    // TODO: Call process_and_return with data
    // TODO: Store the returned value and print it
    
    println!("  Expected: Both strings processed successfully");
}

// Helper function that takes ownership
fn process_string(s: String) {
    println!("  Processing: {}", s);
    // s is dropped here
}

// TODO: Create a function that takes ownership and returns it
// fn process_and_return(s: String) -> String {
//     println!("  Processing: {}", s);
//     s  // Return ownership
// }

// Exercise 4: Multiple Ownership Transfers (8 minutes)
// TODO: Pass a String through multiple functions
fn exercise_4() {
    // TODO: Create a String data = "Raw data"
    // TODO: Pass it through: clean_data -> validate_data -> format_data
    // TODO: Print the final result
    
    println!("  Expected: Final data = 'RAW DATA [CLEANED] [VALIDATED] [FORMATTED]'");
}

// TODO: Implement these functions that take and return ownership
// fn clean_data(data: String) -> String {
//     format!("{} [CLEANED]", data.to_uppercase())
// }

// fn validate_data(data: String) -> String {
//     format!("{} [VALIDATED]", data)
// }

// fn format_data(data: String) -> String {
//     format!("{} [FORMATTED]", data)
// }

// Exercise 5: Data Processing Pipeline (8 minutes)
// Data for AI: Build a data processing pipeline with ownership
fn exercise_5() {
    // TODO: Create a vector of data samples
    // let samples = vec![
    //     String::from("sample1.csv"),
    //     String::from("sample2.csv"),
    //     String::from("sample3.csv"),
    // ];
    
    // TODO: Process each sample through the pipeline
    // For each sample:
    //   1. Load it (simulate by adding " [LOADED]")
    //   2. Transform it (add " [TRANSFORMED]")
    //   3. Store the result in a new vector
    
    // TODO: Print all processed samples
    
    println!("  Expected: 3 samples processed through pipeline");
}

// TODO: Implement helper functions for the pipeline
// fn load_sample(filename: String) -> String {
//     format!("{} [LOADED]", filename)
// }

// fn transform_sample(data: String) -> String {
//     format!("{} [TRANSFORMED]", data)
// }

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
        fn process(data: String) -> String {
            format!("{} [PROCESSED]", data)
        }
        
        let data = String::from("input");
        let result = process(data);
        assert_eq!(result, "input [PROCESSED]");
    }
}
