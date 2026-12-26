#!/bin/sh
# Builds the web page into web/. Needs, once:
#   rustup target add wasm32-unknown-unknown
#   cargo install wasm-bindgen-cli --version 0.2.131
set -e
cd "$(dirname "$0")"
./tools/bundle-source.sh
cargo build --release -p sim-app --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/release/sim-app.wasm --out-dir web/pkg --target web --no-typescript
