// Day 17: JSON Parsing - Complete Solution
use serde::{Deserialize, Serialize};
use serde_json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🦀 Day 17: JSON Parsing with serde_json - Complete Solution\n");
    
    println!("📝 Exercise 1: Parse Simple JSON");
    let json = r#"{"id": 1, "username": "alice", "active": true}"#;
    let user = parse_user(json)?;
    println!("  Parsed: {:?}", user);
    
    println!("\n📝 Exercise 2: Serialize to JSON");
    let json = user_to_json(&user)?;
    println!("  JSON: {}", json);
    let pretty = user_to_json_pretty(&user)?;
    println!("  Pretty:\n{}", pretty);
    
    println!("\n📝 Exercise 3: Nested Structures");
    let post_json = r#"{
        "id": 1,
        "title": "Hello World",
        "author": {"id": 1, "username": "alice", "active": true}
    }"#;
    let post = parse_post(post_json)?;
    println!("  Post: {:?}", post);
    
    println!("\n📝 Exercise 4: Handle Arrays");
    let users_json = r#"[
        {"id": 1, "username": "alice", "active": true},
        {"id": 2, "username": "bob", "active": false}
    ]"#;
    let users = parse_users(users_json)?;
    println!("  Parsed {} users", users.len());
    
    println!("\n📝 Exercise 5: API Response Parser");
    let sensor_json = r#"[
        {"timestamp": 1000, "sensor": "temp_1", "value": 23.5, "metadata": "room_a"},
        {"timestamp": 2000, "sensor": "temp_1", "value": 24.1, "metadata": null},
        {"timestamp": 3000, "sensor": "temp_2", "value": 22.8, "metadata": "room_b"}
    ]"#;
    let data = parse_sensor_data(sensor_json)?;
    let stats = calculate_stats(&data);
    println!("  Parsed {} data points", data.len());
    println!("  Average value: {:.2}", stats.0);
    println!("  Min: {:.2}, Max: {:.2}", stats.1, stats.2);
    
    println!("\n✅ All exercises complete!");
    Ok(())
}

// Exercise 1: Parse Simple JSON
#[derive(Debug, Serialize, Deserialize, Clone)]
struct User {
    id: u32,
    username: String,
    active: bool,
}

fn parse_user(json: &str) -> Result<User, serde_json::Error> {
    serde_json::from_str(json)
}

// Exercise 2: Serialize to JSON
fn user_to_json(user: &User) -> Result<String, serde_json::Error> {
    serde_json::to_string(user)
}

fn user_to_json_pretty(user: &User) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(user)
}

// Exercise 3: Nested Structures
#[derive(Debug, Serialize, Deserialize)]
struct Post {
    id: u32,
    title: String,
    author: User,
}

fn parse_post(json: &str) -> Result<Post, serde_json::Error> {
    serde_json::from_str(json)
}

// Exercise 4: Handle Arrays
fn parse_users(json: &str) -> Result<Vec<User>, serde_json::Error> {
    serde_json::from_str(json)
}

// Exercise 5: API Response Parser
#[derive(Debug, Serialize, Deserialize)]
struct DataPoint {
    timestamp: u64,
    sensor: String,
    value: f64,
    metadata: Option<String>,
}

fn parse_sensor_data(json: &str) -> Result<Vec<DataPoint>, serde_json::Error> {
    serde_json::from_str(json)
}

fn calculate_stats(data: &[DataPoint]) -> (f64, f64, f64) {
    if data.is_empty() {
        return (0.0, 0.0, 0.0);
    }
    
    let sum: f64 = data.iter().map(|d| d.value).sum();
    let avg = sum / data.len() as f64;
    
    let min = data.iter()
        .map(|d| d.value)
        .fold(f64::INFINITY, f64::min);
    
    let max = data.iter()
        .map(|d| d.value)
        .fold(f64::NEG_INFINITY, f64::max);
    
    (avg, min, max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_user() {
        let json = r#"{"id": 1, "username": "test", "active": true}"#;
        let user = parse_user(json).unwrap();
        assert_eq!(user.id, 1);
        assert_eq!(user.username, "test");
        assert!(user.active);
    }

    #[test]
    fn test_serialize_user() {
        let user = User {
            id: 1,
            username: "test".to_string(),
            active: true,
        };
        let json = user_to_json(&user).unwrap();
        assert!(json.contains("test"));
    }

    #[test]
    fn test_parse_users() {
        let json = r#"[{"id": 1, "username": "a", "active": true}]"#;
        let users = parse_users(json).unwrap();
        assert_eq!(users.len(), 1);
    }

    #[test]
    fn test_parse_sensor_data() {
        let json = r#"[{"timestamp": 1000, "sensor": "s1", "value": 23.5, "metadata": null}]"#;
        let data = parse_sensor_data(json).unwrap();
        assert_eq!(data.len(), 1);
        assert_eq!(data[0].value, 23.5);
    }

    #[test]
    fn test_calculate_stats() {
        let data = vec![
            DataPoint { timestamp: 1000, sensor: "s1".to_string(), value: 10.0, metadata: None },
            DataPoint { timestamp: 2000, sensor: "s1".to_string(), value: 20.0, metadata: None },
            DataPoint { timestamp: 3000, sensor: "s1".to_string(), value: 30.0, metadata: None },
        ];
        let (avg, min, max) = calculate_stats(&data);
        assert_eq!(avg, 20.0);
        assert_eq!(min, 10.0);
        assert_eq!(max, 30.0);
    }
}
