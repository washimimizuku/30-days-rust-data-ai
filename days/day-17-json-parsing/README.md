# Day 17: JSON Parsing with serde_json

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Parse JSON with serde_json
- Serialize and deserialize Rust structs
- Handle nested JSON structures
- Work with dynamic JSON values
- Apply JSON parsing to API responses

---

## Theory

### Basic JSON Parsing

```rust
use serde::{Deserialize, Serialize};
use serde_json;

#[derive(Serialize, Deserialize, Debug)]
struct Person {
    name: String,
    age: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Deserialize from JSON string
    let json = r#"{"name": "Alice", "age": 30}"#;
    let person: Person = serde_json::from_str(json)?;
    println!("{:?}", person);
    
    // Serialize to JSON string
    let json = serde_json::to_string(&person)?;
    println!("{}", json);
    
    Ok(())
}
```

### Pretty Printing

```rust
let json = serde_json::to_string_pretty(&person)?;
println!("{}", json);
```

### Nested Structures

```rust
#[derive(Serialize, Deserialize, Debug)]
struct Address {
    street: String,
    city: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Person {
    name: String,
    age: u32,
    address: Address,
}
```

### Optional Fields

```rust
#[derive(Serialize, Deserialize, Debug)]
struct Person {
    name: String,
    age: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    email: Option<String>,
}
```

### Dynamic JSON with Value

```rust
use serde_json::Value;

let json = r#"{"name": "Alice", "age": 30}"#;
let v: Value = serde_json::from_str(json)?;

println!("Name: {}", v["name"]);
println!("Age: {}", v["age"]);
```

### Arrays

```rust
let json = r#"[1, 2, 3, 4, 5]"#;
let numbers: Vec<i32> = serde_json::from_str(json)?;
```

---

## 💻 Exercises (40 min)

### Exercise 1: Parse Simple JSON (8 min)
```rust
// TODO: Define struct User { id: u32, username: String, active: bool }
// TODO: Create function parse_user(json: &str) -> Result<User, serde_json::Error>
```

### Exercise 2: Serialize to JSON (8 min)
```rust
// TODO: Create function user_to_json(user: &User) -> Result<String, serde_json::Error>
// TODO: Test with pretty printing
```

### Exercise 3: Nested Structures (8 min)
```rust
// TODO: Define struct Post { id: u32, title: String, author: User }
// TODO: Parse and serialize nested JSON
```

### Exercise 4: Handle Arrays (8 min)
```rust
// TODO: Create function parse_users(json: &str) -> Result<Vec<User>, serde_json::Error>
// TODO: Parse JSON array of users
```

### Exercise 5: API Response Parser (8 min) 🤖 Data for AI
```rust
// TODO: Define struct DataPoint { timestamp: u64, sensor: String, value: f64, metadata: Option<String> }
// TODO: Create function parse_sensor_data(json: &str) -> Result<Vec<DataPoint>, serde_json::Error>
// TODO: Calculate statistics from parsed data
```

---

## 🧠 Key Takeaways

1. **serde_json is powerful** - Easy JSON handling
2. **Derive macros** - Automatic serialization
3. **Type safety** - Structs ensure correct data
4. **Optional fields** - Handle missing data
5. **Value for dynamic JSON** - When structure is unknown

---

## 📚 Resources

- [serde_json documentation](https://docs.rs/serde_json/)
- [serde documentation](https://serde.rs/)
- [JSON Tutorial](https://serde.rs/json.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: String Manipulation - Learn advanced string operations in Rust.
