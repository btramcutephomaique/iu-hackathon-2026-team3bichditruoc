"""
test_checker.py - self-tests for checker.py

Run with:   python -m unittest test_checker -v        (from the checker folder)

Every test builds a tiny problem + layout by hand, runs the checker, and
checks the verdict. The cases come straight from the contest statement.
"""

import math
import random
import unittest

import checker
from checker import check_solution

FABRIC_L, FABRIC_W = 6000, 1500


# --------------------------------------------------------------------------
# Helpers to build problems and layouts quickly
# --------------------------------------------------------------------------

def square(size, x=0.0, y=0.0):
    """Axis-aligned square, counter-clockwise, lower-left corner at (x, y)."""
    return [[x, y], [x + size, y], [x + size, y + size], [x, y + size]]


def rectangle(width, height):
    return [[0, 0], [width, 0], [width, height], [0, height]]


def make_problem(*pieces):
    return {"L": FABRIC_L, "W": FABRIC_W, "pieces": list(pieces)}


def polygon_piece(piece_id, quantity, vertices):
    return {"id": piece_id, "quantity": quantity, "vertices": vertices}


def circle_piece(piece_id, quantity, radius):
    return {"id": piece_id, "quantity": quantity, "radius": radius}


def polygon_placement(set_id, piece_id, vertices):
    return {"set_id": set_id, "piece_id": piece_id, "vertices": vertices}


def circle_placement(set_id, piece_id, center):
    return {"set_id": set_id, "piece_id": piece_id, "center": center}


def rotate_and_move(vertices, angle_degrees, shift_x, shift_y):
    """Rotate vertices about the origin (counter-clockwise), then shift them."""
    angle = math.radians(angle_degrees)
    cos_a, sin_a = math.cos(angle), math.sin(angle)
    return [[cos_a * x - sin_a * y + shift_x, sin_a * x + cos_a * y + shift_y]
            for x, y in vertices]


def layout(*placements):
    return {"placements": list(placements)}


# The example from the contest statement: one set = 2 rectangles R1 + 1 circle C1.
EXAMPLE_PROBLEM = make_problem(polygon_piece("R1", 2, rectangle(60, 80)),
                               circle_piece("C1", 1, 50))
EXAMPLE_SET_1 = [
    polygon_placement(1, "R1", [[0, 0], [60, 0], [60, 80], [0, 80]]),
    polygon_placement(1, "R1", [[180, 0], [180, 60], [100, 60], [100, 0]]),
    circle_placement(1, "C1", [260, 50]),
]
EXAMPLE_SET_2 = [
    polygon_placement(2, "R1", [[400, 0], [460, 0], [460, 80], [400, 80]]),
    polygon_placement(2, "R1", [[580, 0], [580, 60], [500, 60], [500, 0]]),
    circle_placement(2, "C1", [660, 50]),
]
EXAMPLE_SET_AREA = 2 * 60 * 80 + math.pi * 50 ** 2


def error_codes(result):
    return {e["code"] for e in result["errors"]}


# --------------------------------------------------------------------------
# Tests
# --------------------------------------------------------------------------

class ExamplesFromTheStatement(unittest.TestCase):

    def test_one_set_is_valid(self):
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1))
        self.assertTrue(result["valid"], result["errors"])
        self.assertEqual(result["n"], 1)
        self.assertAlmostEqual(result["WA"], FABRIC_L * FABRIC_W - EXAMPLE_SET_AREA, places=6)
        self.assertAlmostEqual(result["utilization"], EXAMPLE_SET_AREA / (FABRIC_L * FABRIC_W))

    def test_two_sets_are_valid(self):
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1, *EXAMPLE_SET_2))
        self.assertTrue(result["valid"], result["errors"])
        self.assertEqual(result["n"], 2)

    def test_empty_layout_is_valid_with_n_zero(self):
        result = check_solution(EXAMPLE_PROBLEM, layout())
        self.assertTrue(result["valid"])
        self.assertEqual(result["n"], 0)
        self.assertEqual(result["WA"], FABRIC_L * FABRIC_W)
        self.assertEqual(result["utilization"], 0)


class RigidCopyRule(unittest.TestCase):
    """Submitted vertices must be the original rotated + moved: nothing else."""

    problem = make_problem(polygon_piece("P", 1, [[0, 0], [40, 0], [40, 10], [10, 10], [10, 30], [0, 30]]))
    original = [[0, 0], [40, 0], [40, 10], [10, 10], [10, 30], [0, 30]]

    def run_with(self, vertices):
        return check_solution(self.problem, layout(polygon_placement(1, "P", vertices)))

    def test_any_rotation_is_accepted(self):
        for angle in (0, 1, 37.5, 90, 123.456, 180, 271, 359.9):
            vertices = rotate_and_move(self.original, angle, 500, 700)
            self.assertTrue(self.run_with(vertices)["valid"], f"angle {angle}")

    def test_printing_with_nine_decimals_is_accepted(self):
        vertices = rotate_and_move(self.original, 33.3333, 812.12345, 400.98765)
        rounded = [[round(x, 9), round(y, 9)] for x, y in vertices]
        self.assertTrue(self.run_with(rounded)["valid"])

    def test_mirror_image_is_rejected(self):
        mirrored = [[-x + 100, y + 100] for x, y in self.original]
        result = self.run_with(mirrored)
        self.assertFalse(result["valid"])
        self.assertIn("not_rigid_copy", error_codes(result))
        self.assertEqual(result["n"], 0)

    def test_resized_copy_is_rejected(self):
        bigger = [[x * 1.001 + 50, y * 1.001 + 50] for x, y in self.original]
        self.assertIn("not_rigid_copy", error_codes(self.run_with(bigger)))

    def test_one_vertex_moved_is_rejected(self):
        vertices = rotate_and_move(self.original, 20, 300, 300)
        vertices[2][0] += 0.01
        self.assertIn("not_rigid_copy", error_codes(self.run_with(vertices)))

    def test_vertex_error_just_below_epsilon_is_accepted(self):
        vertices = rotate_and_move(self.original, 0, 300, 300)
        vertices[2][0] += 2e-7   # fit spreads the error, so worst error stays < 1e-6
        self.assertTrue(self.run_with(vertices)["valid"])

    def test_missing_vertex_is_rejected(self):
        vertices = rotate_and_move(self.original, 0, 300, 300)[:-1]
        self.assertIn("not_rigid_copy", error_codes(self.run_with(vertices)))

    def test_shifted_vertex_order_is_rejected(self):
        vertices = rotate_and_move(self.original, 0, 300, 300)
        vertices = vertices[1:] + vertices[:1]
        self.assertIn("not_rigid_copy", error_codes(self.run_with(vertices)))


class InsideFabricRule(unittest.TestCase):

    problem = make_problem(polygon_piece("S", 1, square(10)))

    def run_with(self, vertices):
        return check_solution(self.problem, layout(polygon_placement(1, "S", vertices)))

    def test_touching_all_four_edges_is_ok(self):
        self.assertTrue(self.run_with(square(10, 0, 0))["valid"])
        self.assertTrue(self.run_with(square(10, FABRIC_L - 10, FABRIC_W - 10))["valid"])

    def test_sticking_out_left_is_rejected(self):
        result = self.run_with(square(10, -0.001, 0))
        self.assertIn("outside_fabric", error_codes(result))

    def test_sticking_out_by_less_than_epsilon_is_ok(self):
        self.assertTrue(self.run_with(square(10, -5e-7, 0))["valid"])

    def test_sticking_out_top_and_right_are_rejected(self):
        self.assertIn("outside_fabric", error_codes(self.run_with(square(10, 0, FABRIC_W - 9.99))))
        self.assertIn("outside_fabric", error_codes(self.run_with(square(10, FABRIC_L - 9.99, 0))))

    def test_circle_crossing_the_edge_is_rejected(self):
        problem = make_problem(circle_piece("C", 1, 50))
        ok = check_solution(problem, layout(circle_placement(1, "C", [50, 50])))
        bad = check_solution(problem, layout(circle_placement(1, "C", [49, 50])))
        self.assertTrue(ok["valid"])
        self.assertIn("outside_fabric", error_codes(bad))


class CuttingGapRule(unittest.TestCase):
    """Two pieces must be at least 1 mm apart (tolerance 1e-6)."""

    problem = make_problem(polygon_piece("A", 1, square(10)), polygon_piece("B", 1, square(10)))

    def run_with_distance(self, gap):
        return check_solution(self.problem, layout(
            polygon_placement(1, "A", square(10, 0, 0)),
            polygon_placement(1, "B", square(10, 10 + gap, 0))))

    def test_exactly_one_mm_is_ok(self):
        result = self.run_with_distance(1.0)
        self.assertTrue(result["valid"], result["errors"])
        self.assertAlmostEqual(result["extra"]["min_gap"], 1.0)

    def test_just_under_one_mm_is_rejected(self):
        self.assertIn("gap_violation", error_codes(self.run_with_distance(0.999)))

    def test_within_epsilon_below_one_mm_is_ok(self):
        self.assertTrue(self.run_with_distance(1.0 - 5e-7)["valid"])

    def test_beyond_epsilon_below_one_mm_is_rejected(self):
        self.assertIn("gap_violation", error_codes(self.run_with_distance(1.0 - 2e-6)))

    def test_touching_is_rejected(self):
        self.assertIn("gap_violation", error_codes(self.run_with_distance(0.0)))

    def test_overlapping_is_rejected(self):
        self.assertIn("gap_violation", error_codes(self.run_with_distance(-4.0)))

    def test_crossing_without_any_vertex_inside_is_rejected(self):
        # A long horizontal bar and a long vertical bar form a "+" sign:
        # no corner of either lies inside the other, yet they overlap.
        problem = make_problem(polygon_piece("H", 1, rectangle(100, 10)),
                               polygon_piece("V", 1, rectangle(10, 100)))
        result = check_solution(problem, layout(
            polygon_placement(1, "H", [[0, 45], [100, 45], [100, 55], [0, 55]]),
            polygon_placement(1, "V", [[45, 0], [55, 0], [55, 100], [45, 100]])))
        self.assertIn("gap_violation", error_codes(result))

    def test_small_piece_completely_inside_big_piece_is_rejected(self):
        problem = make_problem(polygon_piece("BIG", 1, square(100)), polygon_piece("SMALL", 1, square(10)))
        result = check_solution(problem, layout(
            polygon_placement(1, "BIG", square(100, 0, 0)),
            polygon_placement(1, "SMALL", square(10, 45, 45))))
        self.assertIn("gap_violation", error_codes(result))

    def test_gap_between_rotated_pieces_is_measured_exactly(self):
        # Square rotated 45 degrees: its corner points at the other square.
        diamond = rotate_and_move(square(10), 45, 30, 0)   # leftmost corner at x = 30 - 0 ...
        left_corner_x = min(x for x, _ in diamond)
        # place a flat square so that its right edge is exactly 1 mm from the diamond corner
        flat = square(10, left_corner_x - 1.0 - 10, min(y for _, y in diamond) + 2)
        # the corner is at height min_y + 7.07; flat square spans min_y+2 .. min_y+12
        result = check_solution(self.problem, layout(
            polygon_placement(1, "A", flat),
            polygon_placement(1, "B", diamond)))
        self.assertTrue(result["valid"], result["errors"])
        self.assertAlmostEqual(result["extra"]["min_gap"], 1.0, places=6)


class ConcavePieces(unittest.TestCase):
    """A small piece may sit inside the notch of an L-shaped piece."""

    L_SHAPE = [[0, 0], [100, 0], [100, 20], [20, 20], [20, 100], [0, 100]]
    problem = make_problem(polygon_piece("L", 1, L_SHAPE), polygon_piece("S", 1, square(10)))

    def run_with_small_square_at(self, x, y):
        return check_solution(self.problem, layout(
            polygon_placement(1, "L", self.L_SHAPE),
            polygon_placement(1, "S", square(10, x, y))))

    def test_square_in_notch_with_one_mm_gap_is_ok(self):
        result = self.run_with_small_square_at(21, 21)
        self.assertTrue(result["valid"], result["errors"])
        self.assertAlmostEqual(result["extra"]["min_gap"], 1.0)

    def test_square_in_notch_with_less_than_one_mm_is_rejected(self):
        self.assertIn("gap_violation", error_codes(self.run_with_small_square_at(20.5, 21)))

    def test_square_overlapping_the_arm_is_rejected(self):
        self.assertIn("gap_violation", error_codes(self.run_with_small_square_at(10, 10)))


class CirclesRule(unittest.TestCase):

    def test_two_circles_gap(self):
        problem = make_problem(circle_piece("C", 2, 10))
        for gap, expect_valid in ((1.0, True), (0.9, False)):
            result = check_solution(problem, layout(
                circle_placement(1, "C", [10, 10]),
                circle_placement(1, "C", [30 + gap, 10])))
            self.assertEqual(result["valid"], expect_valid, gap)

    def test_circle_next_to_polygon(self):
        problem = make_problem(polygon_piece("S", 1, square(20)), circle_piece("C", 1, 10))
        for gap, expect_valid in ((1.0, True), (0.9, False)):
            result = check_solution(problem, layout(
                polygon_placement(1, "S", square(20, 0, 0)),
                circle_placement(1, "C", [20 + gap + 10, 10])))
            self.assertEqual(result["valid"], expect_valid, gap)

    def test_circle_near_a_corner_uses_corner_distance(self):
        problem = make_problem(polygon_piece("S", 1, square(20)), circle_piece("C", 1, 10))
        corner_distance = 1.0
        offset = (10 + corner_distance) / math.sqrt(2)
        result = check_solution(problem, layout(
            polygon_placement(1, "S", square(20, 100, 100)),
            circle_placement(1, "C", [120 + offset, 120 + offset])))
        self.assertTrue(result["valid"], result["errors"])
        self.assertAlmostEqual(result["extra"]["min_gap"], 1.0, places=6)

    def test_circle_inside_a_big_polygon_is_rejected(self):
        problem = make_problem(polygon_piece("BIG", 1, square(200)), circle_piece("C", 1, 10))
        result = check_solution(problem, layout(
            polygon_placement(1, "BIG", square(200, 0, 0)),
            circle_placement(1, "C", [100, 100])))
        self.assertIn("gap_violation", error_codes(result))

    def test_circle_containing_a_small_polygon_is_rejected(self):
        problem = make_problem(circle_piece("C", 1, 100), polygon_piece("S", 1, square(10)))
        result = check_solution(problem, layout(
            circle_placement(1, "C", [150, 150]),
            polygon_placement(1, "S", square(10, 145, 145))))
        self.assertIn("gap_violation", error_codes(result))


class SetsAndScoring(unittest.TestCase):

    def test_missing_piece_removes_that_set_only(self):
        # set 1 is complete; set 2 lacks its circle
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1, *EXAMPLE_SET_2[:2]))
        self.assertFalse(result["valid"])
        self.assertEqual(result["n"], 1)
        self.assertIn("incomplete_set", error_codes(result))

    def test_extra_piece_removes_the_set(self):
        extra = circle_placement(1, "C1", [900, 50])
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1, extra))
        self.assertEqual(result["n"], 0)

    def test_unknown_piece_id_is_an_error(self):
        result = check_solution(EXAMPLE_PROBLEM, layout(
            *EXAMPLE_SET_1, circle_placement(1, "NOPE", [900, 50])))
        self.assertIn("unknown_piece", error_codes(result))
        self.assertEqual(result["n"], 0)

    def test_gap_violation_removes_both_sets(self):
        # Set 2 is moved so that its first rectangle overlaps set 1's circle.
        broken_set_2 = [polygon_placement(2, "R1", [[230, 0], [290, 0], [290, 80], [230, 80]])] + EXAMPLE_SET_2[1:]
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1, *broken_set_2))
        self.assertEqual(result["n"], 0)

    def test_one_good_set_survives_a_bad_neighbour(self):
        set_3 = [polygon_placement(3, "R1", [[800, 0], [860, 0], [860, 80], [800, 80]]),
                 polygon_placement(3, "R1", [[800, 0], [860, 0], [860, 80], [800, 80]]),   # overlap itself
                 circle_placement(3, "C1", [1000, 50])]
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1, *EXAMPLE_SET_2, *set_3))
        self.assertEqual(result["n"], 2)
        self.assertFalse(result["valid"])

    def test_strict_mode_gives_zero_when_anything_is_wrong(self):
        set_3_incomplete = [circle_placement(3, "C1", [1000, 50])]
        layout_data = layout(*EXAMPLE_SET_1, *EXAMPLE_SET_2, *set_3_incomplete)
        normal = check_solution(EXAMPLE_PROBLEM, layout_data)
        strict = check_solution(EXAMPLE_PROBLEM, layout_data, strict=True)
        self.assertEqual(normal["n"], 2)
        self.assertEqual(strict["n"], 0)
        self.assertEqual(strict["WA"], FABRIC_L * FABRIC_W)

    def test_strict_mode_changes_nothing_for_a_clean_layout(self):
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1, *EXAMPLE_SET_2), strict=True)
        self.assertEqual(result["n"], 2)

    def test_set_id_must_be_an_integer(self):
        bad = dict(EXAMPLE_SET_1[2], set_id=1.0)
        result = check_solution(EXAMPLE_PROBLEM, layout(*EXAMPLE_SET_1[:2], bad))
        self.assertIn("bad_set_id", error_codes(result))
        self.assertEqual(result["n"], 0)

    def test_set_ids_do_not_need_to_be_consecutive(self):
        renumbered = [dict(p, set_id=42) for p in EXAMPLE_SET_1]
        result = check_solution(EXAMPLE_PROBLEM, layout(*renumbered))
        self.assertTrue(result["valid"])
        self.assertEqual(result["n"], 1)

    def test_garbage_files_do_not_crash(self):
        for garbage in ({}, {"placements": 5}, {"placements": [1, "x", None]}, [], None):
            result = check_solution(EXAMPLE_PROBLEM, garbage)
            self.assertFalse(result["valid"])
            self.assertEqual(result["n"], 0)

    def test_nan_coordinates_are_rejected(self):
        bad = polygon_placement(1, "R1", [[float("nan"), 0], [60, 0], [60, 80], [0, 80]])
        result = check_solution(EXAMPLE_PROBLEM, layout(bad, *EXAMPLE_SET_1[1:]))
        self.assertIn("bad_vertices", error_codes(result))


@unittest.skipUnless(__import__("importlib").util.find_spec("shapely"), "shapely is not installed")
class AgainstShapely(unittest.TestCase):
    """Compare our exact distances with Shapely on random star-shaped polygons."""

    @staticmethod
    def random_star_polygon(rng, center_x, center_y):
        count = rng.randint(4, 30)
        angles = sorted(rng.uniform(0, 2 * math.pi) for _ in range(count))
        return [(center_x + rng.uniform(5, 40) * math.cos(a),
                 center_y + rng.uniform(5, 40) * math.sin(a)) for a in angles]

    def test_polygon_distance_matches_shapely(self):
        from shapely.geometry import Polygon
        rng = random.Random(12345)
        for _ in range(300):
            first = self.random_star_polygon(rng, 0, 0)
            second = self.random_star_polygon(rng, rng.uniform(-80, 80), rng.uniform(-80, 80))
            shape_1 = checker.PlacedShape(1, 1, "a", "polygon", points=first)
            shape_2 = checker.PlacedShape(2, 1, "b", "polygon", points=second)
            ours = checker.shape_distance(shape_1, shape_2, cap=1e9)
            reference = Polygon(first).distance(Polygon(second))
            if not Polygon(first).is_valid or not Polygon(second).is_valid:
                continue
            self.assertAlmostEqual(ours, reference, places=7)


if __name__ == "__main__":
    unittest.main()
