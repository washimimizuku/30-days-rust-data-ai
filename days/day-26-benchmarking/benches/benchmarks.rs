// Day 26: Criterion Benchmarks

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use std::collections::HashMap;

// Import functions from main.rs
// Note: In a real project, these would be in a lib.rs

fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();
    for i in 0..n {
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
            }
        }
    }
}

fn sum_loop(data: &[i32]) -> i32 {
    let mut sum = 0;
    for &item in data {
        sum += item;
    }
    sum
}

fn sum_iterator(data: &[i32]) -> i32 {
    data.iter().sum()
}

fn vec_lookup(data: &[i32], target: i32) -> bool {
    data.contains(&target)
}

fn hashmap_lookup(data: &HashMap<i32, bool>, target: i32) -> bool {
    data.contains_key(&target)
}

fn concat_with_push_str(strings: &[&str]) -> String {
    let mut result = String::new();
    for s in strings {
        result.push_str(s);
    }
    result
}

fn concat_with_capacity(strings: &[&str]) -> String {
    let capacity: usize = strings.iter().map(|s| s.len()).sum();
    let mut result = String::with_capacity(capacity);
    for s in strings {
        result.push_str(s);
    }
    result
}

fn preprocess_simple(data: &[f64]) -> Vec<f64> {
    data.iter()
        .filter(|&&x| x > 0.0)
        .map(|&x| x * 2.0)
        .collect()
}

fn preprocess_optimized(data: &[f64]) -> Vec<f64> {
    let mut result = Vec::with_capacity(data.len());
    for &x in data {
        if x > 0.0 {
            result.push(x * 2.0);
        }
    }
    result
}

// Benchmark 1: Sorting
fn bench_sorting(c: &mut Criterion) {
    let mut group = c.benchmark_group("sorting");
    
    for size in [10, 100, 1000].iter() {
        let data: Vec<i32> = (0..*size).rev().collect();
        
        group.bench_with_input(BenchmarkId::new("bubble_sort", size), &data, |b, data| {
            b.iter(|| {
                let mut arr = data.clone();
                bubble_sort(black_box(&mut arr));
            });
        });
    }
    
    group.finish();
}

// Benchmark 2: Sum implementations
fn bench_sum(c: &mut Criterion) {
    let mut group = c.benchmark_group("sum");
    let data: Vec<i32> = (1..=1000).collect();
    
    group.bench_function("loop", |b| {
        b.iter(|| sum_loop(black_box(&data)));
    });
    
    group.bench_function("iterator", |b| {
        b.iter(|| sum_iterator(black_box(&data)));
    });
    
    group.finish();
}

// Benchmark 3: Data structure lookups
fn bench_lookups(c: &mut Criterion) {
    let mut group = c.benchmark_group("lookups");
    
    let vec_data: Vec<i32> = (1..=1000).collect();
    let mut map_data = HashMap::new();
    for i in 1..=1000 {
        map_data.insert(i, true);
    }
    
    group.bench_function("vec", |b| {
        b.iter(|| vec_lookup(black_box(&vec_data), black_box(500)));
    });
    
    group.bench_function("hashmap", |b| {
        b.iter(|| hashmap_lookup(black_box(&map_data), black_box(500)));
    });
    
    group.finish();
}

// Benchmark 4: String concatenation
fn bench_string_concat(c: &mut Criterion) {
    let mut group = c.benchmark_group("string_concat");
    let strings: Vec<&str> = vec!["Hello"; 100];
    
    group.bench_function("push_str", |b| {
        b.iter(|| concat_with_push_str(black_box(&strings)));
    });
    
    group.bench_function("with_capacity", |b| {
        b.iter(|| concat_with_capacity(black_box(&strings)));
    });
    
    group.finish();
}

// Benchmark 5: Data preprocessing
fn bench_preprocessing(c: &mut Criterion) {
    let mut group = c.benchmark_group("preprocessing");
    let data: Vec<f64> = (0..1000).map(|i| if i % 2 == 0 { i as f64 } else { -(i as f64) }).collect();
    
    group.bench_function("simple", |b| {
        b.iter(|| preprocess_simple(black_box(&data)));
    });
    
    group.bench_function("optimized", |b| {
        b.iter(|| preprocess_optimized(black_box(&data)));
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_sorting,
    bench_sum,
    bench_lookups,
    bench_string_concat,
    bench_preprocessing
);
criterion_main!(benches);
