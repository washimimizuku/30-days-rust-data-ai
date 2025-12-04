# Day 3: Data Types and Operators

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand Rust's scalar types (integers, floats, booleans, characters)
- Work with compound types (tuples and arrays)
- Use arithmetic, comparison, and logical operators
- Understand type inference and explicit type annotations
- Apply operators in practical data processing scenarios

---

## Theory

### Scalar Types

Rust has four primary scalar types:

#### 1. Integers

Signed and unsigned integers of various sizes:

```rust
let x: i32 = -42;      // 32-bit signed
let y: u32 = 42;       // 32-bit unsigned
let z: i64 = 1000;     // 64-bit signed
let w: usize = 100;    // Architecture-dependent
```

Integer types: `i8`, `i16`, `i32`, `i64`, `i128`, `isize` (signed)  
Unsigned: `u8`, `u16`, `u32`, `u64`, `u128`, `usize`

#### 2. Floating-Point Numbers

```rust
let x: f32 = 3.14;     // 32-bit float
let y: f64 = 2.71828;  // 64-bit float (default)
```

#### 3. Booleans

```rust
let is_active: bool = true;
let is_valid: bool = false;
```

#### 4. Characters

```rust
let letter: char = 'A';
let emoji: char = '😀';
let chinese: char = '中';
```

Note: `char` is 4 bytes and represents a Unicode scalar value.

### Compound Types

#### Tuples

Group multiple values of different types:

```rust
let tuple: (i32, f64, char) = (42, 3.14, 'A');
let (x, y, z) = tuple;  // Destructuring
let first = tuple.0;     // Access by index
```

#### Arrays

Fixed-size collections of same type:

```rust
let numbers: [i32; 5] = [1, 2, 3, 4, 5];
let first = numbers[0];
let zeros = [0; 10];  // [0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
```

### Operators

#### Arithmetic Operators

```rust
let sum = 5 + 10;
let difference = 95 - 4;
let product = 4 * 30;
let quotient = 56 / 32;      // Integer division: 1
let remainder = 43 % 5;       // Modulo: 3
```

#### Comparison Operators

```rust
let is_equal = 5 == 5;        // true
let is_not_equal = 5 != 3;    // true
let is_greater = 10 > 5;      // true
let is_less_equal = 5 <= 5;   // true
```

#### Logical Operators

```rust
let and = true && false;      // false
let or = true || false;       // true
let not = !true;              // false
```

### Type Inference

Rust can infer types:

```rust
let x = 5;        // i32 by default
let y = 2.5;      // f64 by default
let z = true;     // bool
```

Explicit annotations when needed:

```rust
let x: u32 = 5;
let y: f32 = 2.5;
```

---

## 💻 Exercises (40 min)

Complete the exercises in `src/main.rs`. Run with:

```bash
cargo run
```

### Exercise 1: Integer Types (8 min)
Work with different integer types and understand their ranges.

### Exercise 2: Floating-Point Operations (8 min)
Perform calculations with floating-point numbers.

### Exercise 3: Tuples and Destructuring (8 min)
Create and destructure tuples with multiple types.

### Exercise 4: Arrays and Indexing (8 min)
Work with fixed-size arrays and access elements.

### Exercise 5: Data for AI - Sensor Data Processing (8 min)
Process sensor readings using various data types and operators.

---

## 🎯 Key Takeaways

- Rust has **scalar types** (integers, floats, booleans, chars) and **compound types** (tuples, arrays)
- **Integers** come in signed (`i32`) and unsigned (`u32`) variants
- **Default types**: `i32` for integers, `f64` for floats
- **Tuples** can hold different types, **arrays** hold same type
- Rust has standard **arithmetic**, **comparison**, and **logical** operators
- Type inference works in most cases, but you can use explicit annotations

---

## 📚 Resources

- [The Rust Book - Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Rust by Example - Primitives](https://doc.rust-lang.org/rust-by-example/primitives.html)
- [Rust Documentation - Primitive Types](https://doc.rust-lang.org/std/index.html#primitives)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Ownership Basics - Learn about Rust's unique ownership system that ensures memory safety.
