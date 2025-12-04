# Day 24: Parallel Processing with Rayon

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand data parallelism in Rust
- Use the `rayon` crate for parallel iterators
- Convert sequential code to parallel with minimal changes
- Process large datasets efficiently
- Understand when to use parallelism
- Measure performance improvements

---

## Theory

### What is Rayon?

Rayon is a data-parallelism library that makes it easy to convert sequential computations into parallel ones. It provides parallel iterators that work just like regular iterators.

**Key benefits:**
- **Easy**: Change `.iter()` to `.par_iter()` 
- **Safe**: No data races (guaranteed by Rust)
- **Fast**: Automatic work-stealing scheduler
- **Flexible**: Works with existing iterator methods

### Sequential vs Parallel

```rust
// Sequential
let sum: i32 = data.iter().map(|x| x * 2).sum();

// Parallel (just add par_!)
use rayon::prelude::*;
let sum: i32 = data.par_iter().map(|x| x * 2).sum();
```

### When to Use Parallelism

**Good for:**
- Large datasets (10,000+ items)
- CPU-intensive operations
- Independent computations
- Map, filter, reduce operations

**Not good for:**
- Small datasets (overhead > benefit)
- I/O-bound operations
- Operations with dependencies
- Very fast operations (<1μs per item)

### Rayon Basics

```rust
use rayon::prelude::*;

// Parallel iteration
vec.par_iter().for_each(|x| process(x));

// Parallel map
let results: Vec<_> = vec.par_iter().map(|x| compute(x)).collect();

// Parallel filter
let filtered: Vec<_> = vec.par_iter().filter(|x| x > &10).collect();

// Parallel sum/reduce
let sum: i32 = vec.par_iter().sum();
let max = vec.par_iter().max();

// Parallel sort
vec.par_sort();
```

### Work Stealing

Rayon uses a work-stealing scheduler:
- Divides work into chunks
- Distributes across CPU cores
- Idle threads steal work from busy ones
- Automatic load balancing

---

## 💻 Exercises (40 min)

### Exercise 1: Parallel Sum of Squares (8 min)
Calculate sum of squares sequentially and in parallel. Compare results.

### Exercise 2: Parallel Filter and Map (8 min)
Filter numbers > 5000, square them, collect results. Try both sequential and parallel.

### Exercise 3: Parallel Sum and Max (8 min)
Calculate total sales and find maximum using parallel operations.

### Exercise 4: Performance Comparison (8 min)
Measure and compare sequential vs parallel execution time.

### Exercise 5: Data for AI - Process Sensor Data (8 min)
Convert temperature readings from Celsius to Fahrenheit in parallel. Calculate average temperature.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. Run with:

```bash
cargo run --release  # Always use --release for performance testing!
```

Check your solution against `src/solution.rs`.

---

## 📊 Performance Tips

1. **Always use `--release` mode** for benchmarking
2. **Test with large datasets** (small data = overhead dominates)
3. **Profile before optimizing** (measure, don't guess)
4. **Avoid false sharing** (pad data structures if needed)
5. **Use `par_chunks()` for better cache locality**

### Expected Speedups

On a 4-core CPU:
- CPU-bound: 3-4x speedup
- Mixed workload: 2-3x speedup
- I/O-bound: <1.5x speedup

---

## 📚 Resources

- [Rayon Documentation](https://docs.rs/rayon/)
- [Rayon GitHub](https://github.com/rayon-rs/rayon)
- [Parallel Iterators Guide](https://docs.rs/rayon/latest/rayon/iter/index.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Performance Optimization - Learn advanced techniques to make your Rust code even faster.
