# Day 25 Quiz: Performance Optimization

Test your understanding of Rust performance optimization techniques!

1. **What is the benefit of using `Vec::with_capacity(n)` instead of `Vec::new()`?**
   - A) It makes the code more readable
   - B) It pre-allocates memory, avoiding multiple reallocations as the vector grows
   - C) It automatically sorts the vector
   - D) It makes the vector immutable

2. **Which approach is generally more efficient in Rust?**
   - A) Using for loops with manual indexing
   - B) Using iterator chains with `filter`, `map`, and `collect`
   - C) Using while loops with counters
   - D) Using recursion for all operations

3. **What is the best data structure for checking if an element exists in a collection with O(1) average time complexity?**
   - A) Vec
   - B) LinkedList
   - C) HashSet
   - D) BTreeSet

4. **When building strings from multiple parts, what is the most efficient approach?**
   - A) Using the `+` operator repeatedly
   - B) Using `String::with_capacity()` and `push_str()`
   - C) Creating a new String for each part
   - D) Using `format!()` in a loop

5. **In a data preprocessing pipeline for AI/ML, which approach is most memory efficient for large datasets?**
   - A) Load all data into memory, then process
   - B) Use iterator chains to process data lazily
   - C) Create multiple intermediate vectors
   - D) Clone data at each processing step

**Answers:** 1-B, 2-B, 3-C, 4-B, 5-B
