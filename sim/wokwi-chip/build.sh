#!/usr/bin/env sh
# Builds the chip and places it next to rfm12b.chip.json, as Wokwi expects.
set -eu
cd "$(dirname "$0")"
cargo build --release
cp target/wasm32-unknown-unknown/release/rfm12b_wokwi_chip.wasm rfm12b.chip.wasm
