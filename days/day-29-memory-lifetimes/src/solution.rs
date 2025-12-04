// Day 29: Memory Management and Lifetimes - Complete Solution

use std::rc::Rc;
use std::cell::RefCell;

fn main() {
    println!("🦀 Day 29: Memory Management and Lifetimes - Complete Solution\n");
    
    println!("📝 Exercise 1: Basic Lifetime Annotations");
    let s1 = String::from("hello");
    let s2 = String::from("hi");
    let result = longest(&s1, &s2);
    println!("  ✓ Longest string: {}", result);
    
    println!("\n📝 Exercise 2: Struct with Lifetimes");
    let data = vec![1, 2, 3, 4, 5];
    let holder = DataHolder::new(&data, "test data");
    println!("  ✓ Data holder label: {}", holder.label);
    println!("  ✓ Sum: {}", holder.sum());
    println!("  ✓ Average: {:.2}", holder.average());
    
    println!("\n📝 Exercise 3: Multiple Lifetimes");
    let first = String::from("first");
    let second = String::from("second");
    let result = first_or_second(&first, &second, true);
    println!("  ✓ Selected: {}", result);
    
    println!("\n📝 Exercise 4: Lifetime Bounds");
    let numbers = vec![1, 2, 3, 4, 5];
    let context = String::from("processing numbers");
    let result = process_with_context(&numbers, &context);
    println!("  ✓ Context returned: {}", result);
    
    println!("\n📝 Exercise 5: Data Processing with Lifetimes");
    let values = vec![1.5, -2.0, 3.5, -4.0, 5.5];
    let processor = DataProcessor::new(&values, "ML Dataset");
    println!("  ✓ Dataset: {}", processor.name);
    println!("  ✓ Mean: {:.2}", processor.mean());
    println!("  ✓ Positive values: {:?}", processor.filter_positive());
    println!("  ✓ Normalized: {:?}", processor.normalize());
    
    println!("\n🧠 Advanced: Smart Pointers");
    demonstrate_smart_pointers();
    
    println!("\n✅ All exercises complete!");
    println!("\n💡 Key Lifetime Concepts:");
    println!("  • Lifetimes ensure references are always valid");
    println!("  • Most lifetimes are inferred automatically");
    println!("  • Explicit annotations needed for ambiguous cases");
    println!("  • Lifetimes enable zero-copy data processing");
}

// Exercise 1: Basic Lifetime Annotations (8 min)
// The lifetime 'a indicates that the returned reference will be valid
// as long as both input references are valid
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Alternative: Return the first string if lengths are equal
fn longest_or_first<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() {
        x
    } else {
        y
    }
}

// Exercise 2: Struct with Lifetimes (8 min)
// The lifetime parameter 'a indicates that DataHolder cannot outlive
// the data it references
struct DataHolder<'a> {
    data: &'a [i32],
    label: &'a str,
}

impl<'a> DataHolder<'a> {
    fn new(data: &'a [i32], label: &'a str) -> Self {
        DataHolder { data, label }
    }
    
    fn sum(&self) -> i32 {
        self.data.iter().sum()
    }
    
    fn average(&self) -> f64 {
        if self.data.is_empty() {
            return 0.0;
        }
        self.sum() as f64 / self.data.len() as f64
    }
    
    fn max(&self) -> Option<&i32> {
        self.data.iter().max()
    }
}

// Exercise 3: Multiple Lifetimes (8 min)
// Both input lifetimes are the same, output tied to both
fn first_or_second<'a>(first: &'a str, second: &'a str, use_first: bool) -> &'a str {
    if use_first {
        first
    } else {
        second
    }
}

// Alternative: Different lifetimes for inputs
fn select_string<'a, 'b>(first: &'a str, second: &'b str, use_first: bool) -> &'a str
where
    'b: 'a, // 'b must outlive 'a
{
    if use_first {
        first
    } else {
        // This would require 'b: 'a bound
        panic!("Cannot return second with this signature")
    }
}

// Better: Return either with enum
enum StringChoice<'a, 'b> {
    First(&'a str),
    Second(&'b str),
}

fn choose_string<'a, 'b>(first: &'a str, second: &'b str, use_first: bool) -> StringChoice<'a, 'b> {
    if use_first {
        StringChoice::First(first)
    } else {
        StringChoice::Second(second)
    }
}

// Exercise 4: Lifetime Bounds (8 min)
fn process_with_context<'a, T>(data: &[T], context: &'a str) -> &'a str
where
    T: std::fmt::Debug,
{
    println!("Processing {:?} with context: {}", data, context);
    context
}

// Advanced: Generic with lifetime and trait bounds
fn process_and_format<'a, T>(data: &'a [T], prefix: &'a str) -> String
where
    T: std::fmt::Display,
{
    let formatted: Vec<String> = data.iter()
        .map(|item| format!("{}: {}", prefix, item))
        .collect();
    formatted.join(", ")
}

// Exercise 5: Data Processing with Lifetimes (8 min)
struct DataProcessor<'a> {
    values: &'a [f64],
    name: &'a str,
}

impl<'a> DataProcessor<'a> {
    fn new(values: &'a [f64], name: &'a str) -> Self {
        DataProcessor { values, name }
    }
    
    fn mean(&self) -> f64 {
        if self.values.is_empty() {
            return 0.0;
        }
        self.values.iter().sum::<f64>() / self.values.len() as f64
    }
    
    fn filter_positive(&self) -> Vec<f64> {
        self.values.iter()
            .filter(|&&x| x > 0.0)
            .copied()
            .collect()
    }
    
    fn normalize(&self) -> Vec<f64> {
        if self.values.is_empty() {
            return Vec::new();
        }
        
        let min = self.values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = self.values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        let range = max - min;
        
        if range == 0.0 {
            return vec![0.5; self.values.len()];
        }
        
        self.values.iter()
            .map(|&x| (x - min) / range)
            .collect()
    }
    
    // Zero-copy view into data
    fn get_slice(&self, start: usize, end: usize) -> &'a [f64] {
        &self.values[start..end]
    }
}

// Advanced: Nested lifetimes
struct NestedData<'a, 'b> {
    primary: &'a [f64],
    secondary: &'b [f64],
}

impl<'a, 'b> NestedData<'a, 'b> {
    fn new(primary: &'a [f64], secondary: &'b [f64]) -> Self {
        NestedData { primary, secondary }
    }
    
    fn combine(&self) -> Vec<f64> {
        self.primary.iter()
            .chain(self.secondary.iter())
            .copied()
            .collect()
    }
}

// Bonus: Smart Pointers demonstration
fn demonstrate_smart_pointers() {
    println!("\n  📦 Smart Pointers:");
    
    // Box: Heap allocation
    let boxed = Box::new(vec![1, 2, 3, 4, 5]);
    println!("    Box: {:?}", boxed);
    
    // Rc: Reference counting
    let rc1 = Rc::new(vec![10, 20, 30]);
    let rc2 = Rc::clone(&rc1);
    println!("    Rc count: {}", Rc::strong_count(&rc1));
    println!("    Rc data: {:?}", rc1);
    
    // RefCell: Interior mutability
    let data = RefCell::new(vec![1, 2, 3]);
    data.borrow_mut().push(4);
    println!("    RefCell: {:?}", data.borrow());
}

// Static lifetime example
fn get_static_str() -> &'static str {
    "This string lives for the entire program"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("short", "longer"), "longer");
        // When equal length, returns y (second parameter)
        assert_eq!(longest("same", "size"), "size");
    }

    #[test]
    fn test_longest_or_first() {
        assert_eq!(longest_or_first("hello", "hi"), "hello");
        assert_eq!(longest_or_first("ab", "cd"), "ab");
    }

    #[test]
    fn test_data_holder() {
        let data = vec![1, 2, 3, 4, 5];
        let holder = DataHolder::new(&data, "test");
        
        assert_eq!(holder.sum(), 15);
        assert_eq!(holder.average(), 3.0);
        assert_eq!(holder.max(), Some(&5));
    }

    #[test]
    fn test_data_holder_empty() {
        let data = vec![];
        let holder = DataHolder::new(&data, "empty");
        
        assert_eq!(holder.sum(), 0);
        assert_eq!(holder.average(), 0.0);
        assert_eq!(holder.max(), None);
    }

    #[test]
    fn test_first_or_second() {
        assert_eq!(first_or_second("first", "second", true), "first");
        assert_eq!(first_or_second("first", "second", false), "second");
    }

    #[test]
    fn test_process_with_context() {
        let data = vec![1, 2, 3];
        let context = String::from("test context");
        let result = process_with_context(&data, &context);
        assert_eq!(result, "test context");
    }

    #[test]
    fn test_data_processor() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let processor = DataProcessor::new(&values, "test");
        
        assert_eq!(processor.mean(), 3.0);
        assert_eq!(processor.filter_positive(), vec![1.0, 2.0, 3.0, 4.0, 5.0]);
    }

    #[test]
    fn test_data_processor_with_negatives() {
        let values = vec![1.0, -2.0, 3.0, -4.0, 5.0];
        let processor = DataProcessor::new(&values, "mixed");
        
        assert_eq!(processor.filter_positive(), vec![1.0, 3.0, 5.0]);
    }

    #[test]
    fn test_normalize() {
        let values = vec![0.0, 5.0, 10.0];
        let processor = DataProcessor::new(&values, "normalize");
        let normalized = processor.normalize();
        
        assert!((normalized[0] - 0.0).abs() < 0.001);
        assert!((normalized[1] - 0.5).abs() < 0.001);
        assert!((normalized[2] - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_get_slice() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let processor = DataProcessor::new(&values, "slice");
        let slice = processor.get_slice(1, 4);
        
        assert_eq!(slice, &[2.0, 3.0, 4.0]);
    }

    #[test]
    fn test_nested_data() {
        let primary = vec![1.0, 2.0, 3.0];
        let secondary = vec![4.0, 5.0, 6.0];
        let nested = NestedData::new(&primary, &secondary);
        
        assert_eq!(nested.combine(), vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn test_static_str() {
        let s = get_static_str();
        assert_eq!(s, "This string lives for the entire program");
    }
}
