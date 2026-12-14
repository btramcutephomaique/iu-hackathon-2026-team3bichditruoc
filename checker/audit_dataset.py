"""
audit_dataset.py - kiem tra thu muc file input (*.json) co dung format cua de bai khong.

    python -I audit_dataset.py <thu_muc>            # quet de quy moi *.json
    python -I audit_dataset.py <thu_muc> --btc      # them khoang so lieu cua dataset BTC
                                                     # (6-16 loai, 9-40 manh/bo, 4-96 dinh)

Kiem tra: key dung, L=6000 W=1500, id duy nhat, quantity nguyen >= 1, radius nguyen >= 1,
3..256 dinh, nguoc chieu kim dong ho, dien tich > 0, khong dinh trung, da giac don (khong tu cat),
bbox sat goc (0,0), <= 6 chu so thap phan, <= 30 loai, <= 40 manh/bo, + validate_problem cua checker.
Thoat ma 0 neu sach, 1 neu co loi. Chi dung thu vien chuan.
"""
import collections
import glob
import json
import math
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import checker  # noqa: E402


def area(p):
    return sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1]
               for i in range(len(p))) / 2


def self_intersects(v):
    """Dung ham do khoang cach cua checker: hai canh khong ke nhau khong duoc cham nhau."""
    n = len(v)
    for i in range(n):
        for j in range(i + 1, n):
            if j == i + 1 or (i == 0 and j == n - 1):
                continue
            if checker.segments_touch_or_cross(v[i], v[(i + 1) % n], v[j], v[(j + 1) % n]):
                return True
    return False


def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    btc = "--btc" in sys.argv
    if not args:
        print(__doc__)
        sys.exit(2)
    files = sorted(glob.glob(os.path.join(args[0], "**", "*.json"), recursive=True))
    counts = collections.Counter()
    examples = collections.defaultdict(list)
    stats = collections.defaultdict(list)

    def bad(key, path):
        counts[key] += 1
        if len(examples[key]) < 3:
            examples[key].append(os.path.basename(path))

    for path in files:
        raw = open(path, encoding="utf-8").read()
        data = json.loads(raw)
        if set(data) != {"L", "W", "pieces"}:
            bad("top-level keys", path)
            continue
        if data["L"] != 6000 or data["W"] != 1500:
            bad("L/W != 6000/1500", path)
        for msg in checker.validate_problem(data):
            bad("validate_problem: " + re.sub(r"\[\d+\]", "[i]", msg), path)
        pieces = data["pieces"]
        total = sum(p["quantity"] for p in pieces if isinstance(p.get("quantity"), int))
        stats["types"].append(len(pieces))
        stats["pieces/set"].append(total)
        if len(pieces) > 30:
            bad(">30 types", path)
        if total > 40:
            bad(">40 pieces per set", path)
        if btc and not (6 <= len(pieces) <= 16 and 8 <= total <= 40):
            bad("outside BTC ranges (types 6-16 / pieces 8-40)", path)
        if re.search(r"\d\.\d{7,}", raw):
            bad(">6 decimals", path)
        for p in pieces:
            if set(p) not in ({"id", "quantity", "vertices"}, {"id", "quantity", "radius"}):
                bad("piece keys", path)
                continue
            if "radius" in p:
                if not isinstance(p["radius"], int):
                    bad("radius not integer", path)
                stats["circles"].append(1)
                continue
            v = p["vertices"]
            try:
                pts = [(float(x), float(y)) for x, y in v]
            except (TypeError, ValueError):
                bad("vertex format", path)
                continue
            stats["vertices"].append(len(pts))
            if btc and not 4 <= len(pts) <= 96:
                bad("vertices outside BTC range 4-96", path)
            if len(pts) < 3 or len(pts) > 256:
                bad("vertex count not in 3..256", path)
            if area(pts) <= 0:
                bad("not CCW / area <= 0", path)
            if any(pts[i] == pts[(i + 1) % len(pts)] for i in range(len(pts))):
                bad("consecutive duplicate vertex", path)
            if len(set(pts)) != len(pts):
                bad("repeated vertex", path)
            if min(x for x, _ in pts) != 0 or min(y for _, y in pts) != 0:
                bad("bbox not at origin", path)
            if self_intersects(pts):
                bad("self-intersecting polygon", path)

    print(f"{len(files)} files in {args[0]}")
    for key, values in sorted(stats.items()):
        print(f"  {key}: min {min(values)}  max {max(values)}  total {sum(values)}")
    if counts:
        print("PROBLEMS:")
        for key, n in counts.items():
            print(f"  {key}: {n}  e.g. {examples[key]}")
        sys.exit(1)
    print("OK: no problems")


if __name__ == "__main__":
    main()
