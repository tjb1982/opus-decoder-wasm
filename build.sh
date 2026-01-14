#!/bin/bash
set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "Building opus-decoder-wasm..."
echo "Using unopus (pure Rust libopus) - no native toolchain required!"

# Check for wasm-pack
if ! command -v wasm-pack &> /dev/null; then
    echo "Error: wasm-pack is required but not installed."
    echo "Install with: cargo install wasm-pack"
    exit 1
fi

# Build WASM module with wasm-pack
# No emscripten or native toolchain required - unopus is pure Rust!
echo "Building WASM module..."
wasm-pack build --target web --out-dir pkg --release

# Remove the .gitignore that wasm-pack creates (it ignores everything,
# which prevents npm from including the pkg/ folder when publishing)
rm -f pkg/.gitignore

echo ""
echo "Build complete!"
echo ""
echo "Output files:"
ls -la pkg/
echo ""
echo "WASM size: $(wc -c < pkg/opus_decoder_wasm_bg.wasm) bytes"

# Verify no env imports (should be none with unopus)
if grep -q "from 'env'" pkg/opus_decoder_wasm.js 2>/dev/null; then
    echo "Warning: Found 'env' imports in generated JS. This shouldn't happen with unopus."
    grep "from 'env'" pkg/opus_decoder_wasm.js
else
    echo "✓ No 'env' imports found - WASM is self-contained!"
fi
