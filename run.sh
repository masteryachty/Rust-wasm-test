#!/bin/bash

# Rust WASM On-the-Fly Compiler Demo - Startup Script

set -e

echo "========================================"
echo "Rust WASM On-the-Fly Compiler Demo"
echo "========================================"
echo ""

# Check if wasm-pack is installed
if ! command -v wasm-pack &> /dev/null; then
    echo "ERROR: wasm-pack is not installed"
    echo "Please install it with: cargo install wasm-pack"
    exit 1
fi

echo "✓ wasm-pack is installed"
echo ""

# Navigate to backend directory
cd backend

# Build the backend if needed
if [ ! -f "target/release/wasm-compiler-backend" ]; then
    echo "Building backend server..."
    cargo build --release
    echo "✓ Backend built successfully"
    echo ""
fi

# Start the server
echo "Starting server on http://localhost:8080"
echo ""
echo "Press Ctrl+C to stop the server"
echo "========================================"
echo ""

./target/release/wasm-compiler-backend
