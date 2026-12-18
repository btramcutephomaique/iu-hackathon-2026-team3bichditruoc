#!/usr/bin/env python3
"""seed_verdict.py - verdict GIU/HOAN TAC tu nhieu seed moi ben (phien 6).

block_solver bi chan theo gio that va khong tai lap theo seed, nen mot luot dev e1.0 co nhieu
~0,0036 diem (S6_E001 vs S6_E001b). Cong cu nay gop >= 2 luot moi ben (trung binh n va score tung
test), roi dung dung ham bench.decide() / benchlib.paired_compare() nhu bench.py, voi
noise_margin = verdict.noise_margin_seeds trong bench/config.json.

    python tools/seed_verdict.py --a NEW_s1.json NEW_s2.json --b BASE_s1.json BASE_s2.json [--out exp/verdict_dev.json]

In dong cuoi `VERDICT: ...` (A la ung vien, B la moc). Khong ghi de moc nao.
"""
import argparse
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
sys.path.insert(0, os.path.join(ROOT, "tools"))
import benchlib as bl  # noqa: E402
import bench  # noqa: E402


def merge(paths):
    runs = [bl.load_json(p) for p in paths]
    common = [t for t in runs[0]["tests"] if all(t in r["tests"] for r in runs)]
    tests = {}
    for t in common:
        rs = [r["tests"][t] for r in runs]
        tests[t] = dict(rs[0])
        tests[t]["n"] = sum(x["n"] for x in rs) / len(rs)
        tests[t]["score"] = sum(x["score"] for x in rs) / len(rs)
        tests[t]["status"] = "ok" if all(x["status"] == "ok" for x in rs) else next(x["status"] for x in rs if x["status"] != "ok")
        tests[t]["n_runs"] = [x["n"] for x in rs]
    return {"tests": tests, "runs": paths,
            "sum_n_each": [r["summary"]["sum_n"] for r in runs],
            "wmean_each": [r["summary"]["wmean_score"] for r in runs]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--a", nargs="+", required=True, help="ket qua ung vien (>= 2 seed)")
    ap.add_argument("--b", nargs="+", required=True, help="ket qua moc (>= 2 seed)")
    ap.add_argument("--out", help="ghi ket qua gop + verdict ra file json")
    args = ap.parse_args()
    if len(args.a) < 2 or len(args.b) < 2:
        sys.exit("can >= 2 seed moi ben (KICKSTART_S6 muc 2)")
    cfg = bl.load_config()
    cfg = json.loads(json.dumps(cfg))
    cfg["verdict"]["noise_margin"] = cfg["verdict"].get("noise_margin_seeds", cfg["verdict"]["noise_margin"])
    A, B = merge(args.a), merge(args.b)
    cmp = bl.paired_compare(A["tests"], B["tests"], cfg["bootstrap"])
    w = [A["tests"][t].get("weight", 1.0) for t in A["tests"]]
    wa = bl.wmean([A["tests"][t]["score"] for t in A["tests"]], w)
    wb = bl.wmean([B["tests"][t]["score"] for t in A["tests"] if t in B["tests"]], w)
    print("A (ung vien): %s\n   tong n moi luot %s, diem TB moi luot %s, gop %.4f" % (
        ", ".join(args.a), A["sum_n_each"], ["%.4f" % x for x in A["wmean_each"]], wa))
    print("B (moc):      %s\n   tong n moi luot %s, diem TB moi luot %s, gop %.4f" % (
        ", ".join(args.b), B["sum_n_each"], ["%.4f" % x for x in B["wmean_each"]], wb))
    print("ghep cap tren %d test (TB seed A - TB seed B): %+.4f CI95 [%+.4f, %+.4f]  tang %d / bang %d / giam %d  (noise_margin %.4f)" % (
        cmp["n_common"], cmp["mean_delta"], cmp["ci_low"], cmp["ci_high"], cmp["wins"], cmp["ties"], cmp["losses"],
        cfg["verdict"]["noise_margin"]))
    for t in sorted(A["tests"], key=lambda t: -abs(cmp["delta_by_test"].get(t, 0))):
        if A["tests"][t]["n"] != B["tests"].get(t, {}).get("n"):
            print("   %s n_ub=%d  A %s  B %s" % (bench.short(t), A["tests"][t]["n_ub"], A["tests"][t]["n_runs"], B["tests"][t]["n_runs"]))
    verdict, reason = bench.decide("decision", A, B, cmp, cfg, False)
    if args.out:
        os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
        json.dump({"a": args.a, "b": args.b, "score_a": wa, "score_b": wb,
                   "compare": {k: v for k, v in cmp.items() if k != "delta_by_test"},
                   "noise_margin": cfg["verdict"]["noise_margin"], "verdict": verdict, "reason": reason},
                  open(args.out, "w", encoding="utf-8"), ensure_ascii=False, indent=1)
    print("VERDICT: %s (%s)" % (verdict, reason))


if __name__ == "__main__":
    main()
