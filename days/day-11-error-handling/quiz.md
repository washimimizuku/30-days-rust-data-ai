# Day 11 Quiz: Error Handling

Test your understanding of error handling in Rust!

---

## Questions

1. **What is the difference between Result and Option?**
   - A) There is no difference
   - B) Result provides error information, Option just indicates presence/absence
   - C) Result is faster
   - D) Option can only be used with numbers

   **Your answer:** ___

---

2. **What does the `?` operator do?**
   - A) Makes a value optional
   - B) Unwraps a Result and returns early if it's an Err
   - C) Converts errors to panics
   - D) Checks if a value is null

   **Your answer:** ___

---

3. **When should you use `unwrap()`?**
   - A) Always, it's the best way to handle errors
   - B) In production code for better performance
   - C) Only when you're certain there's no error or in prototypes
   - D) Never, it's deprecated

   **Your answer:** ___

---

4. **What happens if you don't handle all variants of a Result in a match?**
   - A) The program runs but with a warning
   - B) The compiler gives an error
   - C) It defaults to Ok
   - D) It panics at runtime

   **Your answer:** ___

---

5. **How do you convert an Option to a Result?**
   - A) Use .to_result()
   - B) Use .ok_or() or .ok_or_else()
   - C) Use .into()
   - D) You can't convert between them

   **Your answer:** ___

---

## Answers

1. **B) Result provides error information, Option just indicates presence/absence**
   - Explanation: `Result<T, E>` has `Ok(T)` or `Err(E)` with error details. `Option<T>` has `Some(T)` or `None` without error information.

2. **B) Unwraps a Result and returns early if it's an Err**
   - Explanation: The `?` operator is syntactic sugar for error propagation. If the value is `Ok(v)`, it unwraps to `v`. If it's `Err(e)`, it returns `Err(e)` from the function.

3. **C) Only when you're certain there's no error or in prototypes**
   - Explanation: `unwrap()` panics if the Result is Err or Option is None. Use it only when you're absolutely sure it won't fail, or in quick prototypes. In production, handle errors properly.

4. **B) The compiler gives an error**
   - Explanation: Rust's match expressions are exhaustive. The compiler ensures you handle all possible variants, preventing bugs from forgotten cases.

5. **B) Use .ok_or() or .ok_or_else()**
   - Explanation: `option.ok_or(error)` converts `Some(v)` to `Ok(v)` and `None` to `Err(error)`. Use `ok_or_else()` for lazy error creation.

---

## Scoring Guide

- **5 correct**: Excellent! You understand error handling well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the error handling section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Result for recoverable errors**: Use Result<T, E> for operations that can fail
2. **? operator for propagation**: Clean error handling in pipelines
3. **Option for optional values**: Better than null pointers
4. **Match for exhaustive handling**: Compiler ensures all cases handled
5. **unwrap sparingly**: Only when you're certain or prototyping

---

## Next Steps

- If you scored well, move on to Day 12: Collections
- If you need more practice, review the exercises and try creating your own error types
- Experiment with combining multiple Results using `?`

---

**Time to complete**: 5 minutes
