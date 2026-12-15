#!/usr/bin/env python3
"""make_manifests.py - sinh cac tang test co dinh (seed 2026) vao bench/manifests/.

    python tools/make_manifests.py

Cach chon (xem docs/PROTOCOL.md muc 4):
  - Moi test official co vector dac trung chuan hoa: log(n_ub), so manh, log(1+dinh lom), ti le manh lon nhat, so loai.
  - holdout (100) : k-medoids tren ca 1000 file, giu lai, KHONG dung de chon y tuong.
  - dev (40)      : <= 10 test "duoi" ep vao (max/min cua tung dac trung) + k-medoids tren phan con lai.
  - val (100)     : k-medoids tren phan con lai (khong giao dev/holdout).
  - hard          : official nang (ngoai holdout) + 45 extra + 20 tile_cases, moi muc co nhom (group).
  - smoke (8)     : 2 medoid lon nhat + 2 duoi cua dev + 4 ca dac biet (tron, 256 dinh, 1 loai x 40, tile hoan hao).
  Moi muc medoid co `weight` = so file official no dai dien (de uoc luong chung van phan anh phan phoi that).
"""
import json
import math
import os
import random
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import benchlib as bl  # noqa: E402

SEED = 2026
FEATS = ("log_n_ub", "pieces", "log_reflex", "max_piece_frac", "types")


def vec(path):
    f = bl.features(path)
    return [math.log(max(1, f["n_ub"])), f["pieces"], math.log1p(f["reflex"]), f["max_piece_frac"], f["types"]]


def k_medoids(X, idx, k, iters=60):
    """PAM don gian, xac dinh: khoi tao 'xa nhat truoc', roi lap gan-cum / chon medoid. Tra ve [(chi so, kich thuoc cum)]."""
    P = X[idx]
    D = np.sqrt(((P[:, None, :] - P[None, :, :]) ** 2).sum(-1))
    med = [int(np.argmin(D.sum(1)))]
    while len(med) < k:
        med.append(int(np.argmax(D[:, med].min(1))))
    for _ in range(iters):
        lab = D[:, med].argmin(1)
        new = []
        for c in range(k):
            members = np.where(lab == c)[0]
            if len(members) == 0:
                new.append(med[c])
                continue
            new.append(int(members[np.argmin(D[np.ix_(members, members)].sum(1))]))
        if new == med:
            break
        med = new
    lab = D[:, med].argmin(1)
    return [(idx[m], int((lab == c).sum())) for c, m in enumerate(med)]


def coverage(X, tier_idx, pool_idx):
    """Khoang cach TB tu moi file trong pool toi file gan nhat cua tang (cang nho cang phu tot)."""
    P, T = X[pool_idx], X[tier_idx]
    return float(np.sqrt(((P[:, None, :] - T[None, :, :]) ** 2).sum(-1)).min(1).mean())


def family(path):
    name = os.path.splitext(os.path.basename(path))[0]
    parts = name.split("_")  # extra_000_circles_only_0 -> circles_only
    return "_".join(parts[2:-1])


def main():
    official = bl.official_tests()
    raw = np.array([vec(p) for p in official], dtype=float)
    X = (raw - raw.mean(0)) / np.where(raw.std(0) > 0, raw.std(0), 1.0)
    pos = {p: i for i, p in enumerate(official)}
    all_idx = list(range(len(official)))

    holdout = k_medoids(X, all_idx, 100)
    hold_set = {i for i, _ in holdout}
    rest = [i for i in all_idx if i not in hold_set]

    tails = []  # (chi so, ly do)
    for j, name in enumerate(FEATS):
        col = raw[rest, j]
        for tag, i in (("max", rest[int(np.argmax(col))]), ("min", rest[int(np.argmin(col))])):
            if i not in [t for t, _ in tails]:
                tails.append((i, "%s %s" % (tag, name)))
    tail_set = {i for i, _ in tails}
    mid_pool = [i for i in rest if i not in tail_set]
    dev_med = k_medoids(X, mid_pool, 40 - len(tails))
    dev = [(i, 1.0, True, r) for i, r in tails] + [(i, float(w), False, "") for i, w in dev_med]
    dev_set = {i for i, *_ in dev}

    val_pool = [i for i in rest if i not in dev_set]
    val = [(i, float(w), False, "") for i, w in k_medoids(X, val_pool, 100)]

    # hard (official): nang theo 3 tieu chi, ngoai holdout
    f = {i: bl.features(official[i]) for i in rest}
    hard_off, seen = [], set()

    def add_top(key, count, group, reverse):
        for i in sorted(rest, key=lambda i: key(i), reverse=reverse):
            if len([1 for g, _ in hard_off if g == group]) >= count:
                break
            if i not in seen:
                seen.add(i)
                hard_off.append((group, i))
    add_top(lambda i: f[i]["pieces"] * f[i]["reflex"], 8, "official:nhieu_manh_lom", True)
    add_top(lambda i: f[i]["n_ub"], 4, "official:bo_to", False)
    add_top(lambda i: f[i]["max_piece_frac"], 4, "official:manh_khong_lo", True)
    hard = [{"path": official[i], "weight": 1.0, "group": g} for g, i in hard_off]
    hard += [{"path": p, "weight": 1.0, "group": "extra:" + family(p)} for p in bl.extra_tests()]
    hard += [{"path": p, "weight": 1.0, "group": "tile:" + family(p)} for p in bl.tile_tests()]

    # smoke
    def find(prefix):
        return next(p for p in bl.extra_tests() + bl.tile_tests() if os.path.basename(p).startswith(prefix))
    dev_sorted = sorted([d for d in dev if not d[2]], key=lambda d: -d[1])
    smoke_idx = [d[0] for d in dev_sorted[:2]] + [d[0] for d in dev if d[2]][:2]
    smoke = [{"path": official[i], "weight": 1.0} for i in smoke_idx]
    specials = [p for p in bl.extra_tests() if family(p) in ("circles_only", "many_vertices", "one_type_40")]
    chosen, fams = [], set()
    for p in specials:
        if family(p) not in fams:
            fams.add(family(p))
            chosen.append(p)
    chosen.append(find("tile_016_perfect"))
    smoke += [{"path": p, "weight": 1.0} for p in chosen]

    def entry(i, w, tail, reason):
        e = {"path": official[i], "weight": w}
        if tail:
            e["tail"] = True
            e["group"] = "duoi:" + reason
        return e

    out_dir = os.path.join(bl.BENCH_DIR, "manifests")
    os.makedirs(out_dir, exist_ok=True)
    tiers = {
        "smoke": ("Cong kiem tra nhanh moi thi nghiem: khong crash, hop le. 8 test.", smoke),
        "dev": ("Tang QUYET DINH moi thi nghiem. 10 test duoi (tail) + 30 medoid; weight = so file official medoid dai dien.",
                [entry(i, w, t, r) for i, w, t, r in dev]),
        "val": ("Xac nhan truoc khi merge. 100 medoid, khong giao dev/holdout; weight = kich thuoc cum.",
                [entry(i, w, t, r) for i, w, t, r in val]),
        "hard": ("Cong kiem tra do ben/gio: official nang + 45 extra + 20 tile_cases. Khong so diem de chon y tuong.", hard),
        "holdout": ("GIU LAI. 100 medoid tren 1000 file. Chi chay o cuoi phien, KHONG dung de chon y tuong.",
                    [entry(i, float(w), False, "") for i, w in holdout]),
    }
    for name, (note, tests) in tiers.items():
        with open(os.path.join(out_dir, name + ".json"), "w", encoding="utf-8") as fh:
            json.dump({"note": note, "seed": SEED, "tests": tests}, fh, indent=1, ensure_ascii=False)

    # bao cao
    def q(vals):
        v = sorted(vals)
        n = len(v)
        return " ".join("%8.3f" % v[int(p * (n - 1))] for p in (0, .1, .25, .5, .75, .9, 1))
    lines = ["Bao cao tang test (seed %d). Phan vi: min p10 p25 p50 p75 p90 max. 'goc' = 1000 file official." % SEED, ""]
    cols = {"n_ub": lambda p: bl.features(p)["n_ub"], "pieces": lambda p: bl.features(p)["pieces"],
            "reflex": lambda p: bl.features(p)["reflex"], "max_piece_frac": lambda p: bl.features(p)["max_piece_frac"]}
    for name in ("dev", "val", "holdout", "hard", "smoke"):
        tests = [t["path"] for t in json.load(open(os.path.join(out_dir, name + ".json"), encoding="utf-8"))["tests"]]
        lines.append("== %s (%d file) ==" % (name, len(tests)))
        for k, fn in cols.items():
            lines.append("  %-14s tap : %s" % (k, q([fn(p) for p in tests])))
            lines.append("  %-14s goc : %s" % (k, q([fn(p) for p in official])))
        lines.append("")
    lines.append("== Duoi (tail) ep vao dev ==")
    for i, r in tails:
        lines.append("  %-45s %s" % (official[i], r))
    lines.append("")
    lines.append("== Hard: so file theo nhom ==")
    grp = {}
    for h in hard:
        grp[h["group"]] = grp.get(h["group"], 0) + 1
    for g, c in sorted(grp.items()):
        lines.append("  %-34s %d" % (g, c))
    lines.append("")
    rng = random.Random(SEED)
    rand_cov = {k: float(np.mean([coverage(X, rng.sample(all_idx, k), all_idx) for _ in range(30)])) for k in (40, 100)}
    lines.append("== Do phu (khoang cach TB toi file gan nhat cua tang, chuan hoa; NHO = phu tot) ==")
    lines.append("  dev 40   : %.3f   (ngau nhien 40 : %.3f)" % (coverage(X, [i for i, *_ in dev], all_idx), rand_cov[40]))
    lines.append("  val 100  : %.3f   (ngau nhien 100: %.3f)" % (coverage(X, [i for i, *_ in val], all_idx), rand_cov[100]))
    hold_i, dev_i, val_i = hold_set, dev_set, {i for i, *_ in val}
    hard_off_paths = {official[i] for _, i in hard_off}
    lines.append("")
    lines.append("== Kiem tra roi nhau ==")
    lines.append("  holdout&dev=%d holdout&val=%d dev&val=%d holdout&hard(official)=%d" % (
        len(hold_i & dev_i), len(hold_i & val_i), len(dev_i & val_i), len({official[i] for i in hold_i} & hard_off_paths)))
    with open(os.path.join(bl.BENCH_DIR, "manifests_report.txt"), "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    print("\nDa ghi bench/manifests/{smoke,dev,val,hard,holdout}.json va bench/manifests_report.txt")


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    main()
