# Day 16 Quiz: CSV Parsing with Serde

1. **What crate is used for CSV parsing in Rust?**
   - A) serde
   - B) csv
   - C) parse_csv
   - D) file_reader
   
   **Answer: B**

2. **What trait must a struct derive to deserialize from CSV?**
   - A) Debug
   - B) Clone
   - C) Deserialize
   - D) Parse
   
   **Answer: C**

3. **How do you read CSV records with automatic type conversion?**
   - A) reader.records()
   - B) reader.deserialize()
   - C) reader.parse()
   - D) reader.convert()
   
   **Answer: B**

4. **What method writes a struct to CSV?**
   - A) writer.write()
   - B) writer.serialize()
   - C) writer.add()
   - D) writer.append()
   
   **Answer: B**

5. **How do you specify a custom delimiter?**
   - A) Reader::new().delimiter()
   - B) ReaderBuilder::new().delimiter()
   - C) Reader::with_delimiter()
   - D) csv::delimiter()
   
   **Answer: B**

**Time to complete**: 5 minutes
