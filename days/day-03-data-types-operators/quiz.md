# Day 3 Quiz: Data Types and Operators

## Questions

### 1. What is the default integer type in Rust?
   - A) i64
   - B) i32
   - C) u32
   - D) isize

### 2. What is the difference between a tuple and an array?
   - A) No difference, they're the same
   - B) Tuples can hold different types, arrays must have same type
   - C) Arrays can hold different types, tuples must have same type
   - D) Tuples are mutable, arrays are immutable

### 3. How do you access the second element of a tuple `let t = (1, 2, 3);`?
   - A) `t[1]`
   - B) `t.1`
   - C) `t(1)`
   - D) `t->1`

### 4. What does the `as` keyword do?
   - A) Creates a new variable
   - B) Converts between types (type casting)
   - C) Compares two values
   - D) Defines a type alias

### 5. Which operator checks if two values are NOT equal?
   - A) `<>`
   - B) `=/=`
   - C) `!=`
   - D) `!==`

---

## Answers

1. **B** - `i32` is the default integer type in Rust (32-bit signed integer)
2. **B** - Tuples can hold different types like `(i32, f64, char)`, arrays must have same type like `[i32; 5]`
3. **B** - Use dot notation with index: `t.1` accesses the second element (0-indexed)
4. **B** - The `as` keyword converts between types: `let x = 5 as f64;`
5. **C** - `!=` checks inequality. Example: `5 != 3` returns `true`

---

## Score Yourself

- **5/5**: Excellent! You understand data types and operators. Move to Day 4.
- **3-4/5**: Good! Review the concepts you missed in README.md.
- **0-2/5**: Review today's lesson and try the exercises again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 4 - Ownership Basics
- ⚠️ If you scored 0-3: Review `README.md` and complete exercises again
