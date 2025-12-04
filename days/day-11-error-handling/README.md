# Day 11: Error Handling - Result and Option

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Master error handling with Result and Option
- Use the `?` operator for error propagation
- Understand when to use panic vs Result
- Create custom error types
- Apply error handling to data processing pipelines

---

## Theory

### Error Handling in Rust

Rust groups errors into two categories:
1. **Recoverable errors** - Use `Result<T, E>`
2. **Unrecoverable errors** - Use `panic!`

### The Result Enum

```rust
enum Result<T, E> {
    Ok(T),    // Success with value
    Err(E),   // Failure with error
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Division by zero"))
    } else {
        Ok(a / b)
    }
}
```

### Handling Results with match

```rust
fn main() {
    match divide(10.0, 2.0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}
```

### The `?` Operator

Propagate errors up the call stack:

```rust
fn read_and_parse() -> Result<i32, String> {
    let content = read_file()?;  // Returns early if Err
    let number = parse_number(&content)?;  // Returns early if Err
    Ok(number)
}
```

The `?` operator:
- If `Ok(value)`, unwraps and continues
- If `Err(e)`, returns the error immediately

### unwrap and expect

For prototyping or when you're certain there's no error:

```rust
let value = some_result.unwrap();  // Panics if Err
let value = some_result.expect("Custom panic message");
```

**Use sparingly in production code!**

### The Option Enum

For values that might be absent:

```rust
fn find_user(id: u32) -> Option<User> {
    if id == 1 {
        Some(User { name: "Alice".to_string() })
    } else {
        None
    }
}

// Using Option
match find_user(1) {
    Some(user) => println!("Found: {}", user.name),
    None => println!("Not found"),
}
```

### Converting Option to Result

```rust
let option_value: Option<i32> = Some(5);
let result_value: Result<i32, &str> = option_value.ok_or("Value was None");
```

### Combining Results

```rust
fn process_data() -> Result<String, String> {
    let data1 = load_data()?;
    let data2 = transform_data(data1)?;
    let data3 = validate_data(data2)?;
    Ok(data3)
}
```

### Custom Error Types

```rust
#[derive(Debug)]
enum DataError {
    NotFound,
    InvalidFormat,
    ParseError(String),
}

fn load_data(id: u32) -> Result<String, DataError> {
    if id == 0 {
        Err(DataError::NotFound)
    } else {
        Ok(String::from("data"))
    }
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Basic Result Handling (8 min)

Practice returning and handling Results.

**Goal**: Learn Result basics.

```rust
fn exercise_1() {
    // TODO: Create function safe_divide(a: f64, b: f64) -> Result<f64, String>
    // Returns Err if b is 0.0
    
    // TODO: Test with (10.0, 2.0) and (10.0, 0.0)
    // TODO: Handle both cases with match
}
```

### Exercise 2: The ? Operator (8 min)

Use `?` to propagate errors.

**Goal**: Master error propagation.

```rust
fn exercise_2() {
    // TODO: Create function parse_and_double(s: &str) -> Result<i32, String>
    // Parse string to i32, then double it
    // Use ? to propagate parse errors
    
    // TODO: Test with "42" and "invalid"
}
```

### Exercise 3: Option Handling (8 min)

Work with optional values.

**Goal**: Practice Option<T>.

```rust
fn exercise_3() {
    // TODO: Create function get_first(numbers: &[i32]) -> Option<i32>
    // Returns first element or None if empty
    
    // TODO: Create function get_last(numbers: &[i32]) -> Option<i32>
    
    // TODO: Test with [1, 2, 3] and []
}
```

### Exercise 4: Combining Results (8 min)

Chain multiple fallible operations.

**Goal**: Build error handling pipelines.

```rust
fn exercise_4() {
    // TODO: Create function process_input(s: &str) -> Result<i32, String>
    // 1. Check if string is not empty (Err if empty)
    // 2. Parse to i32 (use ?)
    // 3. Check if positive (Err if negative)
    // 4. Return doubled value
    
    // TODO: Test with "42", "", "invalid", "-5"
}
```

### Exercise 5: Data Validation Pipeline (8 min) 🤖 Data for AI

Build a data validation system with proper error handling.

**Goal**: Apply error handling to a realistic data science scenario.

**Scenario**: You're validating data before feeding it to a machine learning model. Each validation step can fail.

```rust
fn exercise_5() {
    // TODO: Define enum ValidationError {
    //   EmptyDataset,
    //   InvalidRange(String),
    //   MissingValues,
    // }
    
    // TODO: Create function validate_dataset(data: &[f64]) -> Result<(), ValidationError>
    // Checks:
    // 1. Not empty
    // 2. All values in range [0.0, 100.0]
    // 3. No NaN or infinite values
    
    // TODO: Test with valid and invalid datasets
}
```

**Real-world application**: In ML pipelines, data validation is critical. Proper error handling helps you catch issues early and provide clear error messages.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Result for recoverable errors** - Use Result<T, E> for operations that can fail
2. **? operator propagates errors** - Clean error handling in pipelines
3. **Option for optional values** - Better than null pointers
4. **Match for exhaustive handling** - Handle all cases explicitly
5. **Custom error types** - Create meaningful error messages

---

## 📚 Resources

- [The Rust Book - Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust by Example - Error Handling](https://doc.rust-lang.org/rust-by-example/error.html)
- [The ? Operator](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html#a-shortcut-for-propagating-errors-the--operator)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Collections - Learn about Vec, HashMap, and other collection types in Rust.
