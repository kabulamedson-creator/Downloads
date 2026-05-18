#!/bin/bash
# origin-network/phase0/ci/validate-reproducibility.sh
# Standalone script to verify build reproducibility for the Rust SDK.

set -e

BUILD_DIR_1="/tmp/origin_build_1"
BUILD_DIR_2="/tmp/origin_build_2"
ARTIFACT_PATTERN="target/release/libpoo_core*"

echo "Checking reproducibility for: $ARTIFACT_PATTERN"

# First build
echo "Running build 1..."
cargo build --release --workspace
mkdir -p $BUILD_DIR_1
find target/release -name "libpoo_core*" -exec cp {} $BUILD_DIR_1/ \;

# Clean
echo "Cleaning workspace..."
cargo clean

# Second build
echo "Running build 2..."
cargo build --release --workspace
mkdir -p $BUILD_DIR_2
find target/release -name "libpoo_core*" -exec cp {} $BUILD_DIR_2/ \;

# Compare
echo "Comparing artifacts..."
if diff -r $BUILD_DIR_1 $BUILD_DIR_2; then
    echo "SUCCESS: Builds are identical."
else
    echo "FAILURE: Build artifacts differ!"
    exit 1
fi
