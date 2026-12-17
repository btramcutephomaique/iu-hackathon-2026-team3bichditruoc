#!/usr/bin/env python3
"""Ve bo cuc cua solver ra PNG (cong cu phat trien, solver khong dung).

CLI:  python tools/plot_layout.py input.json output.json picture.png [--title "..."] [--dpi 60]
Ham:  render(problem, solution, png_path, title=None, dpi=60)

Moi bo mot mau; truc y huong len nhu he toa do cua de bai. Tieu de mac dinh: ten file, n, n_ub, hieu suat.
"""
import colorsys
import html
import json
import math
import sys

try:
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt  # noqa: E402
    from matplotlib.patches import Circle, Polygon  # noqa: E402
    HAS_MPL = True
except ImportError:
    HAS_MPL = False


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


def _rgb_hex(set_id):
    r, g, b = colorsys.hsv_to_rgb((set_id * 0.137) % 1.0, 0.5, 0.9)
    return "#%02x%02x%02x" % (int(r * 255), int(g * 255), int(b * 255))


def render_svg(problem, solution, svg_path, title=None):
    L, W = float(problem["L"]), float(problem["W"])
    radius = {p["id"]: p.get("radius") for p in problem["pieces"]}
    n = len({p["set_id"] for p in solution["placements"]})
    area = set_area(problem)
    n_ub = int(L * W / area + 1e-9) if area > 0 else 0
    eff = 100.0 * n * area / (L * W)
    full_title = (title + "   " if title else "") + "n = %d / n_ub = %d   hieu suat %.1f %%" % (n, n_ub, eff)

    scale = 0.25  # 6000 mm -> 1500 px, 1500 mm -> 375 px
    ml, mr, mt, mb = 60, 20, 44, 40
    pw, ph = L * scale, W * scale
    vw, vh = ml + pw + mr, mt + ph + mb

    lines = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{vw:.0f}" height="{vh:.0f}" viewBox="0 0 {vw:.0f} {vh:.0f}">',
        '<rect width="100%" height="100%" fill="#ffffff"/>',
        f'<text x="{ml + pw / 2:.1f}" y="28" text-anchor="middle" font-family="sans-serif" font-size="18" fill="#111">{html.escape(full_title)}</text>',
        f'<rect x="{ml}" y="{mt}" width="{pw:.1f}" height="{ph:.1f}" fill="#ffffff" stroke="#222" stroke-width="1.2"/>',
        f'<g transform="translate({ml},{mt + ph}) scale({scale},{-scale})">',
    ]
    for p in solution["placements"]:
        col = _rgb_hex(p["set_id"])
        if "vertices" in p:
            pts = " ".join(f"{x:.2f},{y:.2f}" for x, y in p["vertices"])
            lines.append(f'<polygon points="{pts}" fill="{col}" stroke="#222" stroke-width="1.5"/>')
        else:
            cx, cy = p["center"]
            r = radius[p["piece_id"]]
            lines.append(f'<circle cx="{cx:.2f}" cy="{cy:.2f}" r="{r:.2f}" fill="{col}" stroke="#222" stroke-width="1.5"/>')
    lines.append("</g>")
    for x in range(0, int(L) + 1, 1000):
        px = ml + x * scale
        lines.append(f'<line x1="{px:.1f}" y1="{mt + ph:.1f}" x2="{px:.1f}" y2="{mt + ph + 6:.1f}" stroke="#222" stroke-width="1"/>')
        lines.append(f'<text x="{px:.1f}" y="{mt + ph + 22:.1f}" text-anchor="middle" font-family="sans-serif" font-size="12" fill="#222">{x}</text>')
    for y in range(0, int(W) + 1, 200):
        py = mt + ph - y * scale
        lines.append(f'<line x1="{ml - 6}" y1="{py:.1f}" x2="{ml}" y2="{py:.1f}" stroke="#222" stroke-width="1"/>')
        lines.append(f'<text x="{ml - 10}" y="{py + 4:.1f}" text-anchor="end" font-family="sans-serif" font-size="12" fill="#222">{y}</text>')
    lines.append("</svg>\n")
    with open(svg_path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines))


def render(problem, solution, out_path, title=None, dpi=60):
    if out_path.lower().endswith(".svg") or not HAS_MPL:
        svg_path = out_path if out_path.lower().endswith(".svg") else out_path + ".svg"
        render_svg(problem, solution, svg_path, title=title)
        return svg_path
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
    fig.savefig(out_path, dpi=dpi)
    plt.close(fig)
    return out_path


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
