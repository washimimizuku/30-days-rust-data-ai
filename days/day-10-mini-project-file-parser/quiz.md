# Day 10 Quiz: Mini Project - File Parser

## Questions

### 1. What is the best return type for a function that parses a log line and might fail?
   - A) `LogEntry`
   - B) `Option<LogEntry>`
   - C) `Result<LogEntry, String>`
   - D) `Vec<LogEntry>`

### 2. Which method is best for splitting a log line into parts?
   - A) `line.chars()`
   - B) `line.split_whitespace()`
   - C) `line.bytes()`
   - D) `line.trim()`

### 3. How do you read an entire file into a String?
   - A) `fs::open(filename)`
   - B) `fs::read(filename)`
   - C) `fs::read_to_string(filename)`
   - D) `fs::load(filename)`

### 4. What does `filter_map()` do when parsing lines?
   - A) Only filters items
   - B) Only maps items
   - C) Filters and maps in one operation, removing None values
   - D) Creates a new HashMap

### 5. Why use a slice `&[LogEntry]` instead of `&Vec<LogEntry>` in calculate_stats?
   - A) It's faster
   - B) It's more flexible and works with any slice type
   - C) It uses less memory
   - D) It's required by Rust

---

## Answers

1. **B** - `Option<LogEntry>` is best for operations that might fail without needing detailed error info
2. **B** - `split_whitespace()` splits on any whitespace and is perfect for log parsing
3. **C** - `fs::read_to_string(filename)` reads the entire file into a String
4. **C** - `filter_map()` combines filter and map, removing None values in one operation
5. **B** - Slices are more flexible and work with any slice type, not just Vec

---

## Score Yourself

- **5/5**: Excellent! You understand file parsing. Move to Day 11.
- **3-4/5**: Good! Review the concepts you missed.
- **0-2/5**: Review the project and try again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 11 - Error Handling
- ⚠️ If you scored 0-3: Review the project README and solution
