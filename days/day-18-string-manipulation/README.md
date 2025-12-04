# Day 18: String Manipulation

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Master String vs &str differences
- Perform common string operations
- Use string methods for text processing
- Handle Unicode correctly
- Apply string manipulation to data cleaning

---

## Theory

### String vs &str

```rust
// String - owned, heap-allocated, growable
let mut s = String::from("hello");
s.push_str(" world");

// &str - borrowed string slice, immutable
let slice: &str = "hello";
let slice2: &str = &s[0..5];
```

### Creating Strings

```rust
let s1 = String::from("hello");
let s2 = "hello".to_string();
let s3 = String::new();
let s4 = format!("Hello, {}!", "world");
```

### Common Operations

```rust
let s = String::from("  Hello World  ");

// Trimming
let trimmed = s.trim();

// Case conversion
let upper = s.to_uppercase();
let lower = s.to_lowercase();

// Splitting
let words: Vec<&str> = s.split_whitespace().collect();

// Replacing
let replaced = s.replace("World", "Rust");

// Checking
let contains = s.contains("Hello");
let starts = s.starts_with("  Hello");
```

### String Building

```rust
let mut s = String::new();
s.push('H');
s.push_str("ello");

// More efficient for multiple concatenations
let parts = vec!["Hello", " ", "World"];
let result = parts.join("");
```

### Parsing

```rust
let num: i32 = "42".parse().unwrap();
let float: f64 = "3.14".parse().unwrap();
```

### Unicode Handling

```rust
let s = "Hello 世界";

// Iterate by characters
for c in s.chars() {
    println!("{}", c);
}

// Iterate by bytes
for b in s.bytes() {
    println!("{}", b);
}

// Length in bytes vs characters
println!("Bytes: {}", s.len());
println!("Chars: {}", s.chars().count());
```

---

## 💻 Exercises (40 min)

### Exercise 1: Basic String Operations (8 min)
```rust
// TODO: Create function clean_string(s: &str) -> String
// Trims whitespace, converts to lowercase
```

### Exercise 2: String Parsing (8 min)
```rust
// TODO: Create function extract_numbers(s: &str) -> Vec<i32>
// Extracts all numbers from a string
```

### Exercise 3: String Transformation (8 min)
```rust
// TODO: Create function title_case(s: &str) -> String
// Converts "hello world" to "Hello World"
```

### Exercise 4: String Validation (8 min)
```rust
// TODO: Create function is_valid_email(s: &str) -> bool
// Basic email validation
```

### Exercise 5: Text Data Cleaning (8 min) 🤖 Data for AI
```rust
// TODO: Create function clean_dataset(data: &[String]) -> Vec<String>
// Cleans text data: trim, lowercase, remove special chars, filter empty
// TODO: Create function tokenize(text: &str) -> Vec<String>
// Splits text into words, removes punctuation
```

---

## 🧠 Key Takeaways

1. **String is owned, &str is borrowed** - Choose based on ownership needs
2. **Strings are UTF-8** - Handle Unicode correctly
3. **Many methods available** - trim, split, replace, etc.
4. **Use format! for building** - More readable than concatenation
5. **Parse for conversions** - Convert strings to other types

---

## 📚 Resources

- [The Rust Book - Strings](https://doc.rust-lang.org/book/ch08-02-strings.html)
- [String Documentation](https://doc.rust-lang.org/std/string/struct.String.html)
- [str Documentation](https://doc.rust-lang.org/std/primitive.str.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Traits and Generics - Learn about Rust's powerful type system.
