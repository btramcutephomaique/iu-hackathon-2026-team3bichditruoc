#!/usr/bin/env python3
"""exp_summary.py - cap nhat khoi "Tom tat" trong experiments.md tu experiments/*/result_*.json.

    python tools/exp_summary.py          # ghi de noi dung giua <!-- SUMMARY:START --> va <!-- SUMMARY:END -->
    python tools/exp_summary.py --print  # chi in ra
    python tools/exp_summary.py --all    # moi thu muc (mac dinh chi tien to cua phien hien tai, PREFIX)

Khong sua phan nao khac cua experiments.md. Cac so trong bang lay thang tu file ket qua cua bench.py (khong go tay).
"""
import glob
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
START, END = "<!-- SUMMARY:START -->", "<!-- SUMMARY:END -->"
# Phien 5: chi tom tat thu muc experiments/S5_* (phien 4 nam o research/session4_experiments.md).
PREFIX = "S5_"


def build():
    pat = "*" if "--all" in sys.argv else PREFIX + "*"
    rows = [json.load(open(p, encoding="utf-8"))
            for p in sorted(glob.glob(os.path.join(ROOT, "experiments", pat, "result_*.json")))]
    if not rows:
        return "Chưa có thí nghiệm nào (chưa có file `experiments/*/result_*.json`)."
    lines = ["| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |",
             "|---|---|---|---|---|---|---|---|"]
    best = {}
    for r in rows:
        s, c = r["summary"], r.get("compare")
        delta = "—" if not c else "%+.4f [%+.4f, %+.4f]" % (c["mean_delta"], c["ci_low"], c["ci_high"])
        lines.append("| %s | %s | %s · %g | %s | %.4f | %s | %d/%d | %s%s |" % (
            r.get("exp") or "—", r.get("title") or "", r["label"], r["effort"], r["verdict"], s["wmean_score"], delta,
            s["n_ok"], s["n_tests"], (r.get("git_commit") or "?")[:7], " (dirty)" if r.get("git_dirty") else ""))
        if r["verdict"] in ("GIỮ", "ĐẠT") and r["label"] in ("dev", "val"):
            best[r["label"]] = (r.get("exp"), s["wmean_score"])
    head = "Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): " + (
        "; ".join("%s: %s, điểm %.4f" % (k, v[0], v[1]) for k, v in sorted(best.items())) if best else "chưa có")
    return head + "\n\n" + "\n".join(lines)


def main():
    text = build()
    if "--print" in sys.argv:
        print(text)
        return
    path = os.path.join(ROOT, "experiments.md")
    doc = open(path, encoding="utf-8").read()
    a, b = doc.find(START), doc.find(END)
    if a < 0 or b < 0:
        sys.exit("experiments.md thiếu cặp %s ... %s" % (START, END))
    open(path, "w", encoding="utf-8").write(doc[:a + len(START)] + "\n" + text + "\n" + doc[b:])
    print("Đã cập nhật khối tóm tắt trong experiments.md")


if __name__ == "__main__":
    try:
        sys.stdout.reconfigure(encoding="utf-8")
    except Exception:
        pass
    main()
