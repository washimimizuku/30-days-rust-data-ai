/*
Day 30: Capstone - High-Performance Data Transformer (Solution)
Complete implementation of a production-ready data processing pipeline
*/

use anyhow::Result;
use clap::Parser;
use csv::{Reader, Writer};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::time::Instant;

// ============================================================================
// Phase 1: Data Structures
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DataRecord {
    id: i64,
    timestamp: String,
    value: f64,
    category: String,
}

impl DataRecord {
    fn new(id: i64, timestamp: String, value: f64, category: String) -> Self {
        DataRecord {
            id,
            timestamp,
            value,
            category,
        }
    }
    
    // Apply a transformation to the value
    fn transform(&self, multiplier: f64) -> Self {
        DataRecord {
            id: self.id,
            timestamp: self.timestamp.clone(),
            value: self.value * multiplier,
            category: self.category.clone(),
        }
    }
}

#[derive(Debug)]
struct TransformStats {
    total_records: usize,
    processed: usize,
    filtered: usize,
    processing_time_ms: u128,
}

impl TransformStats {
    fn new() -> Self {
        TransformStats {
            total_records: 0,
            processed: 0,
            filtered: 0,
            processing_time_ms: 0,
        }
    }
    
    fn display(&self) {
        println!("\n=== Processing Statistics ===");
        println!("Total records: {}", self.total_records);
        println!("Processed: {}", self.processed);
        println!("Filtered out: {}", self.filtered);
        println!("Processing time: {}ms", self.processing_time_ms);
        println!("Records/sec: {:.0}", 
                 self.processed as f64 / (self.processing_time_ms as f64 / 1000.0));
    }
}

// ============================================================================
// Phase 2: I/O Operations
// ============================================================================

fn read_csv(path: &str) -> Result<Vec<DataRecord>> {
    let mut reader = Reader::from_path(path)?;
    let mut records = Vec::new();
    
    for result in reader.deserialize() {
        let record: DataRecord = result?;
        records.push(record);
    }
    
    Ok(records)
}

fn write_csv(path: &str, records: &[DataRecord]) -> Result<()> {
    let mut writer = Writer::from_path(path)?;
    
    for record in records {
        writer.serialize(record)?;
    }
    
    writer.flush()?;
    Ok(())
}

fn read_json(path: &str) -> Result<Vec<DataRecord>> {
    let file = File::open(path)?;
    let records = serde_json::from_reader(file)?;
    Ok(records)
}

fn write_json(path: &str, records: &[DataRecord]) -> Result<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, records)?;
    Ok(())
}

// ============================================================================
// Phase 3: Transformations
// ============================================================================

fn filter_records(records: Vec<DataRecord>, min_value: f64) -> Vec<DataRecord> {
    records
        .into_iter()
        .filter(|r| r.value >= min_value)
        .collect()
}

fn filter_by_category(records: Vec<DataRecord>, category: &str) -> Vec<DataRecord> {
    records
        .into_iter()
        .filter(|r| r.category == category)
        .collect()
}

fn transform_parallel(records: Vec<DataRecord>, multiplier: f64) -> Vec<DataRecord> {
    records
        .par_iter()
        .map(|r| r.transform(multiplier))
        .collect()
}

fn transform_sequential(records: Vec<DataRecord>, multiplier: f64) -> Vec<DataRecord> {
    records
        .iter()
        .map(|r| r.transform(multiplier))
        .collect()
}

fn calculate_stats(records: &[DataRecord], original_count: usize, elapsed: u128) -> TransformStats {
    TransformStats {
        total_records: original_count,
        processed: records.len(),
        filtered: original_count - records.len(),
        processing_time_ms: elapsed,
    }
}

fn aggregate_by_category(records: &[DataRecord]) -> std::collections::HashMap<String, (usize, f64)> {
    use std::collections::HashMap;
    
    let mut aggregates: HashMap<String, (usize, f64)> = HashMap::new();
    
    for record in records {
        let entry = aggregates.entry(record.category.clone()).or_insert((0, 0.0));
        entry.0 += 1;
        entry.1 += record.value;
    }
    
    aggregates
}

// ============================================================================
// Phase 4: CLI and Main
// ============================================================================

#[derive(Parser, Debug)]
#[command(name = "data-transformer")]
#[command(about = "High-performance data transformation tool", long_about = None)]
struct Args {
    #[arg(short, long, help = "Input file path")]
    input: String,
    
    #[arg(short, long, help = "Output file path")]
    output: String,
    
    #[arg(long, default_value = "csv", help = "Input format (csv or json)")]
    input_format: String,
    
    #[arg(long, default_value = "csv", help = "Output format (csv or json)")]
    output_format: String,
    
    #[arg(long, help = "Filter records with value >= min-value")]
    min_value: Option<f64>,
    
    #[arg(long, help = "Filter by category")]
    category: Option<String>,
    
    #[arg(long, help = "Multiply all values by this factor")]
    multiply: Option<f64>,
    
    #[arg(long, help = "Use parallel processing")]
    parallel: bool,
    
    #[arg(long, help = "Show aggregates by category")]
    aggregate: bool,
}

fn main() -> Result<()> {
    println!("Day 30: Capstone - High-Performance Data Transformer\n");
    
    let args = Args::parse();
    let start_time = Instant::now();
    
    // Read input data
    println!("📖 Reading from {}...", args.input);
    let records = match args.input_format.as_str() {
        "csv" => read_csv(&args.input)?,
        "json" => read_json(&args.input)?,
        _ => anyhow::bail!("Unsupported input format: {}", args.input_format),
    };
    let original_count = records.len();
    println!("✓ Loaded {} records", original_count);
    
    // Apply transformations
    let mut transformed = records;
    
    // Filter by minimum value
    if let Some(min_val) = args.min_value {
        println!("\n🔍 Filtering records with value >= {}...", min_val);
        transformed = filter_records(transformed, min_val);
        println!("✓ {} records after filtering", transformed.len());
    }
    
    // Filter by category
    if let Some(ref category) = args.category {
        println!("\n🔍 Filtering by category: {}...", category);
        transformed = filter_by_category(transformed, category);
        println!("✓ {} records after category filter", transformed.len());
    }
    
    // Apply value transformation
    if let Some(multiplier) = args.multiply {
        println!("\n⚙️  Applying transformation (multiply by {})...", multiplier);
        transformed = if args.parallel {
            println!("Using parallel processing...");
            transform_parallel(transformed, multiplier)
        } else {
            transform_sequential(transformed, multiplier)
        };
        println!("✓ Transformation complete");
    }
    
    // Show aggregates
    if args.aggregate {
        println!("\n📊 Aggregates by category:");
        let aggregates = aggregate_by_category(&transformed);
        for (category, (count, total)) in aggregates {
            println!("  {}: {} records, total value: {:.2}", category, count, total);
        }
    }
    
    // Calculate and display statistics
    let elapsed = start_time.elapsed().as_millis();
    let stats = calculate_stats(&transformed, original_count, elapsed);
    stats.display();
    
    // Write output
    println!("\n💾 Writing to {}...", args.output);
    match args.output_format.as_str() {
        "csv" => write_csv(&args.output, &transformed)?,
        "json" => write_json(&args.output, &transformed)?,
        _ => anyhow::bail!("Unsupported output format: {}", args.output_format),
    }
    println!("✓ Output written successfully");
    
    println!("\n🎉 Processing complete!");
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_record(id: i64, value: f64, category: &str) -> DataRecord {
        DataRecord::new(
            id,
            "2024-01-01 10:00:00".to_string(),
            value,
            category.to_string(),
        )
    }

    #[test]
    fn test_data_record_transform() {
        let record = create_test_record(1, 100.0, "A");
        let transformed = record.transform(2.0);
        assert_eq!(transformed.value, 200.0);
    }

    #[test]
    fn test_filter_records() {
        let records = vec![
            create_test_record(1, 50.0, "A"),
            create_test_record(2, 150.0, "B"),
            create_test_record(3, 75.0, "A"),
        ];
        
        let filtered = filter_records(records, 100.0);
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, 2);
    }

    #[test]
    fn test_filter_by_category() {
        let records = vec![
            create_test_record(1, 50.0, "A"),
            create_test_record(2, 150.0, "B"),
            create_test_record(3, 75.0, "A"),
        ];
        
        let filtered = filter_by_category(records, "A");
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn test_transform_parallel() {
        let records = vec![
            create_test_record(1, 10.0, "A"),
            create_test_record(2, 20.0, "B"),
        ];
        
        let transformed = transform_parallel(records, 2.0);
        assert_eq!(transformed[0].value, 20.0);
        assert_eq!(transformed[1].value, 40.0);
    }

    #[test]
    fn test_aggregate_by_category() {
        let records = vec![
            create_test_record(1, 10.0, "A"),
            create_test_record(2, 20.0, "A"),
            create_test_record(3, 30.0, "B"),
        ];
        
        let aggregates = aggregate_by_category(&records);
        assert_eq!(aggregates.get("A"), Some(&(2, 30.0)));
        assert_eq!(aggregates.get("B"), Some(&(1, 30.0)));
    }
}
