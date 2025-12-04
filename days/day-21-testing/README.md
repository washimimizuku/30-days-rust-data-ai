# Day 21: Testing in Rust

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Write unit tests with #[test]
- Use assertions effectively
- Organize tests in modules
- Write integration tests
- Test error conditions and panics

---

## Theory

### Unit Tests

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(2 + 2, 4);
    }

    #[test]
    fn test_subtraction() {
        assert_eq!(5 - 3, 2);
    }
}
```

### Common Assertions

```rust
#[test]
fn test_assertions() {
    // Equality
    assert_eq!(2 + 2, 4);
    assert_ne!(2 + 2, 5);
    
    // Boolean
    assert!(true);
    assert!(!false);
    
    // Custom message
    assert_eq!(2 + 2, 4, "Math is broken!");
}
```

### Testing Errors

```rust
#[test]
fn test_error() {
    let result = divide(10, 0);
    assert!(result.is_err());
}

#[test]
#[should_panic]
fn test_panic() {
    panic!("This should panic");
}

#[test]
#[should_panic(expected = "divide by zero")]
fn test_panic_message() {
    divide_panic(10, 0);
}
```

### Testing with Result

```rust
#[test]
fn test_with_result() -> Result<(), String> {
    let result = some_function()?;
    assert_eq!(result, expected);
    Ok(())
}
```

### Test Organization

```rust
// In src/lib.rs or module file
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
    }
}
```

### Integration Tests

Create `tests/` directory:

```rust
// tests/integration_test.rs
use my_crate::add;

#[test]
fn test_add_integration() {
    assert_eq!(add(2, 2), 4);
}
```

### Test-Driven Development

```rust
// 1. Write test first
#[test]
fn test_multiply() {
    assert_eq!(multiply(3, 4), 12);
}

// 2. Implement function
fn multiply(a: i32, b: i32) -> i32 {
    a * b
}
```

---

## 💻 Exercises (40 min)

### Exercise 1: Basic Unit Tests (8 min)
```rust
// TODO: Create function is_even(n: i32) -> bool
// TODO: Write tests for even and odd numbers
```

### Exercise 2: Testing with Assertions (8 min)
```rust
// TODO: Create function calculate_average(numbers: &[f64]) -> Option<f64>
// TODO: Write tests for: normal case, empty array, single element
```

### Exercise 3: Testing Errors (8 min)
```rust
// TODO: Create function parse_positive(s: &str) -> Result<u32, String>
// TODO: Write tests for: valid input, invalid input, negative numbers
```

### Exercise 4: Testing Panics (8 min)
```rust
// TODO: Create function get_element(vec: &[i32], index: usize) -> i32
// TODO: Write test that expects panic for out-of-bounds
```

### Exercise 5: Data Validation Tests (8 min) 🤖 Data for AI
```rust
// TODO: Create function validate_data_point(value: f64, min: f64, max: f64) -> Result<f64, String>
// TODO: Write comprehensive tests for:
//   - Valid data in range
//   - Data below minimum
//   - Data above maximum
//   - Edge cases (exactly min/max)
//   - NaN and infinity
```

---

## 🧠 Key Takeaways

1. **Tests are first-class** - Built into Rust
2. **Use #[test] attribute** - Mark test functions
3. **Assertions are powerful** - assert!, assert_eq!, assert_ne!
4. **Test errors too** - Use Result and should_panic
5. **TDD is encouraged** - Write tests first

---

## 📚 Resources

- [The Rust Book - Testing](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Rust by Example - Testing](https://doc.rust-lang.org/rust-by-example/testing.html)
- [Test Documentation](https://doc.rust-lang.org/book/ch11-01-writing-tests.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Cargo and Dependencies - Learn to manage Rust projects and external crates.
