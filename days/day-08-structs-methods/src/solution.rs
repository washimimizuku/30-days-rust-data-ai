// Day 8: Structs and Methods - Complete Solution
// This file contains complete implementations of all exercises

use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("🦀 Day 8: Structs and Methods - Complete Solution\n");

    // Exercise 1: Define a Struct
    println!("📝 Exercise 1: Define a Struct");
    exercise_1();

    // Exercise 2: Tuple Structs
    println!("\n📝 Exercise 2: Tuple Structs");
    exercise_2();

    // Exercise 3: Methods
    println!("\n📝 Exercise 3: Methods");
    exercise_3();

    // Exercise 4: Associated Functions
    println!("\n📝 Exercise 4: Associated Functions");
    exercise_4();

    // Exercise 5: Data Point Struct (Data for AI)
    println!("\n📝 Exercise 5: Data Point Struct");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Define a Struct (8 minutes)
// Create a struct to represent data
fn exercise_1() {
    let person = Person {
        name: String::from("Alice Johnson"),
        age: 28,
        email: String::from("alice@example.com"),
    };
    
    println!("  Name: {}", person.name);
    println!("  Age: {}", person.age);
    println!("  Email: {}", person.email);
}

struct Person {
    name: String,
    age: u32,
    email: String,
}

// Exercise 2: Tuple Structs (8 minutes)
// Use tuple structs for simple data types
fn exercise_2() {
    let point = Point3D(1.5, 2.7, 3.2);
    println!("  Point: ({}, {}, {})", point.0, point.1, point.2);
    
    let color = RGB(255, 128, 0);
    println!("  Color: RGB({}, {}, {})", color.0, color.1, color.2);
}

struct Point3D(f64, f64, f64);
struct RGB(u8, u8, u8);

// Exercise 3: Methods (8 minutes)
// Implement methods on a struct
fn exercise_3() {
    let mut circle = Circle { radius: 5.0 };
    
    println!("  Circle radius: {}", circle.radius);
    println!("  Area: {:.2}", circle.area());
    println!("  Circumference: {:.2}", circle.circumference());
    
    circle.scale(2.0);
    println!("  After scaling by 2:");
    println!("  New radius: {}", circle.radius);
    println!("  New area: {:.2}", circle.area());
}

struct Circle {
    radius: f64,
}

impl Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    
    fn circumference(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
    
    fn scale(&mut self, factor: f64) {
        self.radius *= factor;
    }
}

// Exercise 4: Associated Functions (8 minutes)
// Create constructor functions
fn exercise_4() {
    let rect = Rectangle::new(5.0, 3.0);
    println!("  Rectangle: {}x{}", rect.width, rect.height);
    println!("  Area: {}", rect.area());
    
    let square = Rectangle::square(4.0);
    println!("  Square: {}x{}", square.width, square.height);
    println!("  Area: {}", square.area());
}

struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    fn new(width: f64, height: f64) -> Rectangle {
        Rectangle { width, height }
    }
    
    fn square(size: f64) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
    
    fn area(&self) -> f64 {
        self.width * self.height
    }
}

// Exercise 5: Data Point Struct (8 minutes)
// Data for AI: Model a data point for machine learning
fn exercise_5() {
    let mut point1 = DataPoint::new(
        vec![1.0, 2.0, 3.0, 4.0, 5.0],
        "positive".to_string(),
    );
    
    println!("  DataPoint 1:");
    println!("    Label: {}", point1.label);
    println!("    Features: {:?}", point1.features);
    println!("    Feature count: {}", point1.feature_count());
    println!("    Timestamp: {}", point1.timestamp);
    
    println!("\n  Normalizing features...");
    point1.normalize();
    println!("    Normalized: {:?}", point1.features);
    
    let mut point2 = DataPoint::new(
        vec![10.0, 50.0, 30.0],
        "negative".to_string(),
    );
    
    println!("\n  DataPoint 2:");
    println!("    Label: {}", point2.label);
    println!("    Features: {:?}", point2.features);
    point2.normalize();
    println!("    Normalized: {:?}", point2.features);
}

struct DataPoint {
    features: Vec<f64>,
    label: String,
    timestamp: u64,
}

impl DataPoint {
    fn new(features: Vec<f64>, label: String) -> DataPoint {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        DataPoint {
            features,
            label,
            timestamp,
        }
    }
    
    fn feature_count(&self) -> usize {
        self.features.len()
    }
    
    fn normalize(&mut self) {
        if self.features.is_empty() {
            return;
        }
        
        let min = self.features.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = self.features.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        
        if max - min > 0.0 {
            for feature in &mut self.features {
                *feature = (*feature - min) / (max - min);
            }
        }
    }
}

// ============================================================================
// Additional Examples: Advanced Struct Patterns
// ============================================================================

#[allow(dead_code)]
fn advanced_examples() {
    // Example 1: Struct with lifetime
    struct_with_methods();
    
    // Example 2: Multiple impl blocks
    multiple_impl_blocks();
    
    // Example 3: Builder pattern
    builder_pattern();
}

// Struct with multiple methods
fn struct_with_methods() {
    println!("\nStruct with multiple methods:");
    
    struct Temperature {
        celsius: f64,
    }
    
    impl Temperature {
        fn new(celsius: f64) -> Temperature {
            Temperature { celsius }
        }
        
        fn to_fahrenheit(&self) -> f64 {
            self.celsius * 9.0 / 5.0 + 32.0
        }
        
        fn to_kelvin(&self) -> f64 {
            self.celsius + 273.15
        }
        
        fn is_freezing(&self) -> bool {
            self.celsius <= 0.0
        }
    }
    
    let temp = Temperature::new(25.0);
    println!("  {}°C = {:.1}°F = {:.2}K", temp.celsius, temp.to_fahrenheit(), temp.to_kelvin());
}

// Multiple impl blocks
fn multiple_impl_blocks() {
    println!("\nMultiple impl blocks:");
    
    struct Counter {
        count: i32,
    }
    
    // First impl block - basic operations
    impl Counter {
        fn new() -> Counter {
            Counter { count: 0 }
        }
        
        fn increment(&mut self) {
            self.count += 1;
        }
    }
    
    // Second impl block - additional operations
    impl Counter {
        fn decrement(&mut self) {
            self.count -= 1;
        }
        
        fn reset(&mut self) {
            self.count = 0;
        }
    }
    
    let mut counter = Counter::new();
    counter.increment();
    counter.increment();
    println!("  Count: {}", counter.count);
}

// Builder pattern
fn builder_pattern() {
    println!("\nBuilder pattern:");
    
    struct User {
        name: String,
        email: String,
        age: Option<u32>,
        active: bool,
    }
    
    impl User {
        fn new(name: String, email: String) -> User {
            User {
                name,
                email,
                age: None,
                active: true,
            }
        }
        
        fn with_age(mut self, age: u32) -> User {
            self.age = Some(age);
            self
        }
        
        fn inactive(mut self) -> User {
            self.active = false;
            self
        }
    }
    
    let user = User::new("Alice".to_string(), "alice@example.com".to_string())
        .with_age(25)
        .inactive();
    
    println!("  User: {}, Active: {}", user.name, user.active);
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_person_struct() {
        let person = Person {
            name: String::from("Test"),
            age: 30,
            email: String::from("test@example.com"),
        };
        assert_eq!(person.age, 30);
    }

    #[test]
    fn test_tuple_struct() {
        let point = Point3D(1.0, 2.0, 3.0);
        assert_eq!(point.0, 1.0);
        assert_eq!(point.1, 2.0);
        assert_eq!(point.2, 3.0);
    }

    #[test]
    fn test_circle_methods() {
        let circle = Circle { radius: 5.0 };
        assert!((circle.area() - 78.54).abs() < 0.01);
    }

    #[test]
    fn test_circle_scale() {
        let mut circle = Circle { radius: 5.0 };
        circle.scale(2.0);
        assert_eq!(circle.radius, 10.0);
    }

    #[test]
    fn test_rectangle_new() {
        let rect = Rectangle::new(5.0, 3.0);
        assert_eq!(rect.area(), 15.0);
    }

    #[test]
    fn test_rectangle_square() {
        let square = Rectangle::square(4.0);
        assert_eq!(square.area(), 16.0);
    }

    #[test]
    fn test_datapoint_new() {
        let point = DataPoint::new(vec![1.0, 2.0, 3.0], "test".to_string());
        assert_eq!(point.feature_count(), 3);
        assert_eq!(point.label, "test");
    }

    #[test]
    fn test_datapoint_normalize() {
        let mut point = DataPoint::new(vec![1.0, 2.0, 3.0, 4.0, 5.0], "test".to_string());
        point.normalize();
        
        // After normalization, min should be 0.0 and max should be 1.0
        let min = point.features.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = point.features.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        
        assert!((min - 0.0).abs() < 0.0001);
        assert!((max - 1.0).abs() < 0.0001);
    }
}
