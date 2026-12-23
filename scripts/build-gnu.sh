#!/usr/bin/env bash
# Offline, locked Windows x64 cross-build. Run after cargo fetch --locked.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo_dir="$(cd "${CARGO_HOME:-$HOME/.cargo}" && pwd -P)"
# Rust diagnostics otherwise include the build machine's absolute Cargo cache path.
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$cargo_dir=/cargo"
cargo build --offline --locked --target x86_64-pc-windows-gnu --release
