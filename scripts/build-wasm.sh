#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
rustup target add wasm32-unknown-unknown
cargo build -p kernel --release --target wasm32-unknown-unknown --lib
echo "target/wasm32-unknown-unknown/release/kernel.wasm"
