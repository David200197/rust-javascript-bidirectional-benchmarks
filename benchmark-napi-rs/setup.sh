#!/bin/bash

# ============================================================================
# Setup script for benchmark-napi-rs
# ============================================================================

set -e

echo ""
echo "╔══════════════════════════════════════════════════════════════════╗"
echo "║            Setup: benchmark-napi-rs (JS → Rust)                  ║"
echo "╚══════════════════════════════════════════════════════════════════╝"
echo ""

# Check Rust
if ! command -v rustc &> /dev/null; then
    echo "❌ Rust is not installed"
    echo "   Install it with: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi
echo "✅ Rust: $(rustc --version)"

# Check Node.js
if ! command -v node &> /dev/null; then
    echo "❌ Node.js is not installed"
    exit 1
fi
echo "✅ Node.js: $(node --version)"

# Check npm
if ! command -v npm &> /dev/null; then
    echo "❌ npm is not installed"
    exit 1
fi
echo "✅ npm: $(npm --version)"

# Install @napi-rs/cli globally if it doesn't exist
if ! command -v napi &> /dev/null; then
    echo ""
    echo "📦 Installing @napi-rs/cli..."
    npm install -g @napi-rs/cli
fi
echo "✅ napi-rs CLI installed"

# Install main project dependencies
echo ""
echo "📦 Installing project dependencies..."
npm install

# Install and compile the native addon
echo ""
echo "🔨 Compiling native Rust addon..."
cd native
npm install
npm run build
cd ..

echo ""
echo "╔══════════════════════════════════════════════════════════════════╗"
echo "║                    ✅ Setup completed!                           ║"
echo "╚══════════════════════════════════════════════════════════════════╝"
echo ""
echo "   Run the benchmarks with:"
echo "   npm run benchmark        # Full benchmark"
echo "   npm run benchmark:quick  # Quick benchmark"
echo "   npm run test             # Verify it works"
echo ""
