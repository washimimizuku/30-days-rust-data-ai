// Day 22: Cargo and Dependencies - Complete Solution

fn main() {
    println!("🦀 Day 22: Cargo and Dependencies - Complete Solution\n");
    
    println!("📝 Exercise 1: Project Structure");
    println!("  ✓ Project created with Cargo");
    println!("  ✓ Cargo.toml configured");
    println!("  ✓ src/ directory structure");
    
    println!("\n📝 Exercise 2: Add Dependencies");
    println!("  ✓ serde = {{ version = \"1.0\", features = [\"derive\"] }}");
    println!("  ✓ serde_json = \"1.0\"");
    println!("  ✓ chrono = \"0.4\"");
    
    println!("\n📝 Exercise 3: Use External Crate");
    use_chrono();
    
    println!("\n📝 Exercise 4: Features and Optional Dependencies");
    #[cfg(feature = "extra")]
    println!("  ✓ Extra feature is enabled!");
    
    #[cfg(not(feature = "extra"))]
    println!("  ℹ Extra feature is disabled (run with --features extra)");
    
    println!("\n📝 Exercise 5: Data Processing Dependencies");
    use_data_crates();
    
    println!("\n✅ All exercises complete!");
    println!("\nCargo commands to try:");
    println!("  cargo build --release");
    println!("  cargo test");
    println!("  cargo tree");
    println!("  cargo run --features extra");
}

// Exercise 3: Use External Crate
fn use_chrono() {
    use chrono::{DateTime, Utc};
    
    let now: DateTime<Utc> = Utc::now();
    println!("  Current time: {}", now.format("%Y-%m-%d %H:%M:%S"));
    println!("  Timestamp: {}", now.timestamp());
}

// Exercise 5: Data Processing Dependencies
fn use_data_crates() {
    use serde::{Deserialize, Serialize};
    
    #[derive(Serialize, Deserialize, Debug)]
    struct DataPoint {
        id: u32,
        value: f64,
        label: String,
    }
    
    let data = DataPoint {
        id: 1,
        value: 42.5,
        label: "sample".to_string(),
    };
    
    // Serialize to JSON
    let json = serde_json::to_string(&data).unwrap();
    println!("  Serialized: {}", json);
    
    // Deserialize from JSON
    let parsed: DataPoint = serde_json::from_str(&json).unwrap();
    println!("  Deserialized: {:?}", parsed);
}

// Feature-gated code
#[cfg(feature = "extra")]
fn extra_functionality() {
    println!("Extra functionality enabled!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_chrono_usage() {
        use chrono::Utc;
        let now = Utc::now();
        assert!(now.timestamp() > 0);
    }

    #[test]
    fn test_serde_usage() {
        use serde::{Deserialize, Serialize};
        
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct Test {
            value: i32,
        }
        
        let test = Test { value: 42 };
        let json = serde_json::to_string(&test).unwrap();
        let parsed: Test = serde_json::from_str(&json).unwrap();
        assert_eq!(test, parsed);
    }

    #[test]
    #[cfg(feature = "extra")]
    fn test_extra_feature() {
        // This test only runs when extra feature is enabled
        extra_functionality();
    }
}
