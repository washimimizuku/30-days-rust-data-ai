# Day 15: File I/O

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Read and write files in Rust
- Handle file operations with Result
- Work with paths and directories
- Use buffered I/O for efficiency
- Apply file I/O to data processing

---

## Theory

### Reading Files

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    // Read entire file to String
    let contents = fs::read_to_string("data.txt")?;
    println!("{}", contents);
    
    // Read file to Vec<u8>
    let bytes = fs::read("data.bin")?;
    println!("Read {} bytes", bytes.len());
    
    Ok(())
}
```

### Writing Files

```rust
use std::fs;

fn main() -> std::io::Result<()> {
    // Write string to file
    fs::write("output.txt", "Hello, world!")?;
    
    // Write bytes to file
    let data = vec![1, 2, 3, 4, 5];
    fs::write("output.bin", data)?;
    
    Ok(())
}
```

### Buffered I/O

```rust
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

fn read_lines() -> std::io::Result<()> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);
    
    for line in reader.lines() {
        println!("{}", line?);
    }
    
    Ok(())
}

fn write_lines() -> std::io::Result<()> {
    let file = File::create("output.txt")?;
    let mut writer = BufWriter::new(file);
    
    writeln!(writer, "Line 1")?;
    writeln!(writer, "Line 2")?;
    
    Ok(())
}
```

### Working with Paths

```rust
use std::path::Path;

fn main() {
    let path = Path::new("data/input.txt");
    
    println!("File name: {:?}", path.file_name());
    println!("Extension: {:?}", path.extension());
    println!("Parent: {:?}", path.parent());
    println!("Exists: {}", path.exists());
}
```

---

## 💻 Exercises (40 min)

### Exercise 1: Read and Write Files (8 min)
```rust
// TODO: Create function read_file(path: &str) -> Result<String, std::io::Error>
// TODO: Create function write_file(path: &str, content: &str) -> Result<(), std::io::Error>
// TODO: Test both functions
```

### Exercise 2: Line-by-Line Processing (8 min)
```rust
// TODO: Create function count_lines(path: &str) -> Result<usize, std::io::Error>
// TODO: Create function find_word(path: &str, word: &str) -> Result<Vec<String>, std::io::Error>
```

### Exercise 3: Append to File (8 min)
```rust
// TODO: Create function append_line(path: &str, line: &str) -> Result<(), std::io::Error>
// TODO: Test appending multiple lines
```

### Exercise 4: Copy File (8 min)
```rust
// TODO: Create function copy_file(src: &str, dst: &str) -> Result<(), std::io::Error>
// TODO: Test copying a file
```

### Exercise 5: Data Log System (8 min) 🤖 Data for AI
```rust
// TODO: Create function log_data_point(path: &str, timestamp: u64, value: f64) -> Result<(), std::io::Error>
// TODO: Create function read_data_log(path: &str) -> Result<Vec<(u64, f64)>, std::io::Error>
// TODO: Test logging and reading data points
```

---

## 🧠 Key Takeaways

1. **Use ? for error handling** - Propagate I/O errors
2. **Buffered I/O is faster** - Use BufReader/BufWriter for large files
3. **read_to_string for text** - Convenient for small files
4. **Lines iterator** - Efficient line-by-line processing
5. **Always handle errors** - File operations can fail

---

## 📚 Resources

- [The Rust Book - File I/O](https://doc.rust-lang.org/book/ch12-02-reading-a-file.html)
- [std::fs Documentation](https://doc.rust-lang.org/std/fs/)
- [std::io Documentation](https://doc.rust-lang.org/std/io/)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: CSV Parsing - Learn to parse CSV files with serde.
