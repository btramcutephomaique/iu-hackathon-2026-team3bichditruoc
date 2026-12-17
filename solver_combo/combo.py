"""S5_E002 (mặc định --mode seq): chạy tile_solver với đủ --threads, rồi block_solver với đủ --threads
và --init <bố cục của ta> (điểm xuất phát tách n+1); --no-init để làm đối chứng.
S5_E001 (--mode par): chạy song song hai solver (tile_solver Rust của ta, block_solver C++ của anh Bình),
chấm lại từng bố cục bằng checker (strict), giữ bố cục hợp lệ có n lớn hơn.

    python solver_combo/combo.py IN.json OUT.json [--effort F] [--seed N] [--deadline-s S] [--threads T]

--threads T: tổng số luồng, chia đều cho hai bên (mặc định 4 -> 2 + 2; T = 2 -> 1 + 1).
Biến môi trường COMBO_US / COMBO_BN: đường dẫn file chạy (mặc định solver/target/release/tile_solver.exe
và out/block_solver.exe). Hòa n thì giữ bố cục đến trước.
Luôn ghi sẵn {"placements":[]} trước; mỗi khi một bên xong và hợp lệ, thay file đích nguyên tử (os.replace).
"""
import argparse, json, os, shutil, subprocess, sys, time

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
sys.path.insert(0, os.path.join(ROOT, "checker"))
import checker  # noqa: E402  (đóng băng, chỉ gọi)


def exe(env, default):
    p = os.environ.get(env) or os.path.join(ROOT, default)
    return p if os.path.isabs(p) else os.path.join(ROOT, p)


def write_atomic(path, text):
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(text)
    os.replace(tmp, path)


def stats_of(err):
    for line in reversed(err.splitlines()):
        if line.startswith("STATS "):
            try:
                return json.loads(line[6:])
            except ValueError:
                return {}
    return {}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("input"); ap.add_argument("output")
    ap.add_argument("--effort", type=float, default=1.0)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--deadline-s", type=float, default=100.0)
    ap.add_argument("--threads", type=int, default=int(os.environ.get("COMBO_THREADS", "4")))
    ap.add_argument("--mode", choices=["seq", "par"], default=os.environ.get("COMBO_MODE", "seq"))
    ap.add_argument("--no-init", action="store_true", default=os.environ.get("COMBO_NOINIT") == "1")
    ap.add_argument("--split", type=float, default=float(os.environ.get("COMBO_SPLIT", "0.5")))
    a = ap.parse_args()
    write_atomic(a.output, '{"placements":[]}\n')
    t0 = time.time()
    with open(a.input, encoding="utf-8") as f:
        problem = json.load(f)
    th = max(1, a.threads // 2) if a.mode == "par" else a.threads
    common = ["--effort", "%g" % a.effort, "--seed", str(a.seed), "--threads", str(th)]
    jobs = {}
    best_n, best_from, cpu, work, hit, info = -1, None, 0.0, 0, False, {}
    pending = set()
    hard = t0 + a.deadline_s + 15.0  # lưới an toàn: cả hai đều tự dừng ở hạn
    order = (("us", exe("COMBO_US", "solver/target/release/tile_solver.exe")),
             ("bn", exe("COMBO_BN", "out/block_solver.exe")))

    def launch(name, path):
        out = a.output + "." + name + ".json"
        if os.path.exists(out):
            os.remove(out)
        # S5_E003: nối tiếp chia giờ thật: ta được split * hạn, block_solver phần còn lại (trừ 2 s chấm cuối)
        if a.mode == "par":
            dl = a.deadline_s
        elif name == "us":
            dl = a.split * a.deadline_s
        else:
            dl = max(1.0, a.deadline_s - (time.time() - t0) - 2.0)
        extra = ["--deadline-s", "%g" % dl]
        us_out = a.output + ".us.json"
        if name == "bn" and a.mode == "seq" and not a.no_init and os.path.exists(us_out):
            extra += ["--init", us_out]
        errf = open(a.output + "." + name + ".err", "w+", encoding="utf-8", errors="replace")
        p = subprocess.Popen([path, a.input, out] + common + extra, stdout=subprocess.DEVNULL, stderr=errf)
        jobs[name] = (p, out, errf)
        pending.add(name)

    queue = list(order)
    if a.mode == "par":
        for x in queue:
            launch(*x)
        queue = []
    else:
        launch(*queue.pop(0))
    while pending or queue:
        if not pending:
            launch(*queue.pop(0))
        time.sleep(0.05)
        for name in sorted(pending):
            p, out, errf = jobs[name]
            if p.poll() is None and time.time() < hard:
                continue
            if p.poll() is None:
                p.kill(); p.wait()
            pending.discard(name)
            if queue:  # nối tiếp: khởi động bên sau ngay, chấm bên trước trong lúc đó
                launch(*queue.pop(0))
            errf.seek(0); err = errf.read(); errf.close()
            st = stats_of(err)
            cpu += float(st.get("cpu_s") or 0.0); hit = hit or bool(st.get("deadline_hit"))
            if name == "us":
                work = st.get("work") or 0
            n = 0
            try:
                with open(out, encoding="utf-8") as f:
                    sub = json.load(f)
                r = checker.check_solution(problem, sub, strict=True)
                n = r["n"] if r["valid"] else 0
            except Exception:
                sub = None
            info[name] = {"n": n, "t": round(time.time() - t0, 1)}
            if sub is not None and n > best_n:
                shutil.copyfile(out, a.output + ".tmp")
                os.replace(a.output + ".tmp", a.output)
                best_n, best_from = n, name
    for name, (p, out, errf) in jobs.items():
        for x in (out, a.output + "." + name + ".err"):
            try:
                os.remove(x)
            except OSError:
                pass
    print("n=%d from=%s us=%s bn=%s" % (best_n, best_from, info.get("us"), info.get("bn")), file=sys.stderr)
    print("STATS " + json.dumps({"work": work, "cpu_s": round(cpu, 4), "deadline_hit": hit,
                                 "n_us": info.get("us", {}).get("n"), "n_bn": info.get("bn", {}).get("n")}),
          file=sys.stderr)


if __name__ == "__main__":
    main()
