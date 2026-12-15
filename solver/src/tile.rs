//! Lat gach: dung khoi (greedy), tim vector lat nho nhat giu khe, lat len tam, gom manh, lap ria.

use crate::geom::{separated, Form, BB};
use crate::layout::{bisect, place_piece, place_unit, Ctx, Item, Layout, Unit};

pub struct Prob {
    pub l: f64,
    pub w: f64,
    pub ids: Vec<String>,
    pub qty: Vec<usize>,
    pub area: Vec<f64>,
    pub circ: Vec<bool>,
    /// forms[t][r]: loai t o goc xoay thu r
    pub forms: Vec<Vec<Form>>,
}

impl Prob {
    pub fn set_area(&self) -> f64 {
        (0..self.qty.len()).map(|t| self.area[t] * self.qty[t] as f64).sum()
    }
    pub fn rots(&self, t: usize) -> Vec<usize> {
        (0..self.forms[t].len()).collect()
    }
    pub fn sheet(&self) -> BB {
        BB { x0: 0.0, y0: 0.0, x1: self.l, y1: self.w }
    }
    /// so bo tron ven tu so dem tung loai
    pub fn n_sets(&self, cnt: &[usize]) -> usize {
        (0..self.qty.len()).map(|t| cnt[t] / self.qty[t]).min().unwrap_or(0)
    }
    pub fn counts(&self, items: &[Item]) -> Vec<usize> {
        let mut c = vec![0; self.qty.len()];
        for it in items {
            c[it.t] += 1;
        }
        c
    }
    /// Khoa so sanh: (so bo, tien do toi bo tiep theo)
    pub fn key(&self, items: &[Item]) -> (usize, usize) {
        let c = self.counts(items);
        let n = self.n_sets(&c);
        let prog = (0..self.qty.len()).map(|t| c[t].min((n + 1) * self.qty[t])).sum();
        (n, prog)
    }
}

/// Dung khoi: dat lan luot cac manh (theo `order`) vao dai cao h, tieu chi mep phai nho nhat.
pub fn build_block(pr: &Prob, order: &[usize], h: f64, ny: usize, ctx: &mut Ctx) -> Option<Vec<Item>> {
    let big: f64 = order.iter().map(|&t| pr.forms[t][0].w.max(pr.forms[t][0].h)).sum::<f64>() + 10.0;
    let cont = BB { x0: 0.0, y0: 0.0, x1: big, y1: h };
    let mut lay = Layout::new(BB { x0: 0.0, y0: 0.0, x1: big.min(4.0 * h + 4000.0), y1: h }, order.len());
    for &t in order {
        let rots = pr.rots(t);
        let it = place_piece(&mut lay, &pr.forms, t, &rots, &cont, ny, ctx)?;
        lay.add(it);
        if ctx.stop() {
            return None;
        }
    }
    let mut items: Vec<Item> = lay.alive_items().copied().collect();
    let bb = items.iter().fold(items[0].bb, |a, it| a.union(&it.bb));
    for it in items.iter_mut() {
        it.x -= bb.x0;
        it.y -= bb.y0;
        it.bb = it.bb.shift(-bb.x0, -bb.y0);
    }
    Some(items)
}

/// Dung khoi tu cac nhom bien the don vi (moi phan tu cua `units` la cac bien the cua mot don vi).
pub fn build_block_units(pr: &Prob, units: &[Vec<Unit>], h: f64, ny: usize, ctx: &mut Ctx) -> Option<Vec<Item>> {
    let big: f64 = units.iter().map(|v| v[0].w.max(v[0].h)).sum::<f64>() + 10.0;
    let cont = BB { x0: 0.0, y0: 0.0, x1: big, y1: h };
    let n_items: usize = units.iter().map(|v| v[0].mem.len()).sum();
    let mut lay = Layout::new(BB { x0: 0.0, y0: 0.0, x1: big.min(4.0 * h + 4000.0), y1: h }, n_items);
    for vars in units {
        let (vi, x, y) = place_unit(&mut lay, &pr.forms, vars, &cont, ny, ctx)?;
        for it in vars[vi].items(&pr.forms, x, y) {
            lay.add(it);
        }
        if ctx.stop() {
            return None;
        }
    }
    let mut items: Vec<Item> = lay.alive_items().copied().collect();
    let bb = items.iter().fold(items[0].bb, |a, it| a.union(&it.bb));
    for it in items.iter_mut() {
        it.x -= bb.x0;
        it.y -= bb.y0;
        it.bb = it.bb.shift(-bb.x0, -bb.y0);
    }
    Some(items)
}

/// Cap manh loai t (goc r) voi ban xoay 180 do cua chinh no, dat sat nhau (khe g) sao cho
/// hop bao chung co dien tich nho nhat. Thu B ben phai A (quet dy) va B phia tren A (quet dx).
pub fn make_pair(pr: &Prob, t: usize, r: usize, ctx: &mut Ctx) -> Unit {
    let g = ctx.g;
    let nf = pr.forms[t].len();
    let r2 = (r + nf / 2) % nf; // hinh tron: nf = 1 -> r2 = r
    let a = &pr.forms[t][r];
    let b = &pr.forms[t][r2];
    let ok = |dx: f64, dy: f64, ctx: &mut Ctx| crate::geom::separated(a, 0.0, 0.0, b, dx, dy, g, &mut ctx.sc, &mut ctx.work);
    let mut best: Option<(f64, f64, f64)> = None; // (dien tich, dx, dy)
    let consider = |dx: f64, dy: f64, best: &mut Option<(f64, f64, f64)>| {
        let w = a.w.max(dx + b.w) - 0f64.min(dx);
        let h = a.h.max(dy + b.h) - 0f64.min(dy);
        let area = w * h;
        if best.is_none_or(|(ba, _, _)| area < ba) {
            *best = Some((area, dx, dy));
        }
    };
    const NS: usize = 40;
    // B ben phai A
    let stx = (a.w / 40.0).max(0.5);
    for k in 0..=NS {
        let dy = -b.h + (a.h + b.h) * k as f64 / NS as f64;
        let lim = a.w + g + 1e-6;
        let mut prev = 0.0;
        let mut dx = 0.0;
        if !ok(0.0, dy, ctx) {
            dx = stx;
            while dx < lim && !ok(dx, dy, ctx) {
                prev = dx;
                dx += stx;
            }
            dx = bisect(prev, dx.min(lim), |v| ok(v, dy, ctx), 0.05);
        }
        consider(dx, dy, &mut best);
    }
    // B phia tren A
    let sty = (a.h / 40.0).max(0.5);
    for k in 0..=NS {
        let dx = -b.w + (a.w + b.w) * k as f64 / NS as f64;
        let lim = a.h + g + 1e-6;
        let mut prev = 0.0;
        let mut dy = 0.0;
        if !ok(dx, 0.0, ctx) {
            dy = sty;
            while dy < lim && !ok(dx, dy, ctx) {
                prev = dy;
                dy += sty;
            }
            dy = bisect(prev, dy.min(lim), |v| ok(dx, v, ctx), 0.05);
        }
        consider(dx, dy, &mut best);
    }
    let (_, dx, dy) = best.unwrap();
    let (mx, my) = (0f64.min(dx), 0f64.min(dy));
    Unit {
        mem: vec![(t, r, -mx, -my), (t, r2, dx - mx, dy - my)],
        w: a.w.max(dx + b.w) - mx,
        h: a.h.max(dy + b.h) - my,
    }
}

pub fn block_bb(blk: &[Item]) -> BB {
    blk.iter().fold(blk[0].bb, |a, it| a.union(&it.bb))
}

/// Khoi va ban sao dich (dx, dy) cach nhau >= g?
fn ok_shift(pr: &Prob, blk: &[Item], dx: f64, dy: f64, ctx: &mut Ctx) -> bool {
    let g = ctx.g;
    // kiem hop bao m^2 cap: tinh 1 don vi luong viec moi 16 cap
    ctx.work += (blk.len() * blk.len() / 16) as u64 + 1;
    for a in blk {
        for b in blk {
            if !a.bb.near(&b.bb.shift(dx, dy), g) {
                continue;
            }
            if !separated(&pr.forms[a.t][a.r], a.x, a.y, &pr.forms[b.t][b.r], b.x + dx, b.y + dy, g, &mut ctx.sc, &mut ctx.work) {
                return false;
            }
        }
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct Lattice {
    pub ax: f64,
    pub bx: f64,
    pub by: f64,
}

/// Quet tu nho len voi buoc `st` toi `lim` (luon kha thi), roi chia doi.
fn scan_min(lim: f64, st: f64, mut ok: impl FnMut(f64) -> bool) -> f64 {
    let mut prev = 0.0;
    let mut v = st;
    while v < lim {
        if ok(v) {
            return bisect(prev, v, ok, 0.05);
        }
        prev = v;
        v += st;
    }
    bisect(prev, lim, ok, 0.05)
}

/// Vector a = (ax, 0) nho nhat sao cho moi boi k*a deu giu khe.
pub fn find_ax(pr: &Prob, blk: &[Item], ctx: &mut Ctx) -> f64 {
    let bb = block_bb(blk);
    let lim = bb.w() + ctx.g + 1e-6;
    let st = (bb.w() / 48.0).max(0.5);
    scan_min(lim, st, |ax| {
        let mut k = 1.0;
        while k * ax < lim {
            if !ok_shift(pr, blk, k * ax, 0.0, ctx) {
                return false;
            }
            k += 1.0;
        }
        true
    })
}

/// Voi ax va bx cho truoc, by nho nhat sao cho moi to hop i*a + j*b (j >= 1) gan goc giu khe.
pub fn find_by(pr: &Prob, blk: &[Item], ax: f64, bx: f64, ctx: &mut Ctx) -> f64 {
    let bb = block_bb(blk);
    let limx = bb.w() + ctx.g + 1e-6;
    let limy = bb.h() + ctx.g + 1e-6;
    let st = (bb.h() / 48.0).max(0.5);
    scan_min(limy, st, |by| {
        let mut j = 1.0;
        while j * by < limy {
            let i0 = ((-limx - j * bx) / ax).floor() as i64;
            let i1 = ((limx - j * bx) / ax).ceil() as i64;
            for i in i0..=i1 {
                let dx = i as f64 * ax + j * bx;
                if dx.abs() >= limx {
                    continue;
                }
                if !ok_shift(pr, blk, dx, j * by, ctx) {
                    return false;
                }
            }
            j += 1.0;
        }
        true
    })
}

/// Lat khoi len tam theo luoi, lay moi manh nam tron trong tam.
pub fn tile(pr: &Prob, blk: &[Item], lat: &Lattice, ox: f64, oy: f64) -> Vec<Item> {
    tile_x(pr, blk, lat, ox, oy, 0.0, pr.l)
}

/// Nhu `tile` nhung chi lay manh nam tron trong dai x thuoc [xa, xb].
#[allow(clippy::too_many_arguments)]
pub fn tile_x(pr: &Prob, blk: &[Item], lat: &Lattice, ox: f64, oy: f64, xa: f64, xb: f64) -> Vec<Item> {
    let bb = block_bb(blk);
    let eps = 1e-7;
    let mut out = Vec::new();
    let j0 = ((-bb.h() - oy) / lat.by).floor() as i64;
    let j1 = ((pr.w - oy) / lat.by).ceil() as i64;
    for j in j0..=j1 {
        let y = oy + j as f64 * lat.by;
        let rowx = ox + j as f64 * lat.bx;
        let i0 = ((xa - bb.w() - rowx) / lat.ax).floor() as i64;
        let i1 = ((xb - rowx) / lat.ax).ceil() as i64;
        for i in i0..=i1 {
            let x = rowx + i as f64 * lat.ax;
            for it in blk {
                let b = it.bb.shift(x, y);
                if b.x0 >= xa - eps && b.y0 >= -eps && b.x1 <= xb + eps && b.y1 <= pr.w + eps {
                    out.push(Item { t: it.t, r: it.r, x: it.x + x, y: it.y + y, bb: b });
                }
            }
        }
    }
    out
}

/// Mot cach lat: khoi, luoi, do lech goc va tap manh gom duoc tren tam.
#[derive(Clone)]
pub struct Tiling {
    pub pool: Vec<Item>,
    pub blk: Vec<Item>,
    pub lat: Lattice,
    pub ox: f64,
    pub oy: f64,
}

/// Tim luoi tot nhat cho khoi: ax nho nhat, thu nb gia tri bx, chon theo so bo gom duoc tren tam.
pub fn best_tiling(pr: &Prob, blk: &[Item], nb: usize, ctx: &mut Ctx) -> Option<Tiling> {
    let ax = find_ax(pr, blk, ctx);
    let mut best: Option<((usize, usize), Tiling)> = None;
    for jb in 0..nb {
        if ctx.stop() {
            break;
        }
        let bx = ax * jb as f64 / nb as f64;
        let by = find_by(pr, blk, ax, bx, ctx);
        let lat = Lattice { ax, bx, by };
        for fx in [0.0, 0.25, 0.5, 0.75] {
            for fy in [0.0, 0.25, 0.5, 0.75] {
                let (ox, oy) = (-fx * ax, -fy * by);
                let pool = tile(pr, blk, &lat, ox, oy);
                let k = pr.key(&pool);
                if best.as_ref().is_none_or(|(bk, _)| k > *bk) {
                    best = Some((k, Tiling { pool, blk: blk.to_vec(), lat, ox, oy }));
                }
            }
        }
    }
    best.map(|(_, t)| t)
}

/// E003: ghep hai luoi theo chieu dai. Lay k cot dau cua luoi `a` (manh nam tron trong [0, X]),
/// phan duoi [s, L] voi s = max_x(phan a) + g lat bang cach lat tot nhat trong `others`
/// (moi cach lat thu 4 do lech goc theo x). Hai phan cach nhau >= g theo hop bao nen khong can kiem va cham.
pub fn compose(pr: &Prob, a: &Tiling, others: &[&Tiling], ctx: &mut Ctx) -> Option<(Vec<Item>, (usize, usize))> {
    let g = ctx.g;
    let bba = block_bb(&a.blk);
    let mut best: Option<((usize, usize), Vec<Item>)> = None;
    let mut k = 1;
    loop {
        if ctx.stop() {
            break;
        }
        let x_cut = a.ox + bba.w() + (k - 1) as f64 * a.lat.ax;
        if x_cut >= pr.l {
            break;
        }
        k += 1;
        if x_cut <= 0.0 {
            continue;
        }
        let pa = tile_x(pr, &a.blk, &a.lat, a.ox, a.oy, 0.0, x_cut);
        if pa.is_empty() {
            continue;
        }
        let s0 = pa.iter().map(|it| it.bb.x1).fold(0.0, f64::max) + g + 1e-6;
        let ca = pr.counts(&pa);
        let mut kbest: Option<((usize, usize), Vec<Item>)> = None;
        for b in others {
            for f in [0.0, 0.25, 0.5, 0.75] {
                let pb = tile_x(pr, &b.blk, &b.lat, s0 - f * b.lat.ax, b.oy, s0, pr.l);
                ctx.work += (pb.len() / 16) as u64 + 1;
                let mut c = ca.clone();
                for it in &pb {
                    c[it.t] += 1;
                }
                let n = pr.n_sets(&c);
                let prog: usize = (0..pr.qty.len()).map(|t| c[t].min((n + 1) * pr.qty[t])).sum();
                let key = (n, prog);
                if kbest.as_ref().is_none_or(|(bk, _)| key > *bk) {
                    kbest = Some((key, pb));
                }
            }
        }
        if let Some((key, pb)) = kbest {
            if best.as_ref().is_none_or(|(bk, _)| key > *bk) {
                let mut all = pa.clone();
                all.extend(pb);
                best = Some((key, all));
            }
        }
    }
    best.map(|(k, v)| (v, k))
}

/// Lap ria: tu bo cuc goc, them lan luot cac manh con thieu cho bo n+1, n+2, ...
pub fn rim_fill(pr: &Prob, pool: &[Item], ny: usize, ctx: &mut Ctx) -> Vec<Item> {
    let sheet = pr.sheet();
    let mut lay = Layout::new(sheet, pool.len() * 2 + 64);
    for it in pool {
        lay.add(*it);
    }
    let mut cnt = pr.counts(pool);
    let mut n = pr.n_sets(&cnt);
    let mut ok_items: Vec<Item> = lay.alive_items().copied().collect();
    loop {
        let mut need: Vec<usize> = Vec::new();
        for t in 0..pr.qty.len() {
            let want = (n + 1) * pr.qty[t];
            for _ in cnt[t]..want.max(cnt[t]) {
                need.push(t);
            }
        }
        need.sort_by(|a, b| pr.area[*b].partial_cmp(&pr.area[*a]).unwrap());
        let mut success = true;
        for &t in &need {
            if ctx.stop() {
                success = false;
                break;
            }
            let rots = pr.rots(t);
            match place_piece(&mut lay, &pr.forms, t, &rots, &sheet, ny, ctx) {
                Some(it) => {
                    lay.add(it);
                    cnt[t] += 1;
                }
                None => {
                    success = false;
                    break;
                }
            }
        }
        if !success {
            break;
        }
        n += 1;
        ok_items = lay.alive_items().copied().collect();
    }
    ok_items
}
