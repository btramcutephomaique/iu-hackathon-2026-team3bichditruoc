#!/usr/bin/env python3
"""Ve bo cuc cua solver ra PNG (cong cu phat trien, solver khong dung).

CLI:  python tools/plot_layout.py input.json output.json picture.png [--title "..."] [--dpi 60]
Ham:  render(problem, solution, png_path, title=None, dpi=60)

Moi bo mot mau; truc y huong len nhu he toa do cua de bai. Tieu de mac dinh: ten file, n, n_ub, hieu suat.
"""
import colorsys
import json
import math
import sys

import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
from matplotlib.patches import Circle, Polygon  # noqa: E402


def set_area(problem):
    tot = 0.0
    for p in problem["pieces"]:
        if "radius" in p:
            a = math.pi * p["radius"] ** 2
        else:
            v = p["vertices"]
            a = abs(sum(v[i][0] * v[(i + 1) % len(v)][1] - v[(i + 1) % len(v)][0] * v[i][1]
                        for i in range(len(v)))) / 2.0
        tot += a * p["quantity"]
    return tot


def render(problem, solution, png_path, title=None, dpi=60):
    radius = {p["id"]: p.get("radius") for p in problem["pieces"]}
    n = len({p["set_id"] for p in solution["placements"]})
    area = set_area(problem)
    n_ub = int(problem["L"] * problem["W"] / area + 1e-9) if area > 0 else 0
    eff = 100.0 * n * area / (problem["L"] * problem["W"])
    fig, ax = plt.subplots(figsize=(24, 6.5))
    for p in solution["placements"]:
        colour = colorsys.hsv_to_rgb((p["set_id"] * 0.137) % 1, 0.5, 0.9)
        if "vertices" in p:
            ax.add_patch(Polygon(p["vertices"], fc=colour, ec="k", lw=0.3))
        else:
            ax.add_patch(Circle(p["center"], radius[p["piece_id"]], fc=colour, ec="k", lw=0.3))
    ax.set_xlim(0, problem["L"])
    ax.set_ylim(0, problem["W"])
    ax.set_aspect("equal")
    ax.set_title((title + "   " if title else "") + "n = %d / n_ub = %d   hieu suat %.1f %%" % (n, n_ub, eff),
                 fontsize=16)
    fig.tight_layout()
    fig.savefig(png_path, dpi=dpi)
    plt.close(fig)


def main(argv):
    pos, title, dpi = [], None, 60
    i = 0
    while i < len(argv):
        if argv[i] == "--title":
            title, i = argv[i + 1], i + 2
        elif argv[i] == "--dpi":
            dpi, i = int(argv[i + 1]), i + 2
        else:
            pos.append(argv[i])
            i += 1
    if len(pos) != 3:
        sys.exit(__doc__)
    inp, out, png = pos
    render(json.load(open(inp, encoding="utf-8")), json.load(open(out, encoding="utf-8")), png,
           title or inp.replace("\\", "/").split("/")[-1], dpi)


if __name__ == "__main__":
    main(sys.argv[1:])
