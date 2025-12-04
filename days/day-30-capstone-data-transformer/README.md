# Day 30: Capstone - High-Performance Data Transformer

## 🎯 Project Overview (2+ hours)

Build a complete, production-ready data transformation pipeline that combines everything you've learned. This is a real-world data engineering tool that:

- Reads data from multiple formats (CSV, JSON, Parquet)
- Transforms and filters data with custom rules
- Processes data in parallel for maximum performance
- Writes output in multiple formats
- Provides Python bindings via PyO3
- Includes comprehensive error handling and logging

**This is your portfolio piece!**

---

## 📖 Project Goals

By the end of this capstone, you will have built:

1. **Multi-format data reader** (CSV, JSON, Parquet)
2. **Transformation engine** (filter, map, aggregate)
3. **Parallel processing** (using Rayon)
4. **Multi-format writer** (CSV, JSON, Parquet)
5. **Python module** (using PyO3)
6. **CLI tool** (with clap)
7. **Comprehensive tests**
8. **Performance benchmarks**

---

## 🏗️ Architecture

```
┌─────────────┐
│   Input     │
│ CSV/JSON/   │
│  Parquet    │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   Parser    │
│  (serde)    │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│ Transform   │
│ (parallel)  │
└──────┬──────┘
       │
       ▼
┌─────────────┐
│   Output    │
│ CSV/JSON/   │
│  Parquet    │
└─────────────┘
```

---

## 💻 Core Features

### Feature 1: Data Model

```rust
#[derive(Debug, Serialize, Deserialize, Clone)]
struct DataRecord {
    id: i64,
    timestamp: String,
    value: f64,
    category: String,
    metadata: HashMap<String, String>,
}
```

### Feature 2: Transformation Pipeline

```rust
trait Transformer {
    fn transform(&self, record: DataRecord) -> Option<DataRecord>;
}

struct FilterTransformer {
    min_value: f64,
}

struct MapTransformer {
    multiplier: f64,
}

struct Pipeline {
    transformers: Vec<Box<dyn Transformer>>,
}
```

### Feature 3: Parallel Processing

```rust
use rayon::prelude::*;

fn process_parallel(records: Vec<DataRecord>, pipeline: &Pipeline) -> Vec<DataRecord> {
    records
        .par_iter()
        .filter_map(|r| pipeline.apply(r.clone()))
        .collect()
}
```

### Feature 4: Multi-Format I/O

```rust
enum InputFormat {
    Csv,
    Json,
    Parquet,
}

enum OutputFormat {
    Csv,
    Json,
    Parquet,
}

fn read_data(path: &str, format: InputFormat) -> Result<Vec<DataRecord>>
fn write_data(path: &str, format: OutputFormat, data: &[DataRecord]) -> Result<()>
```

### Feature 5: Python Bindings

```rust
#[pyfunction]
fn transform_csv(
    input_path: &str,
    output_path: &str,
    min_value: f64,
) -> PyResult<usize> {
    // Rust implementation callable from Python
}

#[pymodule]
fn data_transformer(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(transform_csv, m)?)?;
    Ok(())
}
```

### Feature 6: CLI Interface

```rust
use clap::Parser;

#[derive(Parser)]
struct Args {
    #[arg(short, long)]
    input: String,
    
    #[arg(short, long)]
    output: String,
    
    #[arg(long, default_value = "csv")]
    input_format: String,
    
    #[arg(long, default_value = "parquet")]
    output_format: String,
    
    #[arg(long)]
    min_value: Option<f64>,
    
    #[arg(long)]
    parallel: bool,
}
```

---

## 🎯 Implementation Tasks

### Phase 1: Core Data Structures (30 min)
- [ ] Define `DataRecord` struct
- [ ] Implement serialization/deserialization
- [ ] Create test data

### Phase 2: I/O Operations (45 min)
- [ ] Implement CSV reader/writer
- [ ] Implement JSON reader/writer
- [ ] Implement Parquet reader/writer
- [ ] Add error handling

### Phase 3: Transformation Engine (45 min)
- [ ] Define `Transformer` trait
- [ ] Implement filter transformer
- [ ] Implement map transformer
- [ ] Implement aggregate transformer
- [ ] Create transformation pipeline

### Phase 4: Parallel Processing (30 min)
- [ ] Add Rayon for parallel processing
- [ ] Implement parallel transformation
- [ ] Benchmark sequential vs parallel

### Phase 5: CLI Tool (30 min)
- [ ] Add clap for argument parsing
- [ ] Implement main CLI logic
- [ ] Add progress indicators
- [ ] Add logging

### Phase 6: Python Bindings (45 min)
- [ ] Set up PyO3
- [ ] Expose key functions to Python
- [ ] Create Python examples
- [ ] Test from Python

### Phase 7: Testing & Documentation (30 min)
- [ ] Write unit tests
- [ ] Write integration tests
- [ ] Add documentation
- [ ] Create README

---

## 📊 Example Usage

### As CLI Tool:
```bash
# Transform CSV to Parquet with filtering
cargo run --release -- \
    --input data.csv \
    --output data.parquet \
    --input-format csv \
    --output-format parquet \
    --min-value 100.0 \
    --parallel

# Output:
# ✓ Read 1,000,000 records from data.csv
# ✓ Applied 2 transformations
# ✓ Filtered to 750,000 records
# ✓ Wrote to data.parquet
# ⚡ Processed in 1.2s (833,333 records/sec)
```

### As Python Module:
```python
import data_transformer

# Transform data
count = data_transformer.transform_csv(
    "input.csv",
    "output.parquet",
    min_value=100.0
)
print(f"Processed {count} records")

# 50x faster than pure Python!
```

---

## 🎯 Success Criteria

Your capstone project should:

- ✅ Read CSV, JSON, and Parquet files
- ✅ Apply transformations (filter, map, aggregate)
- ✅ Process data in parallel
- ✅ Write to multiple formats
- ✅ Provide Python bindings
- ✅ Include CLI interface
- ✅ Handle errors gracefully
- ✅ Include comprehensive tests
- ✅ Process 1M+ records efficiently
- ✅ Be well-documented

---

## 📚 Dependencies

```toml
[dependencies]
csv = "1.3"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
arrow = "53"
parquet = "53"
rayon = "1.10"
clap = { version = "4.5", features = ["derive"] }
anyhow = "1.0"

[dependencies.pyo3]
version = "0.20"
features = ["extension-module"]
optional = true
```

---

## 🚀 Bonus Challenges

1. **Streaming**: Process files larger than RAM
2. **Compression**: Add gzip/zstd support
3. **Schema inference**: Auto-detect data types
4. **SQL queries**: Add SQL-like filtering
5. **Web API**: Expose as REST API
6. **Monitoring**: Add metrics and dashboards
7. **Cloud**: Add S3/GCS support

---

## 🎓 Congratulations!

You've completed the 30 Days of Rust for Data and AI bootcamp!

You now have:
- ✅ Strong Rust fundamentals
- ✅ Data processing expertise
- ✅ Performance optimization skills
- ✅ Python integration knowledge
- ✅ A portfolio-ready project

**Next steps:**
- Share your capstone project on GitHub
- Contribute to open-source Rust projects
- Build production data tools
- Explore Polars, DataFusion, or other data libraries
- Join the Rust community

**You're now a Rust data engineer! 🦀🚀**
