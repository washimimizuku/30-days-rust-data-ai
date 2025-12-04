// Day 14: Closures - Exercises

fn main() {
    println!("🦀 Day 14: Closures - Exercises\n");

    println!("📝 Exercise 1: Basic Closures");
    exercise_1();

    println!("\n📝 Exercise 2: Capturing Environment");
    exercise_2();

    println!("\n📝 Exercise 3: Closures with Iterators");
    exercise_3();

    println!("\n📝 Exercise 4: Higher-Order Functions");
    exercise_4();

    println!("\n📝 Exercise 5: Data Processing Pipeline");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Basic Closures (8 minutes)
fn exercise_1() {
    // TODO: Create closure that squares a number
    // TODO: Create closure that checks if number is even
    // TODO: Create closure that formats a string with prefix
    // TODO: Test all closures
    
    println!("  Expected: Various closure results");
}

// Exercise 2: Capturing Environment (8 minutes)
fn exercise_2() {
    // TODO: Create a closure that uses a captured variable
    // TODO: Create a closure that modifies a captured variable
    // TODO: Test both closures
    
    println!("  Expected: Captured variables used");
}

// Exercise 3: Closures with Iterators (8 minutes)
fn exercise_3() {
    // TODO: Create function filter_and_transform
    // TODO: Test with [1, 2, 3, 4, 5, 6] and threshold 3
    
    println!("  Expected: [16, 25, 36]");
}

// Exercise 4: Higher-Order Functions (8 minutes)
fn exercise_4() {
    // TODO: Create function apply_twice
    // TODO: Test with different closures
    
    println!("  Expected: Function applied twice");
}

// Exercise 5: Data Processing Pipeline (8 minutes)
fn exercise_5() {
    // TODO: Create function process_dataset
    // TODO: Test with different transformations
    
    println!("  Expected: Transformed datasets");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_closure_basics() {
        let add = |x, y| x + y;
        assert_eq!(add(2, 3), 5);
    }
}
