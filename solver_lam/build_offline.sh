#!/bin/sh
# Build sparrow (patched, MIT) and the nesting checker with NO network: every dependency is taken from the
# `vendor/` directories (see .cargo/config.toml in each crate). Needs only Rust (cargo) >= 1.90.
set -e
D=$(cd "$(dirname "$0")" && pwd)
cd "$D/sparrow" && cargo build --release --offline --frozen --features=only_final_svg
cd "$D/nesting" && cargo build --release --offline --frozen
echo "OK: $D/sparrow/target/release/sparrow  $D/nesting/target/release/nesting"
