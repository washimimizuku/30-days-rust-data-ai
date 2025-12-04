// Day 9: Enums and Pattern Matching - Complete Solution

fn main() {
    println!("🦀 Day 9: Enums and Pattern Matching - Complete Solution\n");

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

// Exercise 1: Basic Enum
fn exercise_1() {
    let lights = [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green];
    
    for light in lights {
        let dur = duration(light);
        println!("  {:?}: {}s", light, dur);
    }
}

#[derive(Debug, Clone, Copy)]
enum TrafficLight {
    Red,
    Yellow,
    Green,
}

fn duration(light: TrafficLight) -> u32 {
    match light {
        TrafficLight::Red => 60,
        TrafficLight::Yellow => 5,
        TrafficLight::Green => 45,
    }
}

// Exercise 2: Enum with Data
fn exercise_2() {
    let circle = Shape::Circle(5.0);
    let rectangle = Shape::Rectangle(4.0, 6.0);
    let triangle = Shape::Triangle(3.0, 4.0, 5.0);
    
    println!("  Circle area: {:.2}", area(circle));
    println!("  Rectangle area: {:.2}", area(rectangle));
    println!("  Triangle area: {:.2}", area(triangle));
}

enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

fn area(shape: Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rectangle(width, height) => width * height,
        Shape::Triangle(a, b, c) => {
            let s = (a + b + c) / 2.0;
            (s * (s - a) * (s - b) * (s - c)).sqrt()
        }
    }
}

// Exercise 3: Option Enum
fn exercise_3() {
    let numbers = [1, 5, 3, 9, 2];
    match find_max(&numbers) {
        Some(max) => println!("  Max of {:?}: {}", numbers, max),
        None => println!("  Empty array"),
    }
    
    let empty: [i32; 0] = [];
    match find_max(&empty) {
        Some(max) => println!("  Max: {}", max),
        None => println!("  Empty array: None"),
    }
}

fn find_max(numbers: &[i32]) -> Option<i32> {
    if numbers.is_empty() {
        None
    } else {
        Some(*numbers.iter().max().unwrap())
    }
}

// Exercise 4: Result Enum
fn exercise_4() {
    match parse_age("25") {
        Ok(age) => println!("  Parsed age: {}", age),
        Err(e) => println!("  Error: {}", e),
    }
    
    match parse_age("invalid") {
        Ok(age) => println!("  Parsed age: {}", age),
        Err(e) => println!("  Error: {}", e),
    }
}

fn parse_age(s: &str) -> Result<u32, String> {
    match s.parse::<u32>() {
        Ok(age) => {
            if age > 150 {
                Err(format!("Age {} is unrealistic", age))
            } else {
                Ok(age)
            }
        }
        Err(_) => Err(format!("'{}' is not a valid age", s)),
    }
}

// Exercise 5: Data Classification
fn exercise_5() {
    let data = vec![
        DataType::Numerical(3.14159),
        DataType::Categorical(String::from("category_a")),
        DataType::Text(String::from("This is a long text that should be truncated to fifty characters maximum")),
        DataType::Missing,
    ];
    
    for (i, item) in data.iter().enumerate() {
        println!("  Data {}: {} -> {}", i + 1, item.type_name(), item.preprocess());
    }
}

enum DataType {
    Numerical(f64),
    Categorical(String),
    Text(String),
    Missing,
}

impl DataType {
    fn preprocess(&self) -> String {
        match self {
            DataType::Numerical(n) => format!("{:.2}", n),
            DataType::Categorical(s) => s.to_uppercase(),
            DataType::Text(s) => {
                if s.len() > 50 {
                    format!("{}...", &s[..50])
                } else {
                    s.clone()
                }
            }
            DataType::Missing => String::from("N/A"),
        }
    }
    
    fn type_name(&self) -> &str {
        match self {
            DataType::Numerical(_) => "Numerical",
            DataType::Categorical(_) => "Categorical",
            DataType::Text(_) => "Text",
            DataType::Missing => "Missing",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_traffic_light() {
        assert_eq!(duration(TrafficLight::Red), 60);
        assert_eq!(duration(TrafficLight::Yellow), 5);
        assert_eq!(duration(TrafficLight::Green), 45);
    }

    #[test]
    fn test_shape_area() {
        let circle = Shape::Circle(5.0);
        assert!((area(circle) - 78.54).abs() < 0.01);
    }

    #[test]
    fn test_find_max() {
        assert_eq!(find_max(&[1, 5, 3, 9, 2]), Some(9));
        assert_eq!(find_max(&[]), None);
    }

    #[test]
    fn test_parse_age() {
        assert_eq!(parse_age("25"), Ok(25));
        assert!(parse_age("invalid").is_err());
    }

    #[test]
    fn test_datatype_preprocess() {
        let num = DataType::Numerical(3.14159);
        assert_eq!(num.preprocess(), "3.14");
        
        let cat = DataType::Categorical(String::from("test"));
        assert_eq!(cat.preprocess(), "TEST");
        
        let missing = DataType::Missing;
        assert_eq!(missing.preprocess(), "N/A");
    }
}
