// Day 10: Mini Project - File Parser (Solution)

use std::fs;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
enum LogLevel {
    Info,
    Debug,
    Warn,
    Error,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

#[derive(Debug)]
struct LogEntry {
    timestamp: String,
    level: LogLevel,
    message: String,
}

impl LogEntry {
    fn new(timestamp: String, level: LogLevel, message: String) -> Self {
        LogEntry {
            timestamp,
            level,
            message,
        }
    }
}

impl fmt::Display for LogEntry {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "[{}] {} - {}", self.timestamp, self.level, self.message)
    }
}

#[derive(Debug)]
struct LogStats {
    total_entries: usize,
    info_count: usize,
    debug_count: usize,
    warn_count: usize,
    error_count: usize,
}

impl LogStats {
    fn new() -> Self {
        LogStats {
            total_entries: 0,
            info_count: 0,
            debug_count: 0,
            warn_count: 0,
            error_count: 0,
        }
    }
}

fn parse_log_line(line: &str) -> Option<LogEntry> {
    let parts: Vec<&str> = line.split_whitespace().collect();
    
    // Need at least: date, time, level, message
    if parts.len() < 4 {
        return None;
    }
    
    let timestamp = format!("{} {}", parts[0], parts[1]);
    let level_str = parts[2];
    let message = parts[3..].join(" ");
    
    let level = match level_str {
        "INFO" => LogLevel::Info,
        "DEBUG" => LogLevel::Debug,
        "WARN" => LogLevel::Warn,
        "ERROR" => LogLevel::Error,
        _ => return None,
    };
    
    Some(LogEntry::new(timestamp, level, message))
}

fn parse_log_file(filename: &str) -> Result<Vec<LogEntry>, std::io::Error> {
    let contents = fs::read_to_string(filename)?;
    
    let entries: Vec<LogEntry> = contents
        .lines()
        .filter_map(|line| parse_log_line(line))
        .collect();
    
    Ok(entries)
}

fn calculate_stats(entries: &[LogEntry]) -> LogStats {
    let mut stats = LogStats::new();
    stats.total_entries = entries.len();
    
    for entry in entries {
        match entry.level {
            LogLevel::Info => stats.info_count += 1,
            LogLevel::Debug => stats.debug_count += 1,
            LogLevel::Warn => stats.warn_count += 1,
            LogLevel::Error => stats.error_count += 1,
        }
    }
    
    stats
}

fn display_report(stats: &LogStats) {
    println!("\n=== Log Analysis Report ===");
    println!("Total entries: {}", stats.total_entries);
    
    if stats.total_entries > 0 {
        let total = stats.total_entries as f64;
        println!("INFO:  {} ({:.1}%)", stats.info_count, (stats.info_count as f64 / total) * 100.0);
        println!("DEBUG: {} ({:.1}%)", stats.debug_count, (stats.debug_count as f64 / total) * 100.0);
        println!("WARN:  {} ({:.1}%)", stats.warn_count, (stats.warn_count as f64 / total) * 100.0);
        println!("ERROR: {} ({:.1}%)", stats.error_count, (stats.error_count as f64 / total) * 100.0);
    }
    println!("===========================\n");
}

fn main() {
    println!("Day 10: Mini Project - File Parser");
    
    // Use command line argument or default
    let args: Vec<String> = std::env::args().collect();
    let filename = if args.len() > 1 {
        &args[1]
    } else {
        "test_logs.txt"
    };
    
    println!("Parsing log file: {}", filename);
    
    match parse_log_file(filename) {
        Ok(entries) => {
            println!("Successfully parsed {} entries", entries.len());
            
            // Display first few entries
            println!("\nFirst 5 entries:");
            for entry in entries.iter().take(5) {
                println!("{}", entry);
            }
            
            // Calculate and display statistics
            let stats = calculate_stats(&entries);
            display_report(&stats);
        }
        Err(e) => eprintln!("Error reading file: {}", e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_line() {
        let line = "2024-12-04 10:30:15 INFO Server started";
        let entry = parse_log_line(line).unwrap();
        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.message, "Server started");
    }

    #[test]
    fn test_parse_invalid_line() {
        let line = "Invalid log line";
        assert!(parse_log_line(line).is_none());
    }

    #[test]
    fn test_calculate_stats() {
        let entries = vec![
            LogEntry::new("2024-12-04 10:00:00".to_string(), LogLevel::Info, "Test".to_string()),
            LogEntry::new("2024-12-04 10:00:01".to_string(), LogLevel::Error, "Test".to_string()),
            LogEntry::new("2024-12-04 10:00:02".to_string(), LogLevel::Info, "Test".to_string()),
        ];
        
        let stats = calculate_stats(&entries);
        assert_eq!(stats.total_entries, 3);
        assert_eq!(stats.info_count, 2);
        assert_eq!(stats.error_count, 1);
    }
}
