# Day 8 Quiz: Structs and Methods

Test your understanding of structs and methods in Rust!

---

## Questions

1. **What is the difference between a method and an associated function?**
   - A) There is no difference
   - B) Methods take `self` as the first parameter, associated functions don't
   - C) Methods are faster
   - D) Associated functions can't access struct fields

   **Your answer:** ___

---

2. **Which `self` parameter allows you to modify the struct?**
   - A) self
   - B) &self
   - C) &mut self
   - D) mut self

   **Your answer:** ___

---

3. **How do you call an associated function?**
   - A) instance.function()
   - B) StructName::function()
   - C) function(StructName)
   - D) StructName.function()

   **Your answer:** ___

---

4. **What is a tuple struct?**
   - A) A struct with named fields
   - B) A struct without any fields
   - C) A struct with unnamed fields accessed by index
   - D) A struct that can only hold tuples

   **Your answer:** ___

---

5. **What does the `impl` keyword do?**
   - A) Implements a trait
   - B) Defines methods and associated functions for a type
   - C) Imports a module
   - D) Implements an interface

   **Your answer:** ___

---

## Answers

1. **B) Methods take `self` as the first parameter, associated functions don't**
   - Explanation: Methods have `self`, `&self`, or `&mut self` as the first parameter and are called with dot notation. Associated functions (like constructors) don't take `self` and are called with `::`.

2. **C) &mut self**
   - Explanation: `&mut self` borrows the struct mutably, allowing you to modify its fields. `&self` is immutable, and `self` takes ownership.

3. **B) StructName::function()**
   - Explanation: Associated functions are called using the `::` syntax: `Rectangle::new(5.0, 3.0)`. Methods use dot notation: `rect.area()`.

4. **C) A struct with unnamed fields accessed by index**
   - Explanation: Tuple structs like `struct Point(f64, f64)` have fields accessed by index: `point.0`, `point.1`.

5. **B) Defines methods and associated functions for a type**
   - Explanation: The `impl` keyword is used to define an implementation block where you add methods and associated functions to a struct (or other types).

---

## Scoring Guide

- **5 correct**: Excellent! You understand structs and methods well.
- **4 correct**: Good job! Review the concepts you missed.
- **3 correct**: You're getting there. Re-read the structs and methods section.
- **2 or fewer**: Review the material and try the exercises again.

---

## Key Concepts to Remember

1. **Structs group related data**: Create custom types for your domain
2. **Methods use &self**: Borrow the struct to read data
3. **&mut self to modify**: Mutably borrow to change fields
4. **Associated functions**: Use `::` syntax, great for constructors
5. **impl blocks**: Define behavior for your structs

---

## Next Steps

- If you scored well, move on to Day 9: Enums and Pattern Matching
- If you need more practice, review the exercises and try creating your own structs
- Experiment with different method signatures and associated functions

---

**Time to complete**: 5 minutes
