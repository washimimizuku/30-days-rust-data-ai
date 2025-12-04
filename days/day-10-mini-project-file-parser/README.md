# Day 10: Mini Project - File Parser

## 🎯 Project Overview (2 hours)

Build a log file parser that reads, analyzes, and reports on server log files. This mini-project combines everything you've learned in Week 1 and Week 2.

**What you'll build:**
- Parse log files with different formats
- Extract structured data from unstructured text
- Count occurrences and generate statistics
- Handle errors gracefully
- Use structs, enums, and pattern matching

---

## 📖 Learning Objectives

By the end of this project, you will:
- Apply ownership and borrowing in a real project
- Use structs and enums to model data
- Parse and process text files
- Work with collections (Vec, HashMap)
- Practice error handling with Result and Option
- Build a complete, working CLI tool

---

## Theory (20 minutes)

### Log File Format

We'll parse a simple server log format:
```
2024-12-04 10:30:15 INFO Server started on port 8080
2024-12-04 10:30:20 DEBUG Connection from 192.168.1.100
2024-12-04 10:30:25 ERROR Failed to connect to database
2024-12-04 10:30:30 WARN High memory usage: 85%
2024-12-04 10:30:35 INFO Request processed in 45ms
```

Each line has:
- Timestamp
- Log level (INFO, DEBUG, WARN, ERROR)
- Message

### Project Structure

```rust
// Represent a log level
enum LogLevel {
    Info,
    Debug,
    Warn,
    Error,
}

// Represent a log entry
struct LogEntry {
    timestamp: String,
    level: LogLevel,
    message: String,
}

// Statistics about the log file
struct LogStats {
    total_entries: usize,
    info_count: usize,
    debug_count: usize,
    warn_count: usize,
    error_count: usize,
}
```

### Key Concepts

**String Parsing:**
```rust
let parts: Vec<&str> = line.split_whitespace().collect();
```

**Pattern Matching:**
```rust
match level_str {
    "INFO" => LogLevel::Info,
    "DEBUG" => LogLevel::Debug,
    "WARN" => LogLevel::Warn,
    "ERROR" => LogLevel::Error,
    _ => LogLevel::Info, // default
}
```

**File Reading:**
```rust
use std::fs;
let contents = fs::read_to_string("logs.txt")?;
```

---

## 💻 Project Tasks (90 minutes)

### Task 1: Define Data Structures (15 min)

Create the `LogLevel` enum and `LogEntry` struct. Implement `Display` trait for pretty printing.

### Task 2: Parse a Single Line (20 min)

Write a function that parses one log line:
```rust
fn parse_log_line(line: &str) -> Option<LogEntry>
```

Handle invalid lines by returning `None`.

### Task 3: Parse Entire File (20 min)

Read a file and parse all lines:
```rust
fn parse_log_file(filename: &str) -> Result<Vec<LogEntry>, std::io::Error>
```

### Task 4: Generate Statistics (20 min)

Count log levels and create a summary:
```rust
fn calculate_stats(entries: &[LogEntry]) -> LogStats
```

### Task 5: Display Report (15 min)

Print a formatted report:
```
=== Log Analysis Report ===
Total entries: 150
INFO: 80 (53%)
DEBUG: 30 (20%)
WARN: 25 (17%)
ERROR: 15 (10%)
```

---

## 🎯 Bonus Challenges

If you finish early:

1. **Filter by level**: Show only ERROR entries
2. **Time range**: Parse timestamps and filter by time
3. **Search**: Find entries containing specific keywords
4. **Export**: Write filtered results to a new file
5. **Multiple files**: Process multiple log files at once

---

## 🧪 Testing

Create a sample log file `test_logs.txt`:
```
2024-12-04 10:00:00 INFO Application started
2024-12-04 10:00:05 DEBUG Loading configuration
2024-12-04 10:00:10 ERROR Database connection failed
2024-12-04 10:00:15 WARN Retrying connection
2024-12-04 10:00:20 INFO Connected successfully
```

Test your parser:
```bash
cargo run test_logs.txt
```

---

## 📚 Resources

- [The Rust Book - Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Rust by Example - File I/O](https://doc.rust-lang.org/rust-by-example/std_misc/file.html)
- [String Methods](https://doc.rust-lang.org/std/string/struct.String.html)

---

## ✅ Success Criteria

Your project should:
- ✅ Parse log files without panicking
- ✅ Handle invalid lines gracefully
- ✅ Count log levels correctly
- ✅ Display a formatted report
- ✅ Use proper error handling
- ✅ Follow Rust best practices

---

## 🚀 Next Steps

After completing this project:
1. Compare your solution with `src/solution.rs`
2. Take the quiz in `quiz.md`
3. Move to Day 11: Error Handling

**Great job!** You've built your first real Rust application. This is a major milestone in your Rust journey.
