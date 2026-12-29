#!/bin/sh
# Builds the web page into web/. Needs, once:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.131
set -e
cd "$(dirname "$0")"
./tools/bundle-source.sh
# Vector and bulk-memory instructions, which every current browser has.
CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS="-C target-feature=+simd128,+nontrapping-fptoint,+bulk-memory" \
  cargo build --release -p sim-app --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/sim-app.wasm --out-dir web/pkg --target web --no-typescript
# For the loading bar: the size is of the file as unpacked, which the server's
# own figure for a compressed download is not.
printf '{"version":"%s","bytes":%s}\n' "$(cat llm/VERSION.txt)" "$(wc -c < web/pkg/sim-app_bg.wasm)" > web/pkg/build.json
