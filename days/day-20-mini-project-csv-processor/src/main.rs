// Day 20: Mini Project - CSV Processor
// Build a data processing tool for CSV files

// TODO: Add dependencies to Cargo.toml:
// csv = "1.3"
// serde = { version = "1.0", features = ["derive"] }

// use csv::{Reader, Writer};
// use serde::{Deserialize, Serialize};
// use std::error::Error;

// TODO: Define the SalesRecord struct
// #[derive(Debug, Deserialize, Serialize, Clone)]
// struct SalesRecord {
//     date: String,
//     product: String,
//     quantity: u32,
//     price: f64,
//     region: String,
// }

// TODO: Define the SalesStats struct
// struct SalesStats {
//     total_sales: f64,
//     total_quantity: u32,
//     average_price: f64,
//     num_records: usize,
// }

// TODO: Implement function to read CSV file
// fn read_csv(path: &str) -> Result<Vec<SalesRecord>, Box<dyn Error>> {
//     // Create CSV reader
//     // Deserialize records
//     // Return vector of records
// }

// TODO: Implement function to filter by region
// fn filter_by_region(records: &[SalesRecord], region: &str) -> Vec<SalesRecord> {
//     // Filter records where region matches
//     // Return filtered vector
// }

// TODO: Implement function to filter by minimum quantity
// fn filter_by_quantity(records: &[SalesRecord], min_qty: u32) -> Vec<SalesRecord> {
//     // Filter records where quantity >= min_qty
// }

// TODO: Implement function to calculate statistics
// fn calculate_stats(records: &[SalesRecord]) -> SalesStats {
//     // Calculate total sales (quantity * price)
//     // Calculate total quantity
//     // Calculate average price
//     // Return SalesStats
// }

// TODO: Implement function to write CSV file
// fn write_csv(path: &str, records: &[SalesRecord]) -> Result<(), Box<dyn Error>> {
//     // Create CSV writer
//     // Serialize records
//     // Write to file
// }

// TODO: Implement function to display statistics
// fn display_stats(stats: &SalesStats) {
//     // Print formatted statistics
// }

fn main() {
    println!("Day 20: Mini Project - CSV Processor");
    println!("Build a data processing tool!");
    
    // TODO: Get filename from command line args
    // let args: Vec<String> = std::env::args().collect();
    // let filename = if args.len() > 1 { &args[1] } else { "sales_data.csv" };
    
    // TODO: Read CSV file
    // match read_csv(filename) {
    //     Ok(records) => {
    //         println!("Loaded {} records", records.len());
    //         
    //         // Calculate and display overall statistics
    //         let stats = calculate_stats(&records);
    //         display_stats(&stats);
    //         
    //         // Example: Filter by region
    //         let north_records = filter_by_region(&records, "North");
    //         println!("\nNorth region: {} records", north_records.len());
    //         
    //         // Example: Write filtered data
    //         if let Err(e) = write_csv("north_sales.csv", &north_records) {
    //             eprintln!("Error writing file: {}", e);
    //         }
    //     }
    //     Err(e) => eprintln!("Error reading CSV: {}", e),
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_by_region() {
        // TODO: Test region filtering
    }

    #[test]
    fn test_calculate_stats() {
        // TODO: Test statistics calculation
    }
}
