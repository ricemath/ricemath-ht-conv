#!/usr/bin/env bash
# Build the WebAssembly module and put it, with the licence files, into the npm package folder
# wasm/js/. The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
cp target/wasm32-unknown-unknown/release/ricemath_ht_conv_wasm.wasm wasm/js/htconv.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
