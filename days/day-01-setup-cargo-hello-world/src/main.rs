/*
Day 1: Setup, Cargo, and Hello World - Exercises
Complete each exercise below. Run with: cargo run
*/

fn main() {
    println!("Day 1: Setup, Cargo, and Hello World\n");
    
    // Exercise 1: Hello World
    // TODO: Print "Hello, [Your Name]!"
    // Example: println!("Hello, Alice!");
    
    // Your code here:
    
    
    println!(); // Empty line for spacing
    
    // Exercise 2: Multiple Print Statements
    // TODO: Print these three lines:
    //   Welcome to Rust!
    //   Day 1: Setup and Hello World
    //   Let's learn Rust for Data and AI
    
    // Your code here:
    
    
    println!(); // Empty line for spacing
    
    // Exercise 3: Basic Calculations
    // TODO: Calculate and print sum, difference, and product
    let num1 = 10;
    let num2 = 5;
    
    // TODO: Calculate these values
    // let sum = ?
    // let difference = ?
    // let product = ?
    
    // TODO: Print the results
    // Example: println!("Sum: {}", sum);
    
    // Your code here:
    
    
    println!(); // Empty line for spacing
    
    // Exercise 4: String Formatting
    // TODO: Use println! with {} placeholders to print calculations
    // Example: println!("{} + {} = {}", num1, num2, sum);
    
    // Your code here:
    
    
    println!(); // Empty line for spacing
    
    // Exercise 5: Data for AI
    // TODO: Create variables for a dataset record
    // let dataset_name = "sensor_readings";
    // let record_count = 1000;
    // let avg_temperature = 25.5;
    // let is_validated = true;
    
    // Your code here:
    
    
    // TODO: Print a formatted summary
    // Expected output: "Dataset 'sensor_readings' contains 1000 records with average temperature 25.5°C (validated: true)"
    
    // Your code here:
    
}

// Exercise 6: Comments (Bonus)
// TODO: Add different types of comments to your code above:
// - Single-line comments with //
// - Multi-line comments with /* */
// - Documentation comments with ///

#[cfg(test)]
mod tests {
    #[test]
    fn test_basic_arithmetic() {
        let num1 = 10;
        let num2 = 5;
        assert_eq!(num1 + num2, 15);
        assert_eq!(num1 - num2, 5);
        assert_eq!(num1 * num2, 50);
    }
    
    #[test]
    fn test_string_formatting() {
        let name = "Rust";
        let message = format!("Hello, {}!", name);
        assert_eq!(message, "Hello, Rust!");
    }
}
