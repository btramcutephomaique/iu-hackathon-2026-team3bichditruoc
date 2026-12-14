"""
gen_extra.py - sinh dataset bo sung (dataset/extra) cho IT Hackathon 2026.

Day KHONG phai du lieu cua BTC. Moi file cung format input cua BTC:
  L=6000, W=1500, pieces = [{id, quantity, vertices | radius}]
  vertices nguoc chieu kim dong ho, da giac don, bbox sat goc (0,0), <= 6 chu so thap phan.

Muc tieu: phu cac truong hop dataset BTC khong co (hinh tron, manh lom manh, manh rat nho / rat lon,
da giac 256 dinh, dinh thang hang, 1 loai x 40 manh, 30 loai, kim tam giac, cap manh guong L/R...).

Chay (seed co dinh, ket qua tai lap duoc):
    python gen_extra.py                 # ghi vao ../extra
    python gen_extra.py <thu_muc_ra>
Chi dung thu vien chuan.
"""
import json
import math
import os
import random
import sys

L, W = 6000, 1500
MAX_VERTS = 256


# ---------------------------------------------------------------- hinh hoc
def signed_area(p):
    return sum(p[i][0] * p[(i + 1) % len(p)][1] - p[(i + 1) % len(p)][0] * p[i][1]
               for i in range(len(p))) / 2.0


def _cross(o, a, b):
    return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])


def _on_seg(a, b, p):
    return min(a[0], b[0]) <= p[0] <= max(a[0], b[0]) and min(a[1], b[1]) <= p[1] <= max(a[1], b[1])


def _seg_touch(a, b, c, d):
    d1, d2, d3, d4 = _cross(a, b, c), _cross(a, b, d), _cross(c, d, a), _cross(c, d, b)
    if ((d1 > 0) != (d2 > 0)) and ((d3 > 0) != (d4 > 0)) and d1 * d2 != 0 and d3 * d4 != 0:
        return True
    return ((d1 == 0 and _on_seg(a, b, c)) or (d2 == 0 and _on_seg(a, b, d)) or
            (d3 == 0 and _on_seg(c, d, a)) or (d4 == 0 and _on_seg(c, d, b)))


def is_simple(p):
    """Da giac don: cac canh khong ke nhau khong duoc cham/cat nhau; canh ke nhau chi chung dau mut."""
    n = len(p)
    for i in range(n):
        a, b = p[i], p[(i + 1) % n]
        for j in range(i + 1, n):
            c, d = p[j], p[(j + 1) % n]
            if j == i + 1 or (i == 0 and j == n - 1):
                # canh ke nhau: khong duoc chong len nhau (3 diem thang hang quay dau)
                shared = b if j == i + 1 else a
                other1 = a if j == i + 1 else b
                other2 = d if j == i + 1 else c
                if _cross(shared, other1, other2) == 0:
                    v1 = (other1[0] - shared[0], other1[1] - shared[1])
                    v2 = (other2[0] - shared[0], other2[1] - shared[1])
                    if v1[0] * v2[0] + v1[1] * v2[1] > 0:
                        return False
                continue
            if _seg_touch(a, b, c, d):
                return False
    return True


def finalize(points):
    """Dich bbox ve goc, lam tron 6 so le, kiem tra hop le. Tra ve None neu khong dung duoc."""
    if signed_area(points) < 0:
        points = points[::-1]
    mx = min(x for x, _ in points)
    my = min(y for _, y in points)
    pts = [[round(x - mx, 6) + 0.0, round(y - my, 6) + 0.0] for x, y in points]
    n = len(pts)
    if not 3 <= n <= MAX_VERTS:
        return None
    for i in range(n):
        a, b = pts[i], pts[(i + 1) % n]
        if math.hypot(a[0] - b[0], a[1] - b[1]) < 0.01:
            return None
    if signed_area(pts) < 1.0 or not is_simple([tuple(q) for q in pts]):
        return None
    return pts


def mirror(pts):
    """Anh guong qua truc y (khong lat lai trong bai toan => day la LOAI MANH RIENG)."""
    return finalize([(-x, y) for x, y in pts][::-1])


# ---------------------------------------------------------------- tao hinh
def rect(w, h):
    return [(0, 0), (w, 0), (w, h), (0, h)]


def near_rect(rng, w, h, jitter=0.02):
    j = lambda s: rng.uniform(-jitter, jitter) * s
    return [(j(w), j(h)), (w + j(w), j(h)), (w + j(w), h + j(h)), (j(w), h + j(h))]


def needle(rng, length, base):
    """Tam giac nhon, manh."""
    return [(0, 0), (length, rng.uniform(0, base)), (rng.uniform(0, length * 0.1), base)]


def star(rng, k, r_out, r_in):
    """Ngoi sao k canh, lom manh."""
    pts = []
    for i in range(2 * k):
        ang = math.pi * i / k
        r = r_out if i % 2 == 0 else r_in
        pts.append((r * math.cos(ang), r * math.sin(ang)))
    return pts


def comb(teeth, tw, gap, th, base_h):
    """Cai luoc: thanh ngang + cac rang."""
    width = teeth * tw + (teeth - 1) * gap
    pts = [(0, 0), (width, 0), (width, base_h)]
    for t in range(teeth - 1, -1, -1):
        x1 = t * (tw + gap)
        x0 = x1 + tw
        pts += [(x0, base_h), (x0, base_h + th), (x1, base_h + th), (x1, base_h)]
    pts.append((0, base_h))
    # bo diem lap
    out = []
    for p in pts:
        if not out or p != out[-1]:
            out.append(p)
    if out[0] == out[-1]:
        out.pop()
    return out


def l_shape(a, b, t):
    return [(0, 0), (a, 0), (a, t), (t, t), (t, b), (0, b)]


def u_shape(w, h, t):
    return [(0, 0), (w, 0), (w, h), (w - t, h), (w - t, t), (t, t), (t, h), (0, h)]


def spiral_c(rng, outer, thick, gap_deg, n):
    """Hinh chu C day (vong cung co mieng ho): nhieu dinh, lom."""
    a0 = math.radians(gap_deg / 2)
    a1 = 2 * math.pi - a0
    outer_pts = [(outer * math.cos(a0 + (a1 - a0) * i / (n - 1)),
                  outer * math.sin(a0 + (a1 - a0) * i / (n - 1))) for i in range(n)]
    inner = outer - thick
    inner_pts = [(inner * math.cos(a1 - (a1 - a0) * i / (n - 1)),
                  inner * math.sin(a1 - (a1 - a0) * i / (n - 1))) for i in range(n)]
    return outer_pts + inner_pts


def blob(rng, n, radius, noise):
    """Hinh ngoi sao-radial ngau nhien, n dinh (den 256), don vi."""
    angs = sorted(rng.uniform(0, 2 * math.pi) for _ in range(n))
    return [(radius * (1 + rng.uniform(-noise, noise)) * math.cos(a),
             radius * (1 + rng.uniform(-noise, noise)) * math.sin(a)) for a in angs]


def regular(n, radius):
    return [(radius * math.cos(2 * math.pi * i / n), radius * math.sin(2 * math.pi * i / n))
            for i in range(n)]


def with_collinear(rng, pts, per_edge):
    """Chen them dinh thang hang len moi canh (de thu checker voi dinh thang hang)."""
    out = []
    n = len(pts)
    for i in range(n):
        a, b = pts[i], pts[(i + 1) % n]
        out.append(a)
        for t in sorted(rng.uniform(0.1, 0.9) for _ in range(rng.randint(0, per_edge))):
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    return out


def rotate(pts, theta):
    c, s = math.cos(theta), math.sin(theta)
    return [(x * c - y * s, x * s + y * c) for x, y in pts]


def random_piece(rng, scale=(30, 400)):
    kind = rng.choice(["rect", "near", "l", "u", "star", "comb", "blob", "needle", "regular"])
    s = rng.uniform(*scale)
    if kind == "rect":
        p = rect(s, s * rng.uniform(0.3, 2.5))
    elif kind == "near":
        p = near_rect(rng, s, s * rng.uniform(0.3, 2.5))
    elif kind == "l":
        p = l_shape(s, s * rng.uniform(0.6, 1.6), s * rng.uniform(0.15, 0.4))
    elif kind == "u":
        p = u_shape(s, s * rng.uniform(0.6, 1.4), s * rng.uniform(0.12, 0.3))
    elif kind == "star":
        p = star(rng, rng.randint(4, 10), s / 2, s / 2 * rng.uniform(0.25, 0.6))
    elif kind == "comb":
        p = comb(rng.randint(3, 8), s / 12, s / 14, s / 2, s / 6)
    elif kind == "blob":
        p = blob(rng, rng.randint(8, 60), s / 2, 0.3)
    elif kind == "needle":
        p = needle(rng, s, s * 0.08)
    else:
        p = regular(rng.randint(5, 24), s / 2)
    return rotate(p, rng.uniform(0, 2 * math.pi)) if rng.random() < 0.5 else p


# ---------------------------------------------------------------- kich ban
class Builder:
    def __init__(self, rng):
        self.rng = rng
        self.pieces = []

    def poly(self, pts, qty, tag):
        for _ in range(60):
            fin = finalize(pts)
            if fin is not None:
                self.pieces.append({"id": f"{tag}{len(self.pieces)}", "quantity": qty, "vertices": fin})
                return fin
            pts = pts  # khong doi: neu fail thi caller se thu hinh khac
            break
        return None

    def poly_retry(self, make, qty, tag):
        for _ in range(100):
            if self.poly(make(), qty, tag) is not None:
                return True
        return False

    def circle(self, radius, qty, tag="circle"):
        self.pieces.append({"id": f"{tag}{len(self.pieces)}", "quantity": int(qty), "radius": int(radius)})


def set_area(pieces):
    tot = 0.0
    for p in pieces:
        a = math.pi * p["radius"] ** 2 if "radius" in p else abs(signed_area(p["vertices"]))
        tot += a * p["quantity"]
    return tot


def split_qty(rng, n_types, total):
    """Chia `total` manh cho n_types loai, moi loai >= 1."""
    q = [1] * n_types
    for _ in range(total - n_types):
        q[rng.randrange(n_types)] += 1
    return q


def sc_circles_only(rng):
    b = Builder(rng)
    k = rng.randint(1, 5)
    for q in split_qty(rng, k, rng.randint(k, 30)):
        b.circle(rng.choice([1, 2, 5, 10, 25, 50, 100, 200, 300, 450]), q)
    return b


def sc_mixed_circles(rng):
    b = Builder(rng)
    for _ in range(rng.randint(2, 5)):
        b.circle(rng.randint(8, 250), rng.randint(1, 4))
    for _ in range(rng.randint(3, 8)):
        b.poly_retry(lambda: random_piece(rng), rng.randint(1, 3), "p")
    return b


def sc_concave(rng):
    b = Builder(rng)
    for _ in range(rng.randint(5, 10)):
        kind = rng.choice(["star", "comb", "u", "l", "c"])
        s = rng.uniform(120, 500)
        if kind == "star":
            mk = lambda s=s: star(rng, rng.randint(5, 14), s / 2, s / 2 * rng.uniform(0.15, 0.4))
        elif kind == "comb":
            mk = lambda s=s: comb(rng.randint(4, 12), s / 16, s / 20, s / 1.5, s / 8)
        elif kind == "u":
            mk = lambda s=s: u_shape(s, s, s * rng.uniform(0.08, 0.2))
        elif kind == "l":
            mk = lambda s=s: l_shape(s, s * 1.3, s * rng.uniform(0.08, 0.2))
        else:
            mk = lambda s=s: spiral_c(rng, s / 2, s * rng.uniform(0.08, 0.2), rng.uniform(15, 60), rng.randint(10, 60))
        b.poly_retry(mk, rng.randint(1, 4), kind)
    return b


def sc_tiny_and_huge(rng):
    b = Builder(rng)
    for _ in range(rng.randint(2, 4)):  # rat nho
        s = rng.uniform(2, 12)
        b.poly_retry(lambda s=s: random_piece(rng, (s, s)), rng.randint(2, 8), "tiny")
    b.circle(rng.randint(1, 4), rng.randint(2, 6), "dot")
    for _ in range(rng.randint(1, 2)):  # rat lon (van lot trong vai 6000x1500 neu xoay)
        w = rng.uniform(900, 1450)
        h = rng.uniform(2500, 5800)
        b.poly_retry(lambda w=w, h=h: near_rect(rng, w, h, 0.01), 1, "huge")
    for _ in range(rng.randint(1, 3)):
        b.poly_retry(lambda: random_piece(rng, (80, 300)), rng.randint(1, 3), "mid")
    return b


def sc_many_vertices(rng):
    b = Builder(rng)
    for n in [256, 256, rng.randint(150, 255), rng.randint(100, 200)]:
        r = rng.uniform(80, 500)
        if rng.random() < 0.5:
            b.poly_retry(lambda n=n, r=r: blob(rng, n, r, 0.25), rng.randint(1, 3), "blob")
        else:
            b.poly_retry(lambda n=n, r=r: regular(n, r), rng.randint(1, 3), "reg")
    for _ in range(rng.randint(1, 3)):
        b.poly_retry(lambda: random_piece(rng), 1, "p")
    return b


def sc_collinear(rng):
    b = Builder(rng)
    for _ in range(rng.randint(4, 9)):
        b.poly_retry(lambda: with_collinear(rng, random_piece(rng), rng.randint(1, 6))[:MAX_VERTS],
                     rng.randint(1, 4), "col")
    return b


def sc_single_type_40(rng):
    b = Builder(rng)
    b.poly_retry(lambda: random_piece(rng, (60, 350)), 40, "only")
    return b


def sc_single_piece(rng):
    b = Builder(rng)
    b.poly_retry(lambda: random_piece(rng, (200, 900)), 1, "solo")
    return b


def sc_30_types(rng):
    b = Builder(rng)
    for _ in range(30):
        b.poly_retry(lambda: random_piece(rng, (40, 300)), 1, "t")
    # 10 manh con lai: tang so luong ngau nhien (tong <= 40)
    for _ in range(10):
        b.pieces[rng.randrange(30)]["quantity"] += 1
    return b


def sc_near_rect(rng):
    b = Builder(rng)
    for _ in range(rng.randint(5, 12)):
        w, h = rng.uniform(40, 600), rng.uniform(40, 600)
        b.poly_retry(lambda w=w, h=h: near_rect(rng, w, h, rng.choice([0.0, 0.003, 0.02, 0.05])),
                     rng.randint(1, 4), "nr")
    return b


def sc_needles(rng):
    b = Builder(rng)
    for _ in range(rng.randint(4, 9)):
        length = rng.uniform(150, 1200)
        b.poly_retry(lambda length=length: rotate(needle(rng, length, length * rng.uniform(0.01, 0.06)),
                                                  rng.uniform(0, 6.28)),
                     rng.randint(1, 4), "needle")
    return b


def sc_mirror_pairs(rng):
    b = Builder(rng)
    for _ in range(rng.randint(3, 7)):
        base = None
        for _ in range(100):
            base = finalize(random_piece(rng, (60, 450)))
            # chi lay hinh khong doi xung guong de L va R that su khac nhau
            if base and mirror(base) and mirror(base) != base:
                break
            base = None
        if base is None:
            continue
        q = rng.randint(1, 3)
        b.pieces.append({"id": f"L{len(b.pieces)}", "quantity": q, "vertices": base})
        b.pieces.append({"id": f"R{len(b.pieces)}", "quantity": q, "vertices": mirror(base)})
    return b


def sc_random_mix(rng):
    b = Builder(rng)
    for _ in range(rng.randint(6, 16)):
        if rng.random() < 0.15:
            b.circle(rng.randint(5, 200), rng.randint(1, 3))
        else:
            b.poly_retry(lambda: random_piece(rng), rng.randint(1, 3), "p")
    return b


SCENARIOS = [
    ("circles_only", sc_circles_only, 4),
    ("mixed_circles", sc_mixed_circles, 4),
    ("concave", sc_concave, 5),
    ("tiny_huge", sc_tiny_and_huge, 4),
    ("many_vertices", sc_many_vertices, 3),
    ("collinear", sc_collinear, 3),
    ("one_type_40", sc_single_type_40, 3),
    ("single_piece", sc_single_piece, 2),
    ("types_30", sc_30_types, 3),
    ("near_rect", sc_near_rect, 3),
    ("needles", sc_needles, 3),
    ("mirror_pairs", sc_mirror_pairs, 4),
    ("random_mix", sc_random_mix, 4),
]


def within_limits(pieces):
    return (1 <= len(pieces) <= 30 and sum(p["quantity"] for p in pieces) <= 40
            and 0 < set_area(pieces) <= 0.9 * L * W)


def dump(path, problem):
    """Ghi JSON giong style cua BTC: moi manh mot dong."""
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write('{"L":%d,"W":%d,"pieces":[\n' % (L, W))
        rows = []
        for p in problem["pieces"]:
            rows.append(json.dumps(p, separators=(",", ":")))
        f.write(",\n".join(rows))
        f.write("\n]}\n")


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "extra")
    os.makedirs(out, exist_ok=True)
    for old in os.listdir(out):
        if old.startswith("extra_") and old.endswith(".json"):
            os.remove(os.path.join(out, old))
    count = 0
    for si, (name, fn, copies) in enumerate(SCENARIOS):
        for v in range(copies):
            for attempt in range(200):
                rng = random.Random(20260000 + si * 1000 + v * 10 + attempt)
                pieces = fn(rng).pieces
                if within_limits(pieces):
                    break
            else:
                raise SystemExit(f"khong sinh duoc {name} #{v}")
            dump(os.path.join(out, f"extra_{count:03d}_{name}_{v}.json"), {"pieces": pieces})
            count += 1
    print(f"da sinh {count} file vao {os.path.abspath(out)}")


if __name__ == "__main__":
    main()
