# Day 5 Quiz: Borrowing and References

Test your understanding of borrowing and references in Rust!

---

## Questions

1. **What symbol is used to create a reference in Rust?**
   - A) *
   - B) &
   - C) @
   - D) #

   **Your answer:** ___

---

2. **What is the main benefit of borrowing over taking ownership?**
   - A) It's faster
   - B) The original value remains valid after the function call
   - C) It uses less memory
   - D) It's easier to write

   **Your answer:** ___

---

3. **Which of the following is allowed by Rust's borrowing rules?**
   - A) Multiple mutable references at the same time
   - B) One mutable reference and one immutable reference at the same time
   - C) Multiple immutable references at the same time
   - D) No references at all

   **Your answer:** ___

---

4. **How do you create a mutable reference?**
   - A) &var
   - B) &mut var
   - C) mut &var
   - D) *mut var

   **Your answer:** ___

---

5. **Why does Rust enforce the borrowing rules?**
   - A) To make code harder to write
   - B) To prevent data races at compile time
   - C) To improve runtime performance
   - D) To reduce memory usage

   **Your answer:** ___

---

## Answers

1. **B) &**
   - Explanation: The ampersand (&) symbol creates a reference. For example, `&s` creates a reference to `s`.

2. **B) The original value remains valid after the function call**
   - Explanation: When you borrow a value, you don't take ownership, so the original variable remains valid and can be used after the function call.

3. **C) Multiple immutable references at the same time**
   - Explanation: Rust allows any number of immutable references, but only one mutable reference at a time (and no immutable references when a mutable one exists).

4. **B) &mut var**
   - Explanation: To create a mutable reference, use `&mut` before the variable name. The variable itself must also be declared as `mut`.

5. **B) To prevent data races at compile time**
   - Explanation: The borrowing rules ensure that you can't have simultaneous reads and writes, or multiple simultaneous writes, preventing data races before the program even runs.

---

## Scoring Guide

- **5 correct**: Excellent! You understand borrowing well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the borrowing section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **& creates a reference**: Use `&` for immutable, `&mut` for mutable
2. **Borrowing doesn't take ownership**: Original value remains valid
3. **One mutable OR many immutable**: Can't mix mutable and immutable borrows
4. **Compile-time safety**: Borrow checker prevents data races
5. **More efficient**: No unnecessary copying or moving

---

## Next Steps

- If you scored well, move on to Day 6: Control Flow
- If you need more practice, review the exercises and try implementing your own examples
- Try breaking the borrowing rules to see the compiler errors - they're very helpful!

---

**Time to complete**: 5 minutes
