//! Phien 4 (S4_E001): toi uu KHOI TUAN HOAN (giai doan 1b).
//!
//! Y tuong: mat do phan luoi cua tile (~78 % o set_000943) quyet dinh so bo o test bo to. Thay vi chi
//! dat bo n+1 vao bo cuc (buoc nhay ~5 % dien tich, qua lon cho tach kieu sparrow), ta cat tu bo cuc tile
//! mot COT cao dung W, tuan hoan theo x voi chu ky P (moi manh co anh o x + k*P; y bi chan trong [0, W]),
//! roi thu P tung buoc nho (0,1-1 %) va tach chong lan. Moi lan thanh cong -> lat cot len tam, lap ria, `offer`.
//! (Ban dau tuan hoan ca theo y bi loai: khoi tran qua mep tren/duoi tam, lat lai mat manh.)
//! Phat cap, poles, GLS, lay mau + coordinate descent: giong sep.rs (tu viet theo mo ta bai sparrow).

use crate::geom::{separated, Kind};
use crate::layout::{Ctx, Item};
use crate::sep::{pole_pen, Poles, Rng};
use crate::tile::Prob;
use std::collections::HashMap;

#[inline]
fn key(a: usize, b: usize) -> u64 {
    let (a, b) = if a < b { (a, b) } else { (b, a) };
    ((a as u64) << 32) | b as u64
}

pub struct PB<'a> {
    pr: &'a Prob,
    poles: &'a Poles,
    sf: Vec<f64>,
    nv: Vec<usize>,
    pub items: Vec<Item>,
    /// chu ky theo x
    pub p: f64,
    /// coll[i] = [(j, v)] cac cap dang va cham (ke ca anh cua chinh no: j == i)
    coll: Vec<Vec<(u32, f64)>>,
    weights: HashMap<u64, f64>,
    g: f64,
    pub rng: Rng,
}

impl<'a> PB<'a> {
    pub fn new(pr: &'a Prob, poles: &'a Poles, hull_area: &[f64], blk: &[Item], p: f64, g: f64, seed: u64) -> PB<'a> {
        let mut s = PB {
            pr,
            poles,
            sf: hull_area.iter().map(|a| a.max(1e-9).sqrt()).collect(),
            nv: (0..pr.qty.len()).map(|t| match &pr.forms[t][0].kind { Kind::Poly(p) => p.len(), Kind::Circ(..) => 1 }).collect(),
            items: blk.to_vec(),
            p,
            coll: vec![Vec::new(); blk.len()],
            weights: HashMap::new(),
            g,
            rng: Rng(seed),
        };
        for it in s.items.iter_mut() {
            it.bb = pr.forms[it.t][it.r].bb_at(it.x, it.y);
        }
        s
    }

    /// Phat co trong so cua item i dat o (r, x, y) voi moi manh khac va moi anh tuan hoan.
    #[allow(clippy::too_many_arguments)]
    fn eval(&self, i: usize, r: usize, x: f64, y: f64, ub: f64, ctx: &mut Ctx, mut rec: Option<&mut Vec<(u32, f64)>>) -> f64 {
        let pr = self.pr;
        let t = self.items[i].t;
        let f = &pr.forms[t][r];
        let bi = f.bb_at(x, y);
        let g = self.g;
        let ax = self.p;
        ctx.work += 1 + (self.items.len() / 8) as u64;
        let mut sum = 0.0;
        for (j, o) in self.items.iter().enumerate() {
            let bj = if j == i { bi } else { o.bb };
            let (tj, rj, xj, yj) = if j == i { (t, r, x, y) } else { (o.t, o.r, o.x, o.y) };
            let fo = &pr.forms[tj][rj];
            if !(bj.y0 < bi.y1 + g && bi.y0 < bj.y1 + g) {
                continue;
            }
            let dy = 0.0;
            {
                let k0 = ((bi.x0 - bj.x1 - g) / ax).floor() as i64;
                let k1 = ((bi.x1 + g - bj.x0) / ax).ceil() as i64;
                for k in k0..=k1 {
                    if j == i && k == 0 {
                        continue;
                    }
                    let dx = k as f64 * ax;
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

    /// Tinh lai toan bo bang va cham (n eval).
    fn refresh(&mut self, ctx: &mut Ctx) {
        for i in 0..self.items.len() {
            let it = self.items[i];
            let mut rec = Vec::new();
            self.eval(i, it.r, it.x, it.y, f64::MAX, ctx, Some(&mut rec));
            self.coll[i] = rec;
        }
    }

    fn set(&mut self, i: usize, r: usize, x: f64, y: f64, ctx: &mut Ctx) {
        // dua diem tham chieu ve o co so (tuong duong vat ly theo tuan hoan)
        let mut x = x;
        x -= (x / self.p).floor() * self.p;
        let t = self.items[i].t;
        self.items[i] = Item { t, r, x, y, bb: self.pr.forms[t][r].bb_at(x, y) };
        // cap nhat va cham cua i va cua cac manh lien quan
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
        let w = self.pr.w;
        for k in 0..n_glob + n_loc {
            if ctx.stop() {
                break;
            }
            let (r, x, y);
            if k < n_glob {
                r = self.rng.below(nr);
                let my = w - self.pr.forms[t][r].h;
                if my < 0.0 {
                    continue;
                }
                x = self.rng.f() * self.p;
                y = self.rng.f() * my;
            } else {
                r = if self.rng.f() < 0.7 { cur.r } else { self.rng.below(nr) };
                let fr = &self.pr.forms[t][r];
                let cx = cur.x + 0.5 * self.pr.forms[t][cur.r].w - 0.5 * fr.w;
                let cy = cur.y + 0.5 * self.pr.forms[t][cur.r].h - 0.5 * fr.h;
                let rad = 0.5 * size;
                let my = w - fr.h;
                if my < 0.0 {
                    continue;
                }
                x = cx + (self.rng.f() * 2.0 - 1.0) * rad;
                y = (cy + (self.rng.f() * 2.0 - 1.0) * rad).clamp(0.0, my);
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
        let my = self.pr.w - self.pr.forms[self.items[i].t][r].h;
        let mut st = 0.05 * size;
        let mut it = 0;
        while st > 0.01 && v > 0.0 && it < 80 {
            it += 1;
            if ctx.stop() {
                break;
            }
            let mut moved = false;
            for (dx, dy) in [(st, 0.0), (-st, 0.0), (0.0, st), (0.0, -st)] {
                let ny = (y + dy).clamp(0.0, my);
                if dx == 0.0 && ny == y {
                    continue;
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

    /// Thu chu ky P theo he so (1 - s); tam manh co gian theo x.
    pub fn shrink(&mut self, s: f64) {
        let f = 1.0 - s;
        let pr = self.pr;
        for it in self.items.iter_mut() {
            let fm = &pr.forms[it.t][it.r];
            let cx = (it.x + 0.5 * fm.w) * f;
            it.x = cx - 0.5 * fm.w;
            it.bb = fm.bb_at(it.x, it.y);
        }
        self.p *= f;
    }

    /// Lat cot len tam: ban sao dich x0 + k*P, giu manh nam tron trong tam.
    pub fn tile_sheet(&self, x0: f64) -> Vec<Item> {
        let pr = self.pr;
        let eps = 1e-7;
        let xmin = self.items.iter().map(|it| it.bb.x0).fold(f64::MAX, f64::min);
        let xmax = self.items.iter().map(|it| it.bb.x1).fold(f64::MIN, f64::max);
        let k0 = ((-xmax - x0) / self.p).floor() as i64;
        let k1 = ((pr.l - xmin - x0) / self.p).ceil() as i64;
        let mut out = Vec::new();
        for k in k0..=k1 {
            let dx = x0 + k as f64 * self.p;
            for it in &self.items {
                let b = it.bb.shift(dx, 0.0);
                if b.x0 >= -eps && b.y0 >= -eps && b.x1 <= pr.l + eps && b.y1 <= pr.w + eps {
                    out.push(Item { t: it.t, r: it.r, x: it.x + dx, y: it.y, bb: b });
                }
            }
        }
        out
    }
}
