#!/bin/bash
# Generate Rust code from Protocol Buffers

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
PROTO_DIR="$ROOT_DIR/proto"
OUT_DIR="$ROOT_DIR/rust-axum/src/proto"

echo "🦀 Generating Rust code..."

# Create output directory
mkdir -p "$OUT_DIR"

# Check if protoc is installed
if ! command -v protoc &> /dev/null; then
    echo "❌ protoc not found. Please install protobuf-compiler."
    exit 1
fi

# Note: Rust typically uses prost-build in build.rs
# This script is for reference; actual generation happens via Cargo build
cat << 'EOF'
For Rust with prost, add to your Cargo.toml:

[dependencies]
prost = "0.12"
prost-types = "0.12"

[build-dependencies]
prost-build = "0.12"

And create build.rs:

fn main() {
    prost_build::compile_protos(
        &["../proto/xq/activity.proto", "../proto/xq/actor.proto", "../proto/xq/object.proto"],
        &["../proto"],
    ).unwrap();
}
EOF

echo "✅ See instructions above for Rust code generation"
