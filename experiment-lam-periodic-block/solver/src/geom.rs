//! Exact (f64 vector) geometry primitives. No rasterisation here.

pub type Pt = [f64; 2];

pub fn signed_area(p: &[Pt]) -> f64 {
    let n = p.len();
    let mut s = 0.0;
    for i in 0..n {
        let a = p[i];
        let b = p[(i + 1) % n];
        s += a[0] * b[1] - b[0] * a[1];
    }
    0.5 * s
}

pub fn rotate(p: &[Pt], theta: f64) -> Vec<Pt> {
    let (s, c) = theta.sin_cos();
    p.iter().map(|q| [c * q[0] - s * q[1], s * q[0] + c * q[1]]).collect()
}

#[derive(Clone, Copy, Debug)]
pub struct BBox {
    pub min: Pt,
    pub max: Pt,
}

impl BBox {
    pub fn of(p: &[Pt]) -> BBox {
        let mut b = BBox { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] };
        for q in p {
            for k in 0..2 {
                b.min[k] = b.min[k].min(q[k]);
                b.max[k] = b.max[k].max(q[k]);
            }
        }
        b
    }
    pub fn circle(c: Pt, r: f64) -> BBox {
        BBox { min: [c[0] - r, c[1] - r], max: [c[0] + r, c[1] + r] }
    }
    /// true if the two boxes are closer than `d` (or overlap)
    pub fn near(&self, o: &BBox, d: f64) -> bool {
        self.min[0] < o.max[0] + d
            && o.min[0] < self.max[0] + d
            && self.min[1] < o.max[1] + d
            && o.min[1] < self.max[1] + d
    }
}

fn sub(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1]]
}
fn cross(a: Pt, b: Pt) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn dot(a: Pt, b: Pt) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn point_seg_dist(p: Pt, a: Pt, b: Pt) -> f64 {
    let ab = sub(b, a);
    let ap = sub(p, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 0.0 { (dot(ap, ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = [a[0] + t * ab[0] - p[0], a[1] + t * ab[1] - p[1]];
    dot(q, q).sqrt()
}

fn orient(a: Pt, b: Pt, c: Pt) -> f64 {
    cross(sub(b, a), sub(c, a))
}

/// Do closed segments ab and cd intersect (touching counts)?
pub fn segs_intersect(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let d1 = orient(c, d, a);
    let d2 = orient(c, d, b);
    let d3 = orient(a, b, c);
    let d4 = orient(a, b, d);
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0)) {
        return true;
    }
    // collinear / touching cases are covered by the endpoint distances being ~0
    false
}

pub fn seg_seg_dist(a: Pt, b: Pt, c: Pt, d: Pt) -> f64 {
    if segs_intersect(a, b, c, d) {
        return 0.0;
    }
    point_seg_dist(a, c, d)
        .min(point_seg_dist(b, c, d))
        .min(point_seg_dist(c, a, b))
        .min(point_seg_dist(d, a, b))
}

/// Even-odd point in polygon (boundary behaviour unspecified; callers also check distances).
pub fn point_in_poly(p: Pt, poly: &[Pt]) -> bool {
    let n = poly.len();
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if p[0] < x {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

pub fn point_poly_dist(p: Pt, poly: &[Pt]) -> f64 {
    if point_in_poly(p, poly) {
        return 0.0;
    }
    let n = poly.len();
    let mut d = f64::INFINITY;
    for i in 0..n {
        d = d.min(point_seg_dist(p, poly[i], poly[(i + 1) % n]));
    }
    d
}

/// Exact min distance between two simple polygons, but only resolved below `thr`:
/// returns a value >= thr whenever the true distance is >= thr.
pub fn poly_poly_dist(a: &[Pt], ba: &BBox, b: &[Pt], bb: &BBox, thr: f64) -> f64 {
    if !ba.near(bb, thr) {
        return thr;
    }
    // containment (one polygon inside the other)
    if point_in_poly(a[0], b) || point_in_poly(b[0], a) {
        return 0.0;
    }
    let ea = edges_near(a, bb, thr);
    let eb = edges_near(b, ba, thr);
    let mut d = thr;
    for &i in &ea {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        for &j in &eb {
            let (r, s) = (b[j], b[(j + 1) % b.len()]);
            let dd = seg_seg_dist(p, q, r, s);
            if dd < d {
                d = dd;
                if d == 0.0 {
                    return 0.0;
                }
            }
        }
    }
    d
}

fn edges_near(p: &[Pt], other: &BBox, thr: f64) -> Vec<usize> {
    let n = p.len();
    (0..n)
        .filter(|&i| BBox::of(&[p[i], p[(i + 1) % n]]).near(other, thr))
        .collect()
}

/// distance from point p to the axis-aligned box [lo, hi]
pub fn point_box_dist(p: Pt, lo: Pt, hi: Pt) -> f64 {
    let dx = (lo[0] - p[0]).max(0.0).max(p[0] - hi[0]);
    let dy = (lo[1] - p[1]).max(0.0).max(p[1] - hi[1]);
    (dx * dx + dy * dy).sqrt()
}

/// does segment ab intersect the closed box [lo, hi]? (Liang–Barsky clipping)
pub fn seg_hits_box(a: Pt, b: Pt, lo: Pt, hi: Pt) -> bool {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    let d = [b[0] - a[0], b[1] - a[1]];
    for k in 0..2 {
        if d[k] == 0.0 {
            if a[k] < lo[k] || a[k] > hi[k] {
                return false;
            }
        } else {
            let (mut u, mut v) = ((lo[k] - a[k]) / d[k], (hi[k] - a[k]) / d[k]);
            if u > v {
                std::mem::swap(&mut u, &mut v);
            }
            t0 = t0.max(u);
            t1 = t1.min(v);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

/// exact distance between segment ab and the box [lo, hi]
pub fn seg_box_dist(a: Pt, b: Pt, lo: Pt, hi: Pt) -> f64 {
    if seg_hits_box(a, b, lo, hi) {
        return 0.0;
    }
    let corners = [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]];
    let mut d = point_box_dist(a, lo, hi).min(point_box_dist(b, lo, hi));
    for c in corners {
        d = d.min(point_seg_dist(c, a, b));
    }
    d
}
