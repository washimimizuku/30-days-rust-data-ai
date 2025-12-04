# Day 8: Structs and Methods

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Define custom data types with structs
- Understand different struct types (classic, tuple, unit)
- Implement methods on structs with `impl` blocks
- Use associated functions (like constructors)
- Apply structs to model real-world data

---

## Theory

### What are Structs?

Structs let you create custom data types by grouping related values together.

```rust
struct User {
    username: String,
    email: String,
    age: u32,
    active: bool,
}

fn main() {
    let user1 = User {
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        age: 25,
        active: true,
    };
    
    println!("User: {}, Age: {}", user1.username, user1.age);
}
```

### Accessing Fields

Use dot notation to access struct fields:

```rust
let username = user1.username;
let age = user1.age;
```

### Mutable Structs

The entire struct must be mutable to modify any field:

```rust
let mut user1 = User {
    username: String::from("alice"),
    email: String::from("alice@example.com"),
    age: 25,
    active: true,
};

user1.age = 26;  // ✅ OK because user1 is mutable
```

### Struct Update Syntax

Create a new struct using values from another:

```rust
let user2 = User {
    email: String::from("bob@example.com"),
    username: String::from("bob"),
    ..user1  // Use remaining fields from user1
};
```

### Tuple Structs

Structs without named fields:

```rust
struct Point(f64, f64);
struct Color(u8, u8, u8);

fn main() {
    let origin = Point(0.0, 0.0);
    let black = Color(0, 0, 0);
    
    println!("Point: ({}, {})", origin.0, origin.1);
}
```

### Methods

Methods are functions defined within the context of a struct:

```rust
struct Rectangle {
    width: f64,
    height: f64,
}

impl Rectangle {
    // Method (takes &self)
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    // Method that modifies (takes &mut self)
    fn scale(&mut self, factor: f64) {
        self.width *= factor;
        self.height *= factor;
    }
    
    // Associated function (doesn't take self)
    fn square(size: f64) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect = Rectangle { width: 5.0, height: 3.0 };
    println!("Area: {}", rect.area());
    
    let square = Rectangle::square(4.0);
    println!("Square area: {}", square.area());
}
```

**Key differences:**
- **Methods** take `&self`, `&mut self`, or `self` as first parameter
- **Associated functions** don't take `self` (like constructors)
- Call methods with dot notation: `rect.area()`
- Call associated functions with `::`: `Rectangle::square(4.0)`

### The `self` Parameter

- `&self`: Borrows the struct immutably (read-only)
- `&mut self`: Borrows the struct mutably (can modify)
- `self`: Takes ownership (consumes the struct)

```rust
impl Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    
    fn set_width(&mut self, width: f64) {
        self.width = width;
    }
    
    fn into_square(self) -> Rectangle {
        let size = self.width.max(self.height);
        Rectangle { width: size, height: size }
    }
}
```

---

## 💻 Exercises (40 min)

Complete 5 exercises in `src/main.rs`. Each exercise takes approximately 8 minutes.

### Exercise 1: Define a Struct (8 min)

Create a struct to represent data.

**Goal**: Practice struct definition and instantiation.

```rust
fn exercise_1() {
    // TODO: Define a struct Person with fields:
    //   - name: String
    //   - age: u32
    //   - email: String
    
    // TODO: Create an instance of Person
    // TODO: Print the person's details
}
```

### Exercise 2: Tuple Structs (8 min)

Use tuple structs for simple data types.

**Goal**: Understand tuple structs.

```rust
fn exercise_2() {
    // TODO: Define a tuple struct Point3D(f64, f64, f64)
    // TODO: Define a tuple struct RGB(u8, u8, u8)
    
    // TODO: Create instances and access fields
}
```

### Exercise 3: Methods (8 min)

Implement methods on a struct.

**Goal**: Learn to add behavior to structs.

```rust
fn exercise_3() {
    // TODO: Define struct Circle { radius: f64 }
    // TODO: Implement methods:
    //   - area(&self) -> f64
    //   - circumference(&self) -> f64
    //   - scale(&mut self, factor: f64)
    
    // TODO: Test the methods
}
```

### Exercise 4: Associated Functions (8 min)

Create constructor functions.

**Goal**: Use associated functions as constructors.

```rust
fn exercise_4() {
    // TODO: Define struct Rectangle { width: f64, height: f64 }
    // TODO: Implement associated functions:
    //   - new(width: f64, height: f64) -> Rectangle
    //   - square(size: f64) -> Rectangle
    
    // TODO: Implement methods:
    //   - area(&self) -> f64
    
    // TODO: Test creating rectangles and calculating area
}
```

### Exercise 5: Data Point Struct (8 min) 🤖 Data for AI

Model a data point for machine learning.

**Goal**: Apply structs to a realistic data science scenario.

**Scenario**: You're building a dataset for a classification model. Each data point has features and a label.

```rust
fn exercise_5() {
    // TODO: Define struct DataPoint {
    //   features: Vec<f64>,
    //   label: String,
    //   timestamp: u64,
    // }
    
    // TODO: Implement methods:
    //   - new(features: Vec<f64>, label: String) -> DataPoint
    //   - feature_count(&self) -> usize
    //   - normalize(&mut self)  // Normalize features to 0-1 range
    
    // TODO: Create sample data points and test methods
}
```

**Real-world application**: In ML, you often need to represent data points with features and labels. Structs provide a clean way to organize this data and add preprocessing methods.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. The compiler will guide you!

```bash
cargo run
cargo test
```

---

## 🧠 Key Takeaways

1. **Structs group related data** - Create custom types for your domain
2. **Methods add behavior** - Use `impl` blocks to add functions to structs
3. **&self for methods** - Borrow the struct to read data
4. **&mut self to modify** - Mutably borrow to change data
5. **Associated functions** - Use for constructors and utilities

---

## 📚 Resources

- [The Rust Book - Structs](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book - Methods](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
- [Rust by Example - Structs](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Enums and Pattern Matching - Learn how to represent data that can be one of several variants.
