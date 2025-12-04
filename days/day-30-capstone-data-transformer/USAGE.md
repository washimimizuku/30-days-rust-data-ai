# Data Transformer - Usage Examples

## Building the Project

```bash
cargo build --release
```

## Basic Usage

### Read CSV, Write CSV
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output output.csv
```

### Convert CSV to JSON
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output output.json \
    --output-format json
```

## Filtering

### Filter by Minimum Value
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output filtered.csv \
    --min-value 100.0
```

### Filter by Category
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output electronics.csv \
    --category Electronics
```

### Combined Filters
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output high_value_electronics.csv \
    --category Electronics \
    --min-value 200.0
```

## Transformations

### Multiply Values (Apply Discount)
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output discounted.csv \
    --multiply 0.9
```

### Parallel Processing
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output processed.csv \
    --multiply 1.1 \
    --parallel
```

## Analysis

### Show Aggregates
```bash
cargo run --release -- \
    --input sample_data.csv \
    --output summary.csv \
    --aggregate
```

## Complete Pipeline Example

Process data with multiple operations:

```bash
cargo run --release -- \
    --input sample_data.csv \
    --output final_output.json \
    --output-format json \
    --min-value 50.0 \
    --category Electronics \
    --multiply 1.15 \
    --parallel \
    --aggregate
```

This will:
1. Read CSV data
2. Filter values >= 50.0
3. Filter Electronics category
4. Apply 15% markup
5. Use parallel processing
6. Show category aggregates
7. Write to JSON

## Expected Output

```
Day 30: Capstone - High-Performance Data Transformer

📖 Reading from sample_data.csv...
✓ Loaded 15 records

🔍 Filtering records with value >= 50.0...
✓ 14 records after filtering

🔍 Filtering by category: Electronics...
✓ 5 records after category filter

⚙️  Applying transformation (multiply by 1.15)...
Using parallel processing...
✓ Transformation complete

📊 Aggregates by category:
  Electronics: 5 records, total value: 1380.06

=== Processing Statistics ===
Total records: 15
Processed: 5
Filtered out: 10
Processing time: 5ms
Records/sec: 1000

💾 Writing to final_output.json...
✓ Output written successfully

🎉 Processing complete!
```

## Testing

Run the test suite:

```bash
cargo test
```

Run with verbose output:

```bash
cargo test -- --nocapture
```

## Performance Tips

1. **Use `--release` mode** for production workloads
2. **Use `--parallel`** for large datasets (10,000+ records)
3. **Filter early** to reduce data size before transformations
4. **Use CSV** for faster I/O, JSON for readability

## Help

View all available options:

```bash
cargo run --release -- --help
```
