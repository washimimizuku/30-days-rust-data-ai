// Day 23: Arrow and Parquet (Solution)

use arrow::array::{Array, BooleanArray, Float64Array, Int32Array, StringArray};
use arrow::compute;
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ArrowWriter;
use parquet::file::properties::WriterProperties;
use std::fs::File;
use std::sync::Arc;

fn create_arrays() -> (Int32Array, StringArray, Int32Array, Float64Array) {
    let ids = Int32Array::from(vec![1, 2, 3, 4, 5]);
    let names = StringArray::from(vec!["Alice", "Bob", "Charlie", "Diana", "Eve"]);
    let ages = Int32Array::from(vec![30, 25, 35, 28, 42]);
    let salaries = Float64Array::from(vec![75000.0, 65000.0, 85000.0, 70000.0, 95000.0]);
    
    (ids, names, ages, salaries)
}

fn create_record_batch() -> Result<RecordBatch, Box<dyn std::error::Error>> {
    // Define schema
    let schema = Schema::new(vec![
        Field::new("id", DataType::Int32, false),
        Field::new("name", DataType::Utf8, false),
        Field::new("age", DataType::Int32, false),
        Field::new("salary", DataType::Float64, false),
    ]);
    
    // Create arrays
    let (ids, names, ages, salaries) = create_arrays();
    
    // Build RecordBatch
    let batch = RecordBatch::try_new(
        Arc::new(schema),
        vec![
            Arc::new(ids),
            Arc::new(names),
            Arc::new(ages),
            Arc::new(salaries),
        ],
    )?;
    
    Ok(batch)
}

fn write_parquet(batch: &RecordBatch, path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(path)?;
    
    // Configure writer with compression
    let props = WriterProperties::builder()
        .set_compression(parquet::basic::Compression::SNAPPY)
        .build();
    
    let mut writer = ArrowWriter::try_new(file, batch.schema(), Some(props))?;
    writer.write(batch)?;
    writer.close()?;
    
    Ok(())
}

fn read_parquet(path: &str) -> Result<Vec<RecordBatch>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = ParquetRecordBatchReaderBuilder::try_new(file)?
        .build()?;
    
    let mut batches = Vec::new();
    for batch_result in reader {
        batches.push(batch_result?);
    }
    
    Ok(batches)
}

fn filter_by_age(batch: &RecordBatch, min_age: i32) -> Result<RecordBatch, Box<dyn std::error::Error>> {
    // Get age column
    let age_col = batch
        .column(2)
        .as_any()
        .downcast_ref::<Int32Array>()
        .ok_or("Failed to downcast age column")?;
    
    // Create filter: age > min_age
    let filter = BooleanArray::from(
        age_col
            .iter()
            .map(|age| age.map(|a| a > min_age).unwrap_or(false))
            .collect::<Vec<bool>>(),
    );
    
    // Apply filter to all columns
    let filtered_columns: Result<Vec<_>, _> = batch
        .columns()
        .iter()
        .map(|col| compute::filter(col, &filter))
        .collect();
    
    let filtered_batch = RecordBatch::try_new(
        batch.schema(),
        filtered_columns?,
    )?;
    
    Ok(filtered_batch)
}

fn display_batch(batch: &RecordBatch) {
    println!("\nRecordBatch with {} rows:", batch.num_rows());
    println!("Schema: {:?}", batch.schema());
    
    // Display data in table format
    let ids = batch.column(0).as_any().downcast_ref::<Int32Array>().unwrap();
    let names = batch.column(1).as_any().downcast_ref::<StringArray>().unwrap();
    let ages = batch.column(2).as_any().downcast_ref::<Int32Array>().unwrap();
    let salaries = batch.column(3).as_any().downcast_ref::<Float64Array>().unwrap();
    
    println!("\n{:<5} {:<10} {:<5} {:<10}", "ID", "Name", "Age", "Salary");
    println!("{}", "-".repeat(35));
    
    for i in 0..batch.num_rows() {
        println!(
            "{:<5} {:<10} {:<5} ${:<9.2}",
            ids.value(i),
            names.value(i),
            ages.value(i),
            salaries.value(i)
        );
    }
}

fn main() {
    println!("Day 23: Arrow and Parquet");
    println!("Working with columnar data formats\n");
    
    // Create RecordBatch
    match create_record_batch() {
        Ok(batch) => {
            println!("✓ Created RecordBatch with {} rows", batch.num_rows());
            display_batch(&batch);
            
            // Write to Parquet
            let parquet_path = "employees.parquet";
            match write_parquet(&batch, parquet_path) {
                Ok(_) => {
                    println!("\n✓ Written to {}", parquet_path);
                    
                    // Check file size
                    if let Ok(metadata) = std::fs::metadata(parquet_path) {
                        println!("  File size: {} bytes", metadata.len());
                    }
                }
                Err(e) => eprintln!("✗ Error writing Parquet: {}", e),
            }
            
            // Read back from Parquet
            match read_parquet(parquet_path) {
                Ok(batches) => {
                    println!("\n✓ Read {} batch(es) from Parquet", batches.len());
                    for (i, batch) in batches.iter().enumerate() {
                        println!("\nBatch {}:", i + 1);
                        display_batch(batch);
                    }
                    
                    // Filter data
                    if let Some(first_batch) = batches.first() {
                        match filter_by_age(first_batch, 30) {
                            Ok(filtered) => {
                                println!("\n✓ Filtered records (age > 30):");
                                display_batch(&filtered);
                            }
                            Err(e) => eprintln!("✗ Error filtering: {}", e),
                        }
                    }
                }
                Err(e) => eprintln!("✗ Error reading Parquet: {}", e),
            }
        }
        Err(e) => eprintln!("✗ Error creating RecordBatch: {}", e),
    }
    
    println!("\n=== Performance Note ===");
    println!("Columnar formats like Arrow and Parquet are:");
    println!("• 10-100x faster for analytical queries");
    println!("• Highly compressed (often 10x smaller than CSV)");
    println!("• Optimized for reading specific columns");
    println!("• Standard format used by Spark, Pandas, DuckDB");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_arrays() {
        let (ids, names, ages, salaries) = create_arrays();
        assert_eq!(ids.len(), 5);
        assert_eq!(names.len(), 5);
        assert_eq!(ages.len(), 5);
        assert_eq!(salaries.len(), 5);
    }

    #[test]
    fn test_create_record_batch() {
        let batch = create_record_batch().unwrap();
        assert_eq!(batch.num_rows(), 5);
        assert_eq!(batch.num_columns(), 4);
    }

    #[test]
    fn test_write_and_read_parquet() {
        let batch = create_record_batch().unwrap();
        let path = "test_employees.parquet";
        
        // Write
        write_parquet(&batch, path).unwrap();
        
        // Read
        let batches = read_parquet(path).unwrap();
        assert_eq!(batches.len(), 1);
        assert_eq!(batches[0].num_rows(), 5);
        
        // Cleanup
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_filter_by_age() {
        let batch = create_record_batch().unwrap();
        let filtered = filter_by_age(&batch, 30).unwrap();
        
        // Should have 2 records: Charlie (35) and Eve (42)
        assert_eq!(filtered.num_rows(), 2);
    }
}
