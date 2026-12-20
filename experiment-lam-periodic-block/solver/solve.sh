#!/bin/sh
# Solver CLI theo quy ước repo:  solver/solve.sh input.json output.json
# Mặc định = E18 (solver/py/sparrow_block5.py), ngân sách 105 s (đổi bằng BUDGET=..).
# Cần chạy trước: solver/setup_sparrow.sh  và  cargo build --release --manifest-path solver/Cargo.toml
D=$(cd "$(dirname "$0")" && pwd)
exec python3 -I "$D/py/${SCRIPT:-sparrow_block5.py}" "$1" "$2" \
  --sparrow "${SPARROW_BIN:-$D/third_party/sparrow/target/release/sparrow}" \
  --checker "${NESTING_BIN:-$D/target/release/nesting}" --budget "${BUDGET:-105}"
