/*
Day 3: Data Types and Operators - Exercises
Complete each exercise below. Run with: cargo run
*/

fn main() {
    println!("Day 3: Data Types and Operators\n");
    
    // Exercise 1: Integer Types
    println!("Exercise 1: Integer Types");
    exercise_1();
    println!();
    
    // Exercise 2: Floating-Point Operations
    println!("Exercise 2: Floating-Point Operations");
    exercise_2();
    println!();
    
    // Exercise 3: Tuples and Destructuring
    println!("Exercise 3: Tuples and Destructuring");
    exercise_3();
    println!();
    
    // Exercise 4: Arrays and Indexing
    println!("Exercise 4: Arrays and Indexing");
    exercise_4();
    println!();
    
    // Exercise 5: Data for AI - Sensor Data Processing
    println!("Exercise 5: Data for AI - Sensor Data Processing");
    exercise_5();
}

// Exercise 1: Integer Types (8 min)
fn exercise_1() {
    // TODO: Create variables of different integer types
    // let small: i8 = 127;
    // let medium: i32 = 1000;
    // let large: i64 = 1_000_000;
    // let unsigned: u32 = 500;
    
    // Your code here:
    
    
    // TODO: Perform arithmetic operations
    // let sum = medium + unsigned as i32;
    // let product = small as i32 * 2;
    
    // Your code here:
    
    
    // TODO: Print the results
    // println!("Sum: {}", sum);
    // println!("Product: {}", product);
    
    // Your code here:
    
}

// Exercise 2: Floating-Point Operations (8 min)
fn exercise_2() {
    // TODO: Create floating-point variables
    // let pi: f64 = 3.14159;
    // let radius: f64 = 5.0;
    
    // Your code here:
    
    
    // TODO: Calculate area of circle (π * r²)
    // let area = pi * radius * radius;
    
    // Your code here:
    
    
    // TODO: Calculate circumference (2 * π * r)
    // let circumference = 2.0 * pi * radius;
    
    // Your code here:
    
    
    // TODO: Print results with 2 decimal places
    // println!("Area: {:.2}", area);
    // println!("Circumference: {:.2}", circumference);
    
    // Your code here:
    
}

// Exercise 3: Tuples and Destructuring (8 min)
fn exercise_3() {
    // TODO: Create a tuple with different types
    // let person: (&str, i32, f64) = ("Alice", 30, 65.5);
    
    // Your code here:
    
    
    // TODO: Destructure the tuple
    // let (name, age, weight) = person;
    
    // Your code here:
    
    
    // TODO: Access tuple elements by index
    // let name_by_index = person.0;
    
    // Your code here:
    
    
    // TODO: Print the values
    // println!("Name: {}, Age: {}, Weight: {}kg", name, age, weight);
    
    // Your code here:
    
}

// Exercise 4: Arrays and Indexing (8 min)
fn exercise_4() {
    // TODO: Create an array of 5 integers
    // let numbers: [i32; 5] = [10, 20, 30, 40, 50];
    
    // Your code here:
    
    
    // TODO: Access elements by index
    // let first = numbers[0];
    // let last = numbers[4];
    
    // Your code here:
    
    
    // TODO: Calculate sum of all elements
    // let sum = numbers[0] + numbers[1] + numbers[2] + numbers[3] + numbers[4];
    
    // Your code here:
    
    
    // TODO: Create an array of zeros
    // let zeros: [i32; 3] = [0; 3];
    
    // Your code here:
    
    
    // TODO: Print results
    // println!("First: {}, Last: {}", first, last);
    // println!("Sum: {}", sum);
    
    // Your code here:
    
}

// Exercise 5: Data for AI - Sensor Data Processing (8 min)
fn exercise_5() {
    // TODO: Define sensor readings as a tuple (id, temperature, humidity, pressure)
    // let sensor_reading: (u32, f64, f64, f64) = (101, 23.5, 65.2, 1013.25);
    
    // Your code here:
    
    
    // TODO: Destructure the reading
    // let (id, temp, humidity, pressure) = sensor_reading;
    
    // Your code here:
    
    
    // TODO: Convert temperature to Fahrenheit (F = C * 9/5 + 32)
    // let temp_f = temp * 9.0 / 5.0 + 32.0;
    
    // Your code here:
    
    
    // TODO: Check if readings are in normal range
    // let temp_normal = temp >= 20.0 && temp <= 30.0;
    // let humidity_normal = humidity >= 30.0 && humidity <= 70.0;
    
    // Your code here:
    
    
    // TODO: Print sensor report
    // println!("Sensor ID: {}", id);
    // println!("Temperature: {:.1}°C ({:.1}°F)", temp, temp_f);
    // println!("Humidity: {:.1}%", humidity);
    // println!("Pressure: {:.2} hPa", pressure);
    // println!("Status: Normal={}, Humidity Normal={}", temp_normal, humidity_normal);
    
    // Your code here:
    
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_integer_arithmetic() {
        let a: i32 = 10;
        let b: i32 = 5;
        assert_eq!(a + b, 15);
        assert_eq!(a - b, 5);
        assert_eq!(a * b, 50);
        assert_eq!(a / b, 2);
    }

    #[test]
    fn test_float_arithmetic() {
        let pi: f64 = 3.14159;
        let radius: f64 = 2.0;
        let area = pi * radius * radius;
        assert!((area - 12.56636).abs() < 0.001);
    }

    #[test]
    fn test_tuple() {
        let tuple = (1, 2.5, 'A');
        assert_eq!(tuple.0, 1);
        assert_eq!(tuple.1, 2.5);
        assert_eq!(tuple.2, 'A');
    }

    #[test]
    fn test_array() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(arr[0], 1);
        assert_eq!(arr[4], 5);
        assert_eq!(arr.len(), 5);
    }
}
