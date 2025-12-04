/*
Day 3: Data Types and Operators - Solution
Complete implementation of all exercises
*/

fn main() {
    println!("Day 3: Data Types and Operators - Solutions\n");
    
    println!("Exercise 1: Integer Types");
    exercise_1();
    println!();
    
    println!("Exercise 2: Floating-Point Operations");
    exercise_2();
    println!();
    
    println!("Exercise 3: Tuples and Destructuring");
    exercise_3();
    println!();
    
    println!("Exercise 4: Arrays and Indexing");
    exercise_4();
    println!();
    
    println!("Exercise 5: Data for AI - Sensor Data Processing");
    exercise_5();
}

// Exercise 1: Integer Types
fn exercise_1() {
    // Different integer types
    let small: i8 = 127;
    let medium: i32 = 1000;
    let large: i64 = 1_000_000;
    let unsigned: u32 = 500;
    
    println!("Small (i8): {}", small);
    println!("Medium (i32): {}", medium);
    println!("Large (i64): {}", large);
    println!("Unsigned (u32): {}", unsigned);
    
    // Arithmetic operations
    let sum = medium + unsigned as i32;
    let product = small as i32 * 2;
    let difference = large as i32 - medium;
    
    println!("\nOperations:");
    println!("Sum: {} + {} = {}", medium, unsigned, sum);
    println!("Product: {} * 2 = {}", small, product);
    println!("Difference: {} - {} = {}", large, medium, difference);
    
    println!("✓ Integer types can be converted with 'as' keyword");
}

// Exercise 2: Floating-Point Operations
fn exercise_2() {
    let pi: f64 = 3.14159;
    let radius: f64 = 5.0;
    
    // Calculate area of circle (π * r²)
    let area = pi * radius * radius;
    
    // Calculate circumference (2 * π * r)
    let circumference = 2.0 * pi * radius;
    
    // Calculate volume of sphere (4/3 * π * r³)
    let volume = (4.0 / 3.0) * pi * radius * radius * radius;
    
    println!("Circle with radius: {}", radius);
    println!("Area: {:.2}", area);
    println!("Circumference: {:.2}", circumference);
    println!("Sphere volume: {:.2}", volume);
    
    // Demonstrate precision
    let f32_pi: f32 = 3.14159;
    let f64_pi: f64 = 3.14159;
    println!("\nPrecision:");
    println!("f32: {:.10}", f32_pi);
    println!("f64: {:.10}", f64_pi);
    
    println!("✓ f64 has higher precision than f32");
}

// Exercise 3: Tuples and Destructuring
fn exercise_3() {
    // Create a tuple with different types
    let person: (&str, i32, f64) = ("Alice", 30, 65.5);
    
    // Destructure the tuple
    let (name, age, weight) = person;
    
    println!("Destructured values:");
    println!("Name: {}", name);
    println!("Age: {}", age);
    println!("Weight: {}kg", weight);
    
    // Access by index
    println!("\nAccess by index:");
    println!("person.0: {}", person.0);
    println!("person.1: {}", person.1);
    println!("person.2: {}", person.2);
    
    // Nested tuples
    let nested = ((1, 2), (3, 4));
    let ((a, b), (c, d)) = nested;
    println!("\nNested tuple: ({}, {}) and ({}, {})", a, b, c, d);
    
    println!("✓ Tuples can hold different types");
}

// Exercise 4: Arrays and Indexing
fn exercise_4() {
    // Create an array
    let numbers: [i32; 5] = [10, 20, 30, 40, 50];
    
    println!("Array: {:?}", numbers);
    
    // Access elements
    let first = numbers[0];
    let last = numbers[4];
    
    println!("First element: {}", first);
    println!("Last element: {}", last);
    
    // Calculate sum
    let sum = numbers[0] + numbers[1] + numbers[2] + numbers[3] + numbers[4];
    println!("Sum of all elements: {}", sum);
    
    // Calculate average
    let average = sum as f64 / numbers.len() as f64;
    println!("Average: {:.2}", average);
    
    // Create array with same value
    let zeros: [i32; 3] = [0; 3];
    println!("\nArray of zeros: {:?}", zeros);
    
    let fives: [i32; 5] = [5; 5];
    println!("Array of fives: {:?}", fives);
    
    println!("✓ Arrays have fixed size and same type");
}

// Exercise 5: Data for AI - Sensor Data Processing
fn exercise_5() {
    // Sensor reading: (id, temperature, humidity, pressure)
    let sensor_reading: (u32, f64, f64, f64) = (101, 23.5, 65.2, 1013.25);
    
    // Destructure
    let (id, temp, humidity, pressure) = sensor_reading;
    
    println!("=== Sensor Data Report ===");
    println!("Sensor ID: {}", id);
    
    // Temperature conversions
    let temp_f = temp * 9.0 / 5.0 + 32.0;
    let temp_k = temp + 273.15;
    
    println!("\nTemperature:");
    println!("  Celsius: {:.1}°C", temp);
    println!("  Fahrenheit: {:.1}°F", temp_f);
    println!("  Kelvin: {:.1}K", temp_k);
    
    // Humidity and pressure
    println!("\nOther Readings:");
    println!("  Humidity: {:.1}%", humidity);
    println!("  Pressure: {:.2} hPa", pressure);
    
    // Validation checks
    let temp_normal = temp >= 20.0 && temp <= 30.0;
    let humidity_normal = humidity >= 30.0 && humidity <= 70.0;
    let pressure_normal = pressure >= 1000.0 && pressure <= 1020.0;
    
    println!("\nStatus Checks:");
    println!("  Temperature: {}", if temp_normal { "✓ Normal" } else { "⚠ Out of range" });
    println!("  Humidity: {}", if humidity_normal { "✓ Normal" } else { "⚠ Out of range" });
    println!("  Pressure: {}", if pressure_normal { "✓ Normal" } else { "⚠ Out of range" });
    
    // Overall status
    let all_normal = temp_normal && humidity_normal && pressure_normal;
    println!("\nOverall Status: {}", if all_normal { "✓ All readings normal" } else { "⚠ Some readings abnormal" });
    
    // Multiple sensor readings in an array
    println!("\n=== Multiple Sensors ===");
    let sensors: [(u32, f64); 3] = [
        (101, 23.5),
        (102, 24.1),
        (103, 22.8),
    ];
    
    for (sensor_id, temperature) in sensors.iter() {
        println!("Sensor {}: {:.1}°C", sensor_id, temperature);
    }
    
    println!("✓ Data types and operators enable sensor data processing");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_integer_types() {
        let x: i32 = 100;
        let y: u32 = 50;
        assert_eq!(x + y as i32, 150);
    }

    #[test]
    fn test_float_operations() {
        let pi: f64 = 3.14159;
        let radius: f64 = 2.0;
        let area = pi * radius * radius;
        assert!((area - 12.56636).abs() < 0.001);
    }

    #[test]
    fn test_tuple_destructuring() {
        let tuple = (1, 2.5, 'A');
        let (a, b, c) = tuple;
        assert_eq!(a, 1);
        assert_eq!(b, 2.5);
        assert_eq!(c, 'A');
    }

    #[test]
    fn test_array_operations() {
        let arr = [1, 2, 3, 4, 5];
        assert_eq!(arr[0], 1);
        assert_eq!(arr[4], 5);
        assert_eq!(arr.len(), 5);
        
        let sum: i32 = arr.iter().sum();
        assert_eq!(sum, 15);
    }

    #[test]
    fn test_temperature_conversion() {
        let celsius = 25.0;
        let fahrenheit = celsius * 9.0 / 5.0 + 32.0;
        assert_eq!(fahrenheit, 77.0);
    }

    #[test]
    fn test_sensor_validation() {
        let temp = 23.5;
        let temp_normal = temp >= 20.0 && temp <= 30.0;
        assert!(temp_normal);
        
        let temp_high = 35.0;
        let temp_high_normal = temp_high >= 20.0 && temp_high <= 30.0;
        assert!(!temp_high_normal);
    }
}
