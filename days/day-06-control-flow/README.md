# Day 6: Control Flow - if/else, loops

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Master if/else expressions in Rust
- Understand different types of loops (loop, while, for)
- Learn loop control with break and continue
- Use ranges and iterators with loops
- Apply control flow to data processing tasks

---

## Theory

### If Expressions

In Rust, `if` is an **expression**, not just a statement. This means it returns a value!

```rust
fn main() {
    let number = 7;
    
    if number < 5 {
        println!("condition was true");
    } else {
        println!("condition was false");
    }
    
    // if as an expression
    let result = if number > 5 { "big" } else { "small" };
    println!("Number is {}", result);
}
```

**Key point**: Both branches must return the same type.

### Multiple Conditions with else if

```rust
fn main() {
    let number = 6;
    
    if number % 4 == 0 {
        println!("divisible by 4");
    } else if number % 3 == 0 {
        println!("divisible by 3");
    } else if number % 2 == 0 {
        println!("divisible by 2");
    } else {
        println!("not divisible by 4, 3, or 2");
    }
}
```

### Loop - Infinite Loop

The `loop` keyword creates an infinite loop. Use `break` to exit.

```rust
fn main() {
    let mut counter = 0;
    
    loop {
        counter += 1;
        
        if counter == 10 {
            break;
        }
    }
    
    println!("Counter: {}", counter);
}
```

### Returning Values from Loops

```rust
fn main() {
    let mut counter = 0;
    
    let result = loop {
        counter += 1;
        
        if counter == 10 {
            break counter * 2;  // Return value from loop
        }
    };
    
    println!("Result: {}", result);  // 20
}
```

### While Loop

Runs while a condition is true:

```rust
fn main() {
    let mut number = 3;
    
    while number != 0 {
        println!("{}!", number);
        number -= 1;
    }
    
    println!("LIFTOFF!");
}
```

### For Loop

The most common loop in Rust, used with iterators:

```rust
fn main() {
    // Loop through an array
    let numbers = [10, 20, 30, 40, 50];
    
    for number in numbers {
        println!("Value: {}", number);
    }
    
    // Loop through a range
    for i in 0..5 {
        println!("Index: {}", i);
    }
    
    // Reverse range
    for i in (1..4).rev() {
        println!("{}!", i);
    }
}
```

### Loop Control: break and continue

```rust
fn main() {
    for i in 0..10 {
        if i == 3 {
            continue;  // Skip this iteration
        }
        
        if i == 7 {
            break;  // Exit the loop
        }
        
        println!("{}", i);
    }
}
```

### Nested Loops and Labels

```rust
fn main() {
    'outer: for x in 0..3 {
        for y in 0..3 {
            if x == 1 && y == 1 {
                break 'outer;  // Break out of outer loop
            }
            println!("({}, {})", x, y);
        }
    }
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Temperature Classifier (8 min)

Use if/else to classify temperatures.

**Goal**: Practice if/else expressions.

```rust
fn exercise_1() {
    // TODO: Create a function classify_temperature(temp: f64) -> &str
    // Returns: "freezing" if < 0, "cold" if < 15, "mild" if < 25, "hot" otherwise
    
    // TODO: Test with temperatures: -5.0, 10.0, 20.0, 30.0
    // TODO: Print each temperature and its classification
}
```

### Exercise 2: Sum with While Loop (8 min)

Calculate sum using a while loop.

**Goal**: Practice while loops.

```rust
fn exercise_2() {
    // TODO: Create a function sum_to_n(n: i32) -> i32
    // Use a while loop to calculate 1 + 2 + 3 + ... + n
    
    // TODO: Test with n = 10 (should return 55)
    // TODO: Test with n = 100
}
```

### Exercise 3: Filtering with For Loop (8 min)

Filter numbers using a for loop.

**Goal**: Practice for loops with continue.

```rust
fn exercise_3() {
    // TODO: Create a function print_even_numbers(numbers: &[i32])
    // Use a for loop and continue to skip odd numbers
    
    // TODO: Test with [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
    // Should print only: 2, 4, 6, 8, 10
}
```

### Exercise 4: Finding Values (8 min)

Search for a value in a collection.

**Goal**: Practice loops with break.

```rust
fn exercise_4() {
    // TODO: Create a function find_first_negative(numbers: &[i32]) -> Option<i32>
    // Use a for loop to find the first negative number
    // Return Some(number) if found, None if not found
    
    // TODO: Test with [5, 3, -2, 8, -1] (should return Some(-2))
    // TODO: Test with [1, 2, 3] (should return None)
}
```

### Exercise 5: Data Validation Pipeline (8 min) 🤖 Data for AI

Validate and process data samples using control flow.

**Goal**: Apply control flow to a realistic data processing scenario.

**Scenario**: You're preprocessing data for machine learning. Each data point needs validation, and you need to collect statistics about the dataset.

```rust
fn exercise_5() {
    // TODO: Create a function process_dataset(data: &[f64]) -> DataStats
    // struct DataStats { valid_count: usize, invalid_count: usize, sum: f64 }
    
    // Validation rules:
    // - Skip NaN values (use value.is_nan())
    // - Skip infinite values (use value.is_infinite())
    // - Skip negative values
    
    // TODO: Test with data: [1.5, -2.0, 3.7, f64::NAN, 5.2, f64::INFINITY, 4.1]
    // Should return: valid_count=4, invalid_count=3, sum=14.5
}
```

**Real-world application**: Data cleaning is crucial in ML pipelines. You often need to filter out invalid values before training models.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **if is an expression** - Can return values, both branches must match types
2. **Three loop types** - `loop` (infinite), `while` (conditional), `for` (iterator)
3. **Loop control** - Use `break` to exit, `continue` to skip
4. **For loops are idiomatic** - Preferred over while for iteration
5. **Ranges are powerful** - Use `0..10` or `(0..10).rev()` for iteration

---

## 📚 Resources

- [The Rust Book - Control Flow](https://doc.rust-lang.org/book/ch03-05-control-flow.html)
- [Rust by Example - Flow Control](https://doc.rust-lang.org/rust-by-example/flow_control.html)
- [Rust Ranges](https://doc.rust-lang.org/std/ops/struct.Range.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Functions and Modules - Learn how to organize your code into reusable functions and modules.
