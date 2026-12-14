"""
checker.py - local replica of the IT Hackathon 2026 cloth-nesting checker.

What it does
------------
Given the problem file (input.json) and a submitted layout (output.json),
it verifies every rule of the contest and reports:

    valid        - True if no rule was broken at all
    n            - number of complete, rule-abiding sets
    WA           - wasted fabric area  = L * W - n * (area of one set)   [mm^2]
    utilization  - n * (area of one set) / (L * W)                       [0..1]
    errors       - list of everything that is wrong
    extra.min_gap- smallest distance between any two nearby pieces [mm]

How it checks (same order as the code below)
--------------------------------------------
    1. Read the files and check the basic format.
    2. "Rigid copy" test: each submitted polygon must be the input polygon
       rotated and moved (no mirroring, no resizing), within 1e-6 mm.
    3. Every piece must lie inside the fabric rectangle [0, L] x [0, W].
    4. Every pair of pieces must be at least 1 mm apart.
    5. Every set must contain every piece type with exactly `quantity` copies.
    6. Score: sets with any problem are removed; n counts the rest.

Usage
-----
    python checker.py input.json output.json
    python checker.py input.json output.json --strict
    python checker.py input.json output.json --json

--strict : if there is ANY error, n becomes 0 (worst-case reading of the rules).

Only the Python standard library is used.
"""

import argparse
import json
import math
import sys
from collections import defaultdict

# --------------------------------------------------------------------------
# Constants
# --------------------------------------------------------------------------

EPSILON = 1e-6          # numeric tolerance allowed by the contest rules (mm)
REQUIRED_GAP = 1.0      # cutting gap between any two pieces (mm)
NEARBY_CUTOFF = 50.0    # pairs farther apart than this are not measured exactly;
                        # they are certainly fine, and skipping them saves time


# --------------------------------------------------------------------------
# Part 1: basic geometry helpers (points are (x, y) tuples)
# --------------------------------------------------------------------------

def cross_product(origin, point_a, point_b):
    """Cross product of (point_a - origin) and (point_b - origin).
    > 0 : point_b is to the left of the ray origin->point_a
    < 0 : point_b is to the right
    = 0 : the three points are on one line
    """
    return ((point_a[0] - origin[0]) * (point_b[1] - origin[1])
            - (point_a[1] - origin[1]) * (point_b[0] - origin[0]))


def polygon_area(points):
    """Area of a polygon using the shoelace formula."""
    twice_area = 0.0
    for i in range(len(points)):
        x1, y1 = points[i]
        x2, y2 = points[(i + 1) % len(points)]
        twice_area += x1 * y2 - x2 * y1
    return abs(twice_area) / 2.0


def polygon_signed_area(points):
    """Signed area: positive when the vertices run counter-clockwise."""
    return sum(points[i][0] * points[(i + 1) % len(points)][1]
               - points[(i + 1) % len(points)][0] * points[i][1]
               for i in range(len(points))) / 2.0


def is_on_segment(segment_start, segment_end, point):
    """True if `point` (already known to be on the same line) lies between the ends."""
    return (min(segment_start[0], segment_end[0]) <= point[0] <= max(segment_start[0], segment_end[0])
            and min(segment_start[1], segment_end[1]) <= point[1] <= max(segment_start[1], segment_end[1]))


def segments_touch_or_cross(a_start, a_end, b_start, b_end):
    """True if the two line segments share at least one point."""
    side_1 = cross_product(a_start, a_end, b_start)
    side_2 = cross_product(a_start, a_end, b_end)
    side_3 = cross_product(b_start, b_end, a_start)
    side_4 = cross_product(b_start, b_end, a_end)

    # Proper crossing: each segment's ends are on opposite sides of the other.
    if ((side_1 > 0 and side_2 < 0) or (side_1 < 0 and side_2 > 0)) and \
       ((side_3 > 0 and side_4 < 0) or (side_3 < 0 and side_4 > 0)):
        return True

    # Touching: an end of one segment lies exactly on the other segment.
    if side_1 == 0 and is_on_segment(a_start, a_end, b_start):
        return True
    if side_2 == 0 and is_on_segment(a_start, a_end, b_end):
        return True
    if side_3 == 0 and is_on_segment(b_start, b_end, a_start):
        return True
    if side_4 == 0 and is_on_segment(b_start, b_end, a_end):
        return True
    return False


def point_to_segment_distance(point, segment_start, segment_end):
    """Shortest distance from a point to a line segment."""
    dx = segment_end[0] - segment_start[0]
    dy = segment_end[1] - segment_start[1]
    length_squared = dx * dx + dy * dy
    if length_squared == 0:
        return math.hypot(point[0] - segment_start[0], point[1] - segment_start[1])
    # Project the point on the segment's line; clamp to stay on the segment.
    t = ((point[0] - segment_start[0]) * dx + (point[1] - segment_start[1]) * dy) / length_squared
    t = max(0.0, min(1.0, t))
    closest_x = segment_start[0] + t * dx
    closest_y = segment_start[1] + t * dy
    return math.hypot(point[0] - closest_x, point[1] - closest_y)


def segment_to_segment_distance(a_start, a_end, b_start, b_end):
    """Shortest distance between two line segments."""
    if segments_touch_or_cross(a_start, a_end, b_start, b_end):
        return 0.0
    # Otherwise the closest points always include an end of one of the segments.
    return min(
        point_to_segment_distance(a_start, b_start, b_end),
        point_to_segment_distance(a_end, b_start, b_end),
        point_to_segment_distance(b_start, a_start, a_end),
        point_to_segment_distance(b_end, a_start, a_end),
    )


def point_is_inside_polygon(point, polygon_points):
    """Ray casting: shoot a ray to the right and count edge crossings (odd = inside)."""
    inside = False
    px, py = point
    count = len(polygon_points)
    for i in range(count):
        x1, y1 = polygon_points[i]
        x2, y2 = polygon_points[(i + 1) % count]
        if (y1 > py) != (y2 > py):  # this edge spans the ray's height
            x_at_ray = x1 + (py - y1) * (x2 - x1) / (y2 - y1)
            if px < x_at_ray:
                inside = not inside
    return inside


# --------------------------------------------------------------------------
# Part 2: placed pieces and distances between them
# --------------------------------------------------------------------------

class PlacedShape:
    """One piece after placement, with the data needed for distance tests.

    kind == "polygon": `points` holds the fitted (exact) vertices.
    kind == "circle" : `center` and `radius` are set.
    """

    def __init__(self, entry_number, set_id, piece_id, kind, points=None, center=None, radius=None):
        self.entry_number = entry_number   # position in the output file (1-based)
        self.set_id = set_id
        self.piece_id = piece_id
        self.kind = kind
        self.points = points
        self.center = center
        self.radius = radius

        if kind == "polygon":
            xs = [p[0] for p in points]
            ys = [p[1] for p in points]
            self.min_x, self.max_x = min(xs), max(xs)
            self.min_y, self.max_y = min(ys), max(ys)
            # Each edge is stored with its own bounding box so far-apart edge
            # pairs can be skipped quickly.
            self.edges = []
            for i in range(len(points)):
                start = points[i]
                end = points[(i + 1) % len(points)]
                self.edges.append((start, end,
                                   min(start[0], end[0]), min(start[1], end[1]),
                                   max(start[0], end[0]), max(start[1], end[1])))
        else:
            self.min_x, self.max_x = center[0] - radius, center[0] + radius
            self.min_y, self.max_y = center[1] - radius, center[1] + radius

    def label(self):
        return f"{self.piece_id} (set {self.set_id}, entry #{self.entry_number})"


def bounding_box_distance(shape_a, shape_b):
    """Distance between the two bounding boxes (a lower bound of the real distance)."""
    gap_x = max(shape_b.min_x - shape_a.max_x, shape_a.min_x - shape_b.max_x, 0.0)
    gap_y = max(shape_b.min_y - shape_a.max_y, shape_a.min_y - shape_b.max_y, 0.0)
    return math.hypot(gap_x, gap_y)


def polygon_to_polygon_distance(poly_a, poly_b, cap):
    """Distance between two simple polygons. Values above `cap` are returned as `cap`.

    Overlapping, touching, or one-inside-the-other gives 0.
    """
    best = cap
    for a_start, a_end, a_min_x, a_min_y, a_max_x, a_max_y in poly_a.edges:
        for b_start, b_end, b_min_x, b_min_y, b_max_x, b_max_y in poly_b.edges:
            # Skip edge pairs whose boxes are already farther than our best distance.
            box_gap_x = max(b_min_x - a_max_x, a_min_x - b_max_x, 0.0)
            box_gap_y = max(b_min_y - a_max_y, a_min_y - b_max_y, 0.0)
            if math.hypot(box_gap_x, box_gap_y) >= best:
                continue
            distance = segment_to_segment_distance(a_start, a_end, b_start, b_end)
            if distance < best:
                best = distance
                if best == 0.0:
                    return 0.0

    # No edges touch. One polygon can still be completely inside the other
    # (distance 0 by the rules), so test that as well.
    if point_is_inside_polygon(poly_a.points[0], poly_b.points):
        return 0.0
    if point_is_inside_polygon(poly_b.points[0], poly_a.points):
        return 0.0
    return best


def circle_to_polygon_distance(circle, polygon):
    """Distance between a circle (disc) and a polygon."""
    if point_is_inside_polygon(circle.center, polygon.points):
        return 0.0
    center_to_boundary = min(
        point_to_segment_distance(circle.center, start, end)
        for start, end, *_ in polygon.edges
    )
    return max(0.0, center_to_boundary - circle.radius)


def circle_to_circle_distance(circle_a, circle_b):
    """Distance between two circles (discs)."""
    center_distance = math.hypot(circle_a.center[0] - circle_b.center[0],
                                 circle_a.center[1] - circle_b.center[1])
    return max(0.0, center_distance - circle_a.radius - circle_b.radius)


def shape_distance(shape_a, shape_b, cap):
    """Distance between any two placed shapes (polygon or circle)."""
    if shape_a.kind == "polygon" and shape_b.kind == "polygon":
        return polygon_to_polygon_distance(shape_a, shape_b, cap)
    if shape_a.kind == "circle" and shape_b.kind == "circle":
        return circle_to_circle_distance(shape_a, shape_b)
    if shape_a.kind == "circle":
        return circle_to_polygon_distance(shape_a, shape_b)
    return circle_to_polygon_distance(shape_b, shape_a)


# --------------------------------------------------------------------------
# Part 3: the "rigid copy" test (rotate + move, no mirror, no resize)
# --------------------------------------------------------------------------

def fit_rigid_copy(original_points, submitted_points):
    """Find the rotation+shift that best maps the original polygon onto the submitted one.

    Returns (fitted_points, None) when every submitted vertex is within EPSILON of
    the fitted copy, otherwise (None, "reason").

    Math, with every point treated as a complex number:
        1. Subtract the average of each polygon (this removes the shift).
        2. z = sum( conj(original_i) * submitted_i )  -> its direction is the best rotation.
        3. rotation = z / |z|   (a complex number of length 1 = cos t + i sin t)
        4. fitted_i = submitted_average + rotation * original_i
    A mirrored or resized polygon cannot match, so the leftover error is large.
    """
    if len(original_points) != len(submitted_points):
        return None, (f"has {len(submitted_points)} vertices, expected "
                      f"{len(original_points)}")

    original = [complex(x, y) for x, y in original_points]
    submitted = [complex(x, y) for x, y in submitted_points]
    original_average = sum(original) / len(original)
    submitted_average = sum(submitted) / len(submitted)

    z = sum((o - original_average).conjugate() * (s - submitted_average)
            for o, s in zip(original, submitted))
    if abs(z) < 1e-12:
        return None, "cannot match the original shape (degenerate)"
    rotation = z / abs(z)

    fitted = [submitted_average + rotation * (o - original_average) for o in original]
    worst_error = max(abs(s - f) for s, f in zip(submitted, fitted))
    if worst_error > EPSILON:
        return None, (f"is not a rotated+moved copy of the original shape "
                      f"(worst vertex error {worst_error:.3g} mm, limit {EPSILON:g})")
    return [(f.real, f.imag) for f in fitted], None


# --------------------------------------------------------------------------
# Part 4: collecting errors
# --------------------------------------------------------------------------

class ErrorLog:
    """Stores every error, and remembers which sets are broken."""

    def __init__(self):
        self.errors = []            # list of dicts, in the order found
        self.broken_set_ids = set()

    def add(self, set_id, code, message):
        """Record an error. If it belongs to a set, that set is removed from the count."""
        self.errors.append({"set_id": set_id, "code": code, "message": message})
        if set_id is not None:
            self.broken_set_ids.add(set_id)


# --------------------------------------------------------------------------
# Part 5: reading the problem and the submission
# --------------------------------------------------------------------------

def is_real_number(value):
    """True for a finite int/float (booleans, NaN and infinity are rejected)."""
    return (isinstance(value, (int, float)) and not isinstance(value, bool)
            and math.isfinite(value))


def is_integer(value):
    """True for a real integer (JSON `1`, not `1.0`, not `true`)."""
    return isinstance(value, int) and not isinstance(value, bool)


def read_point(raw):
    """Turn [x, y] into an (x, y) tuple, or None when it is malformed."""
    if (isinstance(raw, (list, tuple)) and len(raw) == 2
            and is_real_number(raw[0]) and is_real_number(raw[1])):
        return (float(raw[0]), float(raw[1]))
    return None


def validate_problem(problem):
    """Check the input file against the official format. Returns a list of problems (empty = OK).

    Format (verified on all 1000 training files): L, W numbers; `pieces` is a list of
    objects with a unique string `id`, an integer `quantity` >= 1, and either
    `vertices` (3..256 points [x, y], counter-clockwise, simple) or `radius` (integer >= 1).
    """
    problems = []
    if not isinstance(problem, dict):
        return ["input must be an object"]
    for key in ("L", "W"):
        if not is_real_number(problem.get(key)) or problem[key] <= 0:
            problems.append(f"{key} must be a positive number")
    pieces = problem.get("pieces")
    if not isinstance(pieces, list) or not pieces:
        return problems + ["'pieces' must be a non-empty list"]
    seen = set()
    for index, piece in enumerate(pieces):
        where = f"pieces[{index}]"
        if not isinstance(piece, dict):
            problems.append(f"{where}: must be an object")
            continue
        piece_id = piece.get("id")
        if not isinstance(piece_id, str) or piece_id in seen:
            problems.append(f"{where}: 'id' must be a unique string")
        seen.add(piece_id)
        if not is_integer(piece.get("quantity")) or piece["quantity"] < 1:
            problems.append(f"{where}: 'quantity' must be an integer >= 1")
        if "radius" in piece:
            if not is_real_number(piece["radius"]) or piece["radius"] < 1:
                problems.append(f"{where}: 'radius' must be a number >= 1")
            continue
        vertices = piece.get("vertices")
        points = ([read_point(v) for v in vertices] if isinstance(vertices, list) else [None])
        if any(p is None for p in points) or not 3 <= len(points) <= 256:
            problems.append(f"{where}: 'vertices' must be 3..256 points [x, y]")
        elif polygon_signed_area(points) <= 0:
            problems.append(f"{where}: vertices must be counter-clockwise with area > 0")
    return problems


def read_problem(problem):
    """Extract L, W, piece types and the area of one full set from the input data."""
    fabric_length = problem["L"]
    fabric_width = problem["W"]
    piece_types = {}
    area_of_one_set = 0.0
    for piece in problem["pieces"]:
        is_circle = "radius" in piece
        if is_circle:
            area = math.pi * piece["radius"] ** 2
            vertices = None
        else:
            vertices = [(float(x), float(y)) for x, y in piece["vertices"]]
            area = polygon_area(vertices)
        piece_types[piece["id"]] = {
            "quantity": piece["quantity"],
            "is_circle": is_circle,
            "vertices": vertices,
            "radius": piece.get("radius"),
            "area": area,
        }
        area_of_one_set += piece["quantity"] * area
    return fabric_length, fabric_width, piece_types, area_of_one_set


def parse_placement(entry_number, entry, piece_types, log):
    """Check one entry of the output file.

    Returns (set_id, piece_id, shape). `shape` is None if the entry is unusable;
    `set_id`/`piece_id` are None if they could not be read.
    """
    where = f"entry #{entry_number}"

    if not isinstance(entry, dict):
        log.add(None, "bad_entry", f"{where}: must be an object")
        return None, None, None

    set_id = entry.get("set_id")
    if not is_integer(set_id):
        log.add(None, "bad_set_id", f"{where}: set_id must be an integer")
        return None, None, None

    piece_id = entry.get("piece_id")
    if not isinstance(piece_id, str) or piece_id not in piece_types:
        log.add(set_id, "unknown_piece", f"{where} (set {set_id}): unknown piece_id {piece_id!r}")
        return set_id, None, None

    piece_type = piece_types[piece_id]

    # ---- circle: only the center is submitted -------------------------------
    if piece_type["is_circle"]:
        center = read_point(entry.get("center"))
        if center is None:
            log.add(set_id, "bad_center", f"{where}: {piece_id} (set {set_id}) needs a valid 'center'")
            return set_id, piece_id, None
        shape = PlacedShape(entry_number, set_id, piece_id, "circle",
                            center=center, radius=piece_type["radius"])
        return set_id, piece_id, shape

    # ---- polygon: all vertices must be submitted ----------------------------
    raw_vertices = entry.get("vertices")
    if not isinstance(raw_vertices, list):
        log.add(set_id, "bad_vertices", f"{where}: {piece_id} (set {set_id}) needs a 'vertices' list")
        return set_id, piece_id, None
    submitted_points = [read_point(v) for v in raw_vertices]
    if any(p is None for p in submitted_points):
        log.add(set_id, "bad_vertices", f"{where}: {piece_id} (set {set_id}) has a malformed vertex")
        return set_id, piece_id, None

    fitted_points, problem_text = fit_rigid_copy(piece_type["vertices"], submitted_points)
    if fitted_points is None:
        log.add(set_id, "not_rigid_copy", f"{where}: {piece_id} (set {set_id}) {problem_text}")
        return set_id, piece_id, None

    shape = PlacedShape(entry_number, set_id, piece_id, "polygon", points=fitted_points)
    return set_id, piece_id, shape


# --------------------------------------------------------------------------
# Part 6: inside-fabric test, gap test, completeness test
# --------------------------------------------------------------------------

def check_inside_fabric(shape, fabric_length, fabric_width, log):
    """The whole piece must be inside [0, L] x [0, W] (tolerance EPSILON)."""
    # Using the bounding box is exact: polygons have straight edges, so if every
    # vertex is inside the rectangle the whole polygon is. A circle's box is
    # center +/- radius.
    overshoot = max(-shape.min_x, shape.max_x - fabric_length,
                    -shape.min_y, shape.max_y - fabric_width)
    if overshoot > EPSILON:
        log.add(shape.set_id, "outside_fabric",
                f"{shape.label()} sticks out of the fabric by {overshoot:.6f} mm")


def check_gaps(shapes, log):
    """Every pair of pieces must be >= REQUIRED_GAP apart. Returns the smallest gap seen."""
    smallest_gap = None
    for i in range(len(shapes)):
        for j in range(i + 1, len(shapes)):
            first, second = shapes[i], shapes[j]
            if bounding_box_distance(first, second) >= NEARBY_CUTOFF:
                continue  # far apart: certainly fine
            distance = shape_distance(first, second, NEARBY_CUTOFF)
            if distance >= NEARBY_CUTOFF:
                continue
            if smallest_gap is None or distance < smallest_gap:
                smallest_gap = distance
            if distance < REQUIRED_GAP - EPSILON:
                message = (f"{first.label()} and {second.label()} are {distance:.6f} mm apart "
                           f"(need at least {REQUIRED_GAP:g})")
                # Both pieces' sets are ruined by this violation.
                log.add(first.set_id, "gap_violation", message)
                if second.set_id != first.set_id:
                    log.broken_set_ids.add(second.set_id)
    return smallest_gap


def check_sets_are_complete(pieces_per_set, piece_types, log):
    """Each set needs every piece type, with exactly `quantity` copies."""
    for set_id, counts in pieces_per_set.items():
        for piece_id, piece_type in piece_types.items():
            found = counts.get(piece_id, 0)
            if found != piece_type["quantity"]:
                log.add(set_id, "incomplete_set",
                        f"set {set_id}: piece {piece_id} needs {piece_type['quantity']} "
                        f"copies, found {found}")


# --------------------------------------------------------------------------
# Part 7: the whole check
# --------------------------------------------------------------------------

def check_solution(problem, submission, strict=False):
    """Run every rule and return the result dictionary."""
    log = ErrorLog()
    fabric_length, fabric_width, piece_types, area_of_one_set = read_problem(problem)

    placements = submission.get("placements") if isinstance(submission, dict) else None
    if not isinstance(placements, list):
        log.add(None, "bad_file", "output must be an object with a 'placements' list")
        placements = []

    # Step 1+2: read every entry and test the rigid copy
    shapes = []
    all_set_ids = set()
    pieces_per_set = defaultdict(lambda: defaultdict(int))   # set -> piece_id -> count
    for entry_number, entry in enumerate(placements, start=1):
        set_id, piece_id, shape = parse_placement(entry_number, entry, piece_types, log)
        if set_id is not None:
            all_set_ids.add(set_id)
        if set_id is not None and piece_id is not None:
            pieces_per_set[set_id][piece_id] += 1
        if shape is not None:
            shapes.append(shape)

    # Step 3: inside the fabric
    for shape in shapes:
        check_inside_fabric(shape, fabric_length, fabric_width, log)

    # Step 4: cutting gap between every pair
    smallest_gap = check_gaps(shapes, log)

    # Step 5: complete sets
    check_sets_are_complete(pieces_per_set, piece_types, log)

    # Step 6: score
    good_sets = all_set_ids - log.broken_set_ids
    n = len(good_sets)
    if strict and log.errors:
        n = 0

    fabric_area = fabric_length * fabric_width
    used_area = n * area_of_one_set
    return {
        "valid": len(log.errors) == 0,
        "n": n,
        "WA": fabric_area - used_area,
        "utilization": used_area / fabric_area,
        "errors": log.errors,
        "extra": {"min_gap": smallest_gap},
    }


# --------------------------------------------------------------------------
# Part 8: command line
# --------------------------------------------------------------------------

def print_summary(result, max_errors_shown):
    """Human-friendly report."""
    print("Result      :", "VALID" if result["valid"] else "INVALID")
    print("Sets (n)    :", result["n"])
    print("Waste (WA)  : %.4f mm^2" % result["WA"])
    print("Utilization : %.4f %%" % (result["utilization"] * 100))
    min_gap = result["extra"]["min_gap"]
    print("Smallest gap:", "n/a (no nearby pieces)" if min_gap is None else "%.9f mm" % min_gap)
    errors = result["errors"]
    if errors:
        print("Errors (%d):" % len(errors))
        for error in errors[:max_errors_shown]:
            print("  -", error["message"])
        if len(errors) > max_errors_shown:
            print("  ... and %d more (use --json to see all)" % (len(errors) - max_errors_shown))


def main():
    parser = argparse.ArgumentParser(description="IT Hackathon 2026 nesting checker (local replica)")
    parser.add_argument("input", help="problem file (input.json)")
    parser.add_argument("output", help="submitted layout (output.json)")
    parser.add_argument("--strict", action="store_true",
                        help="any error at all makes n = 0")
    parser.add_argument("--json", action="store_true",
                        help="print only the result as JSON")
    parser.add_argument("--max-errors", type=int, default=20,
                        help="how many errors to print in the summary (default 20)")
    args = parser.parse_args()

    try:
        with open(args.input, encoding="utf-8") as f:
            problem = json.load(f)
        with open(args.output, encoding="utf-8") as f:
            submission = json.load(f)
    except (OSError, json.JSONDecodeError) as problem_reading:
        print("Cannot read the files:", problem_reading, file=sys.stderr)
        sys.exit(2)

    input_problems = validate_problem(problem)
    if input_problems:
        print("Invalid input file:", *input_problems[:10], sep="\n  - ", file=sys.stderr)
        sys.exit(2)

    result = check_solution(problem, submission, strict=args.strict)

    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print_summary(result, args.max_errors)
    sys.exit(0 if result["valid"] else 1)


if __name__ == "__main__":
    main()
