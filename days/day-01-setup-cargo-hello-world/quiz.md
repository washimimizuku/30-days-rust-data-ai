
# Day 1 Quiz: Setup, Cargo, and Hello World

## Questions

### 1. What is Cargo in Rust?
   - A) A text editor for Rust
   - B) Rust's build system and package manager
   - C) A debugging tool
   - D) A web framework

### 2. What does the `!` in `println!` indicate?
   - A) It's an error
   - B) It's a macro, not a regular function
   - C) It's optional
   - D) It means the function is deprecated

### 3. Which command creates a new Rust project?
   - A) `cargo create project-name`
   - B) `cargo init project-name`
   - C) `cargo new project-name`
   - D) `rustc new project-name`

### 4. What is the entry point of a Rust program?
   - A) `start()` function
   - B) `begin()` function
   - C) `main()` function
   - D) `run()` function

### 5. How do you include a placeholder in `println!` for formatting?
   - A) `%s` like in C
   - B) `{}` curly braces
   - C) `$` dollar sign
   - D) `[]` square brackets

---

## Answers

1. **B** - Cargo is Rust's build system and package manager that handles building, dependencies, tests, and documentation
2. **B** - The `!` indicates `println!` is a macro, not a regular function. Macros are expanded at compile time
3. **C** - `cargo new project-name` creates a new Rust project with standard structure
4. **C** - The `main()` function is the entry point where execution begins
5. **B** - Use `{}` as a placeholder. Example: `println!("Value: {}", x)`

---

## Score Yourself

- **5/5**: Excellent! You understand the basics. Move to Day 2.
- **3-4/5**: Good! Review the concepts you missed in README.md.
- **0-2/5**: Review today's lesson and try the exercises again.

---

## Next Steps

- ✅ If you scored 4-5: Move to Day 2 - Variables and Mutability
- ⚠️ If you scored 0-3: Review `README.md` and complete exercises again
