#!/usr/bin/env sh
# Compile le moteur en WebAssembly et assemble dist/index.html.
set -e
cd "$(dirname "$0")"
cargo build --release --lib --target wasm32-unknown-unknown
python3 tools/page.py target/wasm32-unknown-unknown/release/vrd_issimo.wasm
