#!/usr/bin/env python3
"""Chay solver cho 1 bo test, luu gon vao thu muc rieng out/runs/<ten_bo>/
gom ca input.json va output.json de nap thang len SVG viewer cua BTC.

Cach dung:
    python3 tools/run_case.py dataset/official/train/set_000015.json
    python3 tools/run_case.py dataset/official/train/set_000015.json --effort 0.1 --seed 1
    python3 tools/run_case.py dataset/official/train/set_000015.json --svg
"""
import argparse
import os
import shlex
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def main():
    ap = argparse.ArgumentParser(description="Chay 1 bo test va luu vao out/runs/<ten_bo>/")
    ap.add_argument("input", help="Duong dan file input.json (vd dataset/official/train/set_000015.json)")
    ap.add_argument("--solver", default="./solver/block_solver", help="Lenh solver (mac dinh ./solver/block_solver)")
    ap.add_argument("--effort", type=float, default=1.0, help="He so thoi gian (mac dinh 1.0 = khoang 100 s nhu nop bai; 0.1 = chay thu khoang 10 s)")
    ap.add_argument("--seed", type=int, default=1, help="Seed (mac dinh 1)")
    ap.add_argument("--deadline-s", type=float, default=100.0, help="Han thoi gian solver (giay)")
    ap.add_argument("--svg", action="store_true", help="Ve them layout.svg trong cung thu muc")
    args = ap.parse_args()

    in_path = os.path.abspath(args.input)
    if not os.path.exists(in_path):
        sys.exit(f"Khong tim thay file input: {args.input}")

    name = os.path.splitext(os.path.basename(in_path))[0]
    case_dir = os.path.join(ROOT, "out", "runs", name)
    os.makedirs(case_dir, exist_ok=True)

    dst_in = os.path.join(case_dir, "input.json")
    dst_out = os.path.join(case_dir, "output.json")
    shutil.copyfile(in_path, dst_in)

    cmd = shlex.split(args.solver) + [
        dst_in, dst_out,
        "--effort", f"{args.effort:g}",
        "--seed", str(args.seed),
        "--deadline-s", f"{args.deadline_s:g}",
    ]
    print(f"Running: {' '.join(cmd)}")
    proc = subprocess.run(cmd, cwd=ROOT)
    if proc.returncode != 0:
        sys.exit(proc.returncode)

    print("\n--- Checker (--strict) ---")
    chk = subprocess.run(
        [sys.executable, os.path.join(ROOT, "checker", "checker.py"), dst_in, dst_out, "--strict"],
        cwd=ROOT,
    )

    if args.svg:
        svg_path = os.path.join(case_dir, "layout.svg")
        subprocess.run(
            [sys.executable, os.path.join(ROOT, "tools", "plot_layout.py"), dst_in, dst_out, svg_path, "--title", name],
            cwd=ROOT,
        )
        print(f"SVG         : {os.path.relpath(svg_path, ROOT)}")

    print(f"\nThu muc ket qua (nap len https://it-hackathon-2026.vercel.app/):")
    print(f"  {os.path.relpath(case_dir, ROOT)}/")
    print(f"    ├── input.json")
    print(f"    └── output.json")
    sys.exit(chk.returncode)


if __name__ == "__main__":
    main()
