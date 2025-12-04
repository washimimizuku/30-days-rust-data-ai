# Day 15 Quiz: File I/O

1. **Which function reads an entire file to a String?**
   - A) fs::read()
   - B) fs::read_to_string()
   - C) File::read()
   - D) read_file()
   
   **Answer: B**

2. **What does BufReader provide?**
   - A) Faster file access
   - B) Buffered reading for efficiency
   - C) Automatic error handling
   - D) File compression
   
   **Answer: B**

3. **How do you append to a file?**
   - A) fs::write()
   - B) File::create()
   - C) OpenOptions::new().append(true)
   - D) fs::append()
   
   **Answer: C**

4. **What type do file operations return?**
   - A) Option<T>
   - B) Result<T, std::io::Error>
   - C) T
   - D) bool
   
   **Answer: B**

5. **Which is most efficient for reading large files line-by-line?**
   - A) read_to_string() then split
   - B) BufReader with lines()
   - C) read() then parse
   - D) Reading byte by byte
   
   **Answer: B**

**Time to complete**: 5 minutes
