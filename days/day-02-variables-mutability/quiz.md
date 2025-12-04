# Day 2 Quiz: Variables and Mutability

## Questions

### 1. What keyword makes a variable mutable in Rust?
   - A) `var`
   - B) `mut`
   - C) `mutable`
   - D) `let mut` is not needed, all variables are mutable

### 2. What is the difference between shadowing and mutability?
   - A) They are the same thing
   - B) Shadowing creates a new variable (can change type), mutability modifies the same variable (type stays same)
   - C) Shadowing is faster than mutability
   - D) Mutability can change types, shadowing cannot

### 3. Can you change the type of a mutable variable?
   - A) Yes, with `mut` you can change both value and type
   - B) No, mutable variables can only change their value, not their type
   - C) Yes, but only to compatible types
   - D) Only if you use `as` keyword

### 4. What is the naming convention for constants in Rust?
   - A) camelCase
   - B) snake_case
   - C) SCREAMING_SNAKE_CASE
   - D) PascalCase

### 5. Are variables immutable or mutable by default in Rust?
   - A) Mutable by default
   - B) Immutable by default
   - C) Depends on the type
   - D) Neither, you must always specify

---

## Answers

1. **B** - `mut` keyword makes variables mutable: `let mut x = 5;`
2. **B** - Shadowing creates a new variable with `let` (can change type), mutability modifies the same variable with `mut` (type stays same)
3. **B** - No, mutable variables can change their value but not their type. Use shadowing to change types.
4. **C** - SCREAMING_SNAKE_CASE - Example: `const MAX_POINTS: u32 = 100_000;`
5. **B** - Immutable by default. This is a key safety feature in Rust.

---

## Score Yourself

- **5/5**: Excellent! You understand variables and mutability. Move to Day 3.
- **3-4/5**: Good! Review the concepts you missed in README.md.
- **0-2/5**: Review today's lesson and try the exercises again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 3 - Data Types and Operators
- ⚠️ If you scored 0-3: Review `README.md` and complete exercises again
