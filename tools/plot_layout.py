#!/usr/bin/env python3
"""Draw a solver output as PNG (dev tool only, not used by the solver).

Usage: python tools/plot_layout.py input.json output.json picture.png
Each set gets its own colour; y points up as in the contest coordinates.
"""
import colorsys
import json
import sys

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
from matplotlib.patches import Circle, Polygon  # noqa: E402


def main(inp, out, png):
    problem, sol = json.load(open(inp)), json.load(open(out))
    radius = {p["id"]: p.get("radius") for p in problem["pieces"]}
    fig, ax = plt.subplots(figsize=(24, 6.5))
    for p in sol["placements"]:
        colour = colorsys.hsv_to_rgb((p["set_id"] * 0.137) % 1, 0.5, 0.9)
        if "vertices" in p:
            ax.add_patch(Polygon(p["vertices"], fc=colour, ec="k", lw=0.3))
        else:
            ax.add_patch(Circle(p["center"], radius[p["piece_id"]], fc=colour, ec="k", lw=0.3))
    ax.set_xlim(0, problem["L"])
    ax.set_ylim(0, problem["W"])
    ax.set_aspect("equal")
    ax.set_title("%s  sets=%d" % (inp, len({p["set_id"] for p in sol["placements"]})))
    fig.tight_layout()
    fig.savefig(png, dpi=50)


if __name__ == "__main__":
    main(*sys.argv[1:4])
