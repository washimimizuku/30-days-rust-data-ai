# Day 19: Traits and Generics

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Define and implement traits
- Use generics for code reusability
- Understand trait bounds
- Work with common standard traits
- Apply traits and generics to data structures

---

## Theory

### Traits - Shared Behavior

Traits define shared behavior across types:

```rust
trait Summary {
    fn summarize(&self) -> String;
}

struct Article {
    title: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}: {}", self.title, self.content)
    }
}
```

### Default Implementations

```rust
trait Summary {
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
}
```

### Generics - Type Parameters

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Self {
        Point { x, y }
    }
}

fn main() {
    let int_point = Point::new(5, 10);
    let float_point = Point::new(1.0, 4.0);
}
```

### Generic Functions

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}
```

### Trait Bounds

```rust
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}

// Multiple bounds
fn process<T: Summary + Display>(item: &T) {
    // ...
}

// Where clause for readability
fn complex<T, U>(t: &T, u: &U)
where
    T: Summary + Clone,
    U: Display + Debug,
{
    // ...
}
```

### Common Standard Traits

```rust
// Clone - duplicate values
#[derive(Clone)]
struct Point { x: i32, y: i32 }

// Debug - format with {:?}
#[derive(Debug)]
struct Point { x: i32, y: i32 }

// PartialEq - compare with ==
#[derive(PartialEq)]
struct Point { x: i32, y: i32 }

// Display - format with {}
use std::fmt;

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

### Trait Objects

```rust
trait Draw {
    fn draw(&self);
}

fn draw_all(items: &[Box<dyn Draw>]) {
    for item in items {
        item.draw();
    }
}
```

---

## 💻 Exercises (40 min)

### Exercise 1: Define and Implement Trait (8 min)
```rust
// TODO: Define trait Describable with method describe() -> String
// TODO: Implement for at least two different types
```

### Exercise 2: Generic Data Structure (8 min)
```rust
// TODO: Create generic struct Container<T> that holds a value
// TODO: Implement methods: new, get, set
```

### Exercise 3: Generic Function with Trait Bounds (8 min)
```rust
// TODO: Create function find_max<T: PartialOrd>(items: &[T]) -> Option<&T>
// Returns the maximum item
```

### Exercise 4: Multiple Trait Bounds (8 min)
```rust
// TODO: Create trait Processable with method process(&self) -> String
// TODO: Create function process_and_print<T: Processable + Debug>(item: &T)
```

### Exercise 5: Data Processing Pipeline (8 min) 🤖 Data for AI
```rust
// TODO: Define trait DataTransform with method transform(&self, data: f64) -> f64
// TODO: Implement for: Normalizer, Scaler, Logger
// TODO: Create function apply_pipeline<T: DataTransform>(data: &[f64], transform: &T) -> Vec<f64>
```

---

## 🧠 Key Takeaways

1. **Traits define shared behavior** - Like interfaces in other languages
2. **Generics enable code reuse** - Write once, use with many types
3. **Trait bounds constrain generics** - Ensure types have required behavior
4. **Derive common traits** - Clone, Debug, PartialEq, etc.
5. **Trait objects for dynamic dispatch** - Use dyn Trait

---

## 📚 Resources

- [The Rust Book - Traits](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [The Rust Book - Generics](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Trait Documentation](https://doc.rust-lang.org/std/keyword.trait.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Testing in Rust - Learn how to write comprehensive tests for your code.
