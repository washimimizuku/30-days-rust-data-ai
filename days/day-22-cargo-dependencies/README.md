# Day 22: Cargo and Dependencies

## 📖 Learning Objectives (15 min)

By the end of today, you will:
- Understand Cargo project structure
- Manage dependencies in Cargo.toml
- Use crates from crates.io
- Understand semantic versioning
- Work with features and optional dependencies

---

## Theory

### Cargo Basics

Cargo is Rust's package manager and build system.

```bash
# Create new project
cargo new my_project
cargo new --lib my_library

# Build and run
cargo build
cargo run
cargo build --release

# Test
cargo test

# Check without building
cargo check
```

### Project Structure

```
my_project/
├── Cargo.toml      # Project manifest
├── Cargo.lock      # Dependency lock file
├── src/
│   ├── main.rs     # Binary entry point
│   └── lib.rs      # Library entry point
└── tests/          # Integration tests
```

### Cargo.toml

```toml
[package]
name = "my_project"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = "1.0"
serde_json = "1.0"
tokio = { version = "1.0", features = ["full"] }

[dev-dependencies]
criterion = "0.5"

[features]
default = ["std"]
std = []
```

### Adding Dependencies

```toml
# Simple version
serde = "1.0"

# Specific version
serde = "1.0.193"

# Version range
serde = ">=1.0, <2.0"

# With features
tokio = { version = "1.0", features = ["full"] }

# Optional dependency
optional_dep = { version = "1.0", optional = true }

# Git dependency
my_crate = { git = "https://github.com/user/repo" }

# Local path
my_local_crate = { path = "../my_local_crate" }
```

### Semantic Versioning

```
1.2.3
^ ^ ^
| | |
| | patch (bug fixes)
| minor (new features, backward compatible)
major (breaking changes)

"1.2.3"   = exactly 1.2.3
"^1.2.3"  = >=1.2.3, <2.0.0 (default)
"~1.2.3"  = >=1.2.3, <1.3.0
"*"       = any version
```

### Workspaces

```toml
# Workspace Cargo.toml
[workspace]
members = [
    "crate1",
    "crate2",
]
```

### Common Commands

```bash
# Update dependencies
cargo update

# Add dependency
cargo add serde

# Remove dependency
cargo remove serde

# Show dependency tree
cargo tree

# Clean build artifacts
cargo clean

# Format code
cargo fmt

# Lint code
cargo clippy
```

---

## 💻 Exercises (40 min)

### Exercise 1: Create Project Structure (8 min)
```bash
# TODO: Create a new library project
# TODO: Add main.rs for binary
# TODO: Understand Cargo.toml structure
```

### Exercise 2: Add Dependencies (8 min)
```toml
# TODO: Add serde with derive feature
# TODO: Add serde_json
# TODO: Add chrono for date/time
```

### Exercise 3: Use External Crate (8 min)
```rust
// TODO: Use chrono to get current date/time
// TODO: Format and print the date
```

### Exercise 4: Features and Optional Dependencies (8 min)
```toml
# TODO: Define custom feature
# TODO: Add optional dependency
# TODO: Use feature in code
```

### Exercise 5: Data Processing Dependencies (8 min) 🤖 Data for AI
```toml
# TODO: Add dependencies for data processing:
#   - csv for CSV parsing
#   - serde for serialization
#   - ndarray for numerical arrays (optional)
# TODO: Create example using these crates
```

---

## 🧠 Key Takeaways

1. **Cargo manages everything** - Build, dependencies, tests
2. **Cargo.toml is manifest** - Project configuration
3. **Semantic versioning** - Understand version constraints
4. **Features for flexibility** - Optional functionality
5. **cargo check is fast** - Quick error checking

---

## 📚 Resources

- [The Cargo Book](https://doc.rust-lang.org/cargo/)
- [crates.io](https://crates.io/) - Package registry
- [Semantic Versioning](https://semver.org/)

---

## ✅ Quiz

Take the quiz in `quiz.md` to test your understanding!

---

## 🚀 Next Steps

Tomorrow: Performance Optimization - Learn techniques to make your Rust code faster.
