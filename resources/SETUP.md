# Setup Guide - 30 Days of Rust for Data and AI

## Prerequisites
- Computer with Windows, macOS, or Linux
- 5GB free disk space
- Internet connection

## Step 1: Install Rust

### All Platforms (Recommended)
```bash
# Install rustup (Rust installer)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow prompts, choose default installation
```

### Windows Alternative
Download from [rust-lang.org](https://www.rust-lang.org/tools/install)

### Verify Installation
```bash
rustc --version  # Should show 1.75+
cargo --version  # Cargo is Rust's package manager
```

## Step 2: Install VS Code (Recommended)

1. Download from [code.visualstudio.com](https://code.visualstudio.com/)
2. Install extensions:
   - rust-analyzer (essential)
   - CodeLLDB (debugging)
   - crates (dependency management)

### Alternative IDEs
- IntelliJ IDEA with Rust plugin
- Any text editor + terminal

## Step 3: Verify Setup

```bash
# Navigate to bootcamp folder
cd 30-days-rust-data-ai

# Run test
cargo run --manifest-path resources/test_setup/Cargo.toml
```

Should output:
```
✅ Rust version: 1.75.x
✅ Cargo working
✅ All set! Ready to start Day 1
```

## Folder Structure

```
30-days-rust-data-ai/
├── README.md
├── CURRICULUM.md
├── resources/
│   ├── SETUP.md (this file)
│   ├── cheatsheet.md
│   └── test_setup/
└── days/
    ├── day-01/
    │   ├── README.md
    │   ├── Cargo.toml
    │   ├── src/
    │   │   ├── main.rs (exercise)
    │   │   └── solution.rs
    │   └── quiz.md
    └── ...
```

## Daily Workflow

1. **Read** `days/day-XX/README.md` (15 min)
2. **Code** `days/day-XX/src/main.rs` (40 min)
3. **Check** `days/day-XX/src/solution.rs` if stuck
4. **Quiz** `days/day-XX/quiz.md` (5 min)

## Cargo Basics

```bash
# Create new project
cargo new project_name

# Build project
cargo build

# Run project
cargo run

# Check code without building
cargo check

# Run tests
cargo test
```

## Troubleshooting

### Rust not found after install
- Restart terminal
- Check PATH: `echo $PATH` should include `.cargo/bin`

### Cargo build fails
```bash
cargo clean
cargo build
```

### rust-analyzer not working
- Restart VS Code
- Run: `cargo check` in terminal

## Getting Help

- Check `resources/cheatsheet.md`
- Rust documentation: [doc.rust-lang.org](https://doc.rust-lang.org/)
- Rust by Example: [doc.rust-lang.org/rust-by-example](https://doc.rust-lang.org/rust-by-example/)

## Ready to Start?

Once setup is complete, go to `days/day-01/` and begin!
