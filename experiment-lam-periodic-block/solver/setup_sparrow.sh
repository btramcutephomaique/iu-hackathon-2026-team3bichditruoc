#!/bin/sh
# Tải sparrow (MIT) đúng commit, áp bản vá khối tuần hoàn, build. Kết quả: solver/third_party/sparrow/target/release/sparrow
set -e
D=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$D/third_party"
if [ ! -d "$D/third_party/sparrow" ]; then
  git clone https://github.com/JeroenGar/sparrow "$D/third_party/sparrow"
fi
cd "$D/third_party/sparrow"
git checkout -q 6186a79ecc33ba74a4b559b74eb68910c830e073
git apply --check "$D/patches/sparrow-0.3.0-6186a79-periodic.patch" 2>/dev/null && git apply "$D/patches/sparrow-0.3.0-6186a79-periodic.patch" || echo "patch da ap (hoac khong ap duoc) - kiem tra git status"
cargo build --release --features=only_final_svg
echo "OK: $D/third_party/sparrow/target/release/sparrow"
