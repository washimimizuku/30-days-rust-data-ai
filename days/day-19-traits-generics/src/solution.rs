// Day 19: Traits and Generics - Complete Solution
use std::fmt::Debug;

fn main() {
    println!("🦀 Day 19: Traits and Generics - Complete Solution\n");
    
    println!("📝 Exercise 1: Define and Implement Trait");
    let book = Book { title: "Rust Programming".to_string(), pages: 300 };
    let movie = Movie { title: "The Matrix".to_string(), duration: 136 };
    println!("  Book: {}", book.describe());
    println!("  Movie: {}", movie.describe());
    
    println!("\n📝 Exercise 2: Generic Data Structure");
    let mut int_container = Container::new(42);
    println!("  Container value: {}", int_container.get());
    int_container.set(100);
    println!("  Updated value: {}", int_container.get());
    
    let string_container = Container::new("Hello".to_string());
    println!("  String container: {}", string_container.get());
    
    println!("\n📝 Exercise 3: Generic Function with Trait Bounds");
    let numbers = vec![3, 7, 2, 9, 1];
    if let Some(max) = find_max(&numbers) {
        println!("  Max of {:?}: {}", numbers, max);
    }
    
    println!("\n📝 Exercise 4: Multiple Trait Bounds");
    let data = ProcessableData { value: 42 };
    process_and_print(&data);
    
    println!("\n📝 Exercise 5: Data Processing Pipeline");
    let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
    
    let normalizer = Normalizer;
    let normalized = apply_pipeline(&data, &normalizer);
    println!("  Original: {:?}", data);
    println!("  Normalized: {:?}", normalized);
    
    let scaler = Scaler { factor: 10.0 };
    let scaled = apply_pipeline(&data, &scaler);
    println!("  Scaled: {:?}", scaled);
    
    println!("\n✅ All exercises complete!");
}

// Exercise 1: Define and Implement Trait
trait Describable {
    fn describe(&self) -> String;
}

struct Book {
    title: String,
    pages: u32,
}

impl Describable for Book {
    fn describe(&self) -> String {
        format!("Book: '{}' ({} pages)", self.title, self.pages)
    }
}

struct Movie {
    title: String,
    duration: u32,
}

impl Describable for Movie {
    fn describe(&self) -> String {
        format!("Movie: '{}' ({} minutes)", self.title, self.duration)
    }
}

// Exercise 2: Generic Data Structure
struct Container<T> {
    value: T,
}

impl<T> Container<T> {
    fn new(value: T) -> Self {
        Container { value }
    }
    
    fn get(&self) -> &T {
        &self.value
    }
    
    fn set(&mut self, value: T) {
        self.value = value;
    }
}

// Exercise 3: Generic Function with Trait Bounds
fn find_max<T: PartialOrd>(items: &[T]) -> Option<&T> {
    if items.is_empty() {
        return None;
    }
    
    let mut max = &items[0];
    for item in items.iter().skip(1) {
        if item > max {
            max = item;
        }
    }
    
    Some(max)
}

// Exercise 4: Multiple Trait Bounds
trait Processable {
    fn process(&self) -> String;
}

#[derive(Debug)]
struct ProcessableData {
    value: i32,
}

impl Processable for ProcessableData {
    fn process(&self) -> String {
        format!("Processed: {}", self.value * 2)
    }
}

fn process_and_print<T: Processable + Debug>(item: &T) {
    println!("  Item: {:?}", item);
    println!("  Result: {}", item.process());
}

// Exercise 5: Data Processing Pipeline
trait DataTransform {
    fn transform(&self, data: f64) -> f64;
}

struct Normalizer;

impl DataTransform for Normalizer {
    fn transform(&self, data: f64) -> f64 {
        // Simple normalization: scale to [0, 1]
        data / 10.0
    }
}

struct Scaler {
    factor: f64,
}

impl DataTransform for Scaler {
    fn transform(&self, data: f64) -> f64 {
        data * self.factor
    }
}

struct Logger;

impl DataTransform for Logger {
    fn transform(&self, data: f64) -> f64 {
        data.ln()
    }
}

fn apply_pipeline<T: DataTransform>(data: &[f64], transform: &T) -> Vec<f64> {
    data.iter().map(|&x| transform.transform(x)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_describable() {
        let book = Book { title: "Test".to_string(), pages: 100 };
        assert!(book.describe().contains("Test"));
    }

    #[test]
    fn test_container() {
        let mut container = Container::new(42);
        assert_eq!(*container.get(), 42);
        container.set(100);
        assert_eq!(*container.get(), 100);
    }

    #[test]
    fn test_find_max() {
        let numbers = vec![3, 7, 2, 9, 1];
        assert_eq!(find_max(&numbers), Some(&9));
        
        let empty: Vec<i32> = vec![];
        assert_eq!(find_max(&empty), None);
    }

    #[test]
    fn test_processable() {
        let data = ProcessableData { value: 10 };
        assert_eq!(data.process(), "Processed: 20");
    }

    #[test]
    fn test_data_transform() {
        let data = vec![10.0, 20.0, 30.0];
        let normalizer = Normalizer;
        let result = apply_pipeline(&data, &normalizer);
        assert_eq!(result, vec![1.0, 2.0, 3.0]);
        
        let scaler = Scaler { factor: 2.0 };
        let result = apply_pipeline(&data, &scaler);
        assert_eq!(result, vec![20.0, 40.0, 60.0]);
    }
}
