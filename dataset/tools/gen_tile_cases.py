"""
gen_tile_cases.py - sinh 20 ca test rieng cho huong "lat gach (tile)" vao dataset/tile_cases.

Day KHONG phai du lieu cua BTC. Cung format input cua BTC (xem gen_extra.py). Dung lai ham hinh hoc
cua gen_extra.py. Seed co dinh, chay lai cho ket qua giong het.

5 ho x 4 file:
  identical_many   ca THUAN LOI cho tile: 1-3 loai manh, tong 36-40 manh (nhieu ban sao giong het)
  all_distinct     ca BAT LOI cho tile: 18-30 loai manh lom/khong deu, moi loai 1-2 ban sao
  thin_long        manh dai mong (1200-2900 x 30-120 mm), vai manh nho di kem
  near_sheet_half  1 manh gan nua tam vai (n chi 1-3 bo), vai manh nho di kem
  perfect_tile     tam giac vuong + chu nhat cung kich thuoc, hai tam giac ghep thanh dung 1 chu nhat:
                   co loi lat gan hoan hao, de kiem tra bo dung khoi/vector lat

Chay:   python dataset/tools/gen_tile_cases.py            # ghi vao dataset/tile_cases
        python dataset/tools/gen_tile_cases.py <thu_muc>
Kiem tra: python -I checker/audit_dataset.py dataset/tile_cases
"""
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import gen_extra as g  # noqa: E402


def sc_identical_many(rng):
    b = g.Builder(rng)
    k = rng.randint(1, 3)
    total = rng.randint(36, 40)
    for q in g.split_qty(rng, k, total):
        b.poly_retry(lambda: g.random_piece(rng, (50, 220)), q, "same")
    return b


def sc_all_distinct(rng):
    b = g.Builder(rng)
    k = rng.randint(18, 30)
    qty = [1] * k
    for _ in range(rng.randint(0, 40 - k)):
        qty[rng.randrange(k)] += 1
    for q in qty:
        if rng.random() < 0.6:
            b.poly_retry(lambda: g.blob(rng, rng.randint(12, 40), rng.uniform(40, 170), 0.35), q, "blob")
        else:
            b.poly_retry(lambda: g.random_piece(rng, (60, 260)), q, "p")
    return b


def sc_thin_long(rng):
    b = g.Builder(rng)
    for _ in range(rng.randint(3, 6)):
        length = rng.uniform(1200, 2900)
        thick = rng.uniform(30, 120)
        shear = rng.uniform(-0.15, 0.15) * length
        pts = [(0, 0), (length, 0), (length + shear, thick), (shear, thick)]
        pts = g.rotate(pts, rng.uniform(-0.05, 0.05))
        b.poly_retry(lambda pts=pts: pts, rng.randint(1, 2), "thin")
    for _ in range(rng.randint(2, 5)):
        b.poly_retry(lambda: g.random_piece(rng, (60, 260)), rng.randint(1, 3), "small")
    return b


def sc_near_sheet_half(rng):
    b = g.Builder(rng)
    w = rng.uniform(2200, 2800)
    h = rng.uniform(1150, 1400)
    b.poly_retry(lambda: g.near_rect(rng, w, h, 0.03), 1, "big")
    for _ in range(rng.randint(3, 8)):
        b.poly_retry(lambda: g.random_piece(rng, (60, 300)), rng.randint(1, 3), "small")
    return b


def sc_perfect_tile(rng):
    """Tam giac vuong a x b (qty chan) + chu nhat a x b: 2 tam giac ghep thanh 1 chu nhat."""
    b = g.Builder(rng)
    a = rng.randint(180, 420)
    c = rng.randint(90, 260)
    tri = [(0, 0), (a, 0), (0, c)]
    pairs = rng.randint(3, 10)
    b.poly_retry(lambda: tri, 2 * pairs, "tri")
    b.poly_retry(lambda: g.rect(a, c), rng.randint(2, 10), "rect")
    return b


FAMILIES = [
    ("identical_many", sc_identical_many, 4),
    ("all_distinct", sc_all_distinct, 4),
    ("thin_long", sc_thin_long, 4),
    ("near_sheet_half", sc_near_sheet_half, 4),
    ("perfect_tile", sc_perfect_tile, 4),
]


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(here, "..", "tile_cases")
    os.makedirs(out, exist_ok=True)
    for old in os.listdir(out):
        if old.startswith("tile_") and old.endswith(".json"):
            os.remove(os.path.join(out, old))
    count = 0
    for si, (name, fn, copies) in enumerate(FAMILIES):
        for v in range(copies):
            for attempt in range(300):
                rng = random.Random(20261215 + si * 1000 + v * 10 + attempt)
                pieces = fn(rng).pieces
                if g.within_limits(pieces):
                    break
            else:
                raise SystemExit(f"khong sinh duoc {name} #{v}")
            g.dump(os.path.join(out, f"tile_{count:03d}_{name}_{v}.json"), {"pieces": pieces})
            count += 1
    print(f"da sinh {count} file vao {os.path.abspath(out)}")


if __name__ == "__main__":
    main()
