# Day 12: Collections - Vec, HashMap

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Master Vec<T> for dynamic arrays
- Use HashMap<K, V> for key-value storage
- Understand when to use each collection type
- Perform common collection operations
- Apply collections to data processing tasks

---

## Theory

### Vectors - Vec<T>

Vectors are resizable arrays stored on the heap.

```rust
fn main() {
    // Creating vectors
    let mut v1: Vec<i32> = Vec::new();
    let v2 = vec![1, 2, 3, 4, 5];  // vec! macro
    
    // Adding elements
    v1.push(10);
    v1.push(20);
    
    // Accessing elements
    let third = v2[2];  // Panics if out of bounds
    let third = v2.get(2);  // Returns Option<&i32>
    
    println!("Third element: {}", third);
}
```

### Iterating Over Vectors

```rust
let v = vec![1, 2, 3, 4, 5];

// Immutable iteration
for num in &v {
    println!("{}", num);
}

// Mutable iteration
let mut v = vec![1, 2, 3];
for num in &mut v {
    *num *= 2;
}

// Taking ownership
for num in v {
    println!("{}", num);
}  // v is no longer valid
```

### Common Vector Operations

```rust
let mut v = vec![1, 2, 3, 4, 5];

v.push(6);           // Add to end
v.pop();             // Remove from end, returns Option<T>
v.len();             // Get length
v.is_empty();        // Check if empty
v.contains(&3);      // Check if contains value
v.clear();           // Remove all elements
```

### HashMaps - HashMap<K, V>

Store key-value pairs with fast lookup.

```rust
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();
    
    // Inserting values
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 50);
    
    // Accessing values
    let team = String::from("Blue");
    let score = scores.get(&team);  // Returns Option<&V>
    
    match score {
        Some(s) => println!("Score: {}", s),
        None => println!("Team not found"),
    }
}
```

### Iterating Over HashMaps

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert("Blue", 10);
scores.insert("Red", 50);

// Iterate over key-value pairs
for (key, value) in &scores {
    println!("{}: {}", key, value);
}
```

### Updating HashMap Values

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();

// Overwrite
scores.insert("Blue", 10);
scores.insert("Blue", 25);  // Overwrites 10

// Only insert if key doesn't exist
scores.entry("Yellow").or_insert(50);
scores.entry("Blue").or_insert(50);  // Doesn't change Blue

// Update based on old value
let text = "hello world wonderful world";
let mut map = HashMap::new();

for word in text.split_whitespace() {
    let count = map.entry(word).or_insert(0);
    *count += 1;
}
```

### Ownership and Collections

```rust
let mut v = vec![1, 2, 3];

// Borrowing
let first = &v[0];
// v.push(4);  // ❌ Error! Can't mutate while borrowed

println!("{}", first);
v.push(4);  // ✅ OK now
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Vector Basics (8 min)

Practice creating and manipulating vectors.

**Goal**: Master Vec operations.

```rust
fn exercise_1() {
    // TODO: Create a vector with numbers 1-10
    // TODO: Add 11 and 12 to the end
    // TODO: Remove the last element
    // TODO: Print the length and all elements
}
```

### Exercise 2: Vector Iteration (8 min)

Transform vector elements.

**Goal**: Learn iteration patterns.

```rust
fn exercise_2() {
    // TODO: Create function double_values(v: &mut Vec<i32>)
    // Doubles each element in place
    
    // TODO: Create function sum_values(v: &Vec<i32>) -> i32
    // Returns sum of all elements
    
    // TODO: Test both functions
}
```

### Exercise 3: HashMap Basics (8 min)

Store and retrieve key-value pairs.

**Goal**: Master HashMap operations.

```rust
fn exercise_3() {
    // TODO: Create a HashMap<String, i32> for student scores
    // TODO: Add at least 3 students
    // TODO: Look up a student's score
    // TODO: Update a score
    // TODO: Print all students and scores
}
```

### Exercise 4: Word Frequency Counter (8 min)

Count word occurrences in text.

**Goal**: Combine HashMap with iteration.

```rust
fn exercise_4() {
    // TODO: Create function word_frequency(text: &str) -> HashMap<String, usize>
    // Returns a map of word -> count
    
    // TODO: Test with "the quick brown fox jumps over the lazy dog"
    // TODO: Print words and their frequencies
}
```

### Exercise 5: Data Aggregation (8 min) 🤖 Data for AI

Aggregate and analyze dataset statistics.

**Goal**: Apply collections to a realistic data science scenario.

**Scenario**: You're analyzing experiment results. Each experiment has a name and multiple measurements.

```rust
fn exercise_5() {
    // TODO: Create HashMap<String, Vec<f64>> for experiment results
    // Add data for experiments: "A", "B", "C"
    
    // TODO: Create function calculate_stats(data: &HashMap<String, Vec<f64>>)
    // For each experiment, print:
    //   - Name
    //   - Number of measurements
    //   - Mean
    //   - Min and Max
    
    // TODO: Test with sample data
}
```

**Real-world application**: In data science, you often need to group measurements by category and calculate statistics. HashMaps with Vec values are perfect for this.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Vec for sequences** - Dynamic arrays with push/pop operations
2. **HashMap for lookups** - Fast key-value storage
3. **Ownership matters** - Collections own their data
4. **Iteration patterns** - Use &, &mut, or move
5. **entry API** - Efficient HashMap updates

---

## 📚 Resources

- [The Rust Book - Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Vec Documentation](https://doc.rust-lang.org/std/vec/struct.Vec.html)
- [HashMap Documentation](https://doc.rust-lang.org/std/collections/struct.HashMap.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Iterators - Learn how to process sequences of data efficiently.
