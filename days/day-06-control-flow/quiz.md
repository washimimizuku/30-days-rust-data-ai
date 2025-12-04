# Day 6 Quiz: Control Flow - if/else, loops

Test your understanding of control flow in Rust!

---

## Questions

1. **What makes `if` special in Rust compared to other languages?**
   - A) It's faster
   - B) It's an expression that returns a value
   - C) It doesn't need parentheses
   - D) It can only be used once per function

   **Your answer:** ___

---

2. **Which loop type is best for iterating over a collection in Rust?**
   - A) loop
   - B) while
   - C) for
   - D) do-while

   **Your answer:** ___

---

3. **What does the `continue` keyword do in a loop?**
   - A) Exits the loop completely
   - B) Skips the rest of the current iteration and moves to the next
   - C) Restarts the loop from the beginning
   - D) Pauses the loop

   **Your answer:** ___

---

4. **How do you return a value from a loop in Rust?**
   - A) Use return inside the loop
   - B) Use break with a value: `break value;`
   - C) Assign to a variable inside the loop
   - D) You can't return values from loops

   **Your answer:** ___

---

5. **What is the range `0..5` in Rust?**
   - A) Includes 0 through 5 (6 numbers)
   - B) Includes 0 through 4 (5 numbers)
   - C) Includes 1 through 5 (5 numbers)
   - D) Includes 1 through 4 (4 numbers)

   **Your answer:** ___

---

## Answers

1. **B) It's an expression that returns a value**
   - Explanation: In Rust, `if` is an expression, meaning it evaluates to a value. You can write `let x = if condition { 5 } else { 10 };`. Both branches must return the same type.

2. **C) for**
   - Explanation: The `for` loop is the most idiomatic way to iterate over collections in Rust. It's safer and more concise than `while` loops for iteration.

3. **B) Skips the rest of the current iteration and moves to the next**
   - Explanation: `continue` skips the remaining code in the current iteration and immediately starts the next iteration of the loop.

4. **B) Use break with a value: `break value;`**
   - Explanation: You can return a value from a loop by using `break` with a value: `let result = loop { break 42; };`

5. **B) Includes 0 through 4 (5 numbers)**
   - Explanation: Ranges in Rust are exclusive of the end value. `0..5` includes 0, 1, 2, 3, 4. Use `0..=5` for an inclusive range (0 through 5).

---

## Scoring Guide

- **5 correct**: Excellent! You understand control flow well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the control flow section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **if is an expression**: Can return values, both branches must match types
2. **for loops are idiomatic**: Preferred for iteration over collections
3. **break exits, continue skips**: Use them to control loop flow
4. **Loops can return values**: Use `break value;` to return from a loop
5. **Ranges are exclusive**: `0..5` is 0-4, use `0..=5` for 0-5

---

## Next Steps

- If you scored well, move on to Day 7: Functions and Modules
- If you need more practice, review the exercises and try implementing your own examples
- Experiment with nested loops and loop labels for complex control flow

---

**Time to complete**: 5 minutes
