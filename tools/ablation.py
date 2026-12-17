#!/usr/bin/env python3
"""Bật/tắt từng hướng cải thiện của block_solver trên cùng tập test, cùng thời gian, chấm bằng checker.

    python3 tools/ablation.py --manifest tune --effort 0.5 --out experiments/P003/ablation.json  "day_du=" "khong_xoay_min=rot=0" ...
Mỗi cấu hình: ten=khoa=gia_tri,khoa=gia_tri. Chạy lần lượt (solver tự dùng hết CPU), đan xen cấu hình theo từng test.
"""
import argparse
import json
import os
import re
import subprocess
import tempfile
import time

import benchlib as bl
import upper_bound


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("configs", nargs="+")
    ap.add_argument("--manifest", default="tune")
    ap.add_argument("--solver", default="solver/block_solver")
    ap.add_argument("--effort", default="0.5")
    ap.add_argument("--seeds", default="1")
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    tests = [t["path"] for t in bl.load_manifest(os.path.join(bl.BENCH_DIR, "manifests", a.manifest + ".json"))]
    res = bl.load_json(a.out) if os.path.exists(a.out) else {}
    tmp = os.path.join(tempfile.mkdtemp(), "o.json")
    for t in tests:
        for seed in a.seeds.split(","):
            for c in a.configs:
                name, _, sets = c.partition("=")
                key = "%s|%s" % (t, seed)
                if key in res.get(name, {}):
                    continue
                cmd = [a.solver, t, tmp, "--effort", a.effort, "--seed", seed, "--set", "log=1"]
                for kv in filter(None, sets.split(",")):
                    cmd += ["--set", kv]
                t0 = time.time()
                err = subprocess.run(cmd, capture_output=True, text=True, cwd=bl.ROOT).stderr
                el = time.time() - t0
                r = bl.checker.check_solution(bl.load_json(os.path.join(bl.ROOT, t)), bl.load_json(tmp))
                dens = [float(x) for x in re.findall(r"mat do=([\d.]+)", err)]
                how = re.search(r"how=(.*) n_ub", err)
                res.setdefault(name, {})[key] = {
                    "n": r["n"] if r["valid"] else 0, "valid": r["valid"], "n_max": upper_bound.n_max(t)[0], "time": round(el, 1),
                    "block_density": max(dens, default=None), "how": how and how[1], "t_best": float(re.search(r"t_best=([\d.]+)", err)[1]),
                    "brick": re.findall(r"BRICK.*", err), "events": re.findall(r"\[([\d.]+)s\] n=(\d+)  (.*)", err)}
                os.makedirs(os.path.dirname(a.out) or ".", exist_ok=True)
                json.dump(res, open(a.out, "w"), indent=1, ensure_ascii=False)
        print(t[-15:-5], {n: [v["n"] for k, v in d.items() if k.startswith(t)] for n, d in res.items()}, flush=True)
    for n, d in res.items():
        print("%-18s tong n=%d  hop le %d/%d" % (n, sum(v["n"] for v in d.values()), sum(v["valid"] for v in d.values()), len(d)))


if __name__ == "__main__":
    main()
