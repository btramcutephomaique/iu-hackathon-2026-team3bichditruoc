#!/usr/bin/env python3
"""Baseline B0 solver: place complete sets one by one with bottom-left.

Usage:  python solver/solve.py input.json output.json

Idea (kept deliberately simple, a neutral yardstick for later experiments):
  1. Pieces of one set are sorted by area, largest first.
  2. Sets are placed one after another on the 6000 x 1500 sheet. Each piece goes
     to the position whose RIGHT edge is smallest (ties: lowest y), trying a few
     discrete rotations. Already-used space is simply "occupied"; later pieces
     may still fill holes left by earlier ones.
  3. When a piece of a set cannot be placed anywhere, that partial set is
     removed and we stop. Every completed set is a valid layout, so the solver
     always has something valid to write (also when the internal deadline hits).

Geometry: collision = "closer than GAP". Polygons are shapely polygons; a circle
is stored as its centre point plus a radius, so the circle distance is exact:
dist(circle, X) = dist(centre, X) - r. No polygon approximation of circles.
No mirroring is ever done (only rotation + translation).
"""
import json
import math
import sys
import time

import numpy as np
import shapely

# ---------------------------------------------------------------- parameters
GAP = 1.001                 # target cut gap (rule: >= 1 mm; we keep 0.001 margin)
ANGLES_DEG = (0, 90, 180, 270)   # discrete rotations tried for polygons
# Multi-start: the whole greedy run is repeated with these numbers of y start
# heights (per rotation) while time remains; the layout with most sets wins.
# The first entry is the single-run setting of E003.
N_Y_PORTFOLIO = (24, 20, 28, 16, 32, 12, 36, 18, 30, 22, 26, 14)
SLIDE_TOL = 0.25            # mm, precision of the final bisection slides
TIME_BUDGET = 90.0          # s, hard internal deadline (contest limit is 120 s)


class TimeUp(Exception):
    pass


# ---------------------------------------------------------------- piece shapes
class Orientation:
    """One rotated copy of a polygon, shifted so its bounding box starts at (0,0)."""

    def __init__(self, coords):
        mn = coords.min(axis=0)
        self.coords = coords - mn
        self.w, self.h = self.coords.max(axis=0)


class PieceType:
    def __init__(self, spec):
        self.id = spec["id"]
        self.quantity = int(spec["quantity"])
        self.is_circle = "radius" in spec
        if self.is_circle:
            self.r = float(spec["radius"])
            self.area = math.pi * self.r ** 2
            self.orients = [None]            # rotation does not matter
        else:
            self.r = 0.0
            pts = np.asarray(spec["vertices"], dtype=float)
            self.area = abs(shapely.area(shapely.polygons(pts)))
            self.orients = [Orientation(rotate(pts, a)) for a in ANGLES_DEG]

    def size(self, orient):
        """Bounding box (w, h) of this piece in the given orientation."""
        if self.is_circle:
            return 2 * self.r, 2 * self.r
        return orient.w, orient.h

    def geometry_at(self, orient, x, y):
        """Shapely geometry with bounding-box corner at (x, y). Circle -> centre point."""
        if self.is_circle:
            return shapely.points(x + self.r, y + self.r)
        return shapely.polygons(orient.coords + (x, y))


def rotate(pts, deg):
    """Rotate counter-clockwise about the origin. Exact for multiples of 90 degrees."""
    exact = {0: (1.0, 0.0), 90: (0.0, 1.0), 180: (-1.0, 0.0), 270: (0.0, -1.0)}
    c, s = exact.get(deg % 360, (math.cos(math.radians(deg)), math.sin(math.radians(deg))))
    return np.column_stack((c * pts[:, 0] - s * pts[:, 1], s * pts[:, 0] + c * pts[:, 1]))


# ---------------------------------------------------------------- the layout
class Layout:
    """Placed items: geometry, extra radius (circles) and bounding box arrays."""

    def __init__(self, L, W, capacity=4096):
        self.L, self.W = L, W
        self.n = 0
        self.geoms = np.empty(capacity, dtype=object)
        self.radii = np.zeros(capacity)
        self.boxes = np.zeros((capacity, 4))      # x0, y0, x1, y1 (circles: full disc)
        self.records = []                          # output entries, same order

    def add(self, geom, radius, box, record):
        if self.n == len(self.radii):              # grow arrays
            k = len(self.radii)
            self.geoms = np.concatenate([self.geoms, np.empty(k, dtype=object)])
            self.radii = np.concatenate([self.radii, np.zeros(k)])
            self.boxes = np.vstack([self.boxes, np.zeros((k, 4))])
        self.geoms[self.n], self.radii[self.n], self.boxes[self.n] = geom, radius, box
        self.records.append(record)
        self.n += 1

    def truncate(self, n):
        """Remove every item placed after the first n (used to drop a partial set)."""
        self.n = n
        del self.records[n:]

    def collisions(self, geom, radius, box):
        """Indices of placed items closer than GAP to the candidate (empty = fits)."""
        b = self.boxes[: self.n]
        x0, y0, x1, y1 = box
        near = np.nonzero((b[:, 0] < x1 + GAP) & (b[:, 2] > x0 - GAP) &
                          (b[:, 1] < y1 + GAP) & (b[:, 3] > y0 - GAP))[0]
        if near.size == 0:
            return near
        # dwithin(a, b, d) is True when distance <= d; for circles add the radii.
        hit = shapely.dwithin(self.geoms[near], geom, GAP + self.radii[near] + radius)
        return near[hit]


# ---------------------------------------------------------------- placement
class Placer:
    def __init__(self, layout, deadline, n_y):
        self.lay = layout
        self.deadline = deadline
        self.n_y = n_y                              # y start heights per rotation
        # Scan start per (piece type, orientation, y). Pieces are only ever added,
        # so the free space only shrinks: where a scan found nothing before, it
        # will find nothing now either, and the next scan may start there.
        self.scan_start = {}

    def check_time(self):
        if time.perf_counter() > self.deadline:
            raise TimeUp()

    def test(self, pt, orient, x, y):
        """Return (geometry, box, colliding indices) for piece pt at corner (x, y)."""
        w, h = pt.size(orient)
        geom = pt.geometry_at(orient, x, y)
        box = (x, y, x + w, y + h)
        return geom, box, self.lay.collisions(geom, pt.r, box)

    def fits(self, pt, orient, x, y):
        return self.test(pt, orient, x, y)[2].size == 0

    def leftmost_x(self, pt, orient, y, x_limit):
        """Scan right along height y; return the smallest feasible x found, or None.

        On a collision we jump just past the colliding item's bounding box
        (that position surely clears it), then bisect back left between the last
        blocked x and the first free x to close the remaining space.
        Stops early once the right edge would not beat x_limit.
        The scan starts where the previous scan with the same key ended.
        """
        w, _ = pt.size(orient)
        key = (id(pt), id(orient), y)
        x, blocked = self.scan_start.get(key, 0.0), None
        while x + w <= self.lay.L and x + w < x_limit:
            self.check_time()
            hits = self.test(pt, orient, x, y)[2]
            if hits.size == 0:
                if blocked is not None:
                    x = self.bisect(lambda v: self.fits(pt, orient, v, y), blocked, x)
                self.scan_start[key] = x
                return x
            blocked = x
            # max(...) guarantees progress: an item exactly GAP away (float rounding)
            # would otherwise send us back to the same x forever.
            x = max(float(self.lay.boxes[hits, 2].min()) + GAP, x + SLIDE_TOL)
        self.scan_start[key] = blocked if blocked is not None else x
        return None

    def bisect(self, ok, bad, good):
        """Move from a feasible value `good` toward an infeasible `bad`; keep feasible."""
        while abs(good - bad) > SLIDE_TOL:
            mid = 0.5 * (good + bad)
            if ok(mid):
                good = mid
            else:
                bad = mid
        return good

    def slide(self, pt, orient, x, y):
        """Compact: alternately drop down and push left while the piece stays feasible."""
        for _ in range(2):
            if y > 0:
                y = 0.0 if self.fits(pt, orient, x, 0.0) else \
                    self.bisect(lambda v: self.fits(pt, orient, x, v), 0.0, y)
            if x > 0:
                x = 0.0 if self.fits(pt, orient, 0.0, y) else \
                    self.bisect(lambda v: self.fits(pt, orient, v, y), 0.0, x)
        return x, y

    def place(self, pt, set_id):
        """Bottom-left placement minimising the right edge. Returns True if placed."""
        best = None                                   # (right edge, y, orient, x)
        for orient in pt.orients:
            w, h = pt.size(orient)
            if w > self.lay.L or h > self.lay.W:
                continue
            ys = np.unique(np.concatenate(([0.0, self.lay.W - h],
                                           np.linspace(0.0, self.lay.W - h, self.n_y))))
            for y in ys:
                limit = best[0] if best else math.inf
                x = self.leftmost_x(pt, orient, float(y), limit)
                if x is not None and (best is None or (x + w, y) < best[:2]):
                    best = (x + w, float(y), orient, x)
        if best is None:
            return False
        _, y, orient, x = best
        x, y = self.slide(pt, orient, x, y)
        geom, box, hits = self.test(pt, orient, x, y)
        assert hits.size == 0
        self.lay.add(geom, pt.r, box, (set_id, pt, orient, x, y))
        return True


# ---------------------------------------------------------------- main loop
def solve(problem, deadline, n_y):
    """One greedy run. Returns (records, pieces per set, number of complete sets)."""
    L, W = float(problem["L"]), float(problem["W"])
    types = [PieceType(p) for p in problem["pieces"]]
    one_set = sorted((t for t in types for _ in range(t.quantity)),
                     key=lambda t: -t.area)
    layout = Layout(L, W)
    placer = Placer(layout, deadline, n_y)
    n_sets = 0
    try:
        while True:
            start = layout.n
            if not all(placer.place(pt, n_sets + 1) for pt in one_set):
                layout.truncate(start)               # drop the partial set
                break
            n_sets += 1
    except TimeUp:
        layout.truncate(n_sets * len(one_set))       # keep only complete sets
    return layout.records, n_sets


def solve_target(problem, deadline, n_y, n_target):
    """Try to place n_target complete sets at once, all pieces of all sets sorted
    by area (big pieces of every set first, small ones fill the gaps last).
    Returns the records, or None if some piece does not fit or time runs out."""
    L, W = float(problem["L"]), float(problem["W"])
    types = [PieceType(p) for p in problem["pieces"]]
    # copy k of a type with quantity q goes to set k // q + 1 (sets are identical)
    todo = [(t, k // t.quantity + 1) for t in types for k in range(t.quantity * n_target)]
    todo.sort(key=lambda item: -item[0].area)        # stable: keeps set order per type
    layout = Layout(L, W)
    placer = Placer(layout, deadline, n_y)
    try:
        if all(placer.place(pt, set_id) for pt, set_id in todo):
            return layout.records
    except TimeUp:
        pass
    return None


def to_output(records):
    out = []
    for set_id, pt, orient, x, y in records:
        entry = {"set_id": set_id, "piece_id": pt.id}
        if pt.is_circle:
            entry["center"] = [x + pt.r, y + pt.r]
        else:
            entry["vertices"] = (orient.coords + (x, y)).tolist()
        out.append(entry)
    return {"placements": out}


def write_json(path, data):
    # repr-style floats (17 significant digits) are well beyond the 9 decimals needed
    with open(path, "w") as f:
        json.dump(data, f)


class Search:
    """Keeps the best layout found so far and the time bookkeeping of main()."""

    def __init__(self, problem, out_path, deadline):
        self.problem, self.out_path, self.deadline = problem, out_path, deadline
        self.best_n, self.longest_run = -1, 0.0

    def time_left_for_a_run(self):
        # start a new run only if it will likely finish (1.2 x the longest so far)
        return time.perf_counter() + 1.2 * self.longest_run <= self.deadline

    def timed(self, fn, *args):
        start = time.perf_counter()
        result = fn(self.problem, self.deadline, *args)
        self.longest_run = max(self.longest_run, time.perf_counter() - start)
        return result

    def run_set_by_set(self, n_y):
        """One greedy run placing set after set (solve)."""
        records, n_sets = self.timed(solve, n_y)
        if n_sets > self.best_n:                     # keep the best; write it at once
            self.best_n = n_sets
            write_json(self.out_path, to_output(records))

    def push_target(self, n_y):
        """Try best_n + 1 sets, all pieces big-first (solve_target), while it succeeds."""
        while self.best_n >= 1 and self.time_left_for_a_run():
            records = self.timed(solve_target, n_y, self.best_n + 1)
            if records is None:
                return
            self.best_n += 1
            write_json(self.out_path, to_output(records))


def main():
    t0 = time.perf_counter()
    in_path, out_path = sys.argv[1], sys.argv[2]
    write_json(out_path, {"placements": []})      # valid fallback if anything goes wrong
    with open(in_path) as f:
        problem = json.load(f)
    search = Search(problem, out_path, t0 + TIME_BUDGET)
    # 1. one set-by-set run gives a first valid layout and a target n
    search.run_set_by_set(N_Y_PORTFOLIO[0])
    # 2. spend time first on reaching n+1 with the big-first order, every n_y
    for n_y in N_Y_PORTFOLIO:
        search.push_target(n_y)
    # 3. remaining time: more set-by-set runs, each followed by a target attempt
    for n_y in N_Y_PORTFOLIO[1:]:
        if not search.time_left_for_a_run():
            break
        search.run_set_by_set(n_y)
        search.push_target(n_y)


if __name__ == "__main__":
    main()
