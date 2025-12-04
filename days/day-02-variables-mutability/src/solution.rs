/*
Day 2: Variables and Mutability - Solution
Complete implementation of all exercises
*/

fn main() {
    println!("Day 2: Variables and Mutability - Solutions\n");
    
    println!("Exercise 1: Immutable Variables");
    exercise_1();
    println!();
    
    println!("Exercise 2: Mutable Variables");
    exercise_2();
    println!();
    
    println!("Exercise 3: Variable Shadowing");
    exercise_3();
    println!();
    
    println!("Exercise 4: Constants");
    exercise_4();
    println!();
    
    println!("Exercise 5: Data for AI - Sensor Configuration");
    exercise_5();
}

// Exercise 1: Immutable Variables
fn exercise_1() {
    let temperature = 25;
    println!("Temperature: {}°C", temperature);
    
    // This would cause an error:
    // temperature = 30; // ❌ Cannot assign twice to immutable variable
    
    println!("✓ Immutable variables cannot be changed");
}

// Exercise 2: Mutable Variables
fn exercise_2() {
    let mut count = 0;
    println!("Initial count: {}", count);
    
    count += 1;
    println!("Count after increment 1: {}", count);
    
    count += 1;
    println!("Count after increment 2: {}", count);
    
    count += 1;
    println!("Count after increment 3: {}", count);
    
    println!("✓ Mutable variables can be changed");
}

// Exercise 3: Variable Shadowing
fn exercise_3() {
    let x = 5;
    println!("Initial x: {}", x);
    
    let x = x + 1;
    println!("x after adding 1: {}", x);
    
    let x = x * 2;
    println!("x after multiplying by 2: {}", x);
    
    // Shadowing can change type
    let x = "now I'm a string!";
    println!("x as string: {}", x);
    
    println!("✓ Shadowing creates new variables");
}

// Exercise 4: Constants
fn exercise_4() {
    const MAX_TEMPERATURE: i32 = 100;
    const MIN_TEMPERATURE: i32 = -50;
    const SENSOR_NAME: &str = "TempSensor-01";
    
    println!("Sensor: {}", SENSOR_NAME);
    println!("Temperature range: {} to {}°C", MIN_TEMPERATURE, MAX_TEMPERATURE);
    
    // Constants can be used in calculations
    const RANGE: i32 = MAX_TEMPERATURE - MIN_TEMPERATURE;
    println!("Temperature range span: {}°C", RANGE);
    
    println!("✓ Constants are always immutable");
}

// Exercise 5: Data for AI - Sensor Configuration
fn exercise_5() {
    // Immutable configuration (doesn't change)
    let sensor_id = "TEMP_001";
    let sensor_type = "temperature";
    let max_readings = 1000;
    let calibration_offset = 0.5;
    
    println!("Sensor Configuration:");
    println!("  ID: {}", sensor_id);
    println!("  Type: {}", sensor_type);
    println!("  Max readings: {}", max_readings);
    println!("  Calibration offset: {:.1}°C", calibration_offset);
    
    // Mutable state (changes over time)
    let mut current_reading = 0.0;
    let mut reading_count = 0;
    let mut total_readings = 0.0;
    
    // Simulate taking readings
    println!("\nTaking readings:");
    
    current_reading = 23.5;
    reading_count += 1;
    total_readings += current_reading;
    println!("  Reading {}: {:.1}°C", reading_count, current_reading);
    
    current_reading = 24.1;
    reading_count += 1;
    total_readings += current_reading;
    println!("  Reading {}: {:.1}°C", reading_count, current_reading);
    
    current_reading = 23.8;
    reading_count += 1;
    total_readings += current_reading;
    println!("  Reading {}: {:.1}°C", reading_count, current_reading);
    
    // Calculate average
    let average = total_readings / reading_count as f64;
    
    println!("\nSummary:");
    println!("  Sensor {} ({}) has taken {} readings", sensor_id, sensor_type, reading_count);
    println!("  Average temperature: {:.2}°C", average);
    println!("  Readings remaining: {}", max_readings - reading_count);
    
    println!("✓ Mix immutable config with mutable state");
}

// Bonus: Demonstrating the difference between shadowing and mutability
#[allow(dead_code)]
fn bonus_shadowing_vs_mutability() {
    println!("\n=== Bonus: Shadowing vs Mutability ===\n");
    
    // Shadowing - can change type
    println!("Shadowing (can change type):");
    let spaces = "   ";
    println!("  spaces as string: '{}'", spaces);
    let spaces = spaces.len();
    println!("  spaces as number: {}", spaces);
    
    // Mutability - cannot change type
    println!("\nMutability (cannot change type):");
    let mut count = 5;
    println!("  count: {}", count);
    count = 10;
    println!("  count after change: {}", count);
    // count = "ten"; // ❌ This would error - cannot change type
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_immutable_variable() {
        let x = 5;
        assert_eq!(x, 5);
        // x = 10; // Would not compile
    }

    #[test]
    fn test_mutable_variable() {
        let mut x = 5;
        assert_eq!(x, 5);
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
    fn test_shadowing_type_change() {
        let spaces = "   ";
        let spaces = spaces.len();
        assert_eq!(spaces, 3);
    }

    #[test]
    fn test_constant() {
        const MAX_VALUE: i32 = 100;
        assert_eq!(MAX_VALUE, 100);
    }

    #[test]
    fn test_sensor_simulation() {
        let sensor_id = "TEMP_001";
        let mut reading_count = 0;
        let mut total = 0.0;
        
        // Simulate readings
        total += 23.5;
        reading_count += 1;
        
        total += 24.1;
        reading_count += 1;
        
        let average = total / reading_count as f64;
        
        assert_eq!(sensor_id, "TEMP_001");
        assert_eq!(reading_count, 2);
        assert!((average - 23.8).abs() < 0.01);
    }
}
