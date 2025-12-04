# Day 7 Quiz: Functions and Modules

Test your understanding of functions and modules in Rust!

---

## Questions

1. **How do you specify the return type of a function in Rust?**
   - A) Use `return type` before the function name
   - B) Use `-> Type` after the parameters
   - C) Use `: Type` after the function name
   - D) Rust infers it automatically

   **Your answer:** ___

---

2. **What happens if you add a semicolon to the last expression in a function?**
   - A) Nothing, it works the same
   - B) It becomes a statement and the function returns `()`
   - C) It causes a compile error
   - D) It returns the value twice

   **Your answer:** ___

---

3. **What keyword makes a function or module item accessible from outside?**
   - A) export
   - B) public
   - C) pub
   - D) visible

   **Your answer:** ___

---

4. **How do you return multiple values from a function in Rust?**
   - A) Use multiple return statements
   - B) Return an array
   - C) Return a tuple
   - D) You can't return multiple values

   **Your answer:** ___

---

5. **What does the `use` keyword do in Rust?**
   - A) Imports external crates
   - B) Brings items into scope to avoid repetition
   - C) Declares a new module
   - D) Marks a function as used

   **Your answer:** ___

---

## Answers

1. **B) Use `-> Type` after the parameters**
   - Explanation: Function return types are specified with `->` after the parameter list: `fn add(a: i32, b: i32) -> i32 { a + b }`

2. **B) It becomes a statement and the function returns `()`**
   - Explanation: Adding a semicolon turns an expression into a statement. The function will return `()` (unit type) instead of the value. This is a common source of errors!

3. **C) pub**
   - Explanation: The `pub` keyword makes items public. Without it, items are private by default: `pub fn my_function() { }`

4. **C) Return a tuple**
   - Explanation: Use tuples to return multiple values: `fn stats() -> (i32, i32, f64) { (min, max, mean) }`. You can then destructure: `let (min, max, mean) = stats();`

5. **B) Brings items into scope to avoid repetition**
   - Explanation: `use` brings items into scope so you don't have to write the full path every time: `use math::add;` lets you write `add(5, 3)` instead of `math::add(5, 3)`.

---

## Scoring Guide

- **5 correct**: Excellent! You understand functions and modules well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the functions and modules section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Return types use `->`**: Specify after parameters
2. **Expressions vs statements**: No semicolon = return value
3. **pub for visibility**: Make items public with `pub`
4. **Tuples for multiple returns**: `(Type1, Type2, Type3)`
5. **use for convenience**: Bring items into scope

---

## Next Steps

- If you scored well, move on to Day 8: Structs and Methods
- If you need more practice, review the exercises and try implementing your own modules
- Experiment with organizing code into multiple modules

---

## 🎉 Week 1 Complete!

Congratulations! You've finished Week 1 of the Rust bootcamp. You now understand:
- Ownership and borrowing
- Control flow
- Functions and modules

Next week, you'll learn about structs, enums, and more advanced Rust features!

---

**Time to complete**: 5 minutes
