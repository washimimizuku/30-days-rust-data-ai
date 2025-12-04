// Day 16: CSV Parsing - Complete Solution
use csv::{Reader, Writer};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🦀 Day 16: CSV Parsing with Serde - Complete Solution\n");
    
    // Create test CSV
    create_test_csv()?;
    
    println!("📝 Exercise 1: Read CSV Records");
    let records = read_csv_file("test.csv")?;
    println!("  Read {} records", records.len());
    
    println!("\n📝 Exercise 2: Deserialize to Struct");
    let people = read_people("test.csv")?;
    println!("  Parsed {} people", people.len());
    for person in &people {
        println!("    {}: {} years old", person.name, person.age);
    }
    
    println!("\n📝 Exercise 3: Write CSV File");
    write_people("output.csv", &people)?;
    println!("  Wrote {} people to output.csv", people.len());
    
    println!("\n📝 Exercise 4: Filter and Transform");
    let filtered = filter_by_age("test.csv", 25)?;
    println!("  Found {} people aged 25+", filtered.len());
    
    println!("\n📝 Exercise 5: Data Analysis Pipeline");
    create_sensor_csv()?;
    let averages = analyze_sensor_data("sensors.csv")?;
    println!("  Sensor averages:");
    for (sensor, avg) in &averages {
        println!("    {}: {:.2}", sensor, avg);
    }
    
    // Cleanup
    let _ = fs::remove_file("test.csv");
    let _ = fs::remove_file("output.csv");
    let _ = fs::remove_file("sensors.csv");
    
    println!("\n✅ All exercises complete!");
    Ok(())
}

// Exercise 1: Read CSV Records
fn read_csv_file(path: &str) -> Result<Vec<Vec<String>>, Box<dyn Error>> {
    let mut reader = Reader::from_path(path)?;
    let mut records = Vec::new();
    
    for result in reader.records() {
        let record = result?;
        let row: Vec<String> = record.iter().map(|s| s.to_string()).collect();
        records.push(row);
    }
    
    Ok(records)
}

// Exercise 2: Deserialize to Struct
#[derive(Debug, Deserialize, Serialize, Clone)]
struct Person {
    name: String,
    age: u32,
    email: String,
}

fn read_people(path: &str) -> Result<Vec<Person>, Box<dyn Error>> {
    let mut reader = Reader::from_path(path)?;
    let mut people = Vec::new();
    
    for result in reader.deserialize() {
        let person: Person = result?;
        people.push(person);
    }
    
    Ok(people)
}

// Exercise 3: Write CSV File
fn write_people(path: &str, people: &[Person]) -> Result<(), Box<dyn Error>> {
    let mut writer = Writer::from_path(path)?;
    
    for person in people {
        writer.serialize(person)?;
    }
    
    writer.flush()?;
    Ok(())
}

// Exercise 4: Filter and Transform
fn filter_by_age(path: &str, min_age: u32) -> Result<Vec<Person>, Box<dyn Error>> {
    let people = read_people(path)?;
    Ok(people.into_iter().filter(|p| p.age >= min_age).collect())
}

// Exercise 5: Data Analysis Pipeline
#[derive(Debug, Deserialize)]
struct DataPoint {
    timestamp: u64,
    sensor_id: String,
    value: f64,
}

fn analyze_sensor_data(path: &str) -> Result<HashMap<String, f64>, Box<dyn Error>> {
    let mut reader = Reader::from_path(path)?;
    let mut sensor_data: HashMap<String, Vec<f64>> = HashMap::new();
    
    for result in reader.deserialize() {
        let point: DataPoint = result?;
        sensor_data.entry(point.sensor_id).or_insert_with(Vec::new).push(point.value);
    }
    
    let mut averages = HashMap::new();
    for (sensor, values) in sensor_data {
        let avg = values.iter().sum::<f64>() / values.len() as f64;
        averages.insert(sensor, avg);
    }
    
    Ok(averages)
}

// Helper functions
fn create_test_csv() -> Result<(), Box<dyn Error>> {
    let mut writer = Writer::from_path("test.csv")?;
    writer.write_record(&["name", "age", "email"])?;
    writer.write_record(&["Alice", "30", "alice@example.com"])?;
    writer.write_record(&["Bob", "25", "bob@example.com"])?;
    writer.write_record(&["Charlie", "35", "charlie@example.com"])?;
    writer.flush()?;
    Ok(())
}

fn create_sensor_csv() -> Result<(), Box<dyn Error>> {
    let mut writer = Writer::from_path("sensors.csv")?;
    writer.write_record(&["timestamp", "sensor_id", "value"])?;
    writer.write_record(&["1000", "sensor_a", "23.5"])?;
    writer.write_record(&["2000", "sensor_a", "24.1"])?;
    writer.write_record(&["3000", "sensor_b", "18.7"])?;
    writer.write_record(&["4000", "sensor_b", "19.2"])?;
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_csv() -> Result<(), Box<dyn Error>> {
        create_test_csv()?;
        let records = read_csv_file("test.csv")?;
        assert_eq!(records.len(), 3);
        fs::remove_file("test.csv")?;
        Ok(())
    }

    #[test]
    fn test_deserialize() -> Result<(), Box<dyn Error>> {
        create_test_csv()?;
        let people = read_people("test.csv")?;
        assert_eq!(people.len(), 3);
        assert_eq!(people[0].name, "Alice");
        fs::remove_file("test.csv")?;
        Ok(())
    }
}
