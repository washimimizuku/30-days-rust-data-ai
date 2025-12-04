# Day 23: Arrow and Parquet (arrow-rs)

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand Apache Arrow's columnar memory format
- Learn about Parquet file format for data storage
- Use the `arrow` and `parquet` crates
- Read and write Parquet files
- Work with Arrow arrays and record batches
- Understand why columnar formats are fast for analytics

---

## Theory

### What is Apache Arrow?

Apache Arrow is a cross-language development platform for in-memory analytics. It specifies a standardized columnar memory format for flat and hierarchical data.

**Why Arrow?**
- **Fast**: Columnar format enables vectorized operations
- **Zero-copy**: Share data between processes without serialization
- **Interoperable**: Works across languages (Rust, Python, C++, Java)
- **Efficient**: Optimized for modern CPUs and cache hierarchies

### What is Parquet?

Apache Parquet is a columnar storage file format optimized for analytics workloads.

**Why Parquet?**
- **Compressed**: Efficient encoding and compression
- **Columnar**: Read only the columns you need
- **Fast**: Skip data using statistics and predicate pushdown
- **Standard**: Widely supported (Spark, Pandas, DuckDB, etc.)

### Arrow vs Parquet

- **Arrow**: In-memory format (fast processing)
- **Parquet**: On-disk format (efficient storage)
- They work together: Read Parquet → Arrow → Process → Parquet

### Basic Usage

```rust
use arrow::array::{Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ArrowWriter;
use std::sync::Arc;

// Create Arrow arrays
let ids = Int32Array::from(vec![1, 2, 3, 4, 5]);
let names = StringArray::from(vec!["Alice", "Bob", "Charlie", "Diana", "Eve"]);

// Define schema
let schema = Schema::new(vec![
    Field::new("id", DataType::Int32, false),
    Field::new("name", DataType::Utf8, false),
]);

// Create record batch
let batch = RecordBatch::try_new(
    Arc::new(schema),
    vec![Arc::new(ids), Arc::new(names)],
)?;

// Write to Parquet
let file = File::create("data.parquet")?;
let mut writer = ArrowWriter::try_new(file, batch.schema(), None)?;
writer.write(&batch)?;
writer.close()?;

// Read from Parquet
let file = File::open("data.parquet")?;
let reader = ParquetRecordBatchReaderBuilder::try_new(file)?
    .build()?;

for batch in reader {
    println!("{:?}", batch?);
}
```

### Key Concepts

**Schema**: Defines column names and types
**Array**: Columnar data of a single type
**RecordBatch**: Collection of arrays with the same length
**Writer**: Writes Arrow data to Parquet files
**Reader**: Reads Parquet files into Arrow data

---

## 💻 Exercises (40 min)

### Exercise 1: Create Arrow Arrays

Create arrays for different data types:
- Int32Array
- Float64Array
- StringArray
- BooleanArray

### Exercise 2: Build a RecordBatch

Create a RecordBatch representing a simple dataset:
```
id | name    | age | salary
1  | Alice   | 30  | 75000.0
2  | Bob     | 25  | 65000.0
3  | Charlie | 35  | 85000.0
```

### Exercise 3: Write to Parquet

Write your RecordBatch to a Parquet file with compression.

### Exercise 4: Read from Parquet

Read the Parquet file back and print the data.

### Exercise 5: Filter Data

Read a Parquet file and filter rows where age > 30.

---

## 🎯 Practice

Complete the exercises in `src/main.rs`. Run with:

```bash
cargo run
```

Check your solution against `src/solution.rs`.

---

## 📊 Performance Benefits

Columnar format advantages:

**Row-oriented (CSV, traditional databases):**
```
[1, "Alice", 30, 75000], [2, "Bob", 25, 65000], ...
```
- Good for: Reading entire rows
- Bad for: Aggregations, analytics

**Column-oriented (Arrow, Parquet):**
```
ids: [1, 2, 3, ...]
names: ["Alice", "Bob", "Charlie", ...]
ages: [30, 25, 35, ...]
```
- Good for: Aggregations, filtering, analytics
- Bad for: Reading entire rows
- **10-100x faster** for analytical queries

---

## 📚 Resources

- [Arrow Rust Documentation](https://docs.rs/arrow/)
- [Parquet Rust Documentation](https://docs.rs/parquet/)
- [Apache Arrow Official Site](https://arrow.apache.org/)
- [Parquet Format Specification](https://parquet.apache.org/)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Parallel Processing with Rayon - Learn how to process data in parallel for maximum performance.
