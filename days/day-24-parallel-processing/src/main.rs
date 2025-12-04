/*
Day 24: Parallel Processing with Rayon - Exercises
Complete each exercise below. Run with: cargo run --release
*/

use rayon::prelude::*;
use std::time::Instant;

fn main() {
    println!("Day 24: Parallel Processing with Rayon\n");
    
    // Exercise 1: Parallel Sum of Squares
    println!("Exercise 1: Sum of Squares");
    exercise_1();
    println!();
    
    // Exercise 2: Parallel Filter and Map
    println!("Exercise 2: Filter and Map");
    exercise_2();
    println!();
    
    // Exercise 3: Parallel Data Processing
    println!("Exercise 3: Sales Data Processing");
    exercise_3();
    println!();
    
    // Exercise 4: Performance Comparison
    println!("Exercise 4: Performance Comparison");
    exercise_4();
    println!();
    
    // Exercise 5: Data for AI - Parallel Feature Extraction
    println!("Exercise 5: Data for AI - Feature Extraction");
    exercise_5();
}

// Exercise 1: Parallel Sum of Squares
fn exercise_1() {
    let data: Vec<i32> = (1..=1000).collect();
    
    // TODO: Implement sequential version
    // fn sum_of_squares_sequential(data: &[i32]) -> i64 {
    //     data.iter().map(|&x| (x as i64) * (x as i64)).sum()
    // }
    
    // TODO: Implement parallel version
    // fn sum_of_squares_parallel(data: &[i32]) -> i64 {
    //     data.par_iter().map(|&x| (x as i64) * (x as i64)).sum()
    // }
    
    // Your code here:
    
    
    // TODO: Compare results
    // let seq_result = sum_of_squares_sequential(&data);
    // let par_result = sum_of_squares_parallel(&data);
    // println!("Sequential: {}", seq_result);
    // println!("Parallel: {}", par_result);
}

// Exercise 2: Parallel Filter and Map
fn exercise_2() {
    let numbers: Vec<i32> = (1..=10000).collect();
    
    // TODO: Filter numbers > 5000, square them, collect results
    // Sequential version:
    // let result: Vec<i64> = numbers.iter()
    //     .filter(|&&x| x > 5000)
    //     .map(|&x| (x as i64) * (x as i64))
    //     .collect();
    
    // TODO: Parallel version (just add par_!)
    // let result: Vec<i64> = numbers.par_iter()
    //     .filter(|&&x| x > 5000)
    //     .map(|&x| (x as i64) * (x as i64))
    //     .collect();
    
    // Your code here:
    
    
    // TODO: Print first 5 results
}

// Exercise 3: Parallel Sum by Category
fn exercise_3() {
    let sales = vec![100.0, 200.0, 150.0, 300.0, 250.0, 175.0, 225.0, 400.0];
    
    // TODO: Calculate total sales (parallel)
    // let total: f64 = sales.par_iter().sum();
    
    // Your code here:
    
    
    // TODO: Find maximum sale (parallel)
    // let max = sales.par_iter().cloned().max_by(|a, b| a.partial_cmp(b).unwrap());
    
    // Your code here:
    
    
    // TODO: Print results
}

// Exercise 4: Performance Comparison (Simple)
fn exercise_4() {
    let data: Vec<i32> = (1..=1_000_000).collect();
    
    // TODO: Time sequential sum
    // let start = Instant::now();
    // let seq_sum: i64 = data.iter().map(|&x| x as i64).sum();
    // let seq_time = start.elapsed();
    
    // Your code here:
    
    
    // TODO: Time parallel sum
    // let start = Instant::now();
    // let par_sum: i64 = data.par_iter().map(|&x| x as i64).sum();
    // let par_time = start.elapsed();
    
    // Your code here:
    
    
    // TODO: Print times and speedup
}

// Exercise 5: Data for AI - Process Sensor Readings
fn exercise_5() {
    // Simulate sensor readings (temperature data)
    let sensor_data: Vec<f64> = (0..10000)
        .map(|i| 20.0 + (i as f64 * 0.01))
        .collect();
    
    // TODO: Convert Celsius to Fahrenheit in parallel
    // Formula: F = C * 9/5 + 32
    // let fahrenheit: Vec<f64> = sensor_data.par_iter()
    //     .map(|&c| c * 9.0 / 5.0 + 32.0)
    //     .collect();
    
    // Your code here:
    
    
    // TODO: Calculate average temperature (parallel)
    // let avg: f64 = sensor_data.par_iter().sum::<f64>() / sensor_data.len() as f64;
    
    // Your code here:
    
    
    // TODO: Print first 5 converted values and average
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum() {
        let data: Vec<i32> = (1..=100).collect();
        let seq_sum: i64 = data.iter().map(|&x| (x as i64) * (x as i64)).sum();
        let par_sum: i64 = data.par_iter().map(|&x| (x as i64) * (x as i64)).sum();
        assert_eq!(seq_sum, par_sum);
    }

    #[test]
    fn test_parallel_filter() {
        let numbers: Vec<i32> = (1..=100).collect();
        let seq: Vec<i32> = numbers.iter().filter(|&&x| x > 50).cloned().collect();
        let par: Vec<i32> = numbers.par_iter().filter(|&&x| x > 50).cloned().collect();
        assert_eq!(seq.len(), par.len());
    }
}
