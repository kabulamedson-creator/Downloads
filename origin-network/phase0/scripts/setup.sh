#!/bin/bash
# origin-network/phase0/scripts/setup.sh
# Environment setup script for Phase 0 development.

set -e

echo "Setting up Origin Network Phase 0 development environment..."

# 1. Verify Rust toolchain
if ! command -v cargo &> /dev/null; then
    echo "Error: Rust/Cargo not found. Please install Rust: https://rustup.rs/"
    exit 1
fi

# 2. Verify Node.js and NPM
if ! command -v npm &> /dev/null; then
    echo "Error: Node.js/NPM not found. Please install Node.js: https://nodejs.org/"
    exit 1
fi

# 3. Install Rust targets
echo "Installing Rust targets..."
rustup target add wasm32-unknown-unknown

# 4. Initialize TypeScript bindings
echo "Initializing TypeScript bindings..."
cd bindings/ts
npm ci

echo "Setup complete. You can now run ./scripts/build-all.sh"
