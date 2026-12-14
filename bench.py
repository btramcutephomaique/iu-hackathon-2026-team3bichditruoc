#!/usr/bin/env python3
"""bench.py - chay solver tren tap test, cham bang checker, in bang va VERDICT.

Chi dung thu vien chuan cua Python 3. Khong sua gi trong checker/.

CACH DUNG
    python bench.py --make-subset                 # sinh bench/manifest_*.json (co dinh, seed 2026)
    python bench.py --solver "python solver/solve.py"                # tap fast (mac dinh, ~30 test)
    python bench.py --solver "..." --set std|holdout|stress|extra   # cac tang khac (xem make_subset)
    python bench.py --solver "python solver/solve.py" --set full     # du 1045 test (moc quan trong)
    python bench.py --solver "..." --set bench/my_manifest.json --jobs 4 --time-limit 120

Solver la CLI:  <lenh solver> input.json output.json

MOI TEST duoc xep loai
    ok       solver thoat ma 0, co output, dung gio, checker bao hop le
    invalid  checker bao co loi (gom khe cat, ra ngoai vai, thieu bo...)   -> test "xau"
    timeout  qua gioi han thoi gian                                          -> test "xau"
    crash    solver thoat ma != 0 hoac khong tao output                      -> test "xau"
Test xau van co n/WA tinh theo checker (che do thuong: bo nao loi thi bi loai);
timeout/crash tinh n = 0.

QUY TAC VERDICT (co dinh, viet o day, KHONG duoc dien giai khac)
    Goi "best" la ket qua da luu cho cung tap test (bench/best_<tap>.json).
    - Chua co best: VERDICT = GIU (day la moc co so; luu lam best).
    - Co best: VERDICT = GIU neu DONG THOI
        (a) khong co test xau MOI: khong test nao la xau o lan nay ma o best la ok;
        (b) tong n lon hon best, HOAC tong n bang best va tong WA nho hon best
            hon 0.01 mm^2 (nguong coi la bang nhau cua de bai).
      Nguoc lai VERDICT = HOAN TAC.
    - Ket qua bang best (khong tot hon) la HOAN TAC. Thoi gian KHONG anh huong
      verdict (chi in ra); neu can tie-break theo toc do thi la quyet dinh cua nguoi dung.
    - GIU thi ghi de best (tru khi --no-save). HOAN TAC thi khong ghi.
    - Test tut n so voi best van duoc liet ke trong muc "tep di" du verdict la GIU.
    Dong cuoi cung cua output la:  VERDICT: GIỮ  hoac  VERDICT: HOÀN TÁC
    (rieng khi dung --limit chi de thu pipeline thi in "KHÔNG ÁP DỤNG").
"""
import argparse
import concurrent.futures
import glob
import json
import os
import random
import re
import shlex
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(ROOT, "checker"))
import checker  # noqa: E402  (checker/checker.py, khong sua)

BENCH_DIR = os.path.join(ROOT, "bench")
OFFICIAL_GLOB = os.path.join(ROOT, "dataset", "official", "train", "*.json")
EXTRA_GLOB = os.path.join(ROOT, "dataset", "extra", "*.json")
WA_TOLERANCE = 0.01  # mm^2, theo de bai


# --------------------------------------------------------------------------
# Tap test
# --------------------------------------------------------------------------
def rel(path):
    return os.path.relpath(path, ROOT).replace("\\", "/")


def all_tests():
    return sorted(rel(p) for p in glob.glob(OFFICIAL_GLOB)) + sorted(rel(p) for p in glob.glob(EXTRA_GLOB))


def count_reflex(poly):
    """So dinh lom (cho thay mang lom). Da giac CCW: re phai = lom."""
    k = 0
    n = len(poly)
    for i in range(n):
        a, b, c = poly[i - 1], poly[i], poly[(i + 1) % n]
        cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
        if cross < -1e-9:
            k += 1
    return k


def features(path):
    with open(os.path.join(ROOT, path), encoding="utf-8") as f:
        p = json.load(f)
    pieces = p["pieces"]
    area = 0.0
    total = 0
    maxv = 0
    reflex = 0
    circles = 0
    for pc in pieces:
        q = pc["quantity"]
        total += q
        if "radius" in pc:
            circles += q
            area += q * 3.141592653589793 * pc["radius"] ** 2
        else:
            v = pc["vertices"]
            maxv = max(maxv, len(v))
            reflex += count_reflex(v) * q
            area += q * checker.polygon_area(v)
    return {"pieces": total, "types": len(pieces), "maxv": maxv, "reflex": reflex,
            "circles": circles, "set_area": area, "ratio": area / (p["L"] * p["W"])}


TIERS = ("fast", "std", "holdout", "stress", "extra")


def manifest_path(tier):
    return os.path.join(BENCH_DIR, "manifest_%s.json" % tier)


def tercile_cell(vals, v):
    s = sorted(vals)
    n = len(s)
    return 0 if v <= s[n // 3] else (1 if v <= s[2 * n // 3] else 2)


def make_subset():
    """Sinh cac tap test PHAN TANG, co dinh (seed 2026), tai lap duoc.

    Phan tang theo 3 dac trung (so manh, so dinh lom, ti le dien tich bo tren vai),
    moi dac trung chia 3 nhom (tercile) -> 27 o. Moi o lay mau theo ti le so file
    (it nhat 1 neu o khong rong) de phan phoi giong 1000 file BTC.

    fast (~30)   : lap moi thi nghiem.            std (~100) : chua fast, moc trung gian.
    holdout (~60): KHONG giao nhau voi fast/std; chi chay o moc lon, KHONG dung de chon y tuong.
    stress (8)   : nang nhat (nhieu manh x nhieu dinh lom), khong thuoc holdout; do ap luc thoi gian.
    extra (45)   : toan bo dataset/extra, chi kiem do ben (tron, lom, 256 dinh...), khong so diem.
    """
    official = sorted(rel(p) for p in glob.glob(OFFICIAL_GLOB))
    extra = sorted(rel(p) for p in glob.glob(EXTRA_GLOB))
    feat = {t: features(t) for t in official}
    keys = ("pieces", "reflex", "ratio")
    cols = {k: [feat[t][k] for t in official] for k in keys}
    cell = {t: tuple(tercile_cell(cols[k], feat[t][k]) for k in keys) for t in official}
    cells = {}
    for t in official:
        cells.setdefault(cell[t], []).append(t)
    rng = random.Random(2026)
    for c in cells:
        rng.shuffle(cells[c])  # thu tu xao co dinh; lay mau = cat tu dau

    def allocate(target):
        """Chia target cho cac o theo ti le (largest remainder), moi o khong rong >= 1."""
        total = len(official)
        quota = {c: len(v) * target / total for c, v in cells.items()}
        alloc = {c: max(1, int(q)) for c, q in quota.items()}
        left = target - sum(alloc.values())
        for c in sorted(quota, key=lambda c: quota[c] - int(quota[c]), reverse=True):
            if left <= 0:
                break
            alloc[c] += 1
            left -= 1
        return alloc

    used = {}
    why = {}

    def draw(name, target, pool_exclude):
        got = []
        alloc = allocate(target)
        for c in sorted(cells):
            take = [t for t in cells[c] if t not in pool_exclude][:alloc[c]]
            got += take
        return sorted(got)

    holdout = draw("holdout", 60, set())
    hold = set(holdout)
    fast = draw("fast", 30, hold)
    std = sorted(set(fast) | set(draw("std", 100, hold)))
    # stress: nang nhat, ngoai holdout
    heavy = sorted((t for t in official if t not in hold),
                   key=lambda t: (-(feat[t]["pieces"] * feat[t]["reflex"]), t))[:8]

    os.makedirs(BENCH_DIR, exist_ok=True)

    def dump(tier, tests, note):
        with open(manifest_path(tier), "w", encoding="utf-8") as f:
            json.dump({"note": note, "tests": [{"path": t} for t in tests]}, f, indent=1)

    dump("fast", fast, "Lap nhanh moi thi nghiem. Phan tang theo so manh/dinh lom/ti le dien tich.")
    dump("std", std, "Moc trung gian; chua toan bo fast.")
    dump("holdout", holdout, "Giu lai: khong giao fast/std. Chi chay o moc lon, khong dung de chon y tuong.")
    dump("stress", heavy, "8 file nang nhat (nhieu manh x nhieu dinh lom), ngoai holdout; do ap luc thoi gian.")
    dump("extra", extra, "45 file tu sinh: kiem do ben (tron, lom, 256 dinh...). Khong so diem de chon y tuong.")

    def q(vals):
        v = sorted(vals)
        n = len(v)
        return " ".join("%8.3f" % v[int(p * (n - 1))] for p in (0, .1, .25, .5, .75, .9, 1))

    lines = ["Phan phoi (min, p10, p25, p50, p75, p90, max) cua tap so voi %d file official" % len(official), ""]
    for tier, tests in (("fast", fast), ("std", std), ("holdout", holdout), ("stress", heavy)):
        lines.append("== %s (%d file) ==" % (tier, len(tests)))
        for k in ("pieces", "maxv", "reflex", "ratio"):
            lines.append("  %-7s tap : %s" % (k, q([feat[t][k] for t in tests])))
            lines.append("  %-7s goc : %s" % (k, q(cols[k] if k in cols else [feat[t][k] for t in official])))
        lines.append("")
    lines.append("Giao nhau: fast&holdout=%d std&holdout=%d stress&holdout=%d fast<=std:%s" % (
        len(set(fast) & hold), len(set(std) & hold), len(set(heavy) & hold), set(fast) <= set(std)))
    report = "\n".join(lines)
    with open(os.path.join(BENCH_DIR, "manifests_report.txt"), "w", encoding="utf-8") as f:
        f.write(report + "\n")
    print(report)
    print("\nDa ghi manifest_{fast,std,holdout,stress,extra}.json va manifests_report.txt trong bench/.")


def load_set(name):
    """Tra ve (ten tap, danh sach duong dan test)."""
    if name == "full":
        return "full", all_tests()
    if name in TIERS:
        path, label = manifest_path(name), name
    else:
        path, label = name, re.sub(r"\W+", "_", os.path.splitext(os.path.basename(name))[0])
    if not os.path.exists(path):
        sys.exit("Khong thay manifest %s. Chay `python bench.py --make-subset` truoc." % path)
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
    tests = [t["path"] if isinstance(t, dict) else t for t in (data["tests"] if isinstance(data, dict) else data)]
    return label, tests


# --------------------------------------------------------------------------
# Chay mot test
# --------------------------------------------------------------------------
def kill_tree(proc):
    try:
        if os.name == "nt":
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(proc.pid)],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        else:
            proc.kill()
    except Exception:
        pass


def run_one(test, solver_cmd, out_dir, time_limit):
    name = os.path.splitext(os.path.basename(test))[0]
    in_path = os.path.join(ROOT, test)
    out_path = os.path.join(out_dir, name + ".json")
    if os.path.exists(out_path):
        os.remove(out_path)
    with open(in_path, encoding="utf-8") as f:
        problem = json.load(f)
    res = {"test": test, "status": "ok", "n": 0, "WA": problem["L"] * problem["W"],
           "time": 0.0, "errors": [], "min_gap": None}

    t0 = time.time()
    try:
        proc = subprocess.Popen(solver_cmd + [in_path, out_path], cwd=ROOT,
                                stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    except OSError as e:
        res.update(status="crash", errors=["khong chay duoc solver: %s" % e])
        return res
    try:
        _, err = proc.communicate(timeout=time_limit)
    except subprocess.TimeoutExpired:
        kill_tree(proc)
        proc.communicate()
        res["time"] = time.time() - t0
        res.update(status="timeout", errors=["qua %.0f s" % time_limit])
        return res
    res["time"] = time.time() - t0
    if proc.returncode != 0 or not os.path.exists(out_path):
        tail = (err or b"").decode("utf-8", "replace").strip().splitlines()[-3:]
        res.update(status="crash", errors=["ma thoat %s; %s" % (proc.returncode, " | ".join(tail))])
        return res
    try:
        with open(out_path, encoding="utf-8") as f:
            submission = json.load(f)
        r = checker.check_solution(problem, submission)
    except Exception as e:  # output hong
        res.update(status="invalid", errors=["khong doc/cham duoc output: %s" % e])
        return res
    res.update(n=r["n"], WA=r["WA"], min_gap=r["extra"].get("min_gap"))
    if not r["valid"]:
        res["status"] = "invalid"
        res["errors"] = ["%s: %s" % (e.get("code"), e.get("message", "")) if isinstance(e, dict) else str(e)
                         for e in r["errors"][:3]]
    return res


# --------------------------------------------------------------------------
# So sanh va verdict
# --------------------------------------------------------------------------
def summarize(results):
    return {"sum_n": sum(r["n"] for r in results.values()),
            "sum_WA": sum(r["WA"] for r in results.values()),
            "n_tests": len(results),
            "n_ok": sum(1 for r in results.values() if r["status"] == "ok"),
            "time_avg": sum(r["time"] for r in results.values()) / max(1, len(results)),
            "time_max": max((r["time"] for r in results.values()), default=0.0)}


def decide(cur, best):
    """Tra ve (verdict_bool, ly do). Quy tac co dinh, xem docstring dau file."""
    if best is None:
        return True, "chua co best: lan chay nay la moc co so"
    new_bad = [t for t, r in cur["tests"].items()
               if r["status"] != "ok" and best["tests"][t]["status"] == "ok"]
    if new_bad:
        return False, "co %d test xau moi (vd %s)" % (len(new_bad), new_bad[0])
    cs, bs = cur["summary"], best["summary"]
    if cs["sum_n"] > bs["sum_n"]:
        return True, "tong n tang %d -> %d" % (bs["sum_n"], cs["sum_n"])
    if cs["sum_n"] == bs["sum_n"] and cs["sum_WA"] < bs["sum_WA"] - WA_TOLERANCE:
        return True, "tong n bang nhau, tong WA giam %.2f -> %.2f" % (bs["sum_WA"], cs["sum_WA"])
    return False, "khong tot hon best (tong n %d vs %d)" % (cs["sum_n"], bs["sum_n"])


def git_commit():
    try:
        return subprocess.run(["git", "rev-parse", "--short", "HEAD"], cwd=ROOT, capture_output=True,
                              text=True, timeout=10).stdout.strip() or None
    except Exception:
        return None


# --------------------------------------------------------------------------
def main():
    ap = argparse.ArgumentParser(description="Benchmark solver bang checker; in bang va VERDICT.")
    ap.add_argument("--make-subset", action="store_true", help="sinh cac manifest phan tang trong bench/ roi thoat")
    ap.add_argument("--solver", default="python solver/solve.py", help='lenh solver, vd "python solver/solve.py"')
    ap.add_argument("--set", default="fast", help="fast (mac dinh) | std | holdout | stress | extra | full | duong dan manifest")
    ap.add_argument("--time-limit", type=float, default=120.0, help="giay moi test (mac dinh 120)")
    ap.add_argument("--jobs", type=int, default=1, help="so test chay song song (mac dinh 1 de do gio sach)")
    ap.add_argument("--no-save", action="store_true", help="khong ghi de best du verdict la GIU")
    ap.add_argument("--reset-best", action="store_true", help="bo qua best cu (coi nhu chua co)")
    ap.add_argument("--verbose", action="store_true", help="in tung test")
    ap.add_argument("--limit", type=int, default=0, help="chi chay N test dau (de thu; KHONG ghi best)")
    args = ap.parse_args()

    if args.make_subset:
        make_subset()
        return

    label, tests = load_set(args.set)
    if args.limit:
        tests = tests[:args.limit]
        args.no_save = True
    solver_cmd = shlex.split(args.solver, posix=(os.name != "nt"))
    out_dir = os.path.join(ROOT, "out", "bench", label)
    os.makedirs(out_dir, exist_ok=True)
    os.makedirs(BENCH_DIR, exist_ok=True)
    best_path = os.path.join(BENCH_DIR, "best_%s.json" % label)
    best = None
    if os.path.exists(best_path) and not args.reset_best:
        with open(best_path, encoding="utf-8") as f:
            best = json.load(f)
        if set(best["tests"]) != set(tests):
            if args.limit:
                best = None
            else:
                sys.exit("Danh sach test khac best da luu (%s). Dung --reset-best neu co y doi tap test." % rel(best_path))

    print("Solver: %s | tap: %s (%d test) | gioi han %.0f s | jobs %d"
          % (args.solver, label, len(tests), args.time_limit, args.jobs), flush=True)
    t_start = time.time()
    results = {}
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.jobs)) as ex:
        futs = {ex.submit(run_one, t, solver_cmd, out_dir, args.time_limit): t for t in tests}
        done = 0
        for fu in concurrent.futures.as_completed(futs):
            r = fu.result()
            results[r["test"]] = r
            done += 1
            if args.verbose or r["status"] != "ok":
                print("  [%d/%d] %-8s n=%-3d %6.1fs  %s %s" % (done, len(tests), r["status"], r["n"], r["time"],
                                                              r["test"], "; ".join(r["errors"][:1])), flush=True)
            elif done % 10 == 0:
                print("  ... %d/%d" % (done, len(tests)), flush=True)
    results = {t: results[t] for t in tests}

    cur = {"label": label, "created": time.strftime("%Y-%m-%d %H:%M:%S"), "git_commit": git_commit(),
           "solver": args.solver, "time_limit": args.time_limit, "tests": results, "summary": summarize(results)}
    ok, reason = decide(cur, best)

    s = cur["summary"]
    print("\n=== TOM TAT (%s, %d test, %.0f s) ===" % (label, s["n_tests"], time.time() - t_start))
    print("tong n        : %d   (n trung binh %.2f)" % (s["sum_n"], s["sum_n"] / max(1, s["n_tests"])))
    print("tong WA       : %.2f mm^2" % s["sum_WA"])
    print("test hop le   : %d / %d" % (s["n_ok"], s["n_tests"]))
    print("thoi gian     : TB %.1f s, lon nhat %.1f s" % (s["time_avg"], s["time_max"]))
    bad = [r for r in results.values() if r["status"] != "ok"]
    if bad:
        print("test xau      : " + ", ".join("%s(%s)" % (os.path.basename(r["test"]), r["status"]) for r in bad[:10])
              + (" ..." if len(bad) > 10 else ""))
    if best:
        bs = best["summary"]
        print("best truoc do : tong n %d, hop le %d/%d, commit %s (%s)"
              % (bs["sum_n"], bs["n_ok"], bs["n_tests"], best.get("git_commit"), best["created"]))
        worse = [(t, best["tests"][t]["n"], r["n"]) for t, r in results.items() if r["n"] < best["tests"][t]["n"]]
        newbad = [t for t, r in results.items() if r["status"] != "ok" and best["tests"][t]["status"] == "ok"]
        better = sum(1 for t, r in results.items() if r["n"] > best["tests"][t]["n"])
        print("so voi best   : %d test tot hon, %d test tut n, %d test xau moi" % (better, len(worse), len(newbad)))
        if worse:
            print("test tut n (test: best -> nay):")
            for t, a, b in sorted(worse, key=lambda x: x[2] - x[1])[:15]:
                print("   %s: %d -> %d" % (t, a, b))
    with open(os.path.join(BENCH_DIR, "last_%s.json" % label), "w", encoding="utf-8") as f:
        json.dump(cur, f, indent=1)
    if ok and not args.no_save:
        with open(best_path, "w", encoding="utf-8") as f:
            json.dump(cur, f, indent=1)
        print("Da ghi best: %s" % rel(best_path))
    elif ok:
        print("(--no-save/--limit: khong ghi best)")
    print("Ly do: " + reason)
    if args.limit:
        print("VERDICT: KHÔNG ÁP DỤNG (--limit chỉ để thử pipeline, không dùng để quyết định)")
        return
    print("VERDICT: " + ("GIỮ" if ok else "HOÀN TÁC"))


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    main()
