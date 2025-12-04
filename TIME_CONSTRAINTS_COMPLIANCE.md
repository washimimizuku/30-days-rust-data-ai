# Time Constraints Compliance

## Time Limits

- **Regular Days (1-9, 11-19, 21-29)**: 1 hour total
  - Theory: 15 minutes
  - Exercises: 40 minutes (5 exercises × 8 min each)
  - Quiz: 5 minutes

- **Mini Projects (10, 20)**: 2 hours total
  - Project overview: 20 minutes
  - Implementation: 90 minutes
  - Testing: 10 minutes

- **Capstone (30)**: 2+ hours
  - Can be longer as it's the final project

---

## Completed Days - Time Analysis

### ✅ Day 1: Setup, Cargo, and Hello World (1 hour)
- **Theory**: 15 min (installation, cargo basics)
- **Exercises**: 40 min
  - Ex 1: Hello World (5 min)
  - Ex 2: Multiple prints (5 min)
  - Ex 3: Basic calculations (10 min)
  - Ex 4: String formatting (10 min)
  - Ex 5: Data for AI variables (10 min)
- **Quiz**: 5 min
- **Total**: ~60 minutes ✅

---

### ✅ Day 10: Mini Project - File Parser (2 hours)
- **Overview**: 20 min (read README, understand requirements)
- **Implementation**: 90 min
  - Define structs (15 min)
  - Parse single line (20 min)
  - Parse file (20 min)
  - Calculate stats (20 min)
  - Display report (15 min)
- **Testing**: 10 min
- **Total**: ~120 minutes ✅

---

### ✅ Day 20: Mini Project - CSV Processor (2 hours)
- **Overview**: 20 min (read README, setup dependencies)
- **Implementation**: 90 min
  - Setup dependencies (10 min)
  - Define structs (15 min)
  - Read CSV (20 min)
  - Filter data (15 min)
  - Calculate stats (20 min)
  - Write results (10 min)
- **Testing**: 10 min
- **Total**: ~120 minutes ✅

---

### ✅ Day 23: Arrow and Parquet (1 hour)
- **Theory**: 15 min (columnar formats, Arrow/Parquet concepts)
- **Exercises**: 40 min
  - Ex 1: Create arrays (8 min)
  - Ex 2: Build RecordBatch (8 min)
  - Ex 3: Write to Parquet (8 min)
  - Ex 4: Read from Parquet (8 min)
  - Ex 5: Filter data (8 min)
- **Quiz**: 5 min
- **Total**: ~60 minutes ✅

---

### ✅ Day 24: Parallel Processing with Rayon (1 hour) - SIMPLIFIED
- **Theory**: 15 min (Rayon basics, when to use parallelism)
- **Exercises**: 40 min
  - Ex 1: Parallel sum of squares (8 min) ✅
  - Ex 2: Parallel filter and map (8 min) ✅
  - Ex 3: Parallel sum and max (8 min) ✅ SIMPLIFIED
  - Ex 4: Performance comparison (8 min) ✅ SIMPLIFIED
  - Ex 5: Process sensor data (8 min) ✅ SIMPLIFIED
- **Quiz**: 5 min
- **Total**: ~60 minutes ✅

**Changes Made:**
- ❌ Removed: Complex fold/reduce with HashMap
- ❌ Removed: Feature extraction with multiple statistics
- ✅ Added: Simple sum and max operations
- ✅ Added: Simple temperature conversion
- ✅ Reduced: Dataset size for faster execution

---

### ✅ Day 27: PyO3 Basics (1 hour) - SIMPLIFIED
- **Theory**: 15 min (PyO3 intro, setup, basic concepts)
- **Exercises**: 40 min
  - Ex 1: Simple functions (8 min) ✅
  - Ex 2: Working with lists (8 min) ✅
  - Ex 3: Return tuples (8 min) ✅
  - Ex 4: Error handling (8 min) ✅
  - Ex 5: Apply tax function (8 min) ✅ SIMPLIFIED
- **Quiz**: 5 min
- **Total**: ~60 minutes ✅

**Changes Made:**
- ❌ Removed: Second function (calculate_revenue)
- ✅ Kept: Single apply_tax function
- ✅ Simplified: Exercise 5 to one function only

---

### ⚠️ Day 28: PyO3 Python Modules (1 hour) - NEEDS SIMPLIFICATION
- **Theory**: 15 min
- **Exercises**: 40 min (NEEDS TO BE DEFINED)
  - Should have 5 exercises × 8 min each
  - Focus on classes, not complex modules
- **Quiz**: 5 min
- **Total**: Should be ~60 minutes

**Recommended Exercises:**
1. Create a simple class with `#[pyclass]` (8 min)
2. Add methods with `#[pymethods]` (8 min)
3. Add properties with `#[pyo3(get, set)]` (8 min)
4. Implement `__repr__` (8 min)
5. Create a data processing class (8 min)

---

### ⚠️ Day 30: Capstone - Data Transformer (2+ hours)
- **Overview**: 30 min (read comprehensive README)
- **Implementation**: 90-120 min
  - Core structures (20 min)
  - I/O operations (30 min)
  - Transformations (30 min)
  - CLI/Testing (30 min)
- **Total**: ~150-180 minutes ✅

**Note**: Capstone can exceed 2 hours as it's the final project.

---

## Guidelines for Creating Exercises

### Regular Days (1 hour)

**Structure:**
```
Theory: 15 min
├── Concept introduction
├── Key syntax
└── Simple examples

Exercises: 40 min (5 × 8 min)
├── Exercise 1: Basic concept (8 min)
├── Exercise 2: Apply concept (8 min)
├── Exercise 3: Combine concepts (8 min)
├── Exercise 4: Error handling/edge cases (8 min)
└── Exercise 5: Data for AI context (8 min)

Quiz: 5 min
└── 5 questions with answers
```

**Exercise Complexity Guidelines:**
- ✅ **8-minute exercise**: 5-15 lines of code
- ✅ **Simple operations**: map, filter, sum, basic logic
- ✅ **Clear TODOs**: Provide example code in comments
- ❌ **Avoid**: Complex algorithms, multiple nested functions
- ❌ **Avoid**: Large data structures, file I/O (unless that's the topic)

### Mini Projects (2 hours)

**Structure:**
```
Overview: 20 min
├── Read requirements
├── Understand data structures
└── Review examples

Implementation: 90 min
├── Phase 1: Setup (15 min)
├── Phase 2: Core logic (30 min)
├── Phase 3: Processing (30 min)
└── Phase 4: Output (15 min)

Testing: 10 min
└── Run tests, verify output
```

**Project Complexity Guidelines:**
- ✅ **Clear phases**: Break into 4-5 distinct tasks
- ✅ **Incremental**: Each phase builds on previous
- ✅ **Testable**: Provide sample data and expected output
- ✅ **Realistic**: Solve a real data processing problem

---

## Verification Checklist

For each day, verify:

- [ ] Theory section is 15 minutes or less to read
- [ ] Exactly 5 exercises (or clear phases for projects)
- [ ] Each exercise takes ~8 minutes (5-15 lines of code)
- [ ] Exercise 5 includes "Data for AI" context
- [ ] Quiz has 5 questions and takes ~5 minutes
- [ ] Total time: 60 minutes (or 120 for mini-projects)
- [ ] No complex algorithms or nested logic
- [ ] Clear TODOs with example code
- [ ] Tests are provided

---

## Common Time Traps to Avoid

### ❌ Too Complex (>8 min per exercise)
- Multiple nested functions
- Complex data structures (HashMap with fold/reduce)
- Feature extraction with 5+ statistics
- File I/O with error handling in one exercise

### ✅ Right Complexity (~8 min per exercise)
- Single function with clear purpose
- Simple data structures (Vec, basic structs)
- One or two operations (filter + map, sum + average)
- Clear examples in comments

### Example: Too Complex
```rust
// Exercise: Calculate statistics per region
// - Group sales by region
// - Calculate sum, mean, std_dev for each
// - Sort by total sales
// - Write to file
// Time: 20+ minutes ❌
```

### Example: Right Complexity
```rust
// Exercise: Calculate total sales
// TODO: Sum all sales amounts using par_iter()
// let total: f64 = sales.par_iter().sum();
// Time: 8 minutes ✅
```

---

## Summary

### Compliant Days
- ✅ Day 1: 60 minutes
- ✅ Day 10: 120 minutes
- ✅ Day 20: 120 minutes
- ✅ Day 23: 60 minutes
- ✅ Day 24: 60 minutes (after simplification)
- ✅ Day 27: 60 minutes (after simplification)

### Needs Work
- ⚠️ Day 28: Needs exercise implementation (should be 60 min)
- ⚠️ Day 30: Needs code implementation (can be 120+ min)

### Changes Made Today
1. **Day 24**: Simplified exercises 3, 4, 5
   - Removed complex fold/reduce
   - Removed feature extraction
   - Added simple operations

2. **Day 27**: Simplified exercise 5
   - Removed second function
   - Kept single apply_tax function

All completed days now fit within the 1-hour constraint! 🎉

---

Last Updated: December 4, 2024
