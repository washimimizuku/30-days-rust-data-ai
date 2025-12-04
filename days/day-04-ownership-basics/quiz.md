# Day 4 Quiz: Ownership Basics

Test your understanding of Rust's ownership system!

---

## Questions

1. **What happens when you assign a String to another variable in Rust?**
   - A) The string is copied to the new variable
   - B) The ownership is moved to the new variable
   - C) Both variables share ownership
   - D) A reference is created automatically

   **Your answer:** ___

---

2. **Which of the following types implements the Copy trait?**
   - A) String
   - B) Vec<i32>
   - C) i32
   - D) Box<i32>

   **Your answer:** ___

---

3. **What happens to a value when it goes out of scope?**
   - A) It remains in memory until the program ends
   - B) It is automatically dropped and memory is freed
   - C) It causes a compile error
   - D) It is moved to the global scope

   **Your answer:** ___

---

4. **When you pass a String to a function, what happens by default?**
   - A) The string is copied
   - B) A reference is created
   - C) Ownership is moved to the function
   - D) The string is cloned automatically

   **Your answer:** ___

---

5. **How can you use a value after passing it to a function that takes ownership?**
   - A) You can't, the value is no longer valid
   - B) Have the function return the value back
   - C) Use clone() before passing it
   - D) Both B and C are correct

   **Your answer:** ___

---

## Answers

1. **B) The ownership is moved to the new variable**
   - Explanation: String is stored on the heap, so assignment moves ownership rather than copying. This prevents double-free errors.

2. **C) i32**
   - Explanation: Simple scalar types like integers are stored on the stack and implement Copy. String, Vec, and Box are heap-allocated and don't implement Copy.

3. **B) It is automatically dropped and memory is freed**
   - Explanation: This is Rust's automatic memory management. When a value goes out of scope, its Drop trait is called and memory is freed.

4. **C) Ownership is moved to the function**
   - Explanation: By default, passing a value to a function moves ownership. The original variable is no longer valid after the call.

5. **D) Both B and C are correct**
   - Explanation: You can either have the function return ownership back, or clone the value before passing it (though cloning has a performance cost).

---

## Scoring Guide

- **5 correct**: Excellent! You understand ownership well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the ownership section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Move by default**: Heap-allocated types are moved, not copied
2. **Copy trait**: Stack types like integers are copied automatically
3. **Automatic cleanup**: Values are dropped when they go out of scope
4. **Function ownership**: Functions take ownership unless you use references
5. **Getting ownership back**: Return values or use clone() when needed

---

## Next Steps

- If you scored well, move on to Day 5: Borrowing and References
- If you need more practice, review the exercises and try implementing your own examples
- Remember: The compiler is your friend! It will catch ownership errors at compile time.

---

**Time to complete**: 5 minutes
