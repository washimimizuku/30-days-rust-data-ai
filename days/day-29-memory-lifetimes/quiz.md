# Day 29 Quiz: Memory Management and Lifetimes

Test your understanding of Rust lifetimes and memory management!

1. **What is the purpose of lifetime annotations in Rust?**
   - A) To make code run faster
   - B) To specify how long references are valid and prevent dangling pointers
   - C) To allocate memory on the heap
   - D) To enable garbage collection

2. **What does the `'static` lifetime mean?**
   - A) The variable is immutable
   - B) The reference is valid for the entire program duration
   - C) The data is stored on the stack
   - D) The variable cannot be moved

3. **When do you need explicit lifetime annotations?**
   - A) Always, for every function
   - B) When the compiler cannot infer the relationship between input and output lifetimes
   - C) Only for structs
   - D) Never, they are always inferred

4. **What is the benefit of using lifetimes in data processing?**
   - A) Faster compilation
   - B) Zero-copy operations by safely borrowing data without cloning
   - C) Automatic parallelization
   - D) Dynamic typing

5. **Which smart pointer provides reference counting for shared ownership?**
   - A) Box<T>
   - B) Rc<T> (or Arc<T> for thread-safe)
   - C) Vec<T>
   - D) String

**Answers:** 1-B, 2-B, 3-B, 4-B, 5-B
