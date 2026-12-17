#!/usr/bin/env python3
"""So sánh bản cũ và bản mới trên 40 file train (tầng dev), DỪNG LÚC NÀO CŨNG ĐƯỢC, chạy lại là làm tiếp.

    python3 tools/so_sanh.py            # chạy tiếp các file còn thiếu rồi in bảng
    python3 tools/so_sanh.py --report   # chỉ in bảng từ kết quả đã có
Mỗi file: bản cũ rồi bản mới, hạn 100 s, chấm bằng checker. Lượt bị máy ngủ chen ngang (> 115 s) bị bỏ và chạy lại.
"""
import json
import os
import subprocess
import sys
import time

import benchlib as bl
import upper_bound

OUT = os.path.join(bl.ROOT, "experiments", "P003", "so_sanh_dev.json")
BIN = os.path.join(bl.ROOT, "out", "bin")
TMP = os.path.join(bl.ROOT, "out", "so_sanh_tmp.json")


def run(binary, test):
    for _ in range(3):
        t0 = time.time()
        p = subprocess.run([os.path.join(BIN, binary), os.path.join(bl.ROOT, test), TMP, "--effort", "1", "--seed", "1"], capture_output=True)
        el = time.time() - t0
        if p.returncode < 0:
            sys.exit("Solver bi ngat, dung lai. Chay lai lenh nay de tiep tuc.")
        if el <= 115:
            r = bl.checker.check_solution(bl.load_json(os.path.join(bl.ROOT, test)), bl.load_json(TMP))
            return {"n": r["n"] if r["valid"] else 0, "valid": r["valid"], "time": round(el, 1)}
    return {"n": 0, "valid": False, "time": round(el, 1)}


def report(res):
    done = {t: r for t, r in res.items() if "cu" in r and "moi" in r}
    if not done:
        return print("Chua co file nao xong ca hai ban.")
    print("%-12s %6s %5s %5s" % ("file", "n_max", "cu", "moi"))
    for t, r in done.items():
        d = r["moi"]["n"] - r["cu"]["n"]
        print("%-12s %6d %5d %5d %s" % (t[-15:-5], r["n_max"], r["cu"]["n"], r["moi"]["n"], "%+d" % d if d else ""))
    c, m = [r["cu"]["n"] for r in done.values()], [r["moi"]["n"] for r in done.values()]
    print("\n%d/40 file | tong bo: cu %d, moi %d (%+d) | tang %d, bang %d, giam %d | khong hop le: cu %d, moi %d | lau nhat ban moi %.1f s" % (
        len(done), sum(c), sum(m), sum(m) - sum(c), sum(b > a for a, b in zip(c, m)), sum(a == b for a, b in zip(c, m)),
        sum(b < a for a, b in zip(c, m)), sum(not r["cu"]["valid"] for r in done.values()),
        sum(not r["moi"]["valid"] for r in done.values()), max(r["moi"]["time"] for r in done.values())))


def main():
    res = bl.load_json(OUT) if os.path.exists(OUT) else {}
    if "--report" not in sys.argv:
        for it in bl.load_manifest(os.path.join(bl.BENCH_DIR, "manifests", "dev.json")):
            t = it["path"]
            r = res.setdefault(t, {"n_max": upper_bound.n_max(t)[0]})
            for key, binary in (("cu", "ban_cu"), ("moi", "ban_moi")):
                if key not in r:
                    r[key] = run(binary, t)
                    with open(OUT + ".tmp", "w", encoding="utf-8") as f:
                        json.dump(res, f, indent=1)
                    os.replace(OUT + ".tmp", OUT)
            print("%s  cu %d  moi %d" % (t[-15:-5], r["cu"]["n"], r["moi"]["n"]), flush=True)
    report(res)


if __name__ == "__main__":
    main()
