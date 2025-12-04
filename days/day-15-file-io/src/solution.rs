// Day 15: File I/O - Complete Solution
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};

fn main() -> io::Result<()> {
    println!("🦀 Day 15: File I/O - Complete Solution\n");
    
    // Create test file
    write_file("test.txt", "Hello\nWorld\nRust\nFile\nIO")?;
    
    println!("📝 Exercise 1: Read and Write");
    let content = read_file("test.txt")?;
    println!("  Read: {} chars", content.len());
    
    println!("\n📝 Exercise 2: Line Processing");
    println!("  Lines: {}", count_lines("test.txt")?);
    
    println!("\n📝 Exercise 3: Append");
    append_line("test.txt", "Appended")?;
    println!("  Appended line");
    
    println!("\n📝 Exercise 4: Copy");
    copy_file("test.txt", "test_copy.txt")?;
    println!("  File copied");
    
    println!("\n📝 Exercise 5: Data Log");
    log_data_point("data.log", 1000, 42.5)?;
    log_data_point("data.log", 2000, 43.1)?;
    let data = read_data_log("data.log")?;
    println!("  Logged {} data points", data.len());
    
    // Cleanup
    let _ = fs::remove_file("test.txt");
    let _ = fs::remove_file("test_copy.txt");
    let _ = fs::remove_file("data.log");
    
    println!("\n✅ All exercises complete!");
    Ok(())
}

fn read_file(path: &str) -> io::Result<String> {
    fs::read_to_string(path)
}

fn write_file(path: &str, content: &str) -> io::Result<()> {
    fs::write(path, content)
}

fn count_lines(path: &str) -> io::Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(reader.lines().count())
}

fn append_line(path: &str, line: &str) -> io::Result<()> {
    let mut file = OpenOptions::new().append(true).open(path)?;
    writeln!(file, "{}", line)
}

fn copy_file(src: &str, dst: &str) -> io::Result<()> {
    fs::copy(src, dst)?;
    Ok(())
}

fn log_data_point(path: &str, timestamp: u64, value: f64) -> io::Result<()> {
    let mut file = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(file, "{},{}", timestamp, value)
}

fn read_data_log(path: &str) -> io::Result<Vec<(u64, f64)>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut data = Vec::new();
    
    for line in reader.lines() {
        let line = line?;
        let parts: Vec<&str> = line.split(',').collect();
        if parts.len() == 2 {
            if let (Ok(ts), Ok(val)) = (parts[0].parse(), parts[1].parse()) {
                data.push((ts, val));
            }
        }
    }
    
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_read_write() -> io::Result<()> {
        write_file("test_rw.txt", "test")?;
        let content = read_file("test_rw.txt")?;
        assert_eq!(content, "test");
        fs::remove_file("test_rw.txt")?;
        Ok(())
    }
}
