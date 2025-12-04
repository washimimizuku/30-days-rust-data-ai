# Day 7: Functions and Modules

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Write functions with parameters and return values
- Understand function signatures and type annotations
- Organize code into modules
- Use `pub` to control visibility
- Apply functions and modules to structure data processing code

---

## Theory

### Functions

Functions are declared with the `fn` keyword. They're the building blocks of Rust programs.

```rust
fn main() {
    println!("Hello!");
    greet("Alice");
    let result = add(5, 3);
    println!("5 + 3 = {}", result);
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon = return value
}
```

**Key points:**
- Parameters must have type annotations
- Return type comes after `->`
- Last expression without `;` is the return value
- Use `return` keyword for early returns

### Multiple Return Values

Use tuples to return multiple values:

```rust
fn calculate(x: i32, y: i32) -> (i32, i32, i32) {
    (x + y, x - y, x * y)
}

fn main() {
    let (sum, diff, product) = calculate(10, 5);
    println!("Sum: {}, Diff: {}, Product: {}", sum, diff, product);
}
```

### Statements vs Expressions

```rust
fn main() {
    // Statement (doesn't return a value)
    let x = 5;
    
    // Expression (returns a value)
    let y = {
        let z = 3;
        z + 1  // No semicolon
    };
    
    println!("y = {}", y);  // 4
}
```

### Modules

Modules help organize code into logical units:

```rust
// Define a module
mod math {
    pub fn add(a: i32, b: i32) -> i32 {
        a + b
    }
    
    pub fn multiply(a: i32, b: i32) -> i32 {
        a * b
    }
    
    // Private function (not pub)
    fn helper() {
        println!("This is private");
    }
}

fn main() {
    let sum = math::add(5, 3);
    let product = math::multiply(5, 3);
    println!("Sum: {}, Product: {}", sum, product);
    
    // math::helper();  // ❌ Error! Private function
}
```

### Nested Modules

```rust
mod data {
    pub mod processing {
        pub fn clean(s: &str) -> String {
            s.trim().to_uppercase()
        }
    }
    
    pub mod validation {
        pub fn is_valid(s: &str) -> bool {
            !s.is_empty()
        }
    }
}

fn main() {
    let cleaned = data::processing::clean("  hello  ");
    let valid = data::validation::is_valid(&cleaned);
    println!("Cleaned: {}, Valid: {}", cleaned, valid);
}
```

### The `use` Keyword

Bring items into scope to avoid repetition:

```rust
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    pub fn sub(a: i32, b: i32) -> i32 { a - b }
}

use math::add;
use math::sub;

fn main() {
    println!("5 + 3 = {}", add(5, 3));
    println!("5 - 3 = {}", sub(5, 3));
}
```

### File-based Modules

In larger projects, modules are typically in separate files:

```
src/
  main.rs
  math.rs
  data/
    mod.rs
    processing.rs
```

```rust
// main.rs
mod math;  // Looks for math.rs

fn main() {
    math::add(5, 3);
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Basic Functions (8 min)

Create functions with different signatures.

**Goal**: Practice function syntax and return values.

```rust
fn exercise_1() {
    // TODO: Create function calculate_area(width: f64, height: f64) -> f64
    // Returns width * height
    
    // TODO: Create function format_name(first: &str, last: &str) -> String
    // Returns "Last, First" format
    
    // TODO: Test both functions
}
```

### Exercise 2: Multiple Return Values (8 min)

Use tuples to return multiple values.

**Goal**: Learn to return and destructure tuples.

```rust
fn exercise_2() {
    // TODO: Create function stats(numbers: &[i32]) -> (i32, i32, f64)
    // Returns (min, max, mean)
    
    // TODO: Test with [1, 5, 3, 9, 2]
    // Should return (1, 9, 4.0)
}
```

### Exercise 3: Expression-based Functions (8 min)

Write functions using expressions.

**Goal**: Understand expressions vs statements.

```rust
fn exercise_3() {
    // TODO: Create function categorize_age(age: u32) -> &'static str
    // Use if expression to return:
    // "child" if < 13, "teen" if < 20, "adult" if < 65, "senior" otherwise
    
    // TODO: Test with ages: 10, 16, 30, 70
}
```

### Exercise 4: Modules for Organization (8 min)

Organize related functions into modules.

**Goal**: Learn module syntax and visibility.

```rust
fn exercise_4() {
    // TODO: Create a module called `string_utils` with:
    //   - pub fn to_uppercase(s: &str) -> String
    //   - pub fn to_lowercase(s: &str) -> String
    //   - pub fn reverse(s: &str) -> String
    
    // TODO: Use the module functions to transform "Hello World"
}
```

### Exercise 5: Data Processing Module (8 min) 🤖 Data for AI

Build a data processing module with multiple functions.

**Goal**: Apply functions and modules to a realistic data science scenario.

**Scenario**: You're building a data preprocessing library. Create a module with functions for common data transformations.

```rust
fn exercise_5() {
    // TODO: Create a module called `data_prep` with:
    //   - pub fn normalize(values: &[f64]) -> Vec<f64>
    //     (subtract mean, divide by std dev)
    //   - pub fn remove_outliers(values: &[f64], threshold: f64) -> Vec<f64>
    //     (remove values > threshold std devs from mean)
    //   - pub fn fill_missing(values: &[Option<f64>]) -> Vec<f64>
    //     (replace None with mean of Some values)
    
    // TODO: Test with sample data
}
```

**Real-world application**: In data science, organizing preprocessing functions into modules makes code reusable and maintainable across different projects.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Functions are building blocks** - Use them to organize and reuse code
2. **Type annotations required** - Parameters and return types must be explicit
3. **Expressions return values** - Last expression without `;` is returned
4. **Modules organize code** - Group related functions together
5. **pub controls visibility** - Use `pub` to make items public

---

## 📚 Resources

- [The Rust Book - Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [The Rust Book - Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Rust by Example - Functions](https://doc.rust-lang.org/rust-by-example/fn.html)
- [Rust by Example - Modules](https://doc.rust-lang.org/rust-by-example/mod.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Structs and Methods - Learn how to create custom data types and add behavior to them.

**🎉 Congratulations!** You've completed Week 1 of the Rust bootcamp! You now understand the fundamentals: ownership, borrowing, control flow, and functions.
