// Day 9: Enums and Pattern Matching - Exercises
// Learn to represent data with multiple variants

fn main() {
    println!("🦀 Day 9: Enums and Pattern Matching - Exercises\n");

    println!("📝 Exercise 1: Basic Enum");
    exercise_1();

    println!("\n📝 Exercise 2: Enum with Data");
    exercise_2();

    println!("\n📝 Exercise 3: Option Enum");
    exercise_3();

    println!("\n📝 Exercise 4: Result Enum");
    exercise_4();

    println!("\n📝 Exercise 5: Data Classification");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Basic Enum (8 minutes)
fn exercise_1() {
    // TODO: Define enum TrafficLight { Red, Yellow, Green }
    // TODO: Create function duration(light: TrafficLight) -> u32
    // TODO: Test with all variants
    
    println!("  Expected: Red=60s, Yellow=5s, Green=45s");
}

// Exercise 2: Enum with Data (8 minutes)
fn exercise_2() {
    // TODO: Define enum Shape with Circle, Rectangle, Triangle
    // TODO: Create function area(shape: Shape) -> f64
    // TODO: Test with different shapes
    
    println!("  Expected: Areas calculated for different shapes");
}

// Exercise 3: Option Enum (8 minutes)
fn exercise_3() {
    // TODO: Create function find_max(numbers: &[i32]) -> Option<i32>
    // TODO: Test with [1, 5, 3, 9, 2] and []
    
    println!("  Expected: Some(9) and None");
}

// Exercise 4: Result Enum (8 minutes)
fn exercise_4() {
    // TODO: Create function parse_age(s: &str) -> Result<u32, String>
    // TODO: Test with "25" and "invalid"
    
    println!("  Expected: Ok(25) and Err(message)");
}

// Exercise 5: Data Classification (8 minutes)
fn exercise_5() {
    // TODO: Define enum DataType
    // TODO: Implement preprocess method
    // TODO: Test with different data types
    
    println!("  Expected: Different preprocessing for each type");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_enum_match() {
        enum Color { Red, Green, Blue }
        
        fn to_string(c: Color) -> &'static str {
            match c {
                Color::Red => "red",
                Color::Green => "green",
                Color::Blue => "blue",
            }
        }
        
        assert_eq!(to_string(Color::Red), "red");
    }
}
