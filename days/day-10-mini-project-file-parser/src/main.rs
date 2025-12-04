// Day 10: Mini Project - File Parser
// Build a log file parser that analyzes server logs

use std::fs;

// TODO: Define the LogLevel enum
// enum LogLevel {
//     Info,
//     Debug,
//     Warn,
//     Error,
// }

// TODO: Define the LogEntry struct
// struct LogEntry {
//     timestamp: String,
//     level: LogLevel,
//     message: String,
// }

// TODO: Define the LogStats struct
// struct LogStats {
//     total_entries: usize,
//     info_count: usize,
//     debug_count: usize,
//     warn_count: usize,
//     error_count: usize,
// }

// TODO: Implement this function to parse a single log line
// fn parse_log_line(line: &str) -> Option<LogEntry> {
//     // Split the line into parts
//     // Extract timestamp, level, and message
//     // Return Some(LogEntry) if valid, None if invalid
// }

// TODO: Implement this function to parse an entire file
// fn parse_log_file(filename: &str) -> Result<Vec<LogEntry>, std::io::Error> {
//     // Read the file
//     // Parse each line
//     // Collect valid entries
// }

// TODO: Implement this function to calculate statistics
// fn calculate_stats(entries: &[LogEntry]) -> LogStats {
//     // Count each log level
//     // Return LogStats
// }

// TODO: Implement this function to display the report
// fn display_report(stats: &LogStats) {
//     // Print formatted statistics
//     // Include percentages
// }

fn main() {
    println!("Day 10: Mini Project - File Parser");
    println!("Build a log file analyzer!");
    
    // TODO: Get filename from command line args or use default
    // let filename = "test_logs.txt";
    
    // TODO: Parse the log file
    // match parse_log_file(filename) {
    //     Ok(entries) => {
    //         let stats = calculate_stats(&entries);
    //         display_report(&stats);
    //     }
    //     Err(e) => eprintln!("Error reading file: {}", e),
    // }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_line() {
        // TODO: Test parsing a valid log line
    }

    #[test]
    fn test_parse_invalid_line() {
        // TODO: Test parsing an invalid log line
    }

    #[test]
    fn test_calculate_stats() {
        // TODO: Test statistics calculation
    }
}
