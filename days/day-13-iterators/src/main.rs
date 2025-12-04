// Day 13: Iterators - Exercises

fn main() {
    println!("🦀 Day 13: Iterators - Exercises\n");

    println!("📝 Exercise 1: Basic Iterator Operations");
    exercise_1();

    println!("\n📝 Exercise 2: Chaining Operations");
    exercise_2();

    println!("\n📝 Exercise 3: Fold and Reduce");
    exercise_3();

    println!("\n📝 Exercise 4: Custom Iterator Logic");
    exercise_4();

    println!("\n📝 Exercise 5: Data Transformation Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Basic Iterator Operations (8 minutes)
fn exercise_1() {
    // TODO: Create function square_evens(numbers: &[i32]) -> Vec<i32>
    // TODO: Test with [1, 2, 3, 4, 5, 6]
    
    println!("  Expected: [4, 16, 36]");
}

// Exercise 2: Chaining Operations (8 minutes)
fn exercise_2() {
    // TODO: Create function process_strings(strings: &[&str]) -> Vec<String>
    // TODO: Test with ["hi", "hello", "rust", "programming"]
    
    println!("  Expected: [HELLO, RUST, PROGRAMMING]");
}

// Exercise 3: Fold and Reduce (8 minutes)
fn exercise_3() {
    // TODO: Create function product(numbers: &[i32]) -> i32
    // TODO: Create function max_value(numbers: &[i32]) -> Option<i32>
    // TODO: Test both functions
    
    println!("  Expected: Product and max value");
}

// Exercise 4: Custom Iterator Logic (8 minutes)
fn exercise_4() {
    // TODO: Create function top_n_scores(scores: &[i32], n: usize) -> Vec<i32>
    // TODO: Test with [85, 92, 78, 95, 88, 91] and n=3
    
    println!("  Expected: [95, 92, 91]");
}

// Exercise 5: Data Transformation Pipeline (8 minutes)
fn exercise_5() {
    // TODO: Create function preprocess_data(data: &[f64]) -> Vec<f64>
    // TODO: Test with [1.0, 2.0, 100.0, 3.0, f64::NAN, 4.0, 5.0]
    
    println!("  Expected: Cleaned and normalized data");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_iterator_basics() {
        let v = vec![1, 2, 3];
        let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
        assert_eq!(doubled, vec![2, 4, 6]);
    }
}
