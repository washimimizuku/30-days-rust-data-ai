# Day 16: CSV Parsing with Serde

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Parse CSV files with the csv crate
- Use serde for automatic deserialization
- Handle CSV headers and records
- Write CSV files programmatically
- Apply CSV parsing to data analysis

---

## Theory

### CSV Crate Basics

```rust
use csv::Reader;
use std::error::Error;

fn read_csv() -> Result<(), Box<dyn Error>> {
    let mut reader = Reader::from_path("data.csv")?;
    
    for result in reader.records() {
        let record = result?;
        println!("{:?}", record);
    }
    
    Ok(())
}
```

### Deserializing with Serde

```rust
use csv::Reader;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Record {
    name: String,
    age: u32,
    city: String,
}

fn read_typed_csv() -> Result<(), Box<dyn Error>> {
    let mut reader = Reader::from_path("data.csv")?;
    
    for result in reader.deserialize() {
        let record: Record = result?;
        println!("{:?}", record);
    }
    
    Ok(())
}
```

### Writing CSV Files

```rust
use csv::Writer;
use serde::Serialize;

#[derive(Serialize)]
struct Record {
    name: String,
    age: u32,
}

fn write_csv() -> Result<(), Box<dyn Error>> {
    let mut writer = Writer::from_path("output.csv")?;
    
    writer.serialize(Record {
        name: "Alice".to_string(),
        age: 30,
    })?;
    
    writer.flush()?;
    Ok(())
}
```

### Reading from String

```rust
let data = "name,age\nAlice,30\nBob,25";
let mut reader = Reader::from_reader(data.as_bytes());

for result in reader.records() {
    let record = result?;
    println!("{:?}", record);
}
```

### Custom Delimiters

```rust
let mut reader = csv::ReaderBuilder::new()
    .delimiter(b';')
    .from_path("data.csv")?;
```

---

## 💻 Exercises (40 min)

### Exercise 1: Read CSV Records (8 min)
```rust
// TODO: Create function read_csv_file(path: &str) -> Result<Vec<Vec<String>>, Box<dyn Error>>
// Reads all records from CSV file
```

### Exercise 2: Deserialize to Struct (8 min)
```rust
// TODO: Define struct Person { name: String, age: u32, email: String }
// TODO: Create function read_people(path: &str) -> Result<Vec<Person>, Box<dyn Error>>
```

### Exercise 3: Write CSV File (8 min)
```rust
// TODO: Create function write_people(path: &str, people: &[Person]) -> Result<(), Box<dyn Error>>
```

### Exercise 4: Filter and Transform (8 min)
```rust
// TODO: Create function filter_by_age(path: &str, min_age: u32) -> Result<Vec<Person>, Box<dyn Error>>
// Reads CSV and filters by age
```

### Exercise 5: Data Analysis Pipeline (8 min) 🤖 Data for AI
```rust
// TODO: Define struct DataPoint { timestamp: u64, sensor_id: String, value: f64 }
// TODO: Create function analyze_sensor_data(path: &str) -> Result<HashMap<String, f64>, Box<dyn Error>>
// Returns average value per sensor
```

---

## 🧠 Key Takeaways

1. **csv crate is powerful** - Easy CSV parsing
2. **Serde integration** - Automatic deserialization
3. **Type safety** - Structs ensure correct data
4. **Error handling** - Use Result for I/O operations
5. **Flexible configuration** - Custom delimiters, headers

---

## 📚 Resources

- [csv crate documentation](https://docs.rs/csv/)
- [serde documentation](https://serde.rs/)
- [CSV Tutorial](https://docs.rs/csv/latest/csv/tutorial/index.html)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: JSON Parsing - Learn to parse JSON with serde_json.
