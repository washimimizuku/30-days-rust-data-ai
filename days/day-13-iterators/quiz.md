# Day 13 Quiz: Iterators

Test your understanding of iterators in Rust!

---

## Questions

1. **What does it mean that iterators are "lazy"?**
   - A) They're slow
   - B) They don't execute until consumed
   - C) They cache results
   - D) They run in the background

   **Your answer:** ___

---

2. **Which method consumes an iterator?**
   - A) map
   - B) filter
   - C) collect
   - D) take

   **Your answer:** ___

---

3. **What does the `fold` method do?**
   - A) Filters elements
   - B) Transforms each element
   - C) Reduces iterator to a single value
   - D) Splits the iterator

   **Your answer:** ___

---

4. **How do you get both index and value when iterating?**
   - A) Use .index()
   - B) Use .enumerate()
   - C) Use .with_index()
   - D) Use .indexed()

   **Your answer:** ___

---

5. **Are iterators zero-cost abstractions?**
   - A) No, they're slower than loops
   - B) Yes, they compile to the same code as hand-written loops
   - C) Only in release mode
   - D) Only for simple operations

   **Your answer:** ___

---

## Answers

1. **B) They don't execute until consumed**
   - Explanation: Iterator adaptors like `map` and `filter` don't do any work until you consume the iterator with methods like `collect`, `sum`, or `for_each`. This allows for efficient chaining.

2. **C) collect**
   - Explanation: `collect` consumes the iterator and gathers the results into a collection. Methods like `map` and `filter` are adaptors that return new iterators.

3. **C) Reduces iterator to a single value**
   - Explanation: `fold` takes an initial value and a closure, applying the closure to each element to produce a single result. It's like `reduce` in other languages.

4. **B) Use .enumerate()**
   - Explanation: `enumerate()` returns an iterator of `(index, value)` pairs: `for (i, val) in vec.iter().enumerate() { }`

5. **B) Yes, they compile to the same code as hand-written loops**
   - Explanation: Rust's iterators are zero-cost abstractions. The compiler optimizes iterator chains to be as fast as hand-written loops, with no runtime overhead.

---

## Scoring Guide

- **5 correct**: Excellent! You understand iterators well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the iterators section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Iterators are lazy**: Operations don't execute until consumed
2. **Adaptors vs consumers**: Adaptors return iterators, consumers produce values
3. **Zero-cost**: As fast as hand-written loops
4. **Chainable**: Compose complex transformations
5. **Functional style**: Clean, readable code

---

## Next Steps

- If you scored well, move on to Day 14: Closures
- If you need more practice, review the exercises and try building your own iterator chains
- Experiment with other iterator methods like `zip`, `take_while`, and `flat_map`

---

**Time to complete**: 5 minutes
