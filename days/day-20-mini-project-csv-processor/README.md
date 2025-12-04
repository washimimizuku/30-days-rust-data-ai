# Day 20: Mini Project - CSV Processor

## 🎯 Project Overview (2 hours)

Build a powerful CSV data processor that reads, transforms, filters, and analyzes CSV files. This is a real-world data engineering tool that combines everything you've learned so far.

**What you'll build:**
- Read and parse CSV files with `csv` crate
- Filter rows based on conditions
- Transform and aggregate data
- Calculate statistics (mean, median, sum)
- Export processed data to new CSV files
- Handle errors gracefully

---

## 📖 Learning Objectives

By the end of this project, you will:
- Work with the `csv` and `serde` crates
- Process real-world data files
- Implement data transformations and filters
- Calculate statistical aggregations
- Build a complete data pipeline
- Create a reusable data processing tool

---

## Theory (20 minutes)

### CSV Processing in Rust

The `csv` crate provides fast, flexible CSV reading and writing:

```rust
use csv::Reader;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct Record {
    name: String,
    age: u32,
    salary: f64,
}

let mut reader = csv::Reader::from_path("data.csv")?;
for result in reader.deserialize() {
    let record: Record = result?;
    println!("{:?}", record);
}
```

### Project Structure

```rust
// Represent a sales record
#[derive(Debug, Deserialize, Serialize)]
struct SalesRecord {
    date: String,
    product: String,
    quantity: u32,
    price: f64,
    region: String,
}

// Statistics for analysis
struct SalesStats {
    total_sales: f64,
    total_quantity: u32,
    average_price: f64,
    num_records: usize,
}
```

### Key Operations

**Reading CSV:**
```rust
fn read_csv(path: &str) -> Result<Vec<SalesRecord>, Box<dyn Error>>
```

**Filtering:**
```rust
fn filter_by_region(records: &[SalesRecord], region: &str) -> Vec<SalesRecord>
```

**Aggregating:**
```rust
fn calculate_stats(records: &[SalesRecord]) -> SalesStats
```

**Writing CSV:**
```rust
fn write_csv(path: &str, records: &[SalesRecord]) -> Result<(), Box<dyn Error>>
```

---

## 💻 Project Tasks (90 minutes)

### Task 1: Setup Dependencies (10 min)

Add to `Cargo.toml`:
```toml
[dependencies]
csv = "1.3"
serde = { version = "1.0", features = ["derive"] }
```

### Task 2: Define Data Structures (15 min)

Create `SalesRecord` struct with serde derive macros. Add `SalesStats` for aggregations.

### Task 3: Read CSV File (20 min)

Implement CSV reading with error handling:
```rust
fn read_csv(path: &str) -> Result<Vec<SalesRecord>, Box<dyn std::error::Error>>
```

### Task 4: Filter Data (15 min)

Implement filtering functions:
- Filter by region
- Filter by minimum quantity
- Filter by date range

### Task 5: Calculate Statistics (20 min)

Implement aggregation functions:
- Total sales (quantity × price)
- Average price
- Total quantity
- Count by region

### Task 6: Write Results (10 min)

Export filtered/processed data to new CSV file.

---

## 🎯 Example Usage

```bash
# Read and analyze sales data
cargo run sales_data.csv

# Filter by region
cargo run sales_data.csv --region "North"

# Calculate statistics
cargo run sales_data.csv --stats

# Export filtered data
cargo run sales_data.csv --region "North" --output north_sales.csv
```

---

## 📊 Sample Data

Create `sales_data.csv`:
```csv
date,product,quantity,price,region
2024-01-15,Widget A,100,29.99,North
2024-01-16,Widget B,50,49.99,South
2024-01-17,Widget A,75,29.99,East
2024-01-18,Widget C,200,19.99,West
2024-01-19,Widget B,30,49.99,North
```

---

## 🎯 Bonus Challenges

1. **Group by product**: Calculate total sales per product
2. **Time series**: Aggregate by month or week
3. **Top N**: Find top 10 products by revenue
4. **Pivot table**: Create region × product summary
5. **Data validation**: Check for missing or invalid values
6. **Multiple files**: Process multiple CSV files at once

---

## 🧪 Testing

Test your processor with various scenarios:
- Empty files
- Missing columns
- Invalid data types
- Large files (10,000+ rows)
- Different delimiters

---

## 📚 Resources

- [csv crate documentation](https://docs.rs/csv/)
- [serde documentation](https://serde.rs/)
- [The Rust Book - Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

---

## ✅ Success Criteria

Your CSV processor should:
- ✅ Read CSV files with proper error handling
- ✅ Deserialize data into structs
- ✅ Filter data based on criteria
- ✅ Calculate accurate statistics
- ✅ Write results to new CSV files
- ✅ Handle edge cases gracefully
- ✅ Provide clear error messages

---

## 🚀 Next Steps

After completing this project:
1. Compare your solution with `src/solution.rs`
2. Take the quiz in `quiz.md`
3. Move to Day 21: Testing in Rust

**Excellent work!** You've built a real data processing tool. This is exactly the kind of tool used in production data pipelines.
