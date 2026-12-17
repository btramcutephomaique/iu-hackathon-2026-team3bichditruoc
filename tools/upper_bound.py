#!/usr/bin/env python3
"""Cận trên số bộ có tính khe cắt 1 mm.

Nở mỗi mảnh ra 0,5 mm: các mảnh nở không chồng nhau và nằm trong tấm (L+1)x(W+1), nên
    n <= floor((L+1)(W+1) / tổng diện tích mảnh nở của một bộ).
Diện tích nở = A + r*P + r^2 * (sum góc/2 ở đỉnh lồi - sum tan(góc/2) ở đỉnh lõm), r = 0,5.

    python3 tools/upper_bound.py dataset/official/train/set_000002.json
"""
import math
import sys

import benchlib as bl

R = 0.5


def grown_area(pc):
    if "radius" in pc:
        return math.pi * (pc["radius"] + R) ** 2
    v = pc["vertices"]
    n = len(v)
    area = bl.checker.polygon_area(v)
    sgn = 1.0 if sum(v[i][0] * v[(i + 1) % n][1] - v[(i + 1) % n][0] * v[i][1] for i in range(n)) > 0 else -1.0
    per = corner = 0.0
    for i in range(n):
        a, b, c = v[i - 1], v[i], v[(i + 1) % n]
        u, w = (b[0] - a[0], b[1] - a[1]), (c[0] - b[0], c[1] - b[1])
        per += math.hypot(*w)
        th = sgn * math.atan2(u[0] * w[1] - u[1] * w[0], u[0] * w[0] + u[1] * w[1])
        corner += th / 2 if th >= 0 else -math.tan(min(-th, 3.0) / 2)
    return area + R * per + R * R * corner


def n_max(path):
    p = bl.load_json(path)
    s = sum(grown_area(pc) * pc["quantity"] for pc in p["pieces"])
    return int((p["L"] + 1) * (p["W"] + 1) / s + 1e-9), (p["L"] + 1) * (p["W"] + 1) / s


if __name__ == "__main__":
    for f in sys.argv[1:]:
        n, x = n_max(f)
        print("%s  n_max=%d (%.2f)  n_ub khong khe=%d" % (f, n, x, bl.features(f)["n_ub"]))
