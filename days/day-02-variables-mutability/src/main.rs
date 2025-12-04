/*
Day 2: Variables and Mutability - Exercises
Complete each exercise below. Run with: cargo run
*/

fn main() {
    println!("Day 2: Variables and Mutability\n");
    
    // Exercise 1: Immutable Variables
    println!("Exercise 1: Immutable Variables");
    exercise_1();
    println!();
    
    // Exercise 2: Mutable Variables
    println!("Exercise 2: Mutable Variables");
    exercise_2();
    println!();
    
    // Exercise 3: Variable Shadowing
    println!("Exercise 3: Variable Shadowing");
    exercise_3();
    println!();
    
    // Exercise 4: Constants
    println!("Exercise 4: Constants");
    exercise_4();
    println!();
    
    // Exercise 5: Data for AI - Sensor Configuration
    println!("Exercise 5: Data for AI - Sensor Configuration");
    exercise_5();
}

// Exercise 1: Immutable Variables (8 min)
fn exercise_1() {
    // TODO: Create an immutable variable called 'temperature' with value 25
    // let temperature = 25;
    
    // Your code here:
    
    
    // TODO: Try to print it
    // println!("Temperature: {}°C", temperature);
    
    // Your code here:
    
    
    // TODO: Try to change it (this should cause an error - comment it out after seeing the error)
    // temperature = 30; // ❌ This will error!
}

// Exercise 2: Mutable Variables (8 min)
fn exercise_2() {
    // TODO: Create a MUTABLE variable called 'count' with value 0
    // let mut count = 0;
    
    // Your code here:
    
    
    // TODO: Increment it three times and print after each increment
    // count += 1;
    // println!("Count: {}", count);
    
    // Your code here:
    
}

// Exercise 3: Variable Shadowing (8 min)
fn exercise_3() {
    // TODO: Create a variable 'x' with value 5
    // let x = 5;
    
    // Your code here:
    
    
    // TODO: Shadow it by adding 1
    // let x = x + 1;
    // println!("x after adding 1: {}", x);
    
    // Your code here:
    
    
    // TODO: Shadow it again by multiplying by 2
    // let x = x * 2;
    // println!("x after multiplying by 2: {}", x);
    
    // Your code here:
    
    
    // TODO: Shadow it with a different type (string)
    // let x = "now I'm a string!";
    // println!("x as string: {}", x);
    
    // Your code here:
    
}

// Exercise 4: Constants (8 min)
fn exercise_4() {
    // TODO: Define a constant MAX_TEMPERATURE with value 100
    // const MAX_TEMPERATURE: i32 = 100;
    
    // Your code here:
    
    
    // TODO: Define a constant MIN_TEMPERATURE with value -50
    // const MIN_TEMPERATURE: i32 = -50;
    
    // Your code here:
    
    
    // TODO: Print both constants
    // println!("Temperature range: {} to {}°C", MIN_TEMPERATURE, MAX_TEMPERATURE);
    
    // Your code here:
    
}

// Exercise 5: Data for AI - Sensor Configuration (8 min)
fn exercise_5() {
    // TODO: Create immutable sensor configuration
    // let sensor_id = "TEMP_001";
    // let sensor_type = "temperature";
    // let max_readings = 1000;
    
    // Your code here:
    
    
    // TODO: Create mutable sensor state
    // let mut current_reading = 0.0;
    // let mut reading_count = 0;
    
    // Your code here:
    
    
    // TODO: Simulate taking 3 readings
    // current_reading = 23.5;
    // reading_count += 1;
    // println!("Reading {}: {:.1}°C", reading_count, current_reading);
    
    // Your code here:
    
    
    // TODO: Print summary
    // println!("\nSensor {} ({}) has taken {} readings", sensor_id, sensor_type, reading_count);
    
    // Your code here:
    
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_immutable_variable() {
        let x = 5;
        assert_eq!(x, 5);
    }

    #[test]
    fn test_mutable_variable() {
        let mut x = 5;
        x = 10;
        assert_eq!(x, 10);
    }

    #[test]
    fn test_shadowing() {
        let x = 5;
        let x = x + 1;
        let x = x * 2;
        assert_eq!(x, 12);
    }

    #[test]
    fn test_constant() {
        const MAX_VALUE: i32 = 100;
        assert_eq!(MAX_VALUE, 100);
    }
}
