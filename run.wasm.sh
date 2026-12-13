#!/bin/sh

# Resolve the directory containing this script
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)

# Change to the wasm directory relative to the script
cd "$SCRIPT_DIR/wasm" || {
    echo "Error: wasm directory not found at $SCRIPT_DIR/wasm"
    exit 1
}

echo "Serving WASM from $(pwd) on http://localhost:8080"
echo "Press Ctrl+C to stop"

#basic-http-server -a 127.0.0.1:8080 wasm
python3 -m http.server 8080 --bind 127.0.0.1