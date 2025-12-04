// Day 12: Collections - Exercises

fn main() {
    println!("🦀 Day 12: Collections - Vec, HashMap - Exercises\n");

    println!("📝 Exercise 1: Vector Basics");
    exercise_1();

    println!("\n📝 Exercise 2: Vector Iteration");
    exercise_2();

    println!("\n📝 Exercise 3: HashMap Basics");
    exercise_3();

    println!("\n📝 Exercise 4: Word Frequency Counter");
    exercise_4();

    println!("\n📝 Exercise 5: Data Aggregation");
    exercise_5();

    println!("\n✅ All exercises complete!");
}

// Exercise 1: Vector Basics (8 minutes)
fn exercise_1() {
    // TODO: Create a vector with numbers 1-10
    // TODO: Add 11 and 12 to the end
    // TODO: Remove the last element
    // TODO: Print the length and all elements
    
    println!("  Expected: Length 11, elements 1-11");
}

// Exercise 2: Vector Iteration (8 minutes)
fn exercise_2() {
    // TODO: Create function double_values(v: &mut Vec<i32>)
    // TODO: Create function sum_values(v: &Vec<i32>) -> i32
    // TODO: Test both functions
    
    println!("  Expected: Doubled values and sum");
}

// Exercise 3: HashMap Basics (8 minutes)
fn exercise_3() {
    // TODO: Create a HashMap<String, i32> for student scores
    // TODO: Add at least 3 students
    // TODO: Look up a student's score
    // TODO: Update a score
    // TODO: Print all students and scores
    
    println!("  Expected: Student scores displayed");
}

// Exercise 4: Word Frequency Counter (8 minutes)
fn exercise_4() {
    // TODO: Create function word_frequency(text: &str) -> HashMap<String, usize>
    // TODO: Test with "the quick brown fox jumps over the lazy dog"
    // TODO: Print words and their frequencies
    
    println!("  Expected: Word frequencies (the: 2, others: 1)");
}

// Exercise 5: Data Aggregation (8 minutes)
fn exercise_5() {
    // TODO: Create HashMap<String, Vec<f64>> for experiment results
    // TODO: Create function calculate_stats
    // TODO: Test with sample data
    
    println!("  Expected: Statistics for each experiment");
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_vec_basics() {
        let mut v = vec![1, 2, 3];
        v.push(4);
        assert_eq!(v.len(), 4);
        assert_eq!(v.pop(), Some(4));
    }
}
