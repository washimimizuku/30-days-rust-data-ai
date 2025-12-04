// Day 13: Iterators - Complete Solution

fn main() {
    println!("🦀 Day 13: Iterators - Complete Solution\n");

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

// Exercise 1: Basic Iterator Operations
fn exercise_1() {
    let numbers = [1, 2, 3, 4, 5, 6];
    let result = square_evens(&numbers);
    println!("  Input: {:?}", numbers);
    println!("  Squared evens: {:?}", result);
}

fn square_evens(numbers: &[i32]) -> Vec<i32> {
    numbers.iter()
        .filter(|x| *x % 2 == 0)
        .map(|x| x * x)
        .collect()
}

// Exercise 2: Chaining Operations
fn exercise_2() {
    let strings = ["hi", "hello", "rust", "programming"];
    let result = process_strings(&strings);
    println!("  Input: {:?}", strings);
    println!("  Processed: {:?}", result);
}

fn process_strings(strings: &[&str]) -> Vec<String> {
    strings.iter()
        .filter(|s| s.len() > 3)
        .map(|s| s.to_uppercase())
        .collect()
}

// Exercise 3: Fold and Reduce
fn exercise_3() {
    let numbers = [2, 3, 4, 5];
    
    let prod = product(&numbers);
    println!("  Product of {:?}: {}", numbers, prod);
    
    let max = max_value(&numbers);
    println!("  Max of {:?}: {:?}", numbers, max);
    
    let empty: [i32; 0] = [];
    println!("  Max of empty: {:?}", max_value(&empty));
}

fn product(numbers: &[i32]) -> i32 {
    numbers.iter().fold(1, |acc, x| acc * x)
}

fn max_value(numbers: &[i32]) -> Option<i32> {
    if numbers.is_empty() {
        None
    } else {
        Some(numbers.iter().fold(numbers[0], |acc, &x| acc.max(x)))
    }
}

// Exercise 4: Custom Iterator Logic
fn exercise_4() {
    let scores = [85, 92, 78, 95, 88, 91];
    let top_3 = top_n_scores(&scores, 3);
    println!("  All scores: {:?}", scores);
    println!("  Top 3: {:?}", top_3);
}

fn top_n_scores(scores: &[i32], n: usize) -> Vec<i32> {
    let mut sorted = scores.to_vec();
    sorted.sort_by(|a, b| b.cmp(a));  // Descending order
    sorted.into_iter().take(n).collect()
}

// Exercise 5: Data Transformation Pipeline
fn exercise_5() {
    let data = vec![1.0, 2.0, 100.0, 3.0, f64::NAN, 4.0, 5.0];
    println!("  Raw data: {:?}", data);
    
    let processed = preprocess_data(&data);
    println!("  Processed: {:?}", processed);
    println!("  Count: {} -> {}", data.len(), processed.len());
}

fn preprocess_data(data: &[f64]) -> Vec<f64> {
    // Step 1: Filter out NaN and infinite values
    let clean: Vec<f64> = data.iter()
        .filter(|x| x.is_finite())
        .copied()
        .collect();
    
    if clean.is_empty() {
        return vec![];
    }
    
    // Step 2: Calculate mean and std dev for outlier detection
    let mean: f64 = clean.iter().sum::<f64>() / clean.len() as f64;
    let variance: f64 = clean.iter()
        .map(|x| (x - mean).powi(2))
        .sum::<f64>() / clean.len() as f64;
    let std_dev = variance.sqrt();
    
    // Step 3: Remove outliers (> 3 std devs from mean)
    let no_outliers: Vec<f64> = clean.iter()
        .filter(|&&x| (x - mean).abs() <= 3.0 * std_dev)
        .copied()
        .collect();
    
    if no_outliers.is_empty() {
        return vec![];
    }
    
    // Step 4: Normalize to [0, 1] range
    let min = no_outliers.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = no_outliers.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    
    if max - min == 0.0 {
        return no_outliers;
    }
    
    no_outliers.iter()
        .map(|x| (x - min) / (max - min))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_square_evens() {
        assert_eq!(square_evens(&[1, 2, 3, 4, 5, 6]), vec![4, 16, 36]);
    }

    #[test]
    fn test_process_strings() {
        let result = process_strings(&["hi", "hello", "rust"]);
        assert_eq!(result, vec!["HELLO", "RUST"]);
    }

    #[test]
    fn test_product() {
        assert_eq!(product(&[2, 3, 4]), 24);
        assert_eq!(product(&[1, 2, 3, 4, 5]), 120);
    }

    #[test]
    fn test_max_value() {
        assert_eq!(max_value(&[1, 5, 3, 9, 2]), Some(9));
        assert_eq!(max_value(&[]), None);
    }

    #[test]
    fn test_top_n_scores() {
        let scores = [85, 92, 78, 95, 88, 91];
        assert_eq!(top_n_scores(&scores, 3), vec![95, 92, 91]);
    }

    #[test]
    fn test_preprocess_data() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let result = preprocess_data(&data);
        
        // Should be normalized to [0, 1]
        assert!(result.len() > 0);
        let min = result.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = result.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        assert!((min - 0.0).abs() < 0.0001);
        assert!((max - 1.0).abs() < 0.0001);
    }
}
