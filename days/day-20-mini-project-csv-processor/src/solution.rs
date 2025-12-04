// Day 20: Mini Project - CSV Processor (Solution)

use csv::{Reader, Writer};
use serde::{Deserialize, Serialize};
use std::error::Error;

#[derive(Debug, Deserialize, Serialize, Clone)]
struct SalesRecord {
    date: String,
    product: String,
    quantity: u32,
    price: f64,
    region: String,
}

impl SalesRecord {
    fn total_sale(&self) -> f64 {
        self.quantity as f64 * self.price
    }
}

struct SalesStats {
    total_sales: f64,
    total_quantity: u32,
    average_price: f64,
    num_records: usize,
}

fn read_csv(path: &str) -> Result<Vec<SalesRecord>, Box<dyn Error>> {
    let mut reader = Reader::from_path(path)?;
    let mut records = Vec::new();
    
    for result in reader.deserialize() {
        let record: SalesRecord = result?;
        records.push(record);
    }
    
    Ok(records)
}

fn filter_by_region(records: &[SalesRecord], region: &str) -> Vec<SalesRecord> {
    records
        .iter()
        .filter(|r| r.region == region)
        .cloned()
        .collect()
}

fn filter_by_quantity(records: &[SalesRecord], min_qty: u32) -> Vec<SalesRecord> {
    records
        .iter()
        .filter(|r| r.quantity >= min_qty)
        .cloned()
        .collect()
}

fn filter_by_product(records: &[SalesRecord], product: &str) -> Vec<SalesRecord> {
    records
        .iter()
        .filter(|r| r.product == product)
        .cloned()
        .collect()
}

fn calculate_stats(records: &[SalesRecord]) -> SalesStats {
    let num_records = records.len();
    
    if num_records == 0 {
        return SalesStats {
            total_sales: 0.0,
            total_quantity: 0,
            average_price: 0.0,
            num_records: 0,
        };
    }
    
    let total_sales: f64 = records.iter().map(|r| r.total_sale()).sum();
    let total_quantity: u32 = records.iter().map(|r| r.quantity).sum();
    let average_price: f64 = records.iter().map(|r| r.price).sum::<f64>() / num_records as f64;
    
    SalesStats {
        total_sales,
        total_quantity,
        average_price,
        num_records,
    }
}

fn write_csv(path: &str, records: &[SalesRecord]) -> Result<(), Box<dyn Error>> {
    let mut writer = Writer::from_path(path)?;
    
    for record in records {
        writer.serialize(record)?;
    }
    
    writer.flush()?;
    Ok(())
}

fn display_stats(stats: &SalesStats) {
    println!("\n=== Sales Statistics ===");
    println!("Total Records: {}", stats.num_records);
    println!("Total Sales: ${:.2}", stats.total_sales);
    println!("Total Quantity: {}", stats.total_quantity);
    println!("Average Price: ${:.2}", stats.average_price);
    println!("========================\n");
}

fn display_records(records: &[SalesRecord], limit: usize) {
    println!("\nSample Records (showing up to {}):", limit);
    for (i, record) in records.iter().take(limit).enumerate() {
        println!(
            "{}. {} | {} | Qty: {} | ${:.2} | {} | Total: ${:.2}",
            i + 1,
            record.date,
            record.product,
            record.quantity,
            record.price,
            record.region,
            record.total_sale()
        );
    }
}

fn main() {
    println!("Day 20: Mini Project - CSV Processor\n");
    
    // Get filename from command line args
    let args: Vec<String> = std::env::args().collect();
    let filename = if args.len() > 1 {
        &args[1]
    } else {
        "sales_data.csv"
    };
    
    println!("Processing file: {}", filename);
    
    // Read CSV file
    match read_csv(filename) {
        Ok(records) => {
            println!("✓ Loaded {} records", records.len());
            
            // Display sample records
            display_records(&records, 5);
            
            // Calculate and display overall statistics
            let stats = calculate_stats(&records);
            display_stats(&stats);
            
            // Filter by region
            println!("--- Regional Analysis ---");
            for region in &["North", "South", "East", "West"] {
                let filtered = filter_by_region(&records, region);
                if !filtered.is_empty() {
                    let region_stats = calculate_stats(&filtered);
                    println!(
                        "{}: {} records, ${:.2} total sales",
                        region, region_stats.num_records, region_stats.total_sales
                    );
                }
            }
            
            // Filter by high quantity
            println!("\n--- High Volume Sales (>= 75 units) ---");
            let high_volume = filter_by_quantity(&records, 75);
            println!("Found {} high-volume sales", high_volume.len());
            display_records(&high_volume, 3);
            
            // Export filtered data
            let north_records = filter_by_region(&records, "North");
            if !north_records.is_empty() {
                match write_csv("north_sales.csv", &north_records) {
                    Ok(_) => println!("\n✓ Exported North region data to north_sales.csv"),
                    Err(e) => eprintln!("✗ Error writing file: {}", e),
                }
            }
        }
        Err(e) => eprintln!("✗ Error reading CSV: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_records() -> Vec<SalesRecord> {
        vec![
            SalesRecord {
                date: "2024-01-15".to_string(),
                product: "Widget A".to_string(),
                quantity: 100,
                price: 29.99,
                region: "North".to_string(),
            },
            SalesRecord {
                date: "2024-01-16".to_string(),
                product: "Widget B".to_string(),
                quantity: 50,
                price: 49.99,
                region: "South".to_string(),
            },
            SalesRecord {
                date: "2024-01-17".to_string(),
                product: "Widget A".to_string(),
                quantity: 75,
                price: 29.99,
                region: "North".to_string(),
            },
        ]
    }

    #[test]
    fn test_filter_by_region() {
        let records = create_test_records();
        let north = filter_by_region(&records, "North");
        assert_eq!(north.len(), 2);
        assert!(north.iter().all(|r| r.region == "North"));
    }

    #[test]
    fn test_filter_by_quantity() {
        let records = create_test_records();
        let high_qty = filter_by_quantity(&records, 75);
        assert_eq!(high_qty.len(), 2);
    }

    #[test]
    fn test_calculate_stats() {
        let records = create_test_records();
        let stats = calculate_stats(&records);
        assert_eq!(stats.num_records, 3);
        assert_eq!(stats.total_quantity, 225);
        assert!(stats.total_sales > 0.0);
    }

    #[test]
    fn test_total_sale() {
        let record = SalesRecord {
            date: "2024-01-15".to_string(),
            product: "Widget A".to_string(),
            quantity: 10,
            price: 5.0,
            region: "North".to_string(),
        };
        assert_eq!(record.total_sale(), 50.0);
    }
}
