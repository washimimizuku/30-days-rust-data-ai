# Day 13: Iterators

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand iterator patterns in Rust
- Use iterator adapters (map, filter, fold)
- Chain multiple iterator operations
- Create custom iterators
- Apply iterators to data processing pipelines

---

## Theory

### What are Iterators?

Iterators allow you to process sequences of elements one at a time.

```rust
fn main() {
    let v = vec![1, 2, 3, 4, 5];
    
    // Create an iterator
    let mut iter = v.iter();
    
    // Get next element
    println!("{:?}", iter.next());  // Some(&1)
    println!("{:?}", iter.next());  // Some(&2)
}
```

### The Iterator Trait

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

### Common Iterator Methods

```rust
let v = vec![1, 2, 3, 4, 5];

// map - transform each element
let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();

// filter - keep elements that match predicate
let evens: Vec<&i32> = v.iter().filter(|x| *x % 2 == 0).collect();

// fold - reduce to single value
let sum: i32 = v.iter().fold(0, |acc, x| acc + x);

// for_each - perform action on each element
v.iter().for_each(|x| println!("{}", x));
```

### Chaining Iterators

```rust
let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

let result: Vec<i32> = v.iter()
    .filter(|x| *x % 2 == 0)  // Keep evens
    .map(|x| x * x)            // Square them
    .collect();                // Collect into Vec

println!("{:?}", result);  // [4, 16, 36, 64, 100]
```

### Consuming vs Adapting

**Consuming adaptors** - consume the iterator:
```rust
let v = vec![1, 2, 3];
let sum: i32 = v.iter().sum();  // Consumes iterator
```

**Iterator adaptors** - produce new iterators:
```rust
let v = vec![1, 2, 3];
let doubled = v.iter().map(|x| x * 2);  // Returns new iterator
let result: Vec<i32> = doubled.collect();  // Consume it
```

### Common Iterator Adaptors

```rust
let v = vec![1, 2, 3, 4, 5];

// take - first n elements
let first_three: Vec<&i32> = v.iter().take(3).collect();

// skip - skip first n elements
let after_two: Vec<&i32> = v.iter().skip(2).collect();

// enumerate - add index
for (i, val) in v.iter().enumerate() {
    println!("{}: {}", i, val);
}

// zip - combine two iterators
let a = vec![1, 2, 3];
let b = vec!["a", "b", "c"];
let zipped: Vec<_> = a.iter().zip(b.iter()).collect();
```

### Collecting Results

```rust
let strings = vec!["1", "2", "3", "4"];

// Collect into Vec
let numbers: Vec<i32> = strings.iter()
    .map(|s| s.parse().unwrap())
    .collect();

// Collect into HashMap
use std::collections::HashMap;
let map: HashMap<_, _> = strings.iter()
    .enumerate()
    .map(|(i, s)| (i, s))
    .collect();
```

### Iterator Performance

Iterators are zero-cost abstractions - they compile to the same code as hand-written loops!

```rust
// These are equivalent in performance:

// Iterator style
let sum: i32 = v.iter().sum();

// Loop style
let mut sum = 0;
for x in &v {
    sum += x;
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Basic Iterator Operations (8 min)

Practice common iterator methods.

**Goal**: Master map, filter, and collect.

```rust
fn exercise_1() {
    // TODO: Create function square_evens(numbers: &[i32]) -> Vec<i32>
    // Returns squares of even numbers
    
    // TODO: Test with [1, 2, 3, 4, 5, 6]
    // Should return [4, 16, 36]
}
```

### Exercise 2: Chaining Operations (8 min)

Combine multiple iterator operations.

**Goal**: Learn to chain iterators.

```rust
fn exercise_2() {
    // TODO: Create function process_strings(strings: &[&str]) -> Vec<String>
    // 1. Filter strings longer than 3 chars
    // 2. Convert to uppercase
    // 3. Collect into Vec
    
    // TODO: Test with ["hi", "hello", "rust", "programming"]
}
```

### Exercise 3: Fold and Reduce (8 min)

Use fold to aggregate values.

**Goal**: Master fold operations.

```rust
fn exercise_3() {
    // TODO: Create function product(numbers: &[i32]) -> i32
    // Returns product of all numbers using fold
    
    // TODO: Create function max_value(numbers: &[i32]) -> Option<i32>
    // Returns maximum using fold
    
    // TODO: Test both functions
}
```

### Exercise 4: Custom Iterator Logic (8 min)

Build complex iterator pipelines.

**Goal**: Combine multiple iterator patterns.

```rust
fn exercise_4() {
    // TODO: Create function top_n_scores(scores: &[i32], n: usize) -> Vec<i32>
    // Returns top n scores in descending order
    // Hint: Use sort, reverse, take
    
    // TODO: Test with [85, 92, 78, 95, 88, 91] and n=3
}
```

### Exercise 5: Data Transformation Pipeline (8 min) 🤖 Data for AI

Build a data preprocessing pipeline using iterators.

**Goal**: Apply iterators to a realistic data science scenario.

**Scenario**: You're preprocessing sensor data for ML. Clean, normalize, and filter the data.

```rust
fn exercise_5() {
    // TODO: Create function preprocess_data(data: &[f64]) -> Vec<f64>
    // Pipeline:
    // 1. Filter out NaN and infinite values
    // 2. Remove outliers (values > 3 std devs from mean)
    // 3. Normalize to [0, 1] range
    // 4. Collect results
    
    // TODO: Test with [1.0, 2.0, 100.0, 3.0, f64::NAN, 4.0, 5.0]
}
```

**Real-world application**: In ML pipelines, iterators provide a clean, functional way to transform data. They're efficient and composable.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Iterators are lazy** - Operations don't execute until consumed
2. **Zero-cost abstraction** - As fast as hand-written loops
3. **Chainable operations** - Compose complex transformations
4. **Functional style** - Clean, readable data processing
5. **Type-safe** - Compiler catches errors

---

## 📚 Resources

- [The Rust Book - Iterators](https://doc.rust-lang.org/book/ch13-02-iterators.html)
- [Iterator Documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [Iterator Cheat Sheet](https://danielkeep.github.io/itercheat_baked.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Closures - Learn how to create anonymous functions and capture environment.
