# Day 26: Benchmarking with Criterion

## Learning Objectives
- Understand performance benchmarking in Rust
- Learn to use the Criterion benchmarking framework
- Measure and compare algorithm performance
- Apply benchmarking to data processing tasks

## Theory (15 minutes)

### Benchmarking in Rust

Benchmarking helps you measure code performance objectively and identify optimization opportunities.

#### Why Benchmark?

**1. Measure Performance**
- Get accurate timing measurements
- Compare different implementations
- Track performance over time
- Identify bottlenecks

**2. Criterion Framework**
- Statistical analysis of results
- Automatic outlier detection
- HTML reports with graphs
- Comparison between benchmarks

**3. Best Practices**
- Benchmark in release mode
- Run multiple iterations
- Warm up the code first
- Isolate what you're measuring

#### Criterion Basics

```rust
use criterion::{black_box, criterion_group, criterion_main, Criterion};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 1,
        1 => 1,
        n => fibonacci(n-1) + fibonacci(n-2),
    }
}

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("fib 20", |b| b.iter(|| fibonacci(black_box(20))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
```

### Key Concepts

**black_box()**: Prevents compiler optimizations from eliminating code
**iter()**: Runs the benchmark multiple times
**bench_function()**: Creates a named benchmark
**criterion_group!()**: Groups related benchmarks

### Example Output
```
fib 20                  time:   [26.029 us 26.251 us 26.505 us]
```

## Exercises (40 minutes)

Complete the exercises in `src/main.rs`:

### Exercise 1: Basic Benchmark Setup (8 min)
Set up a simple benchmark for a sorting function.

### Exercise 2: Compare Implementations (8 min)
Benchmark and compare two different implementations of the same function.

### Exercise 3: Data Structure Benchmarks (8 min)
Compare performance of Vec vs HashMap for different operations.

### Exercise 4: String Processing (8 min)
Benchmark different string concatenation methods.

### Exercise 5: Data Processing Pipeline (8 min)
Benchmark a data preprocessing pipeline for AI/ML workloads.

## Key Takeaways
- Criterion provides statistical benchmarking
- Always benchmark in release mode
- Use `black_box()` to prevent over-optimization
- Compare multiple implementations objectively
- Benchmarks help validate optimizations

## Resources
- [Criterion.rs Documentation](https://bheisler.github.io/criterion.rs/book/)
- [The Rust Performance Book](https://nnethercote.github.io/perf-book/)
- [Benchmarking Guide](https://doc.rust-lang.org/cargo/commands/cargo-bench.html)

## Next Steps
- Complete the exercises
- Check your solution against `src/solution.rs`
- Run benchmarks: `cargo bench`
- Take the quiz in `quiz.md`
- Move to Day 27: PyO3 Basics
