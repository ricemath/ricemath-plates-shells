#!/usr/bin/env bash
# Build the npm package files of wasm/js/: the WebAssembly module and the licence files.
# The copied files are git-ignored; a built .wasm is never committed.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"
cargo build --locked --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml
target="${CARGO_TARGET_DIR:-$root/target}"
cp "$target/wasm32-unknown-unknown/release/ricemath_plates_shells_wasm.wasm" wasm/js/plates-shells.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/plates-shells.wasm and the licence files are ready"
