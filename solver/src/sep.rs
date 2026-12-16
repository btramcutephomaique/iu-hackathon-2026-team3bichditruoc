//! Giai doan 2 (phien 3): toi uu chong lan kieu sparrow tren tam co dinh.
//!
//! Y tuong (tham khao bai bao sparrow, arXiv 2509.13329, muc separation; ma tu viet, khong chep ma sparrow):
//! - Bat dau tu bo cuc tile tot nhat (n bo). Them cac manh con thieu cua bo n+1 vao cho it phat nhat (cho phep chong).
//! - "Tach": lap lai, moi luot dời tung manh dang va cham toi vi tri / huong co phat co trong so nho nhat
//!   (lay mau toan tam + quanh vi tri cu, roi coordinate descent). Phat cap = 0 neu cach >= g (kernel chinh xac),
//!   nguoc lai = xap xi do xuyen sau bang "poles" (hinh tron noi tiep) voi duoi suy giam, toi thieu eps.
//! - GLS: cap nao cu va cham thi trong so tang (x1.2..x2), het va cham thi giam (x0.95) ve 1.
//! - Het chong (moi cap cach >= g = GAP theo kernel chinh xac) -> nhan bo n+1, kiem lai o GAP_CHECK roi ghi, thu n+2.

use crate::geom::{exact_sincos, separated, Form, Kind, BB, P};
use crate::layout::{Ctx, Item};
use crate::tile::Prob;
use std::collections::HashMap;

/// poles[t][r]: danh sach (tam cuc bo, ban kinh) cua loai t o huong r.
pub type Poles = Vec<Vec<Vec<(P, f64)>>>;

const MAX_POLES: usize = 12;

fn seg_d(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let mut t = if l2 > 0.0 { ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2 } else { 0.0 };
    t = t.clamp(0.0, 1.0);
    let (qx, qy) = (a.x + t * dx - p.x, a.y + t * dy - p.y);
    (qx * qx + qy * qy).sqrt()
}

fn inside(p: P, pts: &[P]) -> bool {
    let n = pts.len();
    let mut c = false;
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (pts[i], pts[j]);
        if (a.y > p.y) != (b.y > p.y) {
            let xi = a.x + (p.y - a.y) * (b.x - a.x) / (b.y - a.y);
            if p.x < xi {
                c = !c;
            }
        }
        j = i;
    }
    c
}

/// Poles cua da giac (toa do goc): lan luot chon hinh tron lon nhat nam trong da giac, khong chong cac pole truoc.
fn poles_of(pts: &[P]) -> Vec<(P, f64)> {
    let bb = BB::of_pts(pts);
    let area = crate::geom::poly_area(pts).max(1e-9);
    let step = (area / 1500.0).sqrt().max(0.05);
    let mut cand: Vec<(P, f64)> = Vec::new();
    let mut y = bb.y0 + 0.5 * step;
    while y < bb.y1 {
        let mut x = bb.x0 + 0.5 * step;
        while x < bb.x1 {
            let p = P { x, y };
            if inside(p, pts) {
                let n = pts.len();
                let mut d = f64::MAX;
                for i in 0..n {
                    d = d.min(seg_d(p, pts[i], pts[(i + 1) % n]));
                }
                cand.push((p, d));
            }
            x += step;
        }
        y += step;
    }
    let mut out: Vec<(P, f64)> = Vec::new();
    let mut covered = 0.0;
    while out.len() < MAX_POLES {
        let mut best: Option<(P, f64)> = None;
        for &(p, d) in &cand {
            let mut r = d;
            for &(c, rc) in &out {
                r = r.min(((p.x - c.x).powi(2) + (p.y - c.y).powi(2)).sqrt() - rc);
            }
            if r > 0.0 && best.is_none_or(|(_, br)| r > br) {
                best = Some((p, r));
            }
        }
        let Some((p, r)) = best else { break };
        if !out.is_empty() && r < 0.15 * out[0].1 {
            break;
        }
        out.push((p, r));
        covered += std::f64::consts::PI * r * r;
        if covered > 0.9 * area {
            break;
        }
    }
    if out.is_empty() {
        // da giac qua mong: mot pole nho tai trong tam dinh
        let c = pts.iter().fold(P { x: 0.0, y: 0.0 }, |a, p| P { x: a.x + p.x / pts.len() as f64, y: a.y + p.y / pts.len() as f64 });
        out.push((c, 0.01));
    }
    out
}

/// Tinh poles cho moi loai / huong, cung phep bien doi nhu Form::from_poly.
pub fn make_poles(pr: &Prob, orig: &[Option<Vec<P>>]) -> Poles {
    let mut all = Vec::new();
    for t in 0..pr.qty.len() {
        let mut per_r = Vec::new();
        match &orig[t] {
            None => {
                for f in &pr.forms[t] {
                    if let Kind::Circ(c, r) = f.kind {
                        per_r.push(vec![(c, r)]);
                    }
                }
            }
            Some(pts) => {
                let base = poles_of(pts);
                for f in &pr.forms[t] {
                    let (s, c) = exact_sincos(f.angle);
                    let rot: Vec<P> = pts.iter().map(|p| P { x: c * p.x - s * p.y, y: s * p.x + c * p.y }).collect();
                    let b = BB::of_pts(&rot);
                    per_r.push(base.iter().map(|&(p, r)| (P { x: c * p.x - s * p.y - b.x0, y: s * p.x + c * p.y - b.y0 }, r)).collect());
                }
            }
        }
        all.push(per_r);
    }
    all
}

/// Phat cap (xap xi do xuyen sau bang poles) giua form (ta, ra) tai (xa, ya) va form (tb, rb) tai (xb, yb).
/// sf: sqrt(dien tich bao loi) moi loai. Dung chung cho Sep (giai doan 2) va pblock (khoi tuan hoan).
#[allow(clippy::too_many_arguments)]
pub fn pole_pen(poles: &Poles, sf: &[f64], g: f64, ta: usize, ra: usize, xa: f64, ya: f64, tb: usize, rb: usize, xb: f64, yb: f64, work: &mut u64) -> f64 {
    let pa = &poles[ta][ra];
    let pb = &poles[tb][rb];
    let eps = 0.01 * 0.5 * (sf[ta] + sf[tb]);
    let mut q = 0.0;
    for &(ca, ra_) in pa {
        let (cx, cy) = (ca.x + xa, ca.y + ya);
        for &(cb, rb_) in pb {
            let d = ((cx - cb.x - xb).powi(2) + (cy - cb.y - yb).powi(2)).sqrt();
            let pen = ra_ + rb_ + g - d;
            let f = if pen >= eps { pen } else { eps * eps / (2.0 * eps - pen) };
            q += f * ra_.min(rb_);
        }
    }
    *work += (pa.len() * pb.len() / 8) as u64 + 1;
    q.sqrt().max(eps) * (sf[ta] * sf[tb]).sqrt()
}

/// splitmix64
pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    pub fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

/// Luoi khong gian voi id on dinh (manh duoc doi cho).
struct Grid {
    cs: f64,
    nx: usize,
    ny: usize,
    cells: Vec<Vec<u32>>,
    stamp: Vec<u32>,
    cur: u32,
}

impl Grid {
    fn new(l: f64, w: f64, n: usize) -> Grid {
        let cs = (l * w / (2.0 * n.max(16) as f64)).sqrt().max(5.0);
        let nx = ((l / cs).ceil() as usize).clamp(1, 4096);
        let ny = ((w / cs).ceil() as usize).clamp(1, 4096);
        Grid { cs, nx, ny, cells: vec![Vec::new(); nx * ny], stamp: Vec::new(), cur: 0 }
    }
    fn range(&self, b: &BB, g: f64) -> (usize, usize, usize, usize) {
        let f = |v: f64, n: usize| -> usize {
            let k = (v / self.cs).floor();
            if k < 0.0 { 0 } else if k as usize >= n { n - 1 } else { k as usize }
        };
        (f(b.x0 - g, self.nx), f(b.x1 + g, self.nx), f(b.y0 - g, self.ny), f(b.y1 + g, self.ny))
    }
    fn add(&mut self, id: usize, b: &BB) {
        while self.stamp.len() <= id {
            self.stamp.push(0);
        }
        let (i0, i1, j0, j1) = self.range(b, 0.0);
        for j in j0..=j1 {
            for i in i0..=i1 {
                self.cells[j * self.nx + i].push(id as u32);
            }
        }
    }
    fn remove(&mut self, id: usize, b: &BB) {
        let (i0, i1, j0, j1) = self.range(b, 0.0);
        for j in j0..=j1 {
            for i in i0..=i1 {
                let c = &mut self.cells[j * self.nx + i];
                if let Some(k) = c.iter().position(|&v| v as usize == id) {
                    c.swap_remove(k);
                }
            }
        }
    }
    /// Cac id co the gan hop bao b (khe g); ghi vao out.
    fn query(&mut self, b: &BB, g: f64, out: &mut Vec<u32>) -> u64 {
        out.clear();
        self.cur = self.cur.wrapping_add(1);
        if self.cur == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.cur = 1;
        }
        let (i0, i1, j0, j1) = self.range(b, g);
        let mut visits = 0u64;
        for j in j0..=j1 {
            for i in i0..=i1 {
                let c = &self.cells[j * self.nx + i];
                visits += c.len() as u64;
                for &id in c {
                    if self.stamp[id as usize] != self.cur {
                        self.stamp[id as usize] = self.cur;
                        out.push(id);
                    }
                }
            }
        }
        visits
    }
}

#[inline]
fn key(a: usize, b: usize) -> u64 {
    let (a, b) = if a < b { (a, b) } else { (b, a) };
    ((a as u64) << 32) | b as u64
}

pub struct Sep<'a> {
    pr: &'a Prob,
    poles: &'a Poles,
    /// sqrt(dien tich bao loi) moi loai: he so phat (manh to bi day ra truoc)
    sf: Vec<f64>,
    /// so dinh moi loai (1 cho hinh tron): tinh them luong viec cho kiem tra chinh xac
    nv: Vec<usize>,
    pub items: Vec<Item>,
    grid: Grid,
    /// cap dang va cham: coll[i] = [(j, v)]
    coll: Vec<Vec<(u32, f64)>>,
    weights: HashMap<u64, f64>,
    buf: Vec<u32>,
    g: f64,
    pub rng: Rng,
}

impl<'a> Sep<'a> {
    pub fn new(pr: &'a Prob, poles: &'a Poles, hull_area: &[f64], items: &[Item], g: f64, seed: u64) -> Sep<'a> {
        let mut s = Sep {
            pr,
            poles,
            sf: hull_area.iter().map(|a| a.max(1e-9).sqrt()).collect(),
            nv: (0..pr.qty.len()).map(|t| match &pr.forms[t][0].kind { Kind::Poly(p) => p.len(), Kind::Circ(..) => 1 }).collect(),
            items: Vec::new(),
            grid: Grid::new(pr.l, pr.w, items.len() + 64),
            coll: Vec::new(),
            weights: HashMap::new(),
            buf: Vec::new(),
            g,
            rng: Rng(seed),
        };
        for it in items {
            s.push_raw(*it);
        }
        s
    }

    fn push_raw(&mut self, it: Item) -> usize {
        let id = self.items.len();
        self.items.push(it);
        self.coll.push(Vec::new());
        self.grid.add(id, &it.bb);
        id
    }

    /// Phat cua cap (dang va cham theo kernel) giua form (ta, ra) tai (xa, ya) va item j: xap xi bang poles.
    #[allow(clippy::too_many_arguments)]
    fn proxy(&self, ta: usize, ra: usize, xa: f64, ya: f64, tb: usize, rb: usize, xb: f64, yb: f64, work: &mut u64) -> f64 {
        pole_pen(self.poles, &self.sf, self.g, ta, ra, xa, ya, tb, rb, xb, yb, work)
    }

    fn weight(&self, i: usize, j: usize) -> f64 {
        *self.weights.get(&key(i, j)).unwrap_or(&1.0)
    }

    /// Phat co trong so neu dat item i voi (r, x, y). Dung som khi vuot ub. Neu rec thi ghi cac cap va cham.
    #[allow(clippy::too_many_arguments)]
    fn eval(&mut self, i: usize, r: usize, x: f64, y: f64, ub: f64, ctx: &mut Ctx, rec: Option<&mut Vec<(u32, f64)>>) -> f64 {
        let pr = self.pr;
        let t = self.items[i].t;
        let f: &Form = &pr.forms[t][r];
        let bb = f.bb_at(x, y);
        let g = self.g;
        let mut buf = std::mem::take(&mut self.buf);
        let visits = self.grid.query(&bb, g, &mut buf);
        ctx.work += 1 + visits / 4;
        let mut sum = 0.0;
        let mut rec = rec;
        for &j in &buf {
            let j = j as usize;
            if j == i {
                continue;
            }
            let o = self.items[j];
            if !bb.near(&o.bb, g) {
                continue;
            }
            let fo = &pr.forms[o.t][o.r];
            // vong canh-canh trong kernel co phan loc nhanh khong duoc dem: tinh them na*nb/512
            ctx.work += (self.nv[t] * self.nv[o.t] / 512) as u64;
            if separated(f, x, y, fo, o.x, o.y, g, &mut ctx.sc, &mut ctx.work) {
                continue;
            }
            let v = self.proxy(t, r, x, y, o.t, o.r, o.x, o.y, &mut ctx.work);
            if let Some(rv) = rec.as_deref_mut() {
                rv.push((j as u32, v));
            }
            sum += self.weight(i, j) * v;
            if sum > ub && rec.is_none() {
                break;
            }
        }
        self.buf = buf;
        sum
    }

    /// Dat item i vao (r, x, y) va cap nhat bang va cham.
    fn set(&mut self, i: usize, r: usize, x: f64, y: f64, ctx: &mut Ctx) {
        let old = self.items[i];
        self.grid.remove(i, &old.bb);
        for (j, _) in std::mem::take(&mut self.coll[i]) {
            self.coll[j as usize].retain(|&(k, _)| k as usize != i);
        }
        let pr = self.pr;
        let f = &pr.forms[old.t][r];
        let it = Item { t: old.t, r, x, y, bb: f.bb_at(x, y) };
        self.items[i] = it;
        let mut rec = Vec::new();
        self.eval(i, r, x, y, f64::MAX, ctx, Some(&mut rec));
        for &(j, v) in &rec {
            self.coll[j as usize].push((i as u32, v));
        }
        self.coll[i] = rec;
        self.grid.add(i, &it.bb);
    }

    /// Them manh moi (loai t) o vi tri tot nhat tim duoc. Tra ve false neu khong huong nao vua tam.
    /// S3_E002: dat tam o huong vua tam (truoc day dat o huong 0: manh cao > W nam ngoai tam voi phat 0 va khong bao gio duoc doi).
    pub fn insert(&mut self, t: usize, ctx: &mut Ctx) -> bool {
        let pr = self.pr;
        let Some(r0) = (0..pr.forms[t].len()).find(|&r| self.feasible_range(t, r).is_some()) else { return false };
        let f = &pr.forms[t][r0];
        let it = Item { t, r: r0, x: 0.0, y: 0.0, bb: f.bb_at(0.0, 0.0) };
        let id = self.push_raw(it);
        // dat tam (0,0) roi tim vi tri bang mot lan "move" voi nhieu mau toan tam
        self.set(id, r0, 0.0, 0.0, ctx);
        self.move_item(id, 200, 0, ctx);
        true
    }

    pub fn total(&self) -> f64 {
        self.coll.iter().map(|c| c.iter().map(|&(_, v)| v).sum::<f64>()).sum::<f64>() * 0.5
    }
    pub fn n_colliding(&self) -> usize {
        self.coll.iter().filter(|c| !c.is_empty()).count()
    }

    fn feasible_range(&self, t: usize, r: usize) -> Option<(f64, f64)> {
        let f = &self.pr.forms[t][r];
        let (mx, my) = (self.pr.l - f.w, self.pr.w - f.h);
        if mx < 0.0 || my < 0.0 { None } else { Some((mx, my)) }
    }

    /// Doi item i toi mau tot nhat (n_glob mau toan tam, n_loc mau quanh vi tri cu) + coordinate descent.
    fn move_item(&mut self, i: usize, n_glob: usize, n_loc: usize, ctx: &mut Ctx) {
        let cur = self.items[i];
        let t = cur.t;
        let nr = self.pr.forms[t].len();
        let cur_v = self.eval(i, cur.r, cur.x, cur.y, f64::MAX, ctx, None);
        // top-3 mau: (v, r, x, y)
        let mut top: Vec<(f64, usize, f64, f64)> = vec![(cur_v, cur.r, cur.x, cur.y)];
        let push = |top: &mut Vec<(f64, usize, f64, f64)>, c: (f64, usize, f64, f64)| {
            top.push(c);
            top.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
            top.truncate(3);
        };
        let size = self.pr.forms[t][cur.r].w.max(self.pr.forms[t][cur.r].h);
        for k in 0..n_glob + n_loc {
            if ctx.stop() {
                break;
            }
            let (r, x, y);
            if k < n_glob {
                r = self.rng.below(nr);
                let Some((mx, my)) = self.feasible_range(t, r) else { continue };
                x = self.rng.f() * mx;
                y = self.rng.f() * my;
            } else {
                r = if self.rng.f() < 0.7 { cur.r } else { self.rng.below(nr) };
                let Some((mx, my)) = self.feasible_range(t, r) else { continue };
                let fr = &self.pr.forms[t][r];
                // giu tam gan tam cu
                let cx = cur.x + 0.5 * self.pr.forms[t][cur.r].w - 0.5 * fr.w;
                let cy = cur.y + 0.5 * self.pr.forms[t][cur.r].h - 0.5 * fr.h;
                let rad = 0.5 * size;
                x = (cx + (self.rng.f() * 2.0 - 1.0) * rad).clamp(0.0, mx);
                y = (cy + (self.rng.f() * 2.0 - 1.0) * rad).clamp(0.0, my);
            }
            let ub = top.last().map(|c| c.0).unwrap_or(f64::MAX);
            let ub = if top.len() < 3 { f64::MAX } else { ub };
            let v = self.eval(i, r, x, y, ub, ctx, None);
            if v < ub || top.len() < 3 {
                push(&mut top, (v, r, x, y));
            }
            if v == 0.0 {
                break;
            }
        }
        // coordinate descent tren cac mau tot nhat
        let mut best = top[0];
        for c in top.clone() {
            if best.0 == 0.0 {
                break;
            }
            let d = self.descend(i, c, size, ctx);
            if d.0 < best.0 {
                best = d;
            }
        }
        if best.0 < cur_v || (best.1, best.2, best.3) != (cur.r, cur.x, cur.y) && best.0 <= cur_v {
            self.set(i, best.1, best.2, best.3, ctx);
        }
    }

    fn descend(&mut self, i: usize, c: (f64, usize, f64, f64), size: f64, ctx: &mut Ctx) -> (f64, usize, f64, f64) {
        let (mut v, r, mut x, mut y) = c;
        let t = self.items[i].t;
        let Some((mx, my)) = self.feasible_range(t, r) else { return c };
        let mut st = 0.05 * size;
        let mut it = 0;
        while st > 0.01 && v > 0.0 && it < 80 {
            it += 1;
            if ctx.stop() {
                break;
            }
            let mut moved = false;
            for (dx, dy) in [(st, 0.0), (-st, 0.0), (0.0, st), (0.0, -st)] {
                let (nx, ny) = ((x + dx).clamp(0.0, mx), (y + dy).clamp(0.0, my));
                if nx == x && ny == y {
                    continue;
                }
                let nv = self.eval(i, r, nx, ny, v, ctx, None);
                if nv < v {
                    v = nv;
                    x = nx;
                    y = ny;
                    moved = true;
                    break;
                }
            }
            if moved {
                st *= 1.2;
            } else {
                st *= 0.5;
            }
        }
        (v, r, x, y)
    }

    fn update_weights(&mut self) {
        let mut vmax: f64 = 0.0;
        for c in &self.coll {
            for &(_, v) in c {
                vmax = vmax.max(v);
            }
        }
        let mut hit: Vec<(u64, f64)> = Vec::new();
        for (i, c) in self.coll.iter().enumerate() {
            for &(j, v) in c {
                if (j as usize) > i {
                    hit.push((key(i, j as usize), v));
                }
            }
        }
        for w in self.weights.values_mut() {
            *w = (*w * 0.95).max(1.0);
        }
        for (k, v) in hit {
            let m = 1.2 + 0.8 * v / vmax.max(1e-12);
            let w = self.weights.entry(k).or_insert(1.0);
            *w *= m;
        }
        self.weights.retain(|_, w| *w > 1.0);
    }

    /// Tach: tra ve true neu het chong (moi cap cach >= g).
    pub fn separate(&mut self, n_strikes: usize, n_iter: usize, ctx: &mut Ctx) -> bool {
        let mut best_items = self.items.clone();
        let mut best_total = self.total();
        for _ in 0..n_strikes {
            let mut no_imp = 0;
            while no_imp < n_iter {
                if ctx.stop() {
                    return false;
                }
                let mut order: Vec<usize> = (0..self.items.len()).filter(|&i| !self.coll[i].is_empty()).collect();
                for k in (1..order.len()).rev() {
                    let j = self.rng.below(k + 1);
                    order.swap(k, j);
                }
                for i in order {
                    if self.coll[i].is_empty() {
                        continue;
                    }
                    self.move_item(i, 50, 25, ctx);
                    if ctx.stop() {
                        return false;
                    }
                }
                let tot = self.total();
                if std::env::var("SEP_DEBUG").is_ok() {
                    eprintln!("  it tot={:.1} coll={} best={:.1} noimp={} work={}", tot, self.n_colliding(), best_total, no_imp, ctx.work);
                }
                if tot == 0.0 {
                    return true;
                }
                if tot < best_total {
                    best_total = tot;
                    best_items = self.items.clone();
                    no_imp = 0;
                } else {
                    no_imp += 1;
                }
                self.update_weights();
            }
            // het luot khong cai thien: quay ve trang thai tot nhat
            self.restore(&best_items, ctx);
        }
        false
    }

    fn restore(&mut self, items: &[Item], ctx: &mut Ctx) {
        for i in 0..items.len() {
            let it = items[i];
            let cur = self.items[i];
            if (it.r, it.x, it.y) != (cur.r, cur.x, cur.y) {
                self.set(i, it.r, it.x, it.y, ctx);
            }
        }
    }
}
