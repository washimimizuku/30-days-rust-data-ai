# Day 24 Quiz: Parallel Processing with Rayon

## Questions

### 1. How do you convert a sequential iterator to a parallel iterator in Rayon?
   - A) Change `.iter()` to `.parallel()`
   - B) Change `.iter()` to `.par_iter()`
   - C) Use `.into_par_iter()`
   - D) Add `#[parallel]` attribute

### 2. When is parallel processing beneficial?
   - A) Always, for any dataset size
   - B) For large datasets (10,000+ items) with CPU-intensive operations
   - C) Only for I/O-bound operations
   - D) Only for small datasets to reduce overhead

### 3. What does Rayon's work-stealing scheduler do?
   - A) Steals data from other programs
   - B) Automatically distributes work across CPU cores and balances load
   - C) Prevents other threads from running
   - D) Copies data between threads

### 4. Is parallel processing always faster than sequential?
   - A) Yes, always faster
   - B) No, overhead can exceed benefits for small datasets or fast operations
   - C) Only on multi-core systems
   - D) Only for numeric computations

### 5. How do you calculate a sum using parallel processing?
   - A) `data.par_iter().sum()`
   - B) `data.parallel_sum()`
   - C) `data.par_iter().reduce()`
   - D) `data.iter().par_sum()`

---

## Answers

1. **B** - Change `.iter()` to `.par_iter()`. Rayon makes parallelism as simple as adding `par_`
2. **B** - Beneficial for large datasets with CPU-intensive operations. Not good for small datasets or I/O-bound operations
3. **B** - Automatically distributes work across CPU cores and allows idle threads to steal work from busy threads
4. **B** - No, parallel processing has overhead. For small datasets or fast operations, overhead can exceed benefits
5. **A** - `data.par_iter().sum()` calculates sum in parallel. Rayon provides parallel versions of common operations

---

## Score Yourself

- **5/5**: Excellent! You understand parallel processing. Move to Day 25.
- **3-4/5**: Good! Review the concepts you missed in README.md.
- **0-2/5**: Review today's lesson and try the exercises again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 25 - Performance Optimization
- ⚠️ If you scored 0-3: Review `README.md` and complete exercises again
