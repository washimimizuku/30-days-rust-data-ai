# Day 12 Quiz: Collections - Vec, HashMap

Test your understanding of collections in Rust!

---

## Questions

1. **What is the main difference between an array and a Vec?**
   - A) Arrays are faster
   - B) Vec can grow or shrink at runtime, arrays have fixed size
   - C) Arrays can only hold integers
   - D) There is no difference

   **Your answer:** ___

---

2. **What does `vec.get(index)` return?**
   - A) The value at that index
   - B) Option<&T>
   - C) Result<T, E>
   - D) A mutable reference

   **Your answer:** ___

---

3. **How do you add a key-value pair to a HashMap?**
   - A) map.add(key, value)
   - B) map.push(key, value)
   - C) map.insert(key, value)
   - D) map[key] = value

   **Your answer:** ___

---

4. **What does `map.entry(key).or_insert(value)` do?**
   - A) Always inserts the value
   - B) Inserts the value only if the key doesn't exist
   - C) Updates the value if the key exists
   - D) Removes the key

   **Your answer:** ___

---

5. **What happens when you iterate over a vector with `for item in vec`?**
   - A) You borrow each item
   - B) You get mutable references
   - C) You take ownership of the vector
   - D) Nothing, it doesn't compile

   **Your answer:** ___

---

## Answers

1. **B) Vec can grow or shrink at runtime, arrays have fixed size**
   - Explanation: Arrays like `[i32; 5]` have a fixed size known at compile time. `Vec<i32>` is stored on the heap and can grow or shrink dynamically.

2. **B) Option<&T>**
   - Explanation: `get()` returns `Option<&T>` - `Some(&value)` if the index exists, `None` if out of bounds. This is safer than indexing with `[]` which panics.

3. **C) map.insert(key, value)**
   - Explanation: `insert()` adds or updates a key-value pair in the HashMap. It returns the old value if the key existed.

4. **B) Inserts the value only if the key doesn't exist**
   - Explanation: The `entry` API with `or_insert` only inserts if the key is absent. It returns a mutable reference to the value, allowing you to update it.

5. **C) You take ownership of the vector**
   - Explanation: `for item in vec` moves the vector. Use `for item in &vec` to borrow, or `for item in &mut vec` to mutably borrow.

---

## Scoring Guide

- **5 correct**: Excellent! You understand collections well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the collections section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Vec for dynamic arrays**: Can grow and shrink at runtime
2. **get() is safer than []**: Returns Option instead of panicking
3. **HashMap for key-value**: Fast lookups with insert/get
4. **entry API for updates**: Efficient way to insert or modify
5. **Iteration ownership**: `vec` moves, `&vec` borrows, `&mut vec` mutably borrows

---

## Next Steps

- If you scored well, move on to Day 13: Iterators
- If you need more practice, review the exercises and try building your own data structures
- Experiment with other collection types like HashSet and BTreeMap

---

**Time to complete**: 5 minutes
