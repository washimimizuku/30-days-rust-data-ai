# Day 26 Quiz: Benchmarking with Criterion

Test your understanding of benchmarking in Rust!

1. **What is the purpose of `black_box()` in Criterion benchmarks?**
   - A) It makes the code run faster
   - B) It prevents the compiler from optimizing away the benchmarked code
   - C) It measures memory usage
   - D) It creates a black box test

2. **Which command runs benchmarks in Rust?**
   - A) cargo test --bench
   - B) cargo bench
   - C) cargo run --benchmark
   - D) cargo profile

3. **Why should benchmarks always run in release mode?**
   - A) Debug mode doesn't support benchmarks
   - B) Release mode has optimizations enabled, giving realistic performance measurements
   - C) Release mode is required by Criterion
   - D) Debug mode crashes during benchmarks

4. **What does Criterion provide that simple timing measurements don't?**
   - A) Faster execution
   - B) Statistical analysis, outlier detection, and comparison reports
   - C) Automatic code optimization
   - D) Memory profiling

5. **When benchmarking data processing pipelines for AI/ML, what should you measure?**
   - A) Only the final output
   - B) Each step individually and the complete pipeline
   - C) Only memory usage
   - D) Only compilation time

**Answers:** 1-B, 2-B, 3-B, 4-B, 5-B
