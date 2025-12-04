// Day 12: Collections - Complete Solution

use std::collections::HashMap;

fn main() {
    println!("🦀 Day 12: Collections - Vec, HashMap - Complete Solution\n");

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

// Exercise 1: Vector Basics
fn exercise_1() {
    let mut v: Vec<i32> = (1..=10).collect();
    println!("  Initial vector: {:?}", v);
    
    v.push(11);
    v.push(12);
    println!("  After adding 11, 12: {:?}", v);
    
    v.pop();
    println!("  After removing last: {:?}", v);
    println!("  Length: {}", v.len());
}

// Exercise 2: Vector Iteration
fn exercise_2() {
    let mut v = vec![1, 2, 3, 4, 5];
    println!("  Original: {:?}", v);
    
    double_values(&mut v);
    println!("  Doubled: {:?}", v);
    
    let sum = sum_values(&v);
    println!("  Sum: {}", sum);
}

fn double_values(v: &mut Vec<i32>) {
    for num in v.iter_mut() {
        *num *= 2;
    }
}

fn sum_values(v: &Vec<i32>) -> i32 {
    v.iter().sum()
}

// Exercise 3: HashMap Basics
fn exercise_3() {
    let mut scores = HashMap::new();
    
    scores.insert(String::from("Alice"), 95);
    scores.insert(String::from("Bob"), 87);
    scores.insert(String::from("Charlie"), 92);
    
    println!("  Initial scores:");
    for (name, score) in &scores {
        println!("    {}: {}", name, score);
    }
    
    // Look up a score
    let alice_score = scores.get("Alice");
    println!("\n  Alice's score: {:?}", alice_score);
    
    // Update a score
    scores.insert(String::from("Bob"), 90);
    println!("  Bob's updated score: {}", scores.get("Bob").unwrap());
}

// Exercise 4: Word Frequency Counter
fn exercise_4() {
    let text = "the quick brown fox jumps over the lazy dog";
    let frequencies = word_frequency(text);
    
    println!("  Word frequencies:");
    let mut words: Vec<_> = frequencies.iter().collect();
    words.sort_by_key(|&(word, _)| word);
    
    for (word, count) in words {
        println!("    {}: {}", word, count);
    }
}

fn word_frequency(text: &str) -> HashMap<String, usize> {
    let mut map = HashMap::new();
    
    for word in text.split_whitespace() {
        let count = map.entry(word.to_string()).or_insert(0);
        *count += 1;
    }
    
    map
}

// Exercise 5: Data Aggregation
fn exercise_5() {
    let mut experiments = HashMap::new();
    
    experiments.insert(
        String::from("A"),
        vec![10.5, 11.2, 10.8, 11.0, 10.9],
    );
    experiments.insert(
        String::from("B"),
        vec![15.1, 14.8, 15.3, 15.0],
    );
    experiments.insert(
        String::from("C"),
        vec![20.0, 19.5, 20.2, 19.8, 20.1, 19.9],
    );
    
    calculate_stats(&experiments);
}

fn calculate_stats(data: &HashMap<String, Vec<f64>>) {
    println!("  Experiment Statistics:");
    
    let mut experiments: Vec<_> = data.iter().collect();
    experiments.sort_by_key(|&(name, _)| name);
    
    for (name, measurements) in experiments {
        let count = measurements.len();
        let sum: f64 = measurements.iter().sum();
        let mean = sum / count as f64;
        let min = measurements.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = measurements.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        
        println!("\n  Experiment {}:", name);
        println!("    Measurements: {}", count);
        println!("    Mean: {:.2}", mean);
        println!("    Min: {:.2}", min);
        println!("    Max: {:.2}", max);
        println!("    Range: {:.2}", max - min);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double_values() {
        let mut v = vec![1, 2, 3];
        double_values(&mut v);
        assert_eq!(v, vec![2, 4, 6]);
    }

    #[test]
    fn test_sum_values() {
        let v = vec![1, 2, 3, 4, 5];
        assert_eq!(sum_values(&v), 15);
    }

    #[test]
    fn test_word_frequency() {
        let text = "the quick brown fox jumps over the lazy dog";
        let freq = word_frequency(text);
        assert_eq!(freq.get("the"), Some(&2));
        assert_eq!(freq.get("quick"), Some(&1));
    }

    #[test]
    fn test_calculate_stats() {
        let mut data = HashMap::new();
        data.insert(String::from("A"), vec![1.0, 2.0, 3.0]);
        
        // Just test it doesn't panic
        calculate_stats(&data);
    }
}
