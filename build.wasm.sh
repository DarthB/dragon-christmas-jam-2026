#!/bin/sh

# Usage:
#   ./build-wasm.sh          → debug (default)
#   ./build-wasm.sh release  → release
#   ./build-wasm.sh debug    → debug

MODE="${1:-debug}"

case "$MODE" in
    release)
        PROFILE="wasm-release"
        ;;
    debug)
        PROFILE="debug"
        ;;
    *)
        echo "Unknown mode: $MODE (use 'debug' or 'release')"
        exit 1
        ;;
esac

echo "Building WASM in $PROFILE mode..."

cargo build --profile $PROFILE --target wasm32-unknown-unknown

wasm-bindgen --no-typescript --out-name Dragon_Call_Of_The_Shadows --out-dir wasm --target web \
    "target/wasm32-unknown-unknown/$PROFILE/Dragon_Call_Of_The_Shadows.wasm"
echo "Running wasm-opt"
wasm-opt -Oz --strip-debug --enable-simd -o wasm/Dragon_Call_Of_The_Shadows_bg.wasm wasm/Dragon_Call_Of_The_Shadows_bg.wasm
echo "Done optimizing"

cp -r assets wasm/ || true
# Create empty .meta files so Bevy does not request them (and log 404s)
if [ -d wasm/assets ]; then
    find wasm/assets -type f ! -name '*.meta' -exec sh -c 'touch "$1.meta"' _ {} \;
fi

echo "Done. Output is in ./wasm"