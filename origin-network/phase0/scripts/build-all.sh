#!/bin/bash
# origin-network/phase0/scripts/build-all.sh
# Consolidated build script for Rust and TypeScript components.

set -e

echo "Building all Origin Network components..."

# 1. Build Rust workspace
echo "Building Rust crates..."
cargo build --release --workspace

# 2. Build TypeScript bindings
echo "Building TypeScript bindings..."
cd bindings/ts
npm run build

echo "All components built successfully."
