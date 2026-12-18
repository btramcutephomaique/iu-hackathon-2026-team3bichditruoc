#!/usr/bin/env python3
"""Đo lúc nào n tăng lần cuối khi block_solver chạy đủ giờ, để biết có thể dừng sớm không.

    python3 experiments/P004/do_thoi_diem_dung.py            # 40 file dev, 100 s mỗi file, khoảng 70 phút
    python3 experiments/P004/do_thoi_diem_dung.py --xem      # chỉ in bảng từ kết quả đã có

Dừng bằng Ctrl+C; chạy lại lệnh cũ thì chỉ làm phần còn thiếu. Chỉ cần Python 3, không cần cài thêm gì.
"""
import argparse, json, os, re, shutil, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SOLVER = os.path.join(ROOT, "out", "p004", "block_solver")     # bản P004, không bật công tắc nào nên chạy như bản gốc


def doc(path, giay):
    """Kết quả đã đo với đúng thời gian này; bỏ dòng ghi dở."""
    kq = {}
    if os.path.exists(path):
        for dong in open(path, encoding="utf-8"):
            try:
                r = json.loads(dong)
            except ValueError:
                continue
            if r["giay_dat"] == giay:
                kq[r["file"]] = r
    return kq


def do_mot_file(ten, giay, tam):
    inp = os.path.join(ROOT, "dataset", "official", "train", ten + ".json")
    t = time.time()
    p = subprocess.run([SOLVER, inp, tam, "--deadline-s", "%g" % giay, "--seed", "1", "--set", "log=1"], capture_output=True, text=True)
    el = time.time() - t
    if p.returncode:
        raise RuntimeError("solver loi o %s: %s" % (ten, p.stderr[-500:]))
    cuoi = re.search(r"^n=(\d+) .*n_ub=(\d+)", p.stderr, re.M)
    moc = [[float(a), int(b), c.strip()] for a, b, c in re.findall(r"^\s*\[([\d.]+)s\] n=(\d+)  (.*)$", p.stderr, re.M)]
    ok = subprocess.run([sys.executable, os.path.join(ROOT, "checker", "checker.py"), inp, tam, "--strict"], capture_output=True).returncode == 0
    return {"file": ten, "giay_dat": giay, "giay": round(el, 1), "n": int(cuoi[1]), "n_ub": int(cuoi[2]), "hop_le": ok, "moc": moc}


def n_luc(r, t):
    return max([n for s, n, _ in r["moc"] if s <= t], default=0)


def giay_dung(r, som_nhat, cho):
    """Luật: từ giây som_nhat trở đi, dừng khi đã cho giây liền n không tăng."""
    cuoi = 0.0
    for s, _, _ in sorted(r["moc"]):
        if s > max(som_nhat, cuoi + cho):
            break
        cuoi = s
    return min(r["giay"], max(som_nhat, cuoi + cho))


def bang(kq, giay):
    if not kq:
        return print("Chưa có kết quả.")
    R = list(kq.values())
    tong = sum(r["n"] for r in R)
    print("\n%d file, tổng n = %d, hợp lệ %d/%d, trung bình %.1f s mỗi file" % (len(R), tong, sum(r["hop_le"] for r in R), len(R), sum(r["giay"] for r in R) / len(R)))
    cuoi = sorted((max((s for s, _, _ in r["moc"]), default=0), r["file"]) for r in R)
    print("Lúc n tăng lần cuối: trung vị %.1f s, muộn nhất %.1f s (%s)" % (cuoi[len(cuoi) // 2][0], *cuoi[-1]))
    print("\nDừng ở một mốc cố định:\n  %6s %9s %12s" % ("giây", "mất bộ", "file bị mất"))
    for t in [giay * k / 10 for k in range(1, 10)]:
        print("  %6.0f %9d %12d" % (t, tong - sum(n_luc(r, t) for r in R), sum(n_luc(r, t) < r["n"] for r in R)))
    print("\nDừng khi lâu không tăng:\n  %10s %10s %9s %12s %10s" % ("sớm nhất", "chờ (s)", "mất bộ", "file bị mất", "giây TB"))
    for a in (0.2, 0.4, 0.5):
        for b in (0.1, 0.2, 0.3):
            d = [giay_dung(r, a * giay, b * giay) for r in R]
            print("  %10.0f %10.0f %9d %12d %10.1f" % (a * giay, b * giay, tong - sum(n_luc(r, t) for r, t in zip(R, d)),
                                                    sum(n_luc(r, t) < r["n"] for r, t in zip(R, d)), sum(d) / len(d)))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--giay", type=float, default=100)
    ap.add_argument("--so_file", type=int, default=40)
    ap.add_argument("--ra", default=os.path.join(ROOT, "out", "p004", "moc_thoi_gian.jsonl"))
    ap.add_argument("--xem", action="store_true")
    a = ap.parse_args()
    man = json.load(open(os.path.join(ROOT, "bench", "manifests", "dev.json"), encoding="utf-8"))["tests"]
    files = [os.path.basename(t["path"])[:-5] for t in man][:a.so_file]
    kq = doc(a.ra, a.giay)
    if not a.xem:
        if not os.path.exists(SOLVER):
            sys.exit("Không thấy %s. Hãy chạy bash out/chay_p004.sh một lần để biên dịch." % SOLVER)
        if shutil.which("caffeinate"):
            subprocess.Popen(["caffeinate", "-i", "-s", "-w", str(os.getpid())])
        con = [f for f in files if f not in kq]
        print("Đã có %d file, còn %d file, khoảng %.0f phút." % (len(files) - len(con), len(con), len(con) * (a.giay + 3) / 60), flush=True)
        tam = a.ra + ".tam.json"
        try:
            for i, f in enumerate(con, 1):
                r = do_mot_file(f, a.giay, tam)
                with open(a.ra, "a", encoding="utf-8") as g:
                    g.write(json.dumps(r, ensure_ascii=False) + "\n")
                kq[f] = r
                print("[%s] %d/%d  %s  n=%d (cận trên %d), tăng lần cuối ở %.1f s%s" % (
                    time.strftime("%H:%M"), i, len(con), f, r["n"], r["n_ub"], max((s for s, _, _ in r["moc"]), default=0), "" if r["hop_le"] else "  KHÔNG HỢP LỆ"), flush=True)
        except KeyboardInterrupt:
            print("\nĐã dừng. Chạy lại lệnh cũ để tiếp tục.")
        finally:
            if os.path.exists(tam):
                os.remove(tam)
    bang({f: r for f, r in kq.items() if f in files}, a.giay)


if __name__ == "__main__":
    main()
