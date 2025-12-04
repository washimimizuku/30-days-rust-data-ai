// Day 18: String Manipulation - Complete Solution

fn main() {
    println!("🦀 Day 18: String Manipulation - Complete Solution\n");
    
    println!("📝 Exercise 1: Basic String Operations");
    let dirty = "  HELLO WORLD  ";
    let clean = clean_string(dirty);
    println!("  '{}' -> '{}'", dirty, clean);
    
    println!("\n📝 Exercise 2: String Parsing");
    let text = "I have 3 apples and 5 oranges, total 8 fruits";
    let numbers = extract_numbers(text);
    println!("  '{}' -> {:?}", text, numbers);
    
    println!("\n📝 Exercise 3: String Transformation");
    let text = "hello world from rust";
    let title = title_case(text);
    println!("  '{}' -> '{}'", text, title);
    
    println!("\n📝 Exercise 4: String Validation");
    let emails = vec!["test@example.com", "invalid", "user@domain.co"];
    for email in emails {
        println!("  '{}' is valid: {}", email, is_valid_email(email));
    }
    
    println!("\n📝 Exercise 5: Text Data Cleaning");
    let data = vec![
        "  Hello World!  ".to_string(),
        "RUST Programming".to_string(),
        "  ".to_string(),
        "Data@Science#2024".to_string(),
    ];
    let cleaned = clean_dataset(&data);
    println!("  Original: {:?}", data);
    println!("  Cleaned: {:?}", cleaned);
    
    let text = "Hello, World! This is Rust.";
    let tokens = tokenize(text);
    println!("\n  Text: '{}'", text);
    println!("  Tokens: {:?}", tokens);
    
    println!("\n✅ All exercises complete!");
}

// Exercise 1: Basic String Operations
fn clean_string(s: &str) -> String {
    s.trim().to_lowercase()
}

// Exercise 2: String Parsing
fn extract_numbers(s: &str) -> Vec<i32> {
    s.split_whitespace()
        .filter_map(|word| word.parse::<i32>().ok())
        .collect()
}

// Exercise 3: String Transformation
fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => {
                    first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase()
                }
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

// Exercise 4: String Validation
fn is_valid_email(s: &str) -> bool {
    s.contains('@') && s.contains('.') && s.len() > 5
}

// Exercise 5: Text Data Cleaning
fn clean_dataset(data: &[String]) -> Vec<String> {
    data.iter()
        .map(|s| s.trim().to_lowercase())
        .map(|s| {
            s.chars()
                .filter(|c| c.is_alphanumeric() || c.is_whitespace())
                .collect()
        })
        .filter(|s: &String| !s.is_empty())
        .collect()
}

fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(|s| s.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_string() {
        assert_eq!(clean_string("  HELLO  "), "hello");
        assert_eq!(clean_string("World"), "world");
    }

    #[test]
    fn test_extract_numbers() {
        let result = extract_numbers("I have 3 apples and 5 oranges");
        assert_eq!(result, vec![3, 5]);
    }

    #[test]
    fn test_title_case() {
        assert_eq!(title_case("hello world"), "Hello World");
        assert_eq!(title_case("rust programming"), "Rust Programming");
    }

    #[test]
    fn test_is_valid_email() {
        assert!(is_valid_email("test@example.com"));
        assert!(!is_valid_email("invalid"));
        assert!(!is_valid_email("@."));
    }

    #[test]
    fn test_clean_dataset() {
        let data = vec![
            "  Hello  ".to_string(),
            "WORLD!".to_string(),
            "  ".to_string(),
        ];
        let cleaned = clean_dataset(&data);
        assert_eq!(cleaned.len(), 2);
        assert_eq!(cleaned[0], "hello");
        assert_eq!(cleaned[1], "world");
    }

    #[test]
    fn test_tokenize() {
        let tokens = tokenize("Hello, World!");
        assert_eq!(tokens, vec!["hello", "world"]);
    }
}
