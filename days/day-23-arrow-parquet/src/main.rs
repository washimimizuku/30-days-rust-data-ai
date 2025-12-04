// Day 23: Arrow and Parquet
// Learn to work with columnar data formats

use arrow::array::{Array, Float64Array, Int32Array, StringArray};
use arrow::datatypes::{DataType, Field, Schema};
use arrow::record_batch::RecordBatch;
use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
use parquet::arrow::ArrowWriter;
use std::fs::File;
use std::sync::Arc;

// TODO: Exercise 1 - Create Arrow arrays
// fn create_arrays() -> (Int32Array, StringArray, Int32Array, Float64Array) {
//     // Create arrays for: id, name, age, salary
//     // Return tuple of arrays
// }

// TODO: Exercise 2 - Build a RecordBatch
// fn create_record_batch() -> Result<RecordBatch, Box<dyn std::error::Error>> {
//     // Define schema with fields: id, name, age, salary
//     // Create arrays
//     // Build RecordBatch
// }

// TODO: Exercise 3 - Write to Parquet
// fn write_parquet(batch: &RecordBatch, path: &str) -> Result<(), Box<dyn std::error::Error>> {
//     // Create file
//     // Create ArrowWriter
//     // Write batch
//     // Close writer
// }

// TODO: Exercise 4 - Read from Parquet
// fn read_parquet(path: &str) -> Result<Vec<RecordBatch>, Box<dyn std::error::Error>> {
//     // Open file
//     // Create reader
//     // Read all batches
//     // Return vector of batches
// }

// TODO: Exercise 5 - Filter data
// fn filter_by_age(batch: &RecordBatch, min_age: i32) -> Result<RecordBatch, Box<dyn std::error::Error>> {
//     // Get age column
//     // Find indices where age > min_age
//     // Create filtered arrays
//     // Return new RecordBatch
// }

fn main() {
    println!("Day 23: Arrow and Parquet");
    println!("Working with columnar data formats\n");
    
    // TODO: Create and display a RecordBatch
    // match create_record_batch() {
    //     Ok(batch) => {
    //         println!("Created RecordBatch:");
    //         println!("{:?}", batch);
    //         
    //         // Write to Parquet
    //         if let Err(e) = write_parquet(&batch, "employees.parquet") {
    //             eprintln!("Error writing Parquet: {}", e);
    //         } else {
    //             println!("\n✓ Written to employees.parquet");
    //         }
    //         
    //         // Read back from Parquet
    //         match read_parquet("employees.parquet") {
    //             Ok(batches) => {
    //                 println!("\n✓ Read from Parquet:");
    //                 for batch in batches {
    //                     println!("{:?}", batch);
    //                 }
    //             }
    //             Err(e) => eprintln!("Error reading Parquet: {}", e),
    //         }
    //     }
    //     Err(e) => eprintln!("Error creating RecordBatch: {}", e),
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_arrays() {
        // TODO: Test array creation
    }

    #[test]
    fn test_record_batch() {
        // TODO: Test RecordBatch creation
    }
}
