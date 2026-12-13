# Add the WASM target
rustup target add wasm32-unknown-unknown

version = $(cargo metadata --format-version 1 | jq --raw-output '.packages[] | select(.name=="wasm-bindgen") | .version')
cargo install -f wasm-bindgen-cli --version $version
cargo install -f wasm-opt --version 0.133.0
