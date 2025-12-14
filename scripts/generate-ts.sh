#!/bin/bash
# Generate TypeScript code from Protocol Buffers

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(dirname "$SCRIPT_DIR")"
PROTO_DIR="$ROOT_DIR/proto"

echo "📘 Generating TypeScript code..."

# Check which TypeScript project to generate for
if [ -d "$ROOT_DIR/typescript-hono" ]; then
    OUT_DIR="$ROOT_DIR/typescript-hono/src/proto"
elif [ -d "$ROOT_DIR/typescript-next" ]; then
    OUT_DIR="$ROOT_DIR/typescript-next/src/proto"
else
    echo "❌ No TypeScript project found"
    exit 1
fi

# Create output directory
mkdir -p "$OUT_DIR"

# Check if protoc is installed
if ! command -v protoc &> /dev/null; then
    echo "❌ protoc not found. Please install protobuf-compiler."
    exit 1
fi

# Check if npx is available
if ! command -v npx &> /dev/null; then
    echo "❌ npx not found. Please install Node.js."
    exit 1
fi

# Install ts-proto if needed and generate
echo "📦 Using @bufbuild/protoc-gen-es for code generation..."

cat << 'EOF'
For TypeScript, add to your package.json:

{
  "devDependencies": {
    "@bufbuild/buf": "^1.28.1",
    "@bufbuild/protoc-gen-es": "^1.6.0"
  },
  "dependencies": {
    "@bufbuild/protobuf": "^1.6.0"
  }
}

Then run:
npx buf generate

With buf.gen.yaml:
version: v1
plugins:
  - plugin: es
    out: src/proto
    opt: target=ts
EOF

echo "✅ See instructions above for TypeScript code generation"
