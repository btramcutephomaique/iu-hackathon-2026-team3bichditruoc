//! Phien 4 (S4_E003): O TUAN HOAN 2D TU DO dung bang tach chong lan kieu sparrow (giai doan 1c).
//!
//! Khac giai doan 1b (cat cot tu bo cuc tile): o chua k bo, dat ngau nhien tu dau, tuan hoan theo luoi
//! a = (ax, 0), b = (bx, by) (moi manh co anh o x + i*ax + j*bx, y + j*by). Tach chong lan co tinh anh,
//! roi nen o bang cac phep bien doi tuyen tinh (co theo x, co theo y, truot bx). Moi lan thanh cong:
//! lat o len tam theo luoi (tile::tile), lap ria, `offer`.
//! Phat cap, poles, GLS, lay mau + coordinate descent: giong pblock.rs / sep.rs.

use crate::geom::{separated, Kind};
use crate::layout::{Ctx, Item};
use crate::sep::{pole_pen, Poles, Rng};
use crate::tile::{Lattice, Prob};
use std::collections::HashMap;

#[inline]
fn key(a: usize, b: usize) -> u64 {
    let (a, b) = if a < b { (a, b) } else { (b, a) };
    ((a as u64) << 32) | b as u64
}

pub struct Cell<'a> {
    pr: &'a Prob,
    poles: &'a Poles,
    sf: Vec<f64>,
    nv: Vec<usize>,
    pub items: Vec<Item>,
    pub lat: Lattice,
    coll: Vec<Vec<(u32, f64)>>,
    weights: HashMap<u64, f64>,
    g: f64,
    pub rng: Rng,
    /// Some(W): cot cao dung W, y chan trong [0, W] (khong tuan hoan theo y)
    wy: Option<f64>,
}

impl<'a> Cell<'a> {
    /// O rong voi cac loai `types` (moi phan tu mot manh), dat ngau nhien trong o.
    pub fn new(pr: &'a Prob, poles: &'a Poles, hull_area: &[f64], types: &[usize], lat: Lattice, wy: Option<f64>, g: f64, seed: u64) -> Cell<'a> {
        let mut rng = Rng(seed);
        let mut items = Vec::with_capacity(types.len());
        for &t in types {
            let r = rng.below(pr.forms[t].len());
            let f = &pr.forms[t][r];
            let x = rng.f() * lat.ax - 0.5 * f.w;
            let y = match wy { Some(w) => rng.f() * (w - f.h).max(0.0), None => rng.f() * lat.by - 0.5 * f.h };
            items.push(Item { t, r, x, y, bb: f.bb_at(x, y) });
        }
        let mut s = Cell {
            pr,
            poles,
            sf: hull_area.iter().map(|a| a.max(1e-9).sqrt()).collect(),
            nv: (0..pr.qty.len()).map(|t| match &pr.forms[t][0].kind { Kind::Poly(p) => p.len(), Kind::Circ(..) => 1 }).collect(),
            items: Vec::new(),
            lat,
            coll: vec![Vec::new(); types.len()],
            weights: HashMap::new(),
            g,
            rng,
            wy,
        };
        for it in items {
            let (x, y) = s.reduce(it.t, it.r, it.x, it.y);
            s.items.push(Item { t: it.t, r: it.r, x, y, bb: pr.forms[it.t][it.r].bb_at(x, y) });
        }
        s
    }

    /// Dua tam manh ve o co so [0, ax) x [0, by) (tuong duong vat ly theo tuan hoan).
    fn reduce(&self, t: usize, r: usize, x: f64, y: f64) -> (f64, f64) {
        let f = &self.pr.forms[t][r];
        if let Some(w) = self.wy {
            let cx = x + 0.5 * f.w;
            let cx2 = cx - (cx / self.lat.ax).floor() * self.lat.ax;
            return (cx2 - 0.5 * f.w, y.clamp(0.0, (w - f.h).max(0.0)));
        }
        let (cx, cy) = (x + 0.5 * f.w, y + 0.5 * f.h);
        let j = (cy / self.lat.by).floor();
        let cy2 = cy - j * self.lat.by;
        let cx1 = cx - j * self.lat.bx;
        let cx2 = cx1 - (cx1 / self.lat.ax).floor() * self.lat.ax;
        (cx2 - 0.5 * f.w, cy2 - 0.5 * f.h)
    }

    #[allow(clippy::too_many_arguments)]
    fn eval(&self, i: usize, r: usize, x: f64, y: f64, ub: f64, ctx: &mut Ctx, mut rec: Option<&mut Vec<(u32, f64)>>) -> f64 {
        let pr = self.pr;
        let t = self.items[i].t;
        let f = &pr.forms[t][r];
        let bi = f.bb_at(x, y);
        let g = self.g;
        let Lattice { ax, bx, by } = self.lat;
        ctx.work += 1 + (self.items.len() / 8) as u64;
        let mut sum = 0.0;
        for (j, o) in self.items.iter().enumerate() {
            let bj = if j == i { bi } else { o.bb };
            let (tj, rj, xj, yj) = if j == i { (t, r, x, y) } else { (o.t, o.r, o.x, o.y) };
            let fo = &pr.forms[tj][rj];
            let (m0, m1) = if self.wy.is_some() { (0, 0) } else { (((bi.y0 - bj.y1 - g) / by).ceil() as i64, ((bi.y1 + g - bj.y0) / by).floor() as i64) };
            for m in m0..=m1 {
                let dy = m as f64 * by;
                let sx = m as f64 * bx;
                let k0 = ((bi.x0 - bj.x1 - g - sx) / ax).floor() as i64;
                let k1 = ((bi.x1 + g - bj.x0 - sx) / ax).ceil() as i64;
                for k in k0..=k1 {
                    if j == i && k == 0 && m == 0 {
                        continue;
                    }
                    let dx = sx + k as f64 * ax;
                    let bs = bj.shift(dx, dy);
                    if !bi.near(&bs, g) {
                        continue;
                    }
                    ctx.work += (self.nv[t] * self.nv[tj] / 512) as u64;
                    if separated(f, x, y, fo, xj + dx, yj + dy, g, &mut ctx.sc, &mut ctx.work) {
                        continue;
                    }
                    let v = pole_pen(self.poles, &self.sf, g, t, r, x, y, tj, rj, xj + dx, yj + dy, &mut ctx.work);
                    if let Some(rv) = rec.as_deref_mut() {
                        rv.push((j as u32, v));
                    }
                    sum += self.weight(i, j) * v;
                    if sum > ub && rec.is_none() {
                        return sum;
                    }
                }
            }
        }
        sum
    }

    fn weight(&self, i: usize, j: usize) -> f64 {
        *self.weights.get(&key(i, j)).unwrap_or(&1.0)
    }

    fn refresh(&mut self, ctx: &mut Ctx) {
        for i in 0..self.items.len() {
            let it = self.items[i];
            let mut rec = Vec::new();
            self.eval(i, it.r, it.x, it.y, f64::MAX, ctx, Some(&mut rec));
            self.coll[i] = rec;
        }
    }

    fn set(&mut self, i: usize, r: usize, x: f64, y: f64, ctx: &mut Ctx) {
        let t = self.items[i].t;
        let (x, y) = self.reduce(t, r, x, y);
        self.items[i] = Item { t, r, x, y, bb: self.pr.forms[t][r].bb_at(x, y) };
        for (j, _) in std::mem::take(&mut self.coll[i]) {
            if j as usize != i {
                self.coll[j as usize].retain(|&(k, _)| k as usize != i);
            }
        }
        let mut rec = Vec::new();
        self.eval(i, r, x, y, f64::MAX, ctx, Some(&mut rec));
        for &(j, v) in &rec {
            if j as usize != i {
                self.coll[j as usize].push((i as u32, v));
            }
        }
        self.coll[i] = rec;
    }

    pub fn total(&self) -> f64 {
        self.coll.iter().map(|c| c.iter().map(|&(_, v)| v).sum::<f64>()).sum::<f64>() * 0.5
    }

    fn move_item(&mut self, i: usize, n_glob: usize, n_loc: usize, ctx: &mut Ctx) {
        let cur = self.items[i];
        let t = cur.t;
        let nr = self.pr.forms[t].len();
        let cur_v = self.eval(i, cur.r, cur.x, cur.y, f64::MAX, ctx, None);
        let mut top: Vec<(f64, usize, f64, f64)> = vec![(cur_v, cur.r, cur.x, cur.y)];
        let size = self.pr.forms[t][cur.r].w.max(self.pr.forms[t][cur.r].h);
        for k in 0..n_glob + n_loc {
            if ctx.stop() {
                break;
            }
            let (r, x, mut y);
            if k < n_glob {
                r = self.rng.below(nr);
                let fr = &self.pr.forms[t][r];
                x = self.rng.f() * self.lat.ax - 0.5 * fr.w;
                y = match self.wy { Some(w) => self.rng.f() * (w - fr.h).max(0.0), None => self.rng.f() * self.lat.by - 0.5 * fr.h };
            } else {
                r = if self.rng.f() < 0.7 { cur.r } else { self.rng.below(nr) };
                let fr = &self.pr.forms[t][r];
                let cx = cur.x + 0.5 * self.pr.forms[t][cur.r].w - 0.5 * fr.w;
                let cy = cur.y + 0.5 * self.pr.forms[t][cur.r].h - 0.5 * fr.h;
                let rad = 0.5 * size;
                x = cx + (self.rng.f() * 2.0 - 1.0) * rad;
                y = cy + (self.rng.f() * 2.0 - 1.0) * rad;
                if let Some(w) = self.wy {
                    y = y.clamp(0.0, (w - fr.h).max(0.0));
                }
            }
            let ub = if top.len() < 3 { f64::MAX } else { top[top.len() - 1].0 };
            let v = self.eval(i, r, x, y, ub, ctx, None);
            if v < ub {
                top.push((v, r, x, y));
                top.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
                top.truncate(3);
            }
            if v == 0.0 {
                break;
            }
        }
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
        let mut st = 0.05 * size;
        let mut it = 0;
        while st > 0.01 && v > 0.0 && it < 80 {
            it += 1;
            if ctx.stop() {
                break;
            }
            let mut moved = false;
            for (dx, dy) in [(st, 0.0), (-st, 0.0), (0.0, st), (0.0, -st)] {
                let mut ny = y + dy;
                if let Some(w) = self.wy {
                    ny = ny.clamp(0.0, (w - self.pr.forms[self.items[i].t][r].h).max(0.0));
                    if dx == 0.0 && ny == y {
                        continue;
                    }
                }
                let nv = self.eval(i, r, x + dx, ny, v, ctx, None);
                if nv < v {
                    v = nv;
                    x += dx;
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
                if (j as usize) >= i {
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

    /// Tach: true neu het chong (moi cap, ke ca voi anh, cach >= g theo kernel chinh xac).
    pub fn separate(&mut self, n_strikes: usize, n_iter: usize, ctx: &mut Ctx) -> bool {
        self.refresh(ctx);
        if self.total() == 0.0 {
            return true;
        }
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
            self.items = best_items.clone();
            self.refresh(ctx);
        }
        false
    }

    /// Bien doi tuyen tinh ca mat phang: x' = fx*x + sh*y, y' = fy*y (tam manh bien doi, manh khong co gian).
    pub fn transform(&mut self, fx: f64, fy: f64, sh: f64) {
        let pr = self.pr;
        let Lattice { ax, bx, by } = self.lat;
        self.lat = Lattice { ax: fx * ax, bx: fx * bx + sh * by, by: fy * by };
        let old = std::mem::take(&mut self.items);
        for it in old {
            let fm = &pr.forms[it.t][it.r];
            let (cx, cy) = (it.x + 0.5 * fm.w, it.y + 0.5 * fm.h);
            let (nx, ny) = (fx * cx + sh * cy, fy * cy);
            let (x, y) = self.reduce(it.t, it.r, nx - 0.5 * fm.w, ny - 0.5 * fm.h);
            self.items.push(Item { t: it.t, r: it.r, x, y, bb: fm.bb_at(x, y) });
        }
        // dua bx ve [0, ax)
        let l = &mut self.lat;
        l.bx -= (l.bx / l.ax).floor() * l.ax;
    }

    pub fn area(&self) -> f64 {
        self.lat.ax * self.wy.unwrap_or(self.lat.by)
    }

    /// Lat o len tam: cot (wy) -> 8 do dich theo x; o 2D -> 16 do dich (x, y). Giu manh nam tron trong tam.
    pub fn tile_sheet(&self, ctx: &mut Ctx) -> Vec<Item> {
        let pr = self.pr;
        let mut best: Option<((usize, usize), Vec<Item>)> = None;
        let (nx, nyo) = if self.wy.is_some() { (8, 1) } else { (4, 4) };
        for fx in 0..nx {
            for fy in 0..nyo {
                let ox = -(fx as f64) / nx as f64 * self.lat.ax;
                let oy = -(fy as f64) / nyo as f64 * self.lat.by;
                let pool = crate::tile::tile(pr, &self.items, &self.lat, ox, oy);
                ctx.work += (pool.len() / 4) as u64 + 1;
                let k = pr.key(&pool);
                if best.as_ref().is_none_or(|(bk, _)| k > *bk) {
                    best = Some((k, pool));
                }
            }
        }
        best.map(|b| b.1).unwrap_or_default()
    }
}
