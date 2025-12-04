# Day 9 Quiz: Enums and Pattern Matching

Test your understanding of enums and pattern matching in Rust!

---

## Questions

1. **What is the purpose of enums in Rust?**
   - A) To enumerate numbers
   - B) To define a type that can be one of several variants
   - C) To create arrays
   - D) To define constants

   **Your answer:** ___

---

2. **What does it mean that `match` is exhaustive?**
   - A) It's very thorough
   - B) You must handle all possible variants
   - C) It uses a lot of memory
   - D) It runs slowly

   **Your answer:** ___

---

3. **What does `Option<T>` represent?**
   - A) A value that might be present (Some) or absent (None)
   - B) A configuration option
   - C) An optional parameter
   - D) A nullable pointer

   **Your answer:** ___

---

4. **When should you use `Result<T, E>` instead of `Option<T>`?**
   - A) When you need better performance
   - B) When you want to provide error information, not just absence
   - C) When working with numbers
   - D) When the value is always present

   **Your answer:** ___

---

5. **What is `if let` used for?**
   - A) Conditional variable declaration
   - B) Concise pattern matching when you only care about one variant
   - C) Defining optional functions
   - D) Creating conditional enums

   **Your answer:** ___

---

## Answers

1. **B) To define a type that can be one of several variants**
   - Explanation: Enums let you say a value is one of a possible set of values. For example, `enum Color { Red, Green, Blue }` means a Color can be Red, Green, or Blue.

2. **B) You must handle all possible variants**
   - Explanation: The Rust compiler ensures you handle every possible variant in a match expression. This prevents bugs from forgetting to handle a case.

3. **A) A value that might be present (Some) or absent (None)**
   - Explanation: `Option<T>` is Rust's way of representing optional values without null. It's either `Some(value)` or `None`.

4. **B) When you want to provide error information, not just absence**
   - Explanation: `Result<T, E>` lets you return either `Ok(value)` or `Err(error)`, providing information about what went wrong. `Option` just says "nothing here."

5. **B) Concise pattern matching when you only care about one variant**
   - Explanation: `if let Some(x) = value { }` is shorter than a full match when you only want to handle one variant and ignore the rest.

---

## Scoring Guide

- **5 correct**: Excellent! You understand enums and pattern matching well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the enums section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Enums represent variants**: One value, multiple possibilities
2. **match is exhaustive**: Must handle all cases
3. **Option for optional values**: Replaces null
4. **Result for errors**: Provides error information
5. **if let for convenience**: When you only care about one variant

---

## Next Steps

- If you scored well, move on to Day 10: Mini Project - File Parser
- If you need more practice, review the exercises and try creating your own enums
- Experiment with nested enums and complex pattern matching

---

**Time to complete**: 5 minutes
