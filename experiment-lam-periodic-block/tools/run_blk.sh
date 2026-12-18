#!/bin/sh
# Chạy một wrapper trên cả manifest, mỗi file 1 dòng JSON trong <out_dir>/results.jsonl (bỏ qua file đã có).
# usage (từ gốc repo): tools/run_blk.sh solver/py/<script.py> <list.txt> <out_dir> <budget_s> [extra args...]
# env: SPARROW_BIN, NESTING_BIN (mặc định: bản build trong solver/)
SC=$1; LIST=$2; OUT=$3; BUD=$4; shift 4
ROOT=$(cd "$(dirname "$0")/.." && pwd)
SPB=${SPARROW_BIN:-$ROOT/solver/third_party/sparrow/target/release/sparrow}; NB=${NESTING_BIN:-$ROOT/solver/target/release/nesting}
mkdir -p "$OUT"
grep -v '^#' "$LIST" | while read f; do
  s=$(basename "$f" .json)
  grep -q "\"$s.json\"" "$OUT/results.jsonl" 2>/dev/null && continue
  python3 -I "$SC" "$f" "$OUT/$s.json" --sparrow "$SPB" --checker "$NB" --budget "$BUD" "$@" >> "$OUT/results.jsonl"
done
