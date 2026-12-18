#!/usr/bin/env python3
"""bench.py (v2) - chay solver tren mot tang test, cham bang checker, so GHEP CAP voi moc, in VERDICT.

Chi dung thu vien chuan; checker lay tu checker/checker.py (KHONG sua checker). Quy tac day du: docs/PROTOCOL.md.

CACH DUNG
    python tools/make_manifests.py                       # sinh bench/manifests/*.json (mot lan, seed co dinh)
    python bench.py --solver solver/target/release/tile_solver.exe --tier dev --exp E001 --title "ten ngan"
    python bench.py --solver "..." --tier smoke|dev|val|hard|holdout|full|<duong dan manifest>
    python bench.py --compare ketqua_A.json ketqua_B.json    # so ghep cap hai file ket qua (do nhieu, so 2 seed)

HOP DONG SOLVER:  <lenh> INPUT.json OUTPUT.json --effort F --seed N   (xem docs/PROTOCOL.md muc 2)
    Solver in ra stderr mot dong  STATS {"work":..,"cpu_s":..,"deadline_hit":..}  (tuy chon, bench doc neu co).
    Solver cu khong biet cac doi so nay: them --legacy.

TANG TEST va cach ra VERDICT (co dinh, KHONG dien giai khac)
    smoke, hard : cong kiem tra. DAT neu moi test status ok (khong invalid/crash/timeout); neu khong KHONG DAT.
    dev, val    : tang QUYET DINH. So ghep cap diem n/n_ub voi moc (bench/baseline/<tang>_e<effort>.json).
                  GIU neu: khong co test xau moi VA do lech TB co trong so > 0 VA mot trong hai:
                    (a) can duoi khoang tin cay bootstrap 95% > noise_margin (bench/config.json), hoac
                    (b) khong test nao giam n va so test tang >= min_wins_if_no_losses.
                  Chua co moc: GIU (day la moc co so). Nguoc lai HOAN TAC.
    holdout     : chi bao cao, can --confirm-holdout, moi lan chay duoc ghi vao bench/holdout_log.json.
    full, <path>: chi bao cao (KHONG AP DUNG).
    Tang quyet dinh co dung som: neu sau >= min_tests test, can tren khoang tin cay < 0 (hoac >= 3 test xau moi) thi HOAN TAC ngay.
    Test khong hop le / timeout / crash tinh n = 0 (dung luat de: WA = L*W).
Dong cuoi cung cua output luon la  VERDICT: <...>
"""
import argparse
import concurrent.futures
import json
import os
import random
import shlex
import subprocess
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "tools"))
import benchlib as bl  # noqa: E402

checker = bl.checker
ROOT = bl.ROOT
KIND = {"smoke": "gate", "hard": "gate", "dev": "decision", "val": "decision", "holdout": "report", "full": "report"}


# --------------------------------------------------------------------------- chay 1 test
def kill_tree(proc):
    try:
        if os.name == "nt":
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(proc.pid)],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        else:
            proc.kill()
    except Exception:
        pass


def parse_stats(err_text):
    for line in reversed((err_text or "").splitlines()):
        if line.startswith("STATS "):
            try:
                return json.loads(line[6:])
            except ValueError:
                return {}
    return {}


def run_one(item, solver_cmd, out_dir, time_limit, effort, seed, legacy):
    test = item["path"]
    name = os.path.splitext(os.path.basename(test))[0]
    in_path = os.path.join(ROOT, test)
    out_path = os.path.join(out_dir, name + ".json")
    if os.path.exists(out_path):
        os.remove(out_path)
    problem = bl.load_json(in_path)
    sheet = problem["L"] * problem["W"]
    n_ub = bl.features(test)["n_ub"]
    res = {"test": test, "status": "ok", "n": 0, "WA": sheet, "n_ub": n_ub, "score": 0.0,
           "weight": item["weight"], "tail": item["tail"], "group": item["group"],
           "time": 0.0, "cpu_s": None, "work": None, "deadline_hit": None, "min_gap": None, "errors": []}
    cmd = solver_cmd + [in_path, out_path]
    if not legacy:
        cmd += ["--effort", "%g" % effort, "--seed", str(seed)]
    t0 = time.time()
    try:
        proc = subprocess.Popen(cmd, cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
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
    err_text = (err or b"").decode("utf-8", "replace")
    stats = parse_stats(err_text)
    res.update(cpu_s=stats.get("cpu_s"), work=stats.get("work"), deadline_hit=stats.get("deadline_hit"))
    extra = {k: v for k, v in stats.items() if k not in ("cpu_s", "work", "deadline_hit")}
    if extra:  # phien 6: t_best, hist, wall_s, threads... (chi luu de phan tich, khong dung cho verdict)
        res["stats"] = extra
    if proc.returncode != 0 or not os.path.exists(out_path):
        tail = err_text.strip().splitlines()[-3:]
        res.update(status="crash", errors=["ma thoat %s; %s" % (proc.returncode, " | ".join(tail))])
        return res
    try:
        r = checker.check_solution(problem, bl.load_json(out_path))
    except Exception as e:
        res.update(status="invalid", errors=["khong doc/cham duoc output: %s" % e])
        return res
    res["min_gap"] = r["extra"].get("min_gap")
    if not r["valid"]:
        res["status"] = "invalid"
        res["errors"] = ["%s: %s" % (e.get("code"), e.get("message", "")) if isinstance(e, dict) else str(e)
                         for e in r["errors"][:3]]
        return res
    res.update(n=r["n"], WA=r["WA"], score=(r["n"] / n_ub if n_ub > 0 else 0.0))
    return res


# --------------------------------------------------------------------------- thong ke / verdict
def summarize(results):
    rs = list(results.values())
    ws = [r["weight"] for r in rs]
    cpu = [r["cpu_s"] for r in rs if r["cpu_s"] is not None]
    groups = {}
    for r in rs:
        if r["group"]:
            groups.setdefault(r["group"], []).append(r["score"])
    tails = [r["score"] for r in rs if r["tail"]]
    return {"n_tests": len(rs), "n_ok": sum(1 for r in rs if r["status"] == "ok"),
            "sum_n": sum(r["n"] for r in rs), "sum_WA": sum(r["WA"] for r in rs),
            "mean_score": sum(r["score"] for r in rs) / max(1, len(rs)),
            "wmean_score": bl.wmean([r["score"] for r in rs], ws) if rs else 0.0,
            "tail_mean_score": (sum(tails) / len(tails)) if tails else None,
            "group_mean_score": {g: sum(v) / len(v) for g, v in sorted(groups.items())},
            "time_avg": sum(r["time"] for r in rs) / max(1, len(rs)),
            "time_max": max((r["time"] for r in rs), default=0.0),
            "cpu_avg": (sum(cpu) / len(cpu)) if cpu else None, "cpu_max": max(cpu) if cpu else None,
            "deadline_hits": sum(1 for r in rs if r["deadline_hit"])}


def decide(kind, cur, base, cmp, cfg, early_stopped):
    """Tra ve (nhan verdict, ly do). Quy tac co dinh o docstring dau file."""
    if kind == "gate":
        bad = [t for t, r in cur["tests"].items() if r["status"] != "ok"]
        if bad:
            return "KHÔNG ĐẠT", "%d test xau (vd %s: %s)" % (len(bad), bad[0], cur["tests"][bad[0]]["status"])
        return "ĐẠT", "moi test hop le va dung gio (%d/%d)" % (len(cur["tests"]), len(cur["tests"]))
    if kind == "report":
        return "KHÔNG ÁP DỤNG", "tang chi de bao cao, khong dung de quyet dinh"
    if base is None:
        return "GIỮ", "chua co moc: lan chay nay la moc co so"
    if early_stopped:
        return "HOÀN TÁC", "dung som: can tren khoang tin cay < 0 hoac nhieu test xau moi (%d/%d test da chay)" % (
            cmp["n_common"], len(base["tests"]))
    if cmp["new_bad"]:
        return "HOÀN TÁC", "co %d test xau moi (vd %s)" % (len(cmp["new_bad"]), cmp["new_bad"][0])
    if cmp["mean_delta"] <= 0:
        return "HOÀN TÁC", "do lech trung binh %+.4f khong duong" % cmp["mean_delta"]
    v = cfg["verdict"]
    if cmp["ci_low"] > v["noise_margin"]:
        return "GIỮ", "can duoi khoang tin cay %+.4f > nguong %.4f" % (cmp["ci_low"], v["noise_margin"])
    if cmp["losses"] == 0 and cmp["wins"] >= v["min_wins_if_no_losses"]:
        return "GIỮ", "khong test nao giam, %d test tang (>= %d); khoang tin cay con cham 0 [%+.4f, %+.4f]" % (
            cmp["wins"], v["min_wins_if_no_losses"], cmp["ci_low"], cmp["ci_high"])
    return "HOÀN TÁC", "chua du bang chung: do lech %+.4f, khoang tin cay [%+.4f, %+.4f], %d tang / %d giam" % (
        cmp["mean_delta"], cmp["ci_low"], cmp["ci_high"], cmp["wins"], cmp["losses"])


def baseline_path(label, effort):
    return os.path.join(bl.BENCH_DIR, "baseline", "%s_e%g.json" % (label, effort))


def short(t):
    return os.path.splitext(os.path.basename(t))[0]


# --------------------------------------------------------------------------- compare
def compare_files(a_path, b_path, cfg):
    a, b = bl.load_json(a_path), bl.load_json(b_path)
    cmp = bl.paired_compare(a["tests"], b["tests"], cfg["bootstrap"])
    print("A = %s\nB = %s" % (a_path, b_path))
    print("so ghep cap tren %d test (A - B): TB co trong so %+.4f  CI95 [%+.4f, %+.4f]   A hon %d / bang %d / kem %d"
          % (cmp["n_common"], cmp["mean_delta"], cmp["ci_low"], cmp["ci_high"], cmp["wins"], cmp["ties"], cmp["losses"]))
    print("Neu A, B la CUNG solver khac seed: |do lech| nay la muc nhieu; dat noise_margin trong bench/config.json lon hon no.")


# --------------------------------------------------------------------------- hinh layout
def make_figure(exp_dir, exp, cfg, solver_cmd, effort, seed, legacy, tier_out_dir, results):
    test = cfg["figure_test"]
    name = short(test)
    png = os.path.join(exp_dir, "layout_%s.png" % name)
    out_path = os.path.join(tier_out_dir, name + ".json")
    if test not in results:  # test hinh khong thuoc tang: chay rieng
        item = {"path": test, "weight": 1.0, "tail": False, "group": ""}
        os.makedirs(tier_out_dir, exist_ok=True)
        run_one(item, solver_cmd, tier_out_dir, bl.load_config()["time_limit_s"], effort, seed, legacy)
    if not os.path.exists(out_path):
        print("(khong ve duoc hinh: khong co output cho %s)" % test)
        return None
    sys.path.insert(0, os.path.join(ROOT, "tools"))
    import plot_layout  # noqa: E402
    plot_layout.render(bl.load_json(os.path.join(ROOT, test)), bl.load_json(out_path), png,
                       "%s %s" % (exp, name))
    return bl.rel(png)


# --------------------------------------------------------------------------- main
def main():
    cfg = bl.load_config()
    ap = argparse.ArgumentParser(description="Benchmark solver bang checker; so ghep cap voi moc; in VERDICT.")
    ap.add_argument("--solver", help='lenh solver, vd "solver/target/release/tile_solver.exe"')
    ap.add_argument("--tier", default="dev", help="smoke | dev (mac dinh) | val | hard | holdout | full | duong dan manifest")
    ap.add_argument("--effort", type=float, default=None, help="he so luong viec (mac dinh theo tang, xem bench/config.json)")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=None, help="so test chay song song (mac dinh theo config va so CPU)")
    ap.add_argument("--time-limit", type=float, default=None, help="giay moi test (mac dinh 120)")
    ap.add_argument("--exp", help="ma thi nghiem, vd E007: ghi experiments/E007/result_<tang>.json va hinh layout")
    ap.add_argument("--title", default="", help="ten ngan cua thi nghiem (ghi vao result)")
    ap.add_argument("--no-save", action="store_true", help="khong ghi de moc du verdict la GIU/DAT")
    ap.add_argument("--reset-baseline", action="store_true", help="bo qua moc cu (coi nhu chua co); ghi ly do vao experiments.md")
    ap.add_argument("--no-early-stop", action="store_true")
    ap.add_argument("--no-figure", action="store_true")
    ap.add_argument("--legacy", action="store_true", help="solver cu: khong truyen --effort/--seed")
    ap.add_argument("--confirm-holdout", action="store_true", help="bat buoc de chay tang holdout")
    ap.add_argument("--limit", type=int, default=0, help="chi chay N test dau (thu pipeline; khong ghi gi, khong verdict)")
    ap.add_argument("--compare", nargs=2, metavar=("A", "B"), help="so ghep cap hai file ket qua roi thoat")
    args = ap.parse_args()

    if args.compare:
        compare_files(args.compare[0], args.compare[1], cfg)
        return
    if not args.solver:
        sys.exit("Thieu --solver")

    label = args.tier if args.tier in KIND else os.path.splitext(os.path.basename(args.tier))[0]
    kind = KIND.get(args.tier, "report")
    if label == "holdout" and not args.confirm_holdout:
        sys.exit("Tang holdout chi chay MOT lan moi phien, o cuoi phien (docs/PROTOCOL.md muc 5). Them --confirm-holdout neu chac chan.")
    effort = args.effort if args.effort is not None else cfg["effort"].get(label, 1.0)
    jobs = args.jobs or max(1, min(cfg["default_jobs"], (os.cpu_count() or 2) - 1))
    time_limit = args.time_limit or cfg["time_limit_s"]

    if args.tier == "full":
        items = [{"path": t, "weight": 1.0, "tail": False, "group": ""} for t in bl.all_tests()]
    else:
        mpath = args.tier if os.path.exists(args.tier) else os.path.join(bl.BENCH_DIR, "manifests", args.tier + ".json")
        if not os.path.exists(mpath):
            sys.exit("Khong thay manifest %s. Chay `python tools/make_manifests.py` truoc." % mpath)
        items = bl.load_manifest(mpath)
    if args.limit:
        items = items[:args.limit]
    random.Random(2026).shuffle(items)  # thu tu co dinh nhung xao: dung som khong lech theo thu tu manifest

    solver_cmd = shlex.split(args.solver, posix=(os.name != "nt"))
    if os.path.exists(os.path.join(ROOT, solver_cmd[0])):
        solver_cmd[0] = os.path.join(ROOT, solver_cmd[0])
    out_dir = os.path.join(ROOT, "out", "bench", label)
    os.makedirs(out_dir, exist_ok=True)

    base = None
    bpath = baseline_path(label, effort)
    if kind in ("decision", "gate") and os.path.exists(bpath) and not args.reset_baseline and not args.limit:
        base = bl.load_json(bpath)
        if set(base["tests"]) != {i["path"] for i in items}:
            sys.exit("Danh sach test khac moc da luu (%s). Dung --reset-baseline neu co y doi tap test." % bl.rel(bpath))
    gi = bl.git_info()
    if gi["dirty"] and kind == "decision":
        print("CANH BAO: cay git chua commit. Hay commit truoc khi chay thi nghiem de ket qua gan duoc voi commit.")
    if jobs > 1:
        print("Luu y: chay song song %d tien trinh; thoi gian dong ho KHONG dang tin, dung cpu_s. Do gio that: --jobs 1." % jobs)
    print("Solver: %s | tang %s (%s, %d test) | effort %g | seed %d | jobs %d | gioi han %.0f s"
          % (args.solver, label, kind, len(items), effort, args.seed, jobs, time_limit), flush=True)

    t_start = time.time()
    results, early = {}, False
    es = cfg["early_stop"]
    use_early = kind == "decision" and base is not None and es["enabled"] and not args.no_early_stop
    ex = concurrent.futures.ThreadPoolExecutor(max_workers=jobs)
    futs = [ex.submit(run_one, it, solver_cmd, out_dir, time_limit, effort, args.seed, args.legacy) for it in items]
    done = 0
    try:
        for fu in concurrent.futures.as_completed(futs):
            r = fu.result()
            results[r["test"]] = r
            done += 1
            if r["status"] != "ok":
                print("  [%d/%d] %-8s %s %s" % (done, len(items), r["status"], r["test"], "; ".join(r["errors"][:1])), flush=True)
            elif done % 10 == 0:
                print("  ... %d/%d" % (done, len(items)), flush=True)
            if use_early and done >= es["min_tests"] and done < len(items):
                part = bl.paired_compare(results, base["tests"], dict(cfg["bootstrap"], n=es["n_boot"]))
                if part["ci_high"] < 0 or len(part["new_bad"]) >= 3:
                    early = True
                    break
    finally:
        ex.shutdown(wait=True, cancel_futures=True)
    if early:  # cac test dang chay luc huy van xong: lay het
        for fu in futs:
            if fu.done() and not fu.cancelled():
                r = fu.result()
                results[r["test"]] = r

    cur = {"label": label, "kind": kind, "created": time.strftime("%Y-%m-%d %H:%M:%S"), "exp": args.exp,
           "title": args.title, "git_commit": gi["commit"], "git_dirty": gi["dirty"], "solver": args.solver,
           "effort": effort, "seed": args.seed, "jobs": jobs, "time_limit": time_limit,
           "early_stopped": early, "tests": results, "summary": summarize(results)}
    cmp = bl.paired_compare(results, base["tests"], cfg["bootstrap"]) if base else None
    verdict, reason = decide(kind, cur, base, cmp, cfg, early)
    cur["verdict"], cur["reason"] = verdict, reason
    if cmp:
        cur["compare"] = {k: v for k, v in cmp.items() if k != "delta_by_test"}
        cur["compare"]["delta_by_test"] = cmp["delta_by_test"]

    s = cur["summary"]
    print("\n=== TOM TAT (%s, %d test, %.0f s)%s ===" % (label, s["n_tests"], time.time() - t_start,
                                                          " DUNG SOM" if early else ""))
    print("diem n/n_ub    : TB %.4f   TB co trong so %.4f%s" % (
        s["mean_score"], s["wmean_score"],
        "   nhom duoi (tail) %.4f" % s["tail_mean_score"] if s["tail_mean_score"] is not None else ""))
    print("tong n / WA    : %d  /  %.2f mm^2" % (s["sum_n"], s["sum_WA"]))
    print("test hop le    : %d / %d" % (s["n_ok"], s["n_tests"]))
    print("thoi gian      : dong ho TB %.1f s, lon nhat %.1f s%s" % (
        s["time_avg"], s["time_max"],
        "; cpu TB %.1f s, lon nhat %.1f s" % (s["cpu_avg"], s["cpu_max"]) if s["cpu_max"] is not None else ""))
    if effort >= 1.0:
        risky = [r for r in results.values() if (r["cpu_s"] or 0) > 80]
        if risky:
            print("CANH BAO GIO   : %d test dung > 80 s CPU o effort 1.0 (vd %s): do lai bang --jobs 1, nguy co vuot 120 s" % (
                len(risky), short(risky[0]["test"])))
    if s["deadline_hits"]:
        print("CHAM HAN CUNG  : %d test cham han dong ho cua solver (ket qua bi cat, khong thuan theo luong viec)" % s["deadline_hits"])
    if s["group_mean_score"]:
        print("theo nhom      : " + "; ".join("%s %.3f" % (g, v) for g, v in s["group_mean_score"].items()))
    bad = [r for r in results.values() if r["status"] != "ok"]
    if bad:
        print("test xau       : " + ", ".join("%s(%s)" % (short(r["test"]), r["status"]) for r in bad[:10]) + (" ..." if len(bad) > 10 else ""))
    slow = sorted(results.values(), key=lambda r: -(r["cpu_s"] if r["cpu_s"] is not None else r["time"]))[:5]
    print("5 test cham nhat: " + ", ".join("%s %.1fs" % (short(r["test"]), r["cpu_s"] if r["cpu_s"] is not None else r["time"]) for r in slow))
    with open(os.path.join(bl.BENCH_DIR, "last_slowest.json"), "w", encoding="utf-8") as f:
        json.dump({"note": "10 test cham nhat lan chay gan nhat (cpu_s); chay lai voi --jobs 1 de do gio that",
                   "tests": [{"path": r["test"]} for r in sorted(results.values(), key=lambda r: -(r["cpu_s"] or r["time"]))[:10]]},
                  f, indent=1)
    if base:
        bm = base["summary"]
        print("moc truoc do   : diem TB co trong so %.4f (commit %s, %s)" % (bm["wmean_score"], base.get("git_commit"), base["created"]))
        print("so ghep cap    : %+.4f  CI95 [%+.4f, %+.4f]   %d tang / %d bang / %d giam / %d xau moi" % (
            cmp["mean_delta"], cmp["ci_low"], cmp["ci_high"], cmp["wins"], cmp["ties"], cmp["losses"], len(cmp["new_bad"])))
        ranked = sorted(cmp["delta_by_test"].items(), key=lambda kv: kv[1])
        worse = [(t, d) for t, d in ranked if d < 0][:8]
        better = [(t, d) for t, d in reversed(ranked) if d > 0][:5]
        if better:
            print("tang nhieu nhat: " + ", ".join("%s %+.3f" % (short(t), d) for t, d in better))
        if worse:
            print("giam nhieu nhat: " + ", ".join("%s %+.3f" % (short(t), d) for t, d in worse))
    with open(os.path.join(bl.BENCH_DIR, "last_%s.json" % label), "w", encoding="utf-8") as f:
        json.dump(cur, f, indent=1, ensure_ascii=False)

    positive = verdict in ("GIỮ", "ĐẠT")
    if args.limit:
        print("(--limit: chi thu pipeline; khong ghi moc, khong ghi experiments/)")
        print("VERDICT: KHÔNG ÁP DỤNG (--limit chỉ để thử pipeline, không dùng để quyết định)")
        return
    if args.exp:
        exp_dir = os.path.join(bl.EXP_DIR, args.exp)
        os.makedirs(exp_dir, exist_ok=True)
        if not args.no_figure and kind in ("decision", "gate"):
            cur["figure"] = make_figure(exp_dir, args.exp, cfg, solver_cmd, effort, args.seed, args.legacy, out_dir, results)
            if cur["figure"]:
                print("hinh layout    : %s" % cur["figure"])
        with open(os.path.join(exp_dir, "result_%s.json" % label), "w", encoding="utf-8") as f:
            json.dump(cur, f, indent=1, ensure_ascii=False)
        print("ket qua        : %s" % bl.rel(os.path.join(exp_dir, "result_%s.json" % label)))
    if label == "holdout":
        log_path = os.path.join(bl.BENCH_DIR, "holdout_log.json")
        log = bl.load_json(log_path) if os.path.exists(log_path) else []
        print("holdout da chay %d lan truoc do (xem bench/holdout_log.json)" % len(log))
        log.append({"time": cur["created"], "commit": gi["commit"], "exp": args.exp, "effort": effort,
                    "wmean_score": s["wmean_score"], "n_ok": s["n_ok"], "n_tests": s["n_tests"]})
        with open(log_path, "w", encoding="utf-8") as f:
            json.dump(log, f, indent=1, ensure_ascii=False)
    if kind in ("decision", "gate") and positive and not args.no_save:
        os.makedirs(os.path.dirname(bpath), exist_ok=True)
        with open(bpath, "w", encoding="utf-8") as f:
            json.dump(cur, f, indent=1, ensure_ascii=False)
        print("Da ghi moc: %s" % bl.rel(bpath))
    print("Ly do: " + reason)
    print("VERDICT: " + verdict)


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    main()
