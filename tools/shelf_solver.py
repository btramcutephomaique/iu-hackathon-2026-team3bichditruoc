#!/usr/bin/env python3
"""shelf_solver.py - solver DO THU cho bench (KHONG phai baseline nghien cuu).

Xep hop bao (bbox) theo tung ke (shelf), chua toi uu gi. Luon hop le (cac bbox cach nhau >= 1.5 mm).
Dung de kiem tra ong dan bench.py/checker/manifest chay dung va de thu logic GIU/HOAN TAC.

    python tools/shelf_solver.py INPUT OUTPUT [--effort F] [--seed N]
Cong tac moi truong (de tao hai "phien ban" khac nhau):  SHELF_ROT=1 -> thu them xoay 90 do cho moi manh.
"""
import json
import os
import sys

GAP = 1.5


def bbox(pts):
    xs = [p[0] for p in pts]
    ys = [p[1] for p in pts]
    return min(xs), min(ys), max(xs), max(ys)


def main(argv):
    pos = [a for a in argv if not a.startswith("--")]
    # bo qua gia tri cua --effort/--seed
    clean, skip = [], False
    for a in argv:
        if skip:
            skip = False
        elif a in ("--effort", "--seed", "--deadline-s"):
            skip = True
        else:
            clean.append(a)
    inp, outp = clean[0], clean[1]
    prob = json.load(open(inp, encoding="utf-8"))
    L, W = prob["L"], prob["W"]
    use_rot = os.environ.get("SHELF_ROT", "0") == "1"

    items = []  # (piece_id, kind, data, w, h)
    for pc in prob["pieces"]:
        for _ in range(pc["quantity"]):
            if "radius" in pc:
                d = 2 * pc["radius"]
                items.append((pc["id"], "c", pc["radius"], d, d))
            else:
                x0, y0, x1, y1 = bbox(pc["vertices"])
                items.append((pc["id"], "p", pc["vertices"], x1 - x0, y1 - y0))
    items.sort(key=lambda it: -it[4])

    shelves = []  # [y, h, x]
    placements = []
    set_id = 0
    while True:
        trial_shelves = [list(s) for s in shelves]
        trial = []
        ok = True
        for pid, kind, data, w, h in items:
            options = [(w, h, False)] + ([(h, w, True)] if use_rot and kind == "p" else [])
            best = None
            for ow, oh, rot in options:
                for s in trial_shelves:
                    if oh <= s[1] + 1e-9 and s[2] + ow <= L + 1e-9:
                        cand = (s[2] + ow, oh, rot, ow, s)
                        if best is None or cand[0] < best[0]:
                            best = cand
                        break
            if best is None:
                for ow, oh, rot in options:
                    y = sum(s[1] + GAP for s in trial_shelves)
                    if ow <= L and y + oh <= W + 1e-9:
                        trial_shelves.append([y, oh, 0.0])
                        best = (ow, oh, rot, ow, trial_shelves[-1])
                        break
            if best is None:
                ok = False
                break
            _, oh, rot, ow, s = best
            x, y = s[2], s[0]
            s[2] += ow + GAP
            trial.append((pid, kind, data, rot, x, y))
        if not ok:
            break
        shelves = trial_shelves
        set_id += 1
        for pid, kind, data, rot, x, y in trial:
            if kind == "c":
                placements.append({"set_id": set_id, "piece_id": pid, "center": [x + data, y + data]})
            else:
                pts = [(-py, px) for px, py in data] if rot else [tuple(p) for p in data]
                x0, y0, _, _ = bbox(pts)
                placements.append({"set_id": set_id, "piece_id": pid,
                                   "vertices": [[px - x0 + x, py - y0 + y] for px, py in pts]})
    json.dump({"placements": placements}, open(outp, "w", encoding="utf-8"))
    sys.stderr.write('STATS {"work":%d,"cpu_s":0.0,"deadline_hit":false}\n' % len(placements))


if __name__ == "__main__":
    main(sys.argv[1:])
