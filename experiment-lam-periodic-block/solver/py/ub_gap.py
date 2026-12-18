import json, math, sys, csv, glob, os
from shapely.geometry import Polygon
G = 0.5  # half of required gap (mm)
def bounds(path):
    d = json.load(open(path)); L, W = d["L"], d["W"]
    A = Aoff = 0.0; peri = 0.0
    for p in d["pieces"]:
        q = p["quantity"]
        if "radius" in p:
            r = p["radius"]; a = math.pi*r*r; ao = math.pi*(r+G)**2
        else:
            poly = Polygon(p["vertices"])
            if not poly.is_valid: poly = poly.buffer(0)
            a = poly.area
            # quad_segs lớn; cung tròn xấp xỉ bằng dây cung nội tiếp -> A_off hơi nhỏ hơn thật -> cận vẫn hợp lệ
            ao = poly.buffer(G, quad_segs=256).area
        A += q*a; Aoff += q*ao
    old = math.floor(L*W/A + 1e-9)
    new = math.floor((L+1)*(W+1)/Aoff + 1e-9)
    return dict(A=A, Aoff=Aoff, old=old, new=new, L=L, W=W)
if __name__ == "__main__":
    out = csv.writer(sys.stdout)
    out.writerow(["file","set_area","set_area_off","ratio_pct","n_ub_old","n_ub_new"])
    for f in sys.argv[1:]:
        b = bounds(f)
        out.writerow([os.path.basename(f), f"{b['A']:.3f}", f"{b['Aoff']:.3f}", f"{100*(b['Aoff']/b['A']-1):.3f}", b["old"], b["new"]])
