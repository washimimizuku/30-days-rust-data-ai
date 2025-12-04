/*
Day 24: Parallel Processing with Rayon - Solution
This demonstrates how to use Rayon for parallel data processing
*/

use rayon::prelude::*;
use std::collections::HashMap;
use std::time::Instant;

fn main() {
    println!("Day 24: Parallel Processing with Rayon - Solutions\n");
    
    println!("Exercise 1: Sum of Squares");
    exercise_1();
    println!();
    
    println!("Exercise 2: Filter and Map");
    exercise_2();
    println!();
    
    println!("Exercise 3: Sales Data Processing");
    exercise_3();
    println!();
    
    println!("Exercise 4: Performance Comparison");
    exercise_4();
    println!();
    
    println!("Exercise 5: Data for AI - Feature Extraction");
    exercise_5();
}

// Exercise 1: Parallel Sum of Squares
fn exercise_1() {
    let data: Vec<i32> = (1..=1000).collect();
    
    // Sequential version
    fn sum_of_squares_sequential(data: &[i32]) -> i64 {
        data.iter().map(|&x| (x as i64) * (x as i64)).sum()
    }
    
    // Parallel version
    fn sum_of_squares_parallel(data: &[i32]) -> i64 {
        data.par_iter().map(|&x| (x as i64) * (x as i64)).sum()
    }
    
    let seq_result = sum_of_squares_sequential(&data);
    let par_result = sum_of_squares_parallel(&data);
    
    println!("Sequential result: {}", seq_result);
    println!("Parallel result: {}", par_result);
    println!("Results match: {}", seq_result == par_result);
}

// Exercise 2: Parallel Filter and Map
fn exercise_2() {
    let numbers: Vec<i32> = (1..=10000).collect();
    
    // Sequential version
    let start = Instant::now();
    let seq_result: Vec<i64> = numbers
        .iter()
        .filter(|&&x| x > 5000)
        .map(|&x| (x as i64) * (x as i64))
        .collect();
    let seq_time = start.elapsed();
    
    // Parallel version
    let start = Instant::now();
    let par_result: Vec<i64> = numbers
        .par_iter()
        .filter(|&&x| x > 5000)
        .map(|&x| (x as i64) * (x as i64))
        .collect();
    let par_time = start.elapsed();
    
    println!("Filtered {} numbers", seq_result.len());
    println!("First 5 results: {:?}", &par_result[..5]);
    println!("Sequential time: {:?}", seq_time);
    println!("Parallel time: {:?}", par_time);
}

// Exercise 3: Parallel Data Processing
#[derive(Debug, Clone)]
struct Sale {
    amount: f64,
    region: String,
}

fn exercise_3() {
    // Create sample sales data
    let sales = vec![
        Sale { amount: 100.0, region: "North".to_string() },
        Sale { amount: 200.0, region: "South".to_string() },
        Sale { amount: 150.0, region: "North".to_string() },
        Sale { amount: 300.0, region: "East".to_string() },
        Sale { amount: 250.0, region: "South".to_string() },
        Sale { amount: 175.0, region: "West".to_string() },
        Sale { amount: 225.0, region: "North".to_string() },
        Sale { amount: 400.0, region: "East".to_string() },
    ];
    
    // Method 1: Using fold and reduce
    let totals = sales
        .par_iter()
        .fold(
            || HashMap::new(),
            |mut acc, sale| {
                *acc.entry(sale.region.clone()).or_insert(0.0) += sale.amount;
                acc
            },
        )
        .reduce(
            || HashMap::new(),
            |mut acc, map| {
                for (region, amount) in map {
                    *acc.entry(region).or_insert(0.0) += amount;
                }
                acc
            },
        );
    
    println!("Total sales by region:");
    for (region, total) in &totals {
        println!("  {}: ${:.2}", region, total);
    }
    
    // Method 2: Group by region first, then parallel sum
    let regions = vec!["North", "South", "East", "West"];
    let region_totals: Vec<(String, f64)> = regions
        .par_iter()
        .map(|&region| {
            let total: f64 = sales
                .iter()
                .filter(|s| s.region == region)
                .map(|s| s.amount)
                .sum();
            (region.to_string(), total)
        })
        .collect();
    
    println!("\nAlternative method:");
    for (region, total) in region_totals {
        println!("  {}: ${:.2}", region, total);
    }
}

// Exercise 4: Performance Comparison
fn exercise_4() {
    let data: Vec<i32> = (1..=10_000_000).collect();
    
    println!("Processing {} elements...", data.len());
    
    // Sequential
    let start = Instant::now();
    let seq_sum: i64 = data.iter().map(|&x| (x as i64) * (x as i64)).sum();
    let seq_time = start.elapsed();
    
    // Parallel
    let start = Instant::now();
    let par_sum: i64 = data.par_iter().map(|&x| (x as i64) * (x as i64)).sum();
    let par_time = start.elapsed();
    
    let speedup = seq_time.as_secs_f64() / par_time.as_secs_f64();
    
    println!("Sequential: {:?} (result: {})", seq_time, seq_sum);
    println!("Parallel: {:?} (result: {})", par_time, par_sum);
    println!("Speedup: {:.2}x", speedup);
    println!("Results match: {}", seq_sum == par_sum);
}

// Exercise 5: Data for AI - Parallel Feature Extraction
#[derive(Debug, Clone)]
struct DataPoint {
    id: usize,
    values: Vec<f64>,
}

#[derive(Debug)]
struct Features {
    id: usize,
    mean: f64,
    std_dev: f64,
    min: f64,
    max: f64,
}

fn exercise_5() {
    // Create sample dataset (simulating sensor readings)
    let dataset: Vec<DataPoint> = (0..1000)
        .map(|i| DataPoint {
            id: i,
            values: (0..100)
                .map(|j| 50.0 + (i as f64 * 0.1) + (j as f64 * 0.05))
                .collect(),
        })
        .collect();
    
    println!("Processing {} data points with {} features each...", 
             dataset.len(), dataset[0].values.len());
    
    // Feature extraction function
    fn extract_features(point: &DataPoint) -> Features {
        let n = point.values.len() as f64;
        let mean = point.values.iter().sum::<f64>() / n;
        
        let variance = point.values.iter()
            .map(|x| (x - mean).powi(2))
            .sum::<f64>() / n;
        let std_dev = variance.sqrt();
        
        let min = point.values.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = point.values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        
        Features {
            id: point.id,
            mean,
            std_dev,
            min,
            max,
        }
    }
    
    // Sequential processing
    let start = Instant::now();
    let seq_features: Vec<Features> = dataset
        .iter()
        .map(extract_features)
        .collect();
    let seq_time = start.elapsed();
    
    // Parallel processing
    let start = Instant::now();
    let par_features: Vec<Features> = dataset
        .par_iter()
        .map(extract_features)
        .collect();
    let par_time = start.elapsed();
    
    println!("\nSequential time: {:?}", seq_time);
    println!("Parallel time: {:?}", par_time);
    println!("Speedup: {:.2}x", seq_time.as_secs_f64() / par_time.as_secs_f64());
    
    println!("\nFirst 5 feature sets:");
    for features in par_features.iter().take(5) {
        println!(
            "  ID {}: mean={:.2}, std={:.2}, min={:.2}, max={:.2}",
            features.id, features.mean, features.std_dev, features.min, features.max
        );
    }
    
    // Bonus: Parallel aggregation
    let overall_mean = par_features.par_iter()
        .map(|f| f.mean)
        .sum::<f64>() / par_features.len() as f64;
    
    println!("\nOverall mean across all data points: {:.2}", overall_mean);
}

// Bonus: Advanced parallel patterns
#[allow(dead_code)]
fn bonus_examples() {
    println!("\n=== Bonus: Advanced Parallel Patterns ===\n");
    
    // 1. Parallel chunks for better cache locality
    let data: Vec<i32> = (1..=1000).collect();
    let chunk_sums: Vec<i32> = data
        .par_chunks(100)
        .map(|chunk| chunk.iter().sum())
        .collect();
    println!("Chunk sums: {:?}", &chunk_sums[..5]);
    
    // 2. Parallel sort
    let mut data: Vec<i32> = (1..=1000).rev().collect();
    data.par_sort();
    println!("First 5 sorted: {:?}", &data[..5]);
    
    // 3. Parallel find
    let data: Vec<i32> = (1..=1000).collect();
    let found = data.par_iter().find_any(|&&x| x == 500);
    println!("Found: {:?}", found);
    
    // 4. Parallel partition
    let data: Vec<i32> = (1..=100).collect();
    let (evens, odds): (Vec<_>, Vec<_>) = data
        .par_iter()
        .partition(|&&x| x % 2 == 0);
    println!("Evens: {}, Odds: {}", evens.len(), odds.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum_correctness() {
        let data: Vec<i32> = (1..=1000).collect();
        let seq_sum: i64 = data.iter().map(|&x| (x as i64) * (x as i64)).sum();
        let par_sum: i64 = data.par_iter().map(|&x| (x as i64) * (x as i64)).sum();
        assert_eq!(seq_sum, par_sum);
    }

    #[test]
    fn test_parallel_filter_correctness() {
        let numbers: Vec<i32> = (1..=1000).collect();
        let seq: Vec<i32> = numbers.iter().filter(|&&x| x > 500).cloned().collect();
        let par: Vec<i32> = numbers.par_iter().filter(|&&x| x > 500).cloned().collect();
        assert_eq!(seq.len(), par.len());
    }

    #[test]
    fn test_feature_extraction() {
        let point = DataPoint {
            id: 0,
            values: vec![1.0, 2.0, 3.0, 4.0, 5.0],
        };
        
        let mean = point.values.iter().sum::<f64>() / point.values.len() as f64;
        assert_eq!(mean, 3.0);
    }

    #[test]
    fn test_parallel_fold_reduce() {
        let sales = vec![
            Sale { amount: 100.0, region: "North".to_string() },
            Sale { amount: 200.0, region: "North".to_string() },
        ];
        
        let totals = sales
            .par_iter()
            .fold(
                || HashMap::new(),
                |mut acc, sale| {
                    *acc.entry(sale.region.clone()).or_insert(0.0) += sale.amount;
                    acc
                },
            )
            .reduce(
                || HashMap::new(),
                |mut acc, map| {
                    for (region, amount) in map {
                        *acc.entry(region).or_insert(0.0) += amount;
                    }
                    acc
                },
            );
        
        assert_eq!(totals.get("North"), Some(&300.0));
    }
}
