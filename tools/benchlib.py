"""benchlib.py - ham dung chung cho bench.py, tools/make_manifests.py, tools/exp_summary.py.

Chi dung thu vien chuan + checker/checker.py (khong sua checker).
"""
import glob
import json
import math
import os
import random
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BENCH_DIR = os.path.join(ROOT, "bench")
EXP_DIR = os.path.join(ROOT, "experiments")
sys.path.insert(0, os.path.join(ROOT, "checker"))
import checker  # noqa: E402

OFFICIAL_GLOB = os.path.join(ROOT, "dataset", "official", "train", "*.json")
EXTRA_GLOB = os.path.join(ROOT, "dataset", "extra", "*.json")
TILE_GLOB = os.path.join(ROOT, "dataset", "tile_cases", "*.json")

DEFAULT_CONFIG = {
    "time_limit_s": 120,
    "default_jobs": 7,
    "effort": {"smoke": 0.1, "dev": 0.1, "val": 0.3, "hard": 1.0, "holdout": 1.0, "full": 1.0},
    "bootstrap": {"n": 2000, "seed": 2026, "alpha": 0.05},
    "verdict": {"noise_margin": 0.0, "min_wins_if_no_losses": 3},
    "early_stop": {"enabled": True, "min_tests": 12, "n_boot": 400},
    "figure_test": "dataset/official/train/set_000000.json",
}


def rel(path):
    return os.path.relpath(path, ROOT).replace("\\", "/")


def load_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def load_config():
    cfg = json.loads(json.dumps(DEFAULT_CONFIG))
    path = os.path.join(BENCH_DIR, "config.json")
    if os.path.exists(path):
        user = load_json(path)
        for k, v in user.items():
            if isinstance(v, dict) and isinstance(cfg.get(k), dict):
                cfg[k].update(v)
            else:
                cfg[k] = v
    return cfg


# --------------------------------------------------------------------------- tap test
def official_tests():
    return sorted(rel(p) for p in glob.glob(OFFICIAL_GLOB))


def extra_tests():
    return sorted(rel(p) for p in glob.glob(EXTRA_GLOB))


def tile_tests():
    return sorted(rel(p) for p in glob.glob(TILE_GLOB))


def all_tests():
    return official_tests() + extra_tests() + tile_tests()


# --------------------------------------------------------------------------- dac trung
def count_reflex(poly):
    """So dinh lom. Da giac nguoc chieu kim dong ho: re phai = lom."""
    k = 0
    n = len(poly)
    for i in range(n):
        a, b, c = poly[i - 1], poly[i], poly[(i + 1) % n]
        if (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) < -1e-9:
            k += 1
    return k


_FEATURE_CACHE = {}


def features(path):
    """Dac trung 1 test: so manh, so loai, dinh lom, dien tich bo, n_ub (can tren so bo theo dien tich)...

    n_ub = floor(L*W / dien tich 1 bo): khong the xep nhieu bo hon con so nay du xep hoan hao.
    """
    if path in _FEATURE_CACHE:
        return _FEATURE_CACHE[path]
    p = load_json(os.path.join(ROOT, path))
    total = maxv = reflex = circles = 0
    area = biggest = 0.0
    for pc in p["pieces"]:
        q = pc["quantity"]
        total += q
        if "radius" in pc:
            circles += q
            a = math.pi * pc["radius"] ** 2
        else:
            v = pc["vertices"]
            maxv = max(maxv, len(v))
            reflex += count_reflex(v) * q
            a = checker.polygon_area(v)
        area += a * q
        biggest = max(biggest, a)
    sheet = p["L"] * p["W"]
    f = {"pieces": total, "types": len(p["pieces"]), "maxv": maxv, "reflex": reflex,
         "circles": circles, "set_area": area, "sheet": sheet,
         "n_ub": int(sheet / area + 1e-9) if area > 0 else 0,
         "max_piece_frac": biggest / area if area > 0 else 0.0}
    _FEATURE_CACHE[path] = f
    return f


# --------------------------------------------------------------------------- manifest
def load_manifest(path):
    """Tra ve (nhan, danh sach muc {path, weight, tail, group}). Chap nhan manifest cu (danh sach path)."""
    data = load_json(path)
    items = data["tests"] if isinstance(data, dict) else data
    out = []
    for t in items:
        if isinstance(t, str):
            t = {"path": t}
        out.append({"path": t["path"], "weight": float(t.get("weight", 1.0)),
                    "tail": bool(t.get("tail", False)), "group": t.get("group", "")})
    return out


# --------------------------------------------------------------------------- thong ke
def wmean(vals, weights):
    sw = sum(weights)
    return sum(v * w for v, w in zip(vals, weights)) / sw if sw > 0 else 0.0


def bootstrap_ci(deltas, weights, n_boot=2000, seed=2026, alpha=0.05):
    """Khoang tin cay bootstrap (percentile) cua trung binh co trong so cua cac do lech ghep cap."""
    m = len(deltas)
    if m == 0:
        return (0.0, 0.0)
    rng = random.Random(seed)
    means = []
    for _ in range(n_boot):
        idx = [rng.randrange(m) for _ in range(m)]
        sw = sum(weights[i] for i in idx)
        means.append(sum(deltas[i] * weights[i] for i in idx) / sw if sw > 0 else 0.0)
    means.sort()
    lo = means[int((alpha / 2) * (n_boot - 1))]
    hi = means[int((1 - alpha / 2) * (n_boot - 1))]
    return (lo, hi)


def paired_compare(cur_tests, base_tests, boot):
    """So ghep cap theo diem n/n_ub tren cac test co o ca hai. Tra ve dict thong ke."""
    common = [t for t in cur_tests if t in base_tests]
    deltas, weights, wins, losses, ties = [], [], [], [], []
    for t in common:
        c, b = cur_tests[t], base_tests[t]
        d = c["score"] - b["score"]
        deltas.append(d)
        weights.append(c.get("weight", 1.0))
        if c["n"] > b["n"]:
            wins.append(t)
        elif c["n"] < b["n"]:
            losses.append(t)
        else:
            ties.append(t)
    lo, hi = bootstrap_ci(deltas, weights, boot["n"], boot["seed"], boot["alpha"])
    new_bad = [t for t in common if cur_tests[t]["status"] != "ok" and base_tests[t]["status"] == "ok"]
    return {"n_common": len(common), "wins": len(wins), "ties": len(ties), "losses": len(losses),
            "mean_delta": wmean(deltas, weights) if deltas else 0.0, "ci_low": lo, "ci_high": hi,
            "new_bad": new_bad, "win_tests": wins, "loss_tests": losses,
            "delta_by_test": {t: d for t, d in zip(common, deltas)}}


def git_info():
    def run(args):
        try:
            return subprocess.run(["git"] + args, cwd=ROOT, capture_output=True, text=True, timeout=10).stdout.strip()
        except Exception:
            return ""
    return {"commit": run(["rev-parse", "--short", "HEAD"]) or None,
            "dirty": bool(run(["status", "--porcelain"]))}
