// Day 8: Structs and Methods - Exercises
// Learn to create custom data types and add behavior

fn main() {
    println!("🦀 Day 8: Structs and Methods - Exercises\n");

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
// TODO: Create a struct to represent data
fn exercise_1() {
    // TODO: Define a struct Person with fields:
    //   - name: String
    //   - age: u32
    //   - email: String
    
    // TODO: Create an instance of Person
    // TODO: Print the person's details
    
    println!("  Expected: Person details printed");
}

// TODO: Define Person struct
// struct Person {
//     name: String,
//     age: u32,
//     email: String,
// }

// Exercise 2: Tuple Structs (8 minutes)
// TODO: Use tuple structs for simple data types
fn exercise_2() {
    // TODO: Define a tuple struct Point3D(f64, f64, f64)
    // TODO: Define a tuple struct RGB(u8, u8, u8)
    
    // TODO: Create instances and access fields
    // let point = Point3D(1.0, 2.0, 3.0);
    // let color = RGB(255, 0, 128);
    
    println!("  Expected: Point and color created");
}

// TODO: Define tuple structs
// struct Point3D(f64, f64, f64);
// struct RGB(u8, u8, u8);

// Exercise 3: Methods (8 minutes)
// TODO: Implement methods on a struct
fn exercise_3() {
    // TODO: Define struct Circle { radius: f64 }
    // TODO: Implement methods:
    //   - area(&self) -> f64
    //   - circumference(&self) -> f64
    //   - scale(&mut self, factor: f64)
    
    // TODO: Test the methods
    // let mut circle = Circle { radius: 5.0 };
    // println!("Area: {}", circle.area());
    // circle.scale(2.0);
    
    println!("  Expected: Circle area and circumference calculated");
}

// TODO: Define Circle struct and impl block
// struct Circle {
//     radius: f64,
// }
//
// impl Circle {
//     fn area(&self) -> f64 {
//         std::f64::consts::PI * self.radius * self.radius
//     }
//     
//     fn circumference(&self) -> f64 {
//         2.0 * std::f64::consts::PI * self.radius
//     }
//     
//     fn scale(&mut self, factor: f64) {
//         self.radius *= factor;
//     }
// }

// Exercise 4: Associated Functions (8 minutes)
// TODO: Create constructor functions
fn exercise_4() {
    // TODO: Define struct Rectangle { width: f64, height: f64 }
    // TODO: Implement associated functions:
    //   - new(width: f64, height: f64) -> Rectangle
    //   - square(size: f64) -> Rectangle
    
    // TODO: Implement methods:
    //   - area(&self) -> f64
    
    // TODO: Test creating rectangles and calculating area
    // let rect = Rectangle::new(5.0, 3.0);
    // let square = Rectangle::square(4.0);
    
    println!("  Expected: Rectangle and square created with areas");
}

// TODO: Define Rectangle struct and impl block
// struct Rectangle {
//     width: f64,
//     height: f64,
// }
//
// impl Rectangle {
//     fn new(width: f64, height: f64) -> Rectangle {
//         Rectangle { width, height }
//     }
//     
//     fn square(size: f64) -> Rectangle {
//         Rectangle { width: size, height: size }
//     }
//     
//     fn area(&self) -> f64 {
//         self.width * self.height
//     }
// }

// Exercise 5: Data Point Struct (8 minutes)
// Data for AI: Model a data point for machine learning
fn exercise_5() {
    // TODO: Define struct DataPoint {
    //   features: Vec<f64>,
    //   label: String,
    //   timestamp: u64,
    // }
    
    // TODO: Implement methods:
    //   - new(features: Vec<f64>, label: String) -> DataPoint
    //   - feature_count(&self) -> usize
    //   - normalize(&mut self)  // Normalize features to 0-1 range
    
    // TODO: Create sample data points and test methods
    // let mut point = DataPoint::new(vec![1.0, 2.0, 3.0], "positive".to_string());
    // println!("Features: {}", point.feature_count());
    // point.normalize();
    
    println!("  Expected: DataPoint created with features normalized");
}

// TODO: Define DataPoint struct and impl block
// struct DataPoint {
//     features: Vec<f64>,
//     label: String,
//     timestamp: u64,
// }
//
// impl DataPoint {
//     fn new(features: Vec<f64>, label: String) -> DataPoint {
//         use std::time::{SystemTime, UNIX_EPOCH};
//         let timestamp = SystemTime::now()
//             .duration_since(UNIX_EPOCH)
//             .unwrap()
//             .as_secs();
//         
//         DataPoint {
//             features,
//             label,
//             timestamp,
//         }
//     }
//     
//     fn feature_count(&self) -> usize {
//         self.features.len()
//     }
//     
//     fn normalize(&mut self) {
//         if self.features.is_empty() {
//             return;
//         }
//         
//         let min = self.features.iter().cloned().fold(f64::INFINITY, f64::min);
//         let max = self.features.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
//         
//         if max - min > 0.0 {
//             for feature in &mut self.features {
//                 *feature = (*feature - min) / (max - min);
//             }
//         }
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_struct_creation() {
        struct Point {
            x: i32,
            y: i32,
        }
        
        let p = Point { x: 5, y: 10 };
        assert_eq!(p.x, 5);
        assert_eq!(p.y, 10);
    }

    #[test]
    fn test_method() {
        struct Rectangle {
            width: f64,
            height: f64,
        }
        
        impl Rectangle {
            fn area(&self) -> f64 {
                self.width * self.height
            }
        }
        
        let rect = Rectangle { width: 5.0, height: 3.0 };
        assert_eq!(rect.area(), 15.0);
    }
}
