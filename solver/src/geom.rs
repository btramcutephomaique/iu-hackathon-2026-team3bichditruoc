//! Hinh hoc f64 tu viet: khoang cach giua hai hinh (da giac don / hinh tron) so voi khe g.
//! Mot hinh dat tren tam = Form (toa do cuc bo, hop bao bat dau tu (0,0)) + do dich (x, y).

#[derive(Clone, Copy, Debug, Default)]
pub struct P {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct BB {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl BB {
    pub fn of_pts(p: &[P]) -> BB {
        let mut b = BB { x0: f64::MAX, y0: f64::MAX, x1: f64::MIN, y1: f64::MIN };
        for q in p {
            b.x0 = b.x0.min(q.x);
            b.y0 = b.y0.min(q.y);
            b.x1 = b.x1.max(q.x);
            b.y1 = b.y1.max(q.y);
        }
        b
    }
    #[inline]
    pub fn near(&self, o: &BB, g: f64) -> bool {
        self.x0 < o.x1 + g && o.x0 < self.x1 + g && self.y0 < o.y1 + g && o.y0 < self.y1 + g
    }
    #[inline]
    pub fn shift(&self, dx: f64, dy: f64) -> BB {
        BB { x0: self.x0 + dx, y0: self.y0 + dy, x1: self.x1 + dx, y1: self.y1 + dy }
    }
    #[inline]
    pub fn w(&self) -> f64 {
        self.x1 - self.x0
    }
    #[inline]
    pub fn h(&self) -> f64 {
        self.y1 - self.y0
    }
    pub fn union(&self, o: &BB) -> BB {
        BB { x0: self.x0.min(o.x0), y0: self.y0.min(o.y0), x1: self.x1.max(o.x1), y1: self.y1.max(o.y1) }
    }
}

#[derive(Clone, Debug)]
pub enum Kind {
    Poly(Vec<P>),
    /// tam (cuc bo) va ban kinh
    Circ(P, f64),
}

/// Mot loai manh o mot goc xoay, da dich sao cho hop bao bat dau tu (0,0).
#[derive(Clone, Debug)]
pub struct Form {
    pub kind: Kind,
    pub w: f64,
    pub h: f64,
    pub angle: f64,
}

impl Form {
    /// Xoay da giac goc (thu tu dinh giu nguyen) quanh goc toa do roi chuan hoa.
    pub fn from_poly(orig: &[P], angle_deg: f64) -> Form {
        let (s, c) = exact_sincos(angle_deg);
        let rot: Vec<P> = orig.iter().map(|p| P { x: c * p.x - s * p.y, y: s * p.x + c * p.y }).collect();
        let b = BB::of_pts(&rot);
        let pts: Vec<P> = rot.iter().map(|p| P { x: p.x - b.x0, y: p.y - b.y0 }).collect();
        Form { kind: Kind::Poly(pts), w: b.w(), h: b.h(), angle: angle_deg }
    }
    pub fn circle(r: f64) -> Form {
        Form { kind: Kind::Circ(P { x: r, y: r }, r), w: 2.0 * r, h: 2.0 * r, angle: 0.0 }
    }
    #[inline]
    pub fn bb_at(&self, x: f64, y: f64) -> BB {
        BB { x0: x, y0: y, x1: x + self.w, y1: y + self.h }
    }
}

pub fn exact_sincos(deg: f64) -> (f64, f64) {
    let d = deg.rem_euclid(360.0);
    if d == 0.0 {
        (0.0, 1.0)
    } else if d == 90.0 {
        (1.0, 0.0)
    } else if d == 180.0 {
        (0.0, -1.0)
    } else if d == 270.0 {
        (-1.0, 0.0)
    } else {
        let r = d.to_radians();
        (r.sin(), r.cos())
    }
}

pub fn poly_area(p: &[P]) -> f64 {
    let n = p.len();
    let mut s = 0.0;
    for i in 0..n {
        let a = p[i];
        let b = p[(i + 1) % n];
        s += a.x * b.y - b.x * a.y;
    }
    0.5 * s.abs()
}

#[inline]
fn orient(a: P, b: P, c: P) -> f64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

#[inline]
fn pt_seg2(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let mut t = if l2 > 0.0 { ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2 } else { 0.0 };
    t = t.clamp(0.0, 1.0);
    let (qx, qy) = (a.x + t * dx - p.x, a.y + t * dy - p.y);
    qx * qx + qy * qy
}

#[inline]
fn seg_dist2(a: P, b: P, c: P, d: P) -> f64 {
    let d1 = orient(c, d, a);
    let d2 = orient(c, d, b);
    let d3 = orient(a, b, c);
    let d4 = orient(a, b, d);
    if ((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) && ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0)) {
        return 0.0;
    }
    pt_seg2(a, c, d).min(pt_seg2(b, c, d)).min(pt_seg2(c, a, b)).min(pt_seg2(d, a, b))
}

/// Diem p (toa do the gioi) co nam trong da giac pts + (ox, oy) khong (dem so lan cat).
fn point_in_poly(p: P, pts: &[P], ox: f64, oy: f64) -> bool {
    let (px, py) = (p.x - ox, p.y - oy);
    let n = pts.len();
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (pts[i], pts[j]);
        if (a.y > py) != (b.y > py) {
            let xi = a.x + (py - a.y) * (b.x - a.x) / (b.y - a.y);
            if px < xi {
                inside = !inside;
            }
        }
        j = i;
    }
    inside
}

#[derive(Default)]
pub struct Scratch {
    ea: Vec<u32>,
    eb: Vec<u32>,
}

/// Loc canh cua da giac pts+(ox,oy) co hop bao cat vung r.
fn filter_edges(pts: &[P], ox: f64, oy: f64, r: &BB, out: &mut Vec<u32>) {
    out.clear();
    let n = pts.len();
    for i in 0..n {
        let a = pts[i];
        let b = pts[if i + 1 == n { 0 } else { i + 1 }];
        let (x0, x1) = if a.x < b.x { (a.x, b.x) } else { (b.x, a.x) };
        let (y0, y1) = if a.y < b.y { (a.y, b.y) } else { (b.y, a.y) };
        if x0 + ox <= r.x1 && x1 + ox >= r.x0 && y0 + oy <= r.y1 && y1 + oy >= r.y0 {
            out.push(i as u32);
        }
    }
}

/// true neu hai hinh cach nhau >= g (khong cham, khong chong, khong long nhau).
/// `work` tang theo so phep tinh khoang cach canh-canh (don vi luong viec).
#[allow(clippy::too_many_arguments)]
pub fn separated(a: &Form, ax: f64, ay: f64, b: &Form, bx: f64, by: f64, g: f64, sc: &mut Scratch, work: &mut u64) -> bool {
    let abb = a.bb_at(ax, ay);
    let bbb = b.bb_at(bx, by);
    if !abb.near(&bbb, g) {
        return true;
    }
    *work += 1;
    let g2 = g * g;
    match (&a.kind, &b.kind) {
        (Kind::Circ(ca, ra), Kind::Circ(cb, rb)) => {
            let dx = ca.x + ax - cb.x - bx;
            let dy = ca.y + ay - cb.y - by;
            let s = ra + rb + g;
            dx * dx + dy * dy >= s * s
        }
        (Kind::Poly(pa), Kind::Circ(cb, rb)) => poly_circ(pa, ax, ay, P { x: cb.x + bx, y: cb.y + by }, *rb, g, &bbb, sc, work),
        (Kind::Circ(ca, ra), Kind::Poly(pb)) => poly_circ(pb, bx, by, P { x: ca.x + ax, y: ca.y + ay }, *ra, g, &abb, sc, work),
        (Kind::Poly(pa), Kind::Poly(pb)) => {
            let ra = BB { x0: bbb.x0 - g, y0: bbb.y0 - g, x1: bbb.x1 + g, y1: bbb.y1 + g };
            let rb = BB { x0: abb.x0 - g, y0: abb.y0 - g, x1: abb.x1 + g, y1: abb.y1 + g };
            let mut ea = std::mem::take(&mut sc.ea);
            let mut eb = std::mem::take(&mut sc.eb);
            filter_edges(pa, ax, ay, &ra, &mut ea);
            filter_edges(pb, bx, by, &rb, &mut eb);
            // chi phi loc canh O(na + nb): 1 don vi moi 8 canh
            *work += ((pa.len() + pb.len()) / 8) as u64;
            let na = pa.len();
            let nb = pb.len();
            let mut ok = true;
            'outer: for &i in &ea {
                let i = i as usize;
                let p1 = P { x: pa[i].x + ax, y: pa[i].y + ay };
                let q = pa[if i + 1 == na { 0 } else { i + 1 }];
                let p2 = P { x: q.x + ax, y: q.y + ay };
                let (ex0, ex1) = if p1.x < p2.x { (p1.x - g, p2.x + g) } else { (p2.x - g, p1.x + g) };
                let (ey0, ey1) = if p1.y < p2.y { (p1.y - g, p2.y + g) } else { (p2.y - g, p1.y + g) };
                for &j in &eb {
                    let j = j as usize;
                    let r1 = P { x: pb[j].x + bx, y: pb[j].y + by };
                    let s = pb[if j + 1 == nb { 0 } else { j + 1 }];
                    let r2 = P { x: s.x + bx, y: s.y + by };
                    if (r1.x < ex0 && r2.x < ex0) || (r1.x > ex1 && r2.x > ex1) || (r1.y < ey0 && r2.y < ey0) || (r1.y > ey1 && r2.y > ey1) {
                        continue;
                    }
                    *work += 1;
                    if seg_dist2(p1, p2, r1, r2) < g2 {
                        ok = false;
                        break 'outer;
                    }
                }
            }
            sc.ea = ea;
            sc.eb = eb;
            if !ok {
                return false;
            }
            // Khong canh nao gan nhau: hoac roi nhau hoac long nhau.
            if abb.near(&bbb, 0.0) {
                let a0 = P { x: pa[0].x + ax, y: pa[0].y + ay };
                if point_in_poly(a0, pb, bx, by) {
                    return false;
                }
                let b0 = P { x: pb[0].x + bx, y: pb[0].y + by };
                if point_in_poly(b0, pa, ax, ay) {
                    return false;
                }
            }
            true
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn poly_circ(pa: &[P], ax: f64, ay: f64, c: P, r: f64, g: f64, cbb: &BB, sc: &mut Scratch, work: &mut u64) -> bool {
    let reg = BB { x0: cbb.x0 - g, y0: cbb.y0 - g, x1: cbb.x1 + g, y1: cbb.y1 + g };
    let mut ea = std::mem::take(&mut sc.ea);
    filter_edges(pa, ax, ay, &reg, &mut ea);
    let n = pa.len();
    let s2 = (r + g) * (r + g);
    let mut ok = true;
    for &i in &ea {
        let i = i as usize;
        let p1 = P { x: pa[i].x + ax, y: pa[i].y + ay };
        let q = pa[if i + 1 == n { 0 } else { i + 1 }];
        let p2 = P { x: q.x + ax, y: q.y + ay };
        *work += 1;
        if pt_seg2(c, p1, p2) < s2 {
            ok = false;
            break;
        }
    }
    sc.ea = ea;
    if !ok {
        return false;
    }
    if point_in_poly(c, pa, ax, ay) {
        return false;
    }
    let (dx, dy) = (pa[0].x + ax - c.x, pa[0].y + ay - c.y);
    dx * dx + dy * dy >= r * r
}

/// Goc (do, trong [0, 90)) can xoay da giac de hop bao truc toa do cua bao loi co dien tich nho nhat.
pub fn min_bbox_angle(pts: &[P]) -> f64 {
    let mut v: Vec<P> = pts.to_vec();
    v.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
    let cross = |o: P, a: P, b: P| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut h: Vec<P> = Vec::new();
    for &p in v.iter().chain(v.iter().rev()) {
        while h.len() >= 2 && cross(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
            h.pop();
        }
        h.push(p);
    }
    let mut best = (f64::MAX, 0.0);
    for i in 0..h.len().saturating_sub(1) {
        let (dx, dy) = (h[i + 1].x - h[i].x, h[i + 1].y - h[i].y);
        if dx * dx + dy * dy < 1e-12 {
            continue;
        }
        let a = -dy.atan2(dx); // xoay canh nay ve nam ngang
        let (sn, cs) = a.sin_cos();
        let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
        for q in &h {
            let (x, y) = (cs * q.x - sn * q.y, sn * q.x + cs * q.y);
            x0 = x0.min(x);
            x1 = x1.max(x);
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
        let area = (x1 - x0) * (y1 - y0);
        if area < best.0 - 1e-9 {
            best = (area, a.to_degrees().rem_euclid(90.0));
        }
    }
    best.1
}

