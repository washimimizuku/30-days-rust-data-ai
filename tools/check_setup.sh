#!/bin/bash
# Check Rust development environment setup

echo "🦀 Checking Rust Setup..."
echo ""

# Check rustc
if command -v rustc &> /dev/null; then
    echo "✅ rustc installed: $(rustc --version)"
else
    echo "❌ rustc not found. Install Rust from https://rustup.rs"
    exit 1
fi

# Check cargo
if command -v cargo &> /dev/null; then
    echo "✅ cargo installed: $(cargo --version)"
else
    echo "❌ cargo not found"
    exit 1
fi

# Check rustfmt
if command -v rustfmt &> /dev/null; then
    echo "✅ rustfmt installed: $(rustfmt --version)"
else
    echo "⚠️  rustfmt not found. Install with: rustup component add rustfmt"
fi

# Check clippy
if command -v cargo-clippy &> /dev/null; then
    echo "✅ clippy installed"
else
    echo "⚠️  clippy not found. Install with: rustup component add clippy"
fi

# Check rust-analyzer
if command -v rust-analyzer &> /dev/null; then
    echo "✅ rust-analyzer installed"
else
    echo "⚠️  rust-analyzer not found. Install from VS Code extensions"
fi

echo ""
echo "🎉 Setup check complete!"
echo ""
echo "Next steps:"
echo "1. cd days/day-01-setup-cargo-hello-world"
echo "2. cargo run"
