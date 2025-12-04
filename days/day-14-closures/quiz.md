# Day 14 Quiz: Closures

Test your understanding of closures in Rust!

---

## Questions

1. **What is the main difference between a closure and a regular function?**
   - A) Closures are faster
   - B) Closures can capture variables from their environment
   - C) Closures can't have parameters
   - D) There is no difference

   **Your answer:** ___

---

2. **Which trait represents a closure that can be called multiple times without modifying captured variables?**
   - A) FnOnce
   - B) FnMut
   - C) Fn
   - D) Function

   **Your answer:** ___

---

3. **What does the `move` keyword do with closures?**
   - A) Makes the closure faster
   - B) Forces the closure to take ownership of captured variables
   - C) Moves the closure to another thread
   - D) Prevents the closure from capturing variables

   **Your answer:** ___

---

4. **Can closures infer their parameter and return types?**
   - A) No, you must always specify types
   - B) Yes, the compiler infers them from usage
   - C) Only for simple closures
   - D) Only in release mode

   **Your answer:** ___

---

5. **Which is the correct syntax for a closure that takes two parameters?**
   - A) |x, y| { x + y }
   - B) (x, y) => x + y
   - C) fn(x, y) { x + y }
   - D) closure(x, y) { x + y }

   **Your answer:** ___

---

## Answers

1. **B) Closures can capture variables from their environment**
   - Explanation: Unlike regular functions, closures can capture and use variables from the scope where they're defined. This makes them more flexible for callbacks and functional programming.

2. **C) Fn**
   - Explanation: `Fn` represents closures that borrow captured variables immutably. `FnMut` borrows mutably, and `FnOnce` takes ownership. `Fn` closures can be called multiple times.

3. **B) Forces the closure to take ownership of captured variables**
   - Explanation: The `move` keyword forces the closure to take ownership of all captured variables, even if it would normally just borrow them. This is useful for threads.

4. **B) Yes, the compiler infers them from usage**
   - Explanation: Rust's type inference works with closures. You can specify types explicitly if needed, but usually the compiler can figure them out from how you use the closure.

5. **A) |x, y| { x + y }**
   - Explanation: Closure syntax uses pipes `||` around parameters. For single expressions, braces are optional: `|x, y| x + y`. For multiple statements, use braces.

---

## Scoring Guide

- **5 correct**: Excellent! You understand closures well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the closures section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Closures capture environment**: Can use variables from surrounding scope
2. **Three traits**: Fn (immutable), FnMut (mutable), FnOnce (ownership)
3. **Type inference**: Compiler infers types from usage
4. **move keyword**: Forces ownership transfer
5. **Perfect for iterators**: Clean functional programming style

---

## Next Steps

- If you scored well, move on to Day 15: File I/O
- If you need more practice, review the exercises and try creating your own higher-order functions
- Experiment with closures in different contexts (threads, iterators, callbacks)

---

**Time to complete**: 5 minutes
