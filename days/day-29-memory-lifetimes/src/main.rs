// Day 29: Memory Management and Lifetimes - Exercises

fn main() {
    println!("🦀 Day 29: Memory Management and Lifetimes - Exercises\n");
    
    println!("📝 Exercise 1: Basic Lifetime Annotations");
    println!("TODO: Implement longest() function with lifetime annotations\n");
    
    println!("📝 Exercise 2: Struct with Lifetimes");
    println!("TODO: Create DataHolder struct with lifetime parameter\n");
    
    println!("📝 Exercise 3: Multiple Lifetimes");
    println!("TODO: Implement function with multiple lifetime parameters\n");
    
    println!("📝 Exercise 4: Lifetime Bounds");
    println!("TODO: Create generic function with lifetime bounds\n");
    
    println!("📝 Exercise 5: Data Processing with Lifetimes");
    println!("TODO: Build zero-copy data processing pipeline\n");
    
    println!("Run solution: cargo run --bin solution");
    println!("Run tests: cargo test");
}

// Exercise 1: Basic Lifetime Annotations (8 min)
// TODO: This function needs lifetime annotations
// Hint: Add <'a> after function name and use 'a for references
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Exercise 2: Struct with Lifetimes (8 min)
// TODO: This struct needs a lifetime parameter
// Hint: Add <'a> after struct name and use 'a for references
struct DataHolder<'a> {
    data: &'a [i32],
    label: &'a str,
}

// TODO: Implement methods for DataHolder
// Hint: Add <'a> after impl and struct name
impl<'a> DataHolder<'a> {
    fn new(data: &'a [i32], label: &'a str) -> Self {
        DataHolder { data, label }
    }
    
    fn sum(&self) -> i32 {
        self.data.iter().sum()
    }
}

// Exercise 3: Multiple Lifetimes (8 min)
// TODO: Add lifetime annotations
// Hint: Both inputs and output can use the same lifetime 'a
fn first_or_second<'a>(first: &'a str, second: &'a str, use_first: bool) -> &'a str {
    if use_first {
        first
    } else {
        second
    }
}

// Exercise 4: Lifetime Bounds (8 min)
// TODO: Add lifetime parameter to generic function
// Hint: Add 'a to function signature and use it for context
fn process_with_context<'a, T>(data: &[T], context: &'a str) -> &'a str
where
    T: std::fmt::Debug,
{
    println!("Processing {:?} with context: {}", data, context);
    context
}

// Exercise 5: Data Processing with Lifetimes (8 min)
// TODO: Add lifetime parameter to this struct
// Hint: Similar to DataHolder, add <'a> and use it for references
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
        self.values.iter().filter(|&&x| x > 0.0).copied().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_longest() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("short", "longer"), "longer");
    }

    #[test]
    fn test_data_holder() {
        let data = vec![1, 2, 3, 4, 5];
        let holder = DataHolder::new(&data, "test");
        assert_eq!(holder.sum(), 15);
    }

    #[test]
    fn test_first_or_second() {
        assert_eq!(first_or_second("first", "second", true), "first");
        assert_eq!(first_or_second("first", "second", false), "second");
    }
}
