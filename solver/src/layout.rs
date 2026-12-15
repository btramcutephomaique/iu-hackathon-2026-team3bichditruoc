//! Bo cuc: danh sach manh da dat + luoi khong gian de tim nhanh manh lan can; bo dat tham lam (sweep trai-duoi).

use crate::geom::{separated, Form, Scratch, BB};

#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub t: usize,
    pub r: usize,
    pub x: f64,
    pub y: f64,
    pub bb: BB,
}

/// Don vi dat cung: mot hay nhieu manh voi do lech co dinh (vd. cap manh + ban xoay 180 do).
#[derive(Clone, Debug)]
pub struct Unit {
    /// (loai, goc, dx, dy)
    pub mem: Vec<(usize, usize, f64, f64)>,
    pub w: f64,
    pub h: f64,
}

impl Unit {
    pub fn single(forms: &[Vec<Form>], t: usize, r: usize) -> Unit {
        let f = &forms[t][r];
        Unit { mem: vec![(t, r, 0.0, 0.0)], w: f.w, h: f.h }
    }
    pub fn items(&self, forms: &[Vec<Form>], x: f64, y: f64) -> Vec<Item> {
        self.mem.iter().map(|&(t, r, dx, dy)| Item { t, r, x: x + dx, y: y + dy, bb: forms[t][r].bb_at(x + dx, y + dy) }).collect()
    }
}

/// Ngu canh chung: dem luong viec, ngan sach, han dong ho.
pub struct Ctx {
    pub work: u64,
    pub limit: u64,
    pub t0: std::time::Instant,
    pub deadline_s: f64,
    pub hit: bool,
    pub g: f64,
    pub sc: Scratch,
    checks: u32,
}

impl Ctx {
    pub fn new(limit: u64, deadline_s: f64, g: f64) -> Ctx {
        Ctx { work: 0, limit, t0: std::time::Instant::now(), deadline_s, hit: false, g, sc: Scratch::default(), checks: 0 }
    }
    /// true neu phai dung (het luong viec hoac cham han dong ho).
    pub fn stop(&mut self) -> bool {
        if self.hit || self.work >= self.limit {
            return true;
        }
        self.checks += 1;
        if self.checks % 64 == 0 && self.t0.elapsed().as_secs_f64() > self.deadline_s {
            self.hit = true;
        }
        self.hit
    }
    pub fn deadline_now(&mut self) -> bool {
        if !self.hit && self.t0.elapsed().as_secs_f64() > self.deadline_s {
            self.hit = true;
        }
        self.hit
    }
}

pub struct Layout {
    pub items: Vec<Item>,
    pub alive: Vec<bool>,
    x0: f64,
    y0: f64,
    cs: f64,
    nx: usize,
    ny: usize,
    cells: Vec<Vec<u32>>,
    stamp: Vec<u32>,
    cur: u32,
}

impl Layout {
    pub fn new(region: BB, n_hint: usize) -> Layout {
        let area = (region.w() * region.h()).max(1.0);
        let target_cells = (n_hint.max(16) * 2).min(1 << 16) as f64;
        let cs = (area / target_cells).sqrt().max(5.0);
        let nx = ((region.w() / cs).ceil() as usize).clamp(1, 4096);
        let ny = ((region.h() / cs).ceil() as usize).clamp(1, 4096);
        Layout { items: Vec::new(), alive: Vec::new(), x0: region.x0, y0: region.y0, cs, nx, ny, cells: vec![Vec::new(); nx * ny], stamp: Vec::new(), cur: 0 }
    }

    fn range(&self, b: &BB, g: f64) -> (usize, usize, usize, usize) {
        let f = |v: f64, o: f64, n: usize| -> usize {
            let k = ((v - o) / self.cs).floor();
            if k < 0.0 { 0 } else if k as usize >= n { n - 1 } else { k as usize }
        };
        (f(b.x0 - g, self.x0, self.nx), f(b.x1 + g, self.x0, self.nx), f(b.y0 - g, self.y0, self.ny), f(b.y1 + g, self.y0, self.ny))
    }

    pub fn add(&mut self, it: Item) -> usize {
        let id = self.items.len();
        self.items.push(it);
        self.alive.push(true);
        self.stamp.push(0);
        let (i0, i1, j0, j1) = self.range(&it.bb, 0.0);
        for j in j0..=j1 {
            for i in i0..=i1 {
                self.cells[j * self.nx + i].push(id as u32);
            }
        }
        id
    }

    pub fn remove(&mut self, id: usize) {
        if !self.alive[id] {
            return;
        }
        self.alive[id] = false;
        let bb = self.items[id].bb;
        let (i0, i1, j0, j1) = self.range(&bb, 0.0);
        for j in j0..=j1 {
            for i in i0..=i1 {
                self.cells[j * self.nx + i].retain(|&k| k as usize != id);
            }
        }
    }

    /// Manh dau tien va cham (khe < g) voi form f dat tai (x, y), neu co.
    pub fn collides(&mut self, forms: &[Vec<Form>], f: &Form, x: f64, y: f64, ctx: &mut Ctx) -> Option<usize> {
        let g = ctx.g;
        let bb = f.bb_at(x, y);
        let (i0, i1, j0, j1) = self.range(&bb, g);
        self.cur = self.cur.wrapping_add(1);
        if self.cur == 0 {
            self.stamp.iter_mut().for_each(|s| *s = 0);
            self.cur = 1;
        }
        // E005: dem ca chi phi duyet luoi (1 don vi moi lan goi + 1 moi 4 lan xet manh trong o)
        ctx.work += 1;
        let mut visits: u64 = 0;
        for j in j0..=j1 {
            for i in i0..=i1 {
                let cell = j * self.nx + i;
                visits += self.cells[cell].len() as u64;
                for k in 0..self.cells[cell].len() {
                    let id = self.cells[cell][k] as usize;
                    if self.stamp[id] == self.cur {
                        continue;
                    }
                    self.stamp[id] = self.cur;
                    let it = &self.items[id];
                    if !it.bb.near(&bb, g) {
                        continue;
                    }
                    let fo = &forms[it.t][it.r];
                    if !separated(f, x, y, fo, it.x, it.y, g, &mut ctx.sc, &mut ctx.work) {
                        ctx.work += visits / 4;
                        return Some(id);
                    }
                }
            }
        }
        ctx.work += visits / 4;
        None
    }

    /// Va cham cua don vi tai (x, y): tra ve (manh bi cham, dx cua thanh vien gay cham).
    pub fn collides_unit(&mut self, forms: &[Vec<Form>], u: &Unit, x: f64, y: f64, ctx: &mut Ctx) -> Option<(usize, f64)> {
        for &(t, r, dx, dy) in &u.mem {
            if let Some(o) = self.collides(forms, &forms[t][r], x + dx, y + dy, ctx) {
                return Some((o, dx));
            }
        }
        None
    }

    pub fn alive_items(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().zip(self.alive.iter()).filter(|(_, a)| **a).map(|(it, _)| it)
    }
}

/// Tim vi tri cho mot manh loai t (moi goc xoay trong `rots` la mot bien the don vi 1 manh).
pub fn place_piece(lay: &mut Layout, forms: &[Vec<Form>], t: usize, rots: &[usize], cont: &BB, ny: usize, ctx: &mut Ctx) -> Option<Item> {
    let vars: Vec<Unit> = rots.iter().map(|&r| Unit::single(forms, t, r)).collect();
    let (v, x, y) = place_unit(lay, forms, &vars, cont, ny, ctx)?;
    Some(vars[v].items(forms, x, y)[0])
}

/// Tim vi tri cho mot don vi: thu moi bien the (goc xoay), `ny` muc do cao;
/// moi muc quet x tu trai (nhay qua hop bao manh bi cham roi chia doi lui vao cho lom).
/// Tieu chi: mep phai (x + w) nho nhat, hoa thi y thap hon. Sau do nen xuong roi sang trai.
pub fn place_unit(lay: &mut Layout, forms: &[Vec<Form>], vars: &[Unit], cont: &BB, ny: usize, ctx: &mut Ctx) -> Option<(usize, f64, f64)> {
    let g = ctx.g;
    let mut best: Option<(f64, f64, usize, f64)> = None; // (score, y, bien the, x)
    'vars: for (vi, u) in vars.iter().enumerate() {
        if u.w > cont.w() + 1e-9 || u.h > cont.h() + 1e-9 {
            continue;
        }
        let levels = if ny <= 1 || cont.h() - u.h <= 1e-9 { 1 } else { ny };
        for yi in 0..levels {
            if ctx.stop() {
                break 'vars;
            }
            let y = if levels == 1 { cont.y0 } else { cont.y0 + (cont.h() - u.h) * yi as f64 / (levels - 1) as f64 };
            let mut x = cont.x0;
            let mut bad: Option<f64> = None;
            loop {
                if x + u.w > cont.x1 + 1e-9 {
                    break;
                }
                if let Some((bs, by, _, _)) = best {
                    if x + u.w > bs || (x + u.w == bs && y >= by) {
                        break;
                    }
                }
                match lay.collides_unit(forms, u, x, y, ctx) {
                    Some((o, dx)) => {
                        bad = Some(x);
                        let nx = lay.items[o].bb.x1 + g + 1e-6 - dx;
                        x = if nx > x + 0.25 { nx } else { x + 0.25 };
                    }
                    None => {
                        if let Some(b) = bad {
                            x = bisect(b, x, |v| lay.collides_unit(forms, u, v, y, ctx).is_none(), 0.1);
                        }
                        let s = x + u.w;
                        if best.is_none_or(|(bs, by, _, _)| s < bs || (s == bs && y < by)) {
                            best = Some((s, y, vi, x));
                        }
                        break;
                    }
                }
            }
        }
    }
    let (_, mut y, vi, mut x) = best?;
    let u = &vars[vi];
    for _ in 0..2 {
        // nen xuong
        if y > cont.y0 {
            if lay.collides_unit(forms, u, x, cont.y0, ctx).is_none() {
                y = cont.y0;
            } else {
                y = bisect(cont.y0, y, |v| lay.collides_unit(forms, u, x, v, ctx).is_none(), 0.1);
            }
        }
        // nen trai
        if x > cont.x0 {
            if lay.collides_unit(forms, u, cont.x0, y, ctx).is_none() {
                x = cont.x0;
            } else {
                x = bisect(cont.x0, x, |v| lay.collides_unit(forms, u, v, y, ctx).is_none(), 0.1);
            }
        }
    }
    Some((vi, x, y))
}

/// Chia doi giua `bad` (khong kha thi) va `good` (kha thi); tra ve diem kha thi gan `bad` nhat tim duoc.
pub fn bisect(mut bad: f64, mut good: f64, mut ok: impl FnMut(f64) -> bool, tol: f64) -> f64 {
    for _ in 0..40 {
        if (good - bad).abs() <= tol {
            break;
        }
        let m = 0.5 * (bad + good);
        if ok(m) {
            good = m;
        } else {
            bad = m;
        }
    }
    good
}
