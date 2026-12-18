//! Baseline D: bottom-left-fill on a conservative raster.
//!
//! Each rotated piece is rasterised *conservatively*: a cell is marked when its centre is
//! within R = 0.5 mm + margin/2 + h*sqrt(2)/2 of the exact shape. Two pieces whose marked
//! cells are disjoint are therefore >= 1 mm + margin apart (exact). Placements are on the
//! h-grid, so no exact collision test is needed while searching; the vector checker
//! verifies the final layout anyway.
//!
//! Fit test: per grid column we keep `fr[y]` = number of consecutive free cells from y
//! upward. A piece column with run [a,b] fits at row j iff fr[j+a] >= b-a+1, and on failure
//! the scan can jump j past the blocking cell.
use super::Solver;
use crate::geom::*;
use crate::model::*;

#[derive(Clone, Debug)]
pub struct Params {
    /// raster cell size in mm
    pub h: f64,
    /// number of equally spaced rotation angles (4 => 0/90/180/270)
    pub n_angles: usize,
    /// extra safety on the 1 mm gap
    pub margin: f64,
    /// number of (order, criterion) configurations tried; 1 = original baseline
    pub configs: usize,
    /// exact cell-square vs shape distance (true) instead of centre + half diagonal (false)
    pub exact_cells: bool,
    /// extra equally spaced angles tried only when a piece fits in none of the primary
    /// angles (0 = off)
    pub fallback_angles: usize,
    /// local-search iterations on the piece sequence for target n+1 (0 = off)
    pub ls_iters: usize,
    /// largest periodic block size m (0 = off); blocks of 1..=m sets are tried
    pub block_max: usize,
    /// overlap-minimisation iterations per n+1 attempt (0 = off)
    pub sep_iters: usize,
}

impl Default for Params {
    fn default() -> Self {
        Params { h: 1.0, n_angles: 4, margin: 1e-4, configs: 1, exact_cells: false, fallback_angles: 0, ls_iters: 0, block_max: 0, sep_iters: 0 }
    }
}

pub struct RasterBlf {
    pub p: Params,
}

/// one piece type at one rotation, normalised so its bbox min is (0,0)
struct Orient {
    shape: OShape,
    bw: f64,
    bh: f64,
    /// (column offset, runs [a,b] of marked cells, inclusive, cell units)
    cols: Vec<(i32, Vec<(i32, i32)>)>,
}
enum OShape {
    Poly(Vec<Pt>),
    Circle(f64),
}

struct Grid {
    nx: usize,
    ny: usize,
    pad: i32,
    /// > 0: periodic in x with this many columns (cylinder), used for periodic blocks
    wrap: i32,
    fr: Vec<u16>,
}

impl Grid {
    fn new(nx: usize, ny: usize, pad: i32) -> Grid {
        let mut g = Grid { nx, ny, pad, wrap: 0, fr: vec![0; nx * ny] };
        for x in 0..nx {
            g.recompute(x, &vec![false; ny]);
        }
        g
    }
    fn recompute(&mut self, x: usize, occ: &[bool]) {
        let col = &mut self.fr[x * self.ny..(x + 1) * self.ny];
        let mut run = 0u16;
        for y in (0..self.ny).rev() {
            run = if occ[y] { 0 } else { run + 1 };
            col[y] = run;
        }
    }
    #[inline]
    fn gx(&self, i: i32) -> usize {
        if self.wrap > 0 {
            i.rem_euclid(self.wrap) as usize
        } else {
            (i + self.pad) as usize
        }
    }
    fn occ_col(&self, x: usize) -> Vec<bool> {
        self.fr[x * self.ny..(x + 1) * self.ny].iter().map(|&f| f == 0).collect()
    }
    /// Some(next j to try) if blocked, None if fits
    #[inline]
    fn blocked(&self, o: &Orient, i: i32, j: i32, first: &mut usize) -> Option<i32> {
        let n = o.cols.len();
        for k in 0..n {
            let c = (*first + k) % n;
            let (dc, runs) = &o.cols[c];
            let gx = self.gx(i + dc);
            let base = gx * self.ny;
            for &(a, b) in runs {
                let gy = (j + a + self.pad) as usize;
                let f = self.fr[base + gy] as i32;
                if f < b - a + 1 {
                    *first = c;
                    return Some(j + f + 1);
                }
            }
        }
        None
    }
    fn mark(&mut self, o: &Orient, i: i32, j: i32) {
        for (dc, runs) in &o.cols {
            let gx = self.gx(i + dc);
            let mut occ = self.occ_col(gx);
            for &(a, b) in runs {
                for y in a..=b {
                    occ[(j + y + self.pad) as usize] = true;
                }
            }
            self.recompute(gx, &occ);
        }
    }
}

fn rasterize(shape: &OShape, bw: f64, bh: f64, h: f64, r: f64, exact: bool) -> Vec<(i32, Vec<(i32, i32)>)> {
    // exact: r is the plain dilation (0.5 mm + margin/2) and cells are tested as squares.
    // Conservative either way: any point of the dilated shape lies in a marked cell.
    let rr_range = if exact { r + h } else { r };
    let r_band = r;
    let cell = |c: i32, rr: i32| ([c as f64 * h, rr as f64 * h], [(c + 1) as f64 * h, (rr + 1) as f64 * h]);
    let c0 = ((-rr_range) / h).floor() as i32;
    let c1 = ((bw + rr_range) / h).floor() as i32;
    let r0 = ((-rr_range) / h).floor() as i32;
    let r1 = ((bh + rr_range) / h).floor() as i32;
    let ncol = (c1 - c0 + 1) as usize;
    let nrow = (r1 - r0 + 1) as usize;
    let mut m = vec![false; ncol * nrow];
    let ctr = |c: i32| (c as f64 + 0.5) * h;
    match shape {
        OShape::Circle(rad) => {
            for c in c0..=c1 {
                for rr in r0..=r1 {
                    let d = if exact {
                        let (lo, hi) = cell(c, rr);
                        point_box_dist([*rad, *rad], lo, hi)
                    } else {
                        ((ctr(c) - rad).powi(2) + (ctr(rr) - rad).powi(2)).sqrt()
                    };
                    if d <= rad + r_band {
                        m[(c - c0) as usize * nrow + (rr - r0) as usize] = true;
                    }
                }
            }
        }
        OShape::Poly(v) => {
            let n = v.len();
            // interior: scanline at each column centre
            for c in c0..=c1 {
                let x = ctr(c);
                let mut ys = vec![];
                for i in 0..n {
                    let (a, b) = (v[i], v[(i + 1) % n]);
                    if (a[0] > x) != (b[0] > x) {
                        ys.push(a[1] + (x - a[0]) * (b[1] - a[1]) / (b[0] - a[0]));
                    }
                }
                ys.sort_by(|a, b| a.total_cmp(b));
                for pair in ys.chunks(2) {
                    if pair.len() < 2 {
                        continue;
                    }
                    let lo = ((pair[0] / h) - 0.5).ceil() as i32;
                    let hi = ((pair[1] / h) - 0.5).floor() as i32;
                    for rr in lo.max(r0)..=hi.min(r1) {
                        m[(c - c0) as usize * nrow + (rr - r0) as usize] = true;
                    }
                }
            }
            // boundary band: cells within r of an edge
            for i in 0..n {
                let (a, b) = (v[i], v[(i + 1) % n]);
                let bb = BBox::of(&[a, b]);
                let ca = ((bb.min[0] - rr_range) / h).floor() as i32;
                let cb = ((bb.max[0] + rr_range) / h).floor() as i32;
                let ra = ((bb.min[1] - rr_range) / h).floor() as i32;
                let rb = ((bb.max[1] + rr_range) / h).floor() as i32;
                for c in ca.max(c0)..=cb.min(c1) {
                    for rr in ra.max(r0)..=rb.min(r1) {
                        let idx = (c - c0) as usize * nrow + (rr - r0) as usize;
                        if m[idx] {
                            continue;
                        }
                        let d = if exact {
                            let (lo, hi) = cell(c, rr);
                            seg_box_dist(a, b, lo, hi)
                        } else {
                            point_seg_dist([ctr(c), ctr(rr)], a, b)
                        };
                        if d <= r_band {
                            m[idx] = true;
                        }
                    }
                }
            }
        }
    }
    let mut cols = vec![];
    for c in 0..ncol {
        let mut runs = vec![];
        let mut start: Option<usize> = None;
        for rr in 0..=nrow {
            let on = rr < nrow && m[c * nrow + rr];
            match (on, start) {
                (true, None) => start = Some(rr),
                (false, Some(s)) => {
                    runs.push((s as i32 + r0, rr as i32 - 1 + r0));
                    start = None;
                }
                _ => {}
            }
        }
        if !runs.is_empty() {
            // tallest run first: fails fastest
            runs.sort_by_key(|&(a, b)| -(b - a));
            cols.push((c as i32 + c0, runs));
        }
    }
    cols
}

struct Placed {
    t: usize,
    o: usize,
    i: i32,
    j: i32,
}

struct Ctx<'a> {
    inst: &'a Instance,
    p: &'a Params,
    orients: Vec<Vec<Orient>>,
    /// orients[t][..n_primary[t]] are the primary angles, the rest are fallback angles
    n_primary: Vec<usize>,
    pad: i32,
}

impl<'a> Ctx<'a> {
    fn new(inst: &'a Instance, p: &'a Params) -> Ctx<'a> {
        let r = 0.5 * crate::checker::GAP + 0.5 * p.margin + if p.exact_cells { 0.0 } else { p.h * std::f64::consts::SQRT_2 / 2.0 };
        let mut orients = vec![];
        let mut n_primary = vec![];
        for t in &inst.types {
            let mut os = vec![];
            let na = match t.shape {
                Shape::Circle(_) => 1,
                _ => p.n_angles.max(1),
            };
            let nf = match t.shape {
                Shape::Circle(_) => 0,
                _ => p.fallback_angles,
            };
            let mut angles: Vec<f64> = (0..na).map(|k| k as f64 / na as f64).collect();
            n_primary.push(na);
            for k in 0..nf {
                if (k * na) % nf != 0 {
                    angles.push(k as f64 / nf as f64);
                }
            }
            for frac in angles {
                let th = 2.0 * std::f64::consts::PI * frac;
                let (shape, bw, bh) = match &t.shape {
                    Shape::Circle(rad) => (OShape::Circle(*rad), 2.0 * rad, 2.0 * rad),
                    Shape::Polygon(v) => {
                        let mut w = rotate(v, th);
                        let bb = BBox::of(&w);
                        for q in w.iter_mut() {
                            q[0] -= bb.min[0];
                            q[1] -= bb.min[1];
                        }
                        (OShape::Poly(w), bb.max[0] - bb.min[0], bb.max[1] - bb.min[1])
                    }
                };
                let cols = rasterize(&shape, bw, bh, p.h, r, p.exact_cells);
                os.push(Orient { shape, bw, bh, cols });
            }
            orients.push(os);
        }
        let pad = ((r + p.h) / p.h).ceil() as i32 + 2;
        Ctx { inst, p, orients, n_primary, pad }
    }

    fn grid(&self) -> Grid {
        let nx = (self.inst.l / self.p.h).ceil() as usize + 2 * self.pad as usize + 2;
        let ny = (self.inst.w / self.p.h).ceil() as usize + 2 * self.pad as usize + 2;
        Grid::new(nx, ny, self.pad)
    }

    /// Place pieces of the given types in order. Returns placements, stops at first failure
    /// if `stop_on_fail`.
    fn run(&self, order: &[usize], stop_on_fail: bool, c_right: f64) -> (Vec<Placed>, bool) {
        let mut g = self.grid();
        self.run_grid(&mut g, order, stop_on_fail, c_right)
    }

    /// Same as `run` on a given (possibly pre-filled or periodic) grid.
    fn run_grid(&self, g: &mut Grid, order: &[usize], stop_on_fail: bool, c_right: f64) -> (Vec<Placed>, bool) {
        // monotonicity memo: grid only fills up, so for a (type, orient) the leftmost
        // feasible column can only move right.
        let mut memo: Vec<Vec<i32>> = self.orients.iter().map(|os| vec![0; os.len()]).collect();
        let mut out = vec![];
        let mut all = true;
        for &t in order {
            let mut best: Option<(f64, i32, usize, i32, i32)> = None; // (right edge, j, o, i, j)
            let np = self.n_primary[t];
            let all_o = self.orients[t].len();
            for oi in (0..np).chain(np..all_o) {
                if oi == np && best.is_some() {
                    break; // fallback angles only when no primary angle fits
                }
                let o = &self.orients[t][oi];
                let imax = if g.wrap > 0 {
                    let span = o.cols.last().map_or(0, |c| c.0) - o.cols.first().map_or(0, |c| c.0) + 1;
                    if span > g.wrap {
                        continue; // wider than the period: would overlap its own copy
                    }
                    g.wrap - 1
                } else {
                    ((self.inst.l - o.bw) / self.p.h).floor() as i32
                };
                let jmax = ((self.inst.w - o.bh) / self.p.h).floor() as i32;
                if imax < 0 || jmax < 0 {
                    continue;
                }
                let mut first = 0usize;
                let mut i = memo[t][oi];
                let mut found = None;
                while i <= imax {
                    if let Some((br, ..)) = best {
                        // cannot beat the current best right edge any more
                        if i as f64 * self.p.h + c_right * o.bw > br + 1e-9 {
                            break;
                        }
                    }
                    let mut j = 0;
                    while j <= jmax {
                        match g.blocked(o, i, j, &mut first) {
                            None => {
                                found = Some(j);
                                break;
                            }
                            Some(nj) => j = nj,
                        }
                    }
                    if let Some(j) = found {
                        memo[t][oi] = i;
                        // c_right = 1: minimise right edge; 0: minimise left edge (classic BL)
                        let right = i as f64 * self.p.h + c_right * o.bw;
                        let better = match best {
                            None => true,
                            Some((br, bj, ..)) => right < br - 1e-9 || (right <= br + 1e-9 && j < bj),
                        };
                        if better {
                            best = Some((right, j, oi, i, j));
                        }
                        break;
                    }
                    i += 1;
                }
                if found.is_none() {
                    memo[t][oi] = memo[t][oi].max(i.min(imax + 1));
                }
            }
            match best {
                Some((_, _, oi, i, j)) => {
                    g.mark(&self.orients[t][oi], i, j);
                    out.push(Placed { t, o: oi, i, j });
                }
                None => {
                    all = false;
                    if stop_on_fail {
                        break;
                    }
                }
            }
        }
        (out, all)
    }

    fn to_solution(&self, placed: &[Placed], set_of: impl Fn(usize) -> usize) -> Solution {
        let h = self.p.h;
        let placements = placed
            .iter()
            .enumerate()
            .map(|(k, pl)| {
                let o = &self.orients[pl.t][pl.o];
                let (dx, dy) = (pl.i as f64 * h, pl.j as f64 * h);
                let (vertices, center) = match &o.shape {
                    OShape::Poly(v) => (Some(v.iter().map(|q| [q[0] + dx, q[1] + dy]).collect()), None),
                    OShape::Circle(r) => (None, Some([dx + r, dy + r])),
                };
                Placement { set_id: set_of(k), piece_id: self.inst.types[pl.t].id.clone(), vertices, center }
            })
            .collect();
        Solution { placements }
    }
}

impl Solver for RasterBlf {
    fn name(&self) -> String {
        format!("raster_blf(h={},angles={})", self.p.h, self.p.n_angles)
    }

    fn solve(&self, inst: &Instance) -> Solution {
        let ctx = Ctx::new(inst, &self.p);
        // piece orderings: area desc, longest bbox side desc, bbox area desc
        let nt = inst.types.len();
        let o0 = |t: usize| &ctx.orients[t][0];
        let keys: [Box<dyn Fn(usize) -> f64>; 3] = [
            Box::new(|t| inst.types[t].area),
            Box::new(|t| o0(t).bw.max(o0(t).bh)),
            Box::new(|t| o0(t).bw * o0(t).bh),
        ];
        let mut best: Option<(usize, Solution)> = None;
        let mut best_cfg: (Vec<usize>, f64) = (vec![], 1.0);
        let mut k = 0;
        'outer: for c_right in [1.0, 0.0] {
            for key in keys.iter() {
                if k >= self.p.configs.max(1) {
                    break 'outer;
                }
                k += 1;
                let mut order: Vec<usize> = (0..nt).collect();
                order.sort_by(|&a, &b| key(b).total_cmp(&key(a)));
                let (n, sol) = ctx.solve_order(&order, c_right);
                if std::env::var("NEST_DEBUG").is_ok() {
                    eprintln!("cfg{} c_right={} n={}", k - 1, c_right, n);
                }
                if best.as_ref().map_or(true, |(bn, _)| n > *bn) {
                    best = Some((n, sol));
                    best_cfg = (order.clone(), c_right);
                }
                for m in 1..=self.p.block_max {
                    if let Some((bn, bsol)) = ctx.solve_block(&order, c_right, m) {
                        if best.as_ref().map_or(true, |(n0, _)| bn > *n0) {
                            best = Some((bn, bsol));
                            best_cfg = (order.clone(), c_right);
                        }
                    }
                }
            }
        }
        let (mut n, mut sol) = best.unwrap();
        let _ = &mut n;
        if self.p.ls_iters > 0 {
            // E8: hill-climb on the sequence of piece copies for target n+1, n+2, ...
            let mut seq: Vec<usize> = best_cfg.0.iter().flat_map(|&t| std::iter::repeat(t).take(inst.types[t].quantity * (n + 1))).collect();
            let mut rng = 0x9E3779B97F4A7C15u64 ^ (inst.types.len() as u64 * 7919 + n as u64);
            let mut next = move || {
                rng ^= rng << 13;
                rng ^= rng >> 7;
                rng ^= rng << 17;
                rng
            };
            let area = |pl: &[Placed]| pl.iter().map(|p| inst.types[p.t].area).sum::<f64>();
            let (pl, ok) = ctx.run(&seq, true, best_cfg.1);
            let mut cur = area(&pl);
            let mut target = n + 1;
            let mut done = ok;
            let mut it = 0;
            while target <= inst.n_ub() && it < self.p.ls_iters {
                if done {
                    let (pl, _) = ctx.run(&seq, true, best_cfg.1);
                    sol = ctx.to_solution(&pl, set_assign(inst, &pl));
                    n = target;
                    target += 1;
                    let per: Vec<usize> = best_cfg.0.clone();
                    seq = per.iter().flat_map(|&t| std::iter::repeat(t).take(inst.types[t].quantity * target)).collect();
                    let (pl, ok) = ctx.run(&seq, true, best_cfg.1);
                    cur = area(&pl);
                    done = ok;
                    continue;
                }
                it += 1;
                let len = seq.len();
                let a = (next() % len as u64) as usize;
                let d = 1 + (next() % 12) as usize;
                let b = if next() % 2 == 0 { a.saturating_sub(d) } else { (a + d).min(len - 1) };
                if seq[a] == seq[b] {
                    continue;
                }
                seq.swap(a, b);
                let (pl, ok) = ctx.run(&seq, true, best_cfg.1);
                let sc = area(&pl);
                if ok || sc >= cur {
                    cur = sc;
                    done = ok;
                } else {
                    seq.swap(a, b);
                }
            }
            if std::env::var("NEST_DEBUG").is_ok() {
                eprintln!("ls: n={} iters={}", n, it);
            }
        }
        if self.p.sep_iters > 0 {
            // E11: from the best valid layout, overlap-minimise towards n+1, n+2, ...
            let mut cur: Vec<Placed> = placed_from_solution(&ctx, &sol);
            let mut attempt = 0u64;
            while n < inst.n_ub() {
                attempt += 1;
                // seed: greedy BLF for n+1 sets without stopping (places most pieces validly)
                let seq: Vec<usize> = best_cfg.0.iter().flat_map(|&t| std::iter::repeat(t).take(inst.types[t].quantity * (n + 1))).collect();
                let (greedy, _) = ctx.run(&seq, false, best_cfg.1);
                let seed_pl = if greedy.len() > cur.len() { &greedy } else { &cur };
                match ctx.separate_target(seed_pl, n + 1, self.p.sep_iters, 0x2545F4914F6CDD1D ^ attempt) {
                    Some(pl) => {
                        n += 1;
                        sol = ctx.to_solution(&pl, set_assign(inst, &pl));
                        cur = pl;
                        if std::env::var("NEST_DEBUG").is_ok() {
                            eprintln!("sep: reached n={n}");
                        }
                    }
                    None => break,
                }
            }
        }
        sol
    }
}

impl<'a> Ctx<'a> {
    /// Periodic block (idea from the team's block_solver P003): pack m sets on a cylinder of
    /// period P cells (x wraps), shrink P, then tile the block along the fabric and fill the
    /// tail with ordinary BLF. Returns (n, solution).
    fn solve_block(&self, by_key: &[usize], c_right: f64, m: usize) -> Option<(usize, Solution)> {
        let inst = self.inst;
        let h = self.p.h;
        let ny = (inst.w / h).ceil() as usize + 2 * self.pad as usize + 2;
        let order: Vec<usize> = by_key.iter().flat_map(|&t| std::iter::repeat(t).take(inst.types[t].quantity * m)).collect();
        let try_p = |p: i32| -> Option<Vec<Placed>> {
            let mut g = Grid::new(p as usize, ny, self.pad);
            g.wrap = p;
            let (pl, ok) = self.run_grid(&mut g, &order, true, c_right);
            if ok { Some(pl) } else { None }
        };
        let lo0 = ((m as f64 * inst.set_area() / inst.w) / h).ceil() as i32;
        let maxp = (inst.l / h) as i32;
        // grow until feasible
        let mut p = ((lo0 as f64) * 1.15).ceil() as i32;
        let mut best: Option<(i32, Vec<Placed>)> = None;
        while p <= maxp {
            if let Some(pl) = try_p(p) {
                best = Some((p, pl));
                break;
            }
            p = ((p as f64) * 1.05).ceil() as i32;
        }
        let (mut hi, mut pl) = best?;
        // binary search the smallest feasible period (not monotone, but a good heuristic)
        let mut lo = lo0.max(1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            match try_p(mid) {
                Some(q) => {
                    hi = mid;
                    pl = q;
                }
                None => lo = mid,
            }
        }
        let period = hi;
        // tile with the best phase, then fill the tail with ordinary BLF
        let mut best_sol: Option<(usize, Solution)> = None;
        for ph in 0..8 {
            let shift = (period as i64 * ph / 8) as i32;
            let mut tiled: Vec<Placed> = vec![];
            for q in &pl {
                let o = &self.orients[q.t][q.o];
                let imax = ((inst.l - o.bw) / h).floor() as i32;
                let mut x = (q.i + shift).rem_euclid(period);
                while x <= imax {
                    tiled.push(Placed { t: q.t, o: q.o, i: x, j: q.j });
                    x += period;
                }
            }
            // keep only complete sets: first n*qty copies of each type, left to right
            tiled.sort_by_key(|q| q.i);
            let mut cnt = vec![0usize; inst.types.len()];
            for q in &tiled {
                cnt[q.t] += 1;
            }
            let n_tile = (0..inst.types.len()).map(|t| cnt[t] / inst.types[t].quantity).min().unwrap_or(0);
            let mut seen = vec![0usize; inst.types.len()];
            let kept: Vec<Placed> = tiled
                .into_iter()
                .filter(|q| {
                    seen[q.t] += 1;
                    seen[q.t] <= n_tile * inst.types[q.t].quantity
                })
                .collect();
            let mut g = self.grid();
            for q in &kept {
                g.mark(&self.orients[q.t][q.o], q.i, q.j);
            }
            // fill the remaining space set by set
            let one_set: Vec<usize> = by_key.iter().flat_map(|&t| std::iter::repeat(t).take(inst.types[t].quantity)).collect();
            let extra_order: Vec<usize> = (0..inst.n_ub().saturating_sub(n_tile)).flat_map(|_| one_set.iter().copied()).collect();
            let (extra, _) = self.run_grid(&mut g, &extra_order, true, c_right);
            let n_extra = extra.len() / one_set.len();
            let n = n_tile + n_extra;
            if best_sol.as_ref().map_or(true, |(bn, _)| n > *bn) {
                let mut all = kept;
                all.extend(extra.into_iter().take(n_extra * one_set.len()));
                let sol = self.to_solution(&all, set_assign(inst, &all));
                best_sol = Some((n, sol));
            }
        }
        if std::env::var("NEST_DEBUG").is_ok() {
            eprintln!("block m={m} period={:.1}mm (area bound {:.1}) n={}", period as f64 * h, lo0 as f64 * h, best_sol.as_ref().unwrap().0);
        }
        best_sol
    }

    /// Strategy 1 (set by set) then strategy 2 (target T, type by type), for one type order.
    fn solve_order(&self, by_key: &[usize], c_right: f64) -> (usize, Solution) {
        let inst = self.inst;
        let one_set: Vec<usize> = by_key.iter().flat_map(|&t| std::iter::repeat(t).take(inst.types[t].quantity)).collect();
        let per_set = one_set.len();
        let n_ub = inst.n_ub();

        // Strategy 1: set after set, stop at the first piece that does not fit.
        let order: Vec<usize> = (0..n_ub).flat_map(|_| one_set.iter().copied()).collect();
        let (placed, _) = self.run(&order, true, c_right);
        let n1 = placed.len() / per_set;
        let mut best = self.to_solution(&placed[..n1 * per_set], |k| k / per_set);
        let mut best_n = n1;

        // Strategy 2: target T sets, all copies of the first type first.
        let mut t = n1 + 1;
        while t <= n_ub {
            let order: Vec<usize> = by_key
                .iter()
                .flat_map(|&ty| std::iter::repeat(ty).take(inst.types[ty].quantity * t))
                .collect();
            let (placed, ok) = self.run(&order, true, c_right);
            if !ok {
                break;
            }
            // k-th copy of type ty goes to set k / quantity
            let mut seen = vec![0usize; inst.types.len()];
            let sets: Vec<usize> = placed
                .iter()
                .map(|pl| {
                    let s = seen[pl.t] / inst.types[pl.t].quantity;
                    seen[pl.t] += 1;
                    s
                })
                .collect();
            best = self.to_solution(&placed, |k| sets[k]);
            best_n = t;
            t += 1;
        }
        (best_n, best)
    }
}

/// k-th placed copy of a type goes to set k / quantity
fn set_assign<'a>(inst: &'a Instance, placed: &[Placed]) -> impl Fn(usize) -> usize + 'a {
    let mut seen = vec![0usize; inst.types.len()];
    let sets: Vec<usize> = placed
        .iter()
        .map(|pl| {
            let s = seen[pl.t] / inst.types[pl.t].quantity;
            seen[pl.t] += 1;
            s
        })
        .collect();
    move |k| sets[k]
}

// ---------------------------------------------------------------------------------------
// E11: overlap minimisation on the raster ("chồng rồi tách", light version of sparrow /
// Egeblad et al. 2007). Pieces may overlap; cost = sum over a piece's cells of
// (coverage by other pieces) * (guided-local-search weight of the cell). Pieces with
// overlap are moved to the cheapest sampled pose; weights of persistently overlapped
// cells grow. Zero overlapped cells => layout valid by the same raster argument as BLF.

struct OGrid {
    ny: usize,
    pad: i32,
    cnt: Vec<u8>,
    w: Vec<u16>,
    /// per column prefix sums of cnt*w, length ny+1 per column
    pre: Vec<u32>,
    /// per column prefix sums of w alone (to subtract a piece's own contribution)
    prew: Vec<u32>,
    overlapped: i64,
}

impl OGrid {
    fn new(nx: usize, ny: usize, pad: i32) -> OGrid {
        {
        let mut g = OGrid { ny, pad, cnt: vec![0; nx * ny], w: vec![1; nx * ny], pre: vec![0; nx * (ny + 1)], prew: vec![0; nx * (ny + 1)], overlapped: 0 };
        for x in 0..nx {
            g.refresh_w(x);
        }
        g
        }
    }
    fn refresh(&mut self, x: usize) {
        self.refresh_from(x, 0);
    }
    /// recompute the prefix of column x from row y0 upward
    fn refresh_from(&mut self, x: usize, y0: usize) {
        let (ny, b) = (self.ny, x * (self.ny + 1));
        let mut acc = self.pre[b + y0];
        for y in y0..ny {
            acc += self.cnt[x * ny + y] as u32 * self.w[x * ny + y] as u32;
            self.pre[b + y + 1] = acc;
        }
    }
    fn refresh_w(&mut self, x: usize) {
        let (ny, b) = (self.ny, x * (self.ny + 1));
        let mut acc = 0u32;
        self.prew[b] = 0;
        for y in 0..ny {
            acc += self.w[x * ny + y] as u32;
            self.prew[b + y + 1] = acc;
        }
    }
    /// overlap cost of a piece that IS in the grid at (i,j): its cells' (cnt-1)*w
    fn own_overlap(&self, o: &Orient, i: i32, j: i32) -> u64 {
        let mut c = 0i64;
        for (dc, runs) in &o.cols {
            let b = (i + dc + self.pad) as usize * (self.ny + 1);
            for &(a, e) in runs {
                let lo = (j + a + self.pad) as usize;
                let hi = (j + e + self.pad) as usize + 1;
                c += self.pre[b + hi] as i64 - self.pre[b + lo] as i64 - (self.prew[b + hi] as i64 - self.prew[b + lo] as i64);
            }
        }
        c.max(0) as u64
    }
    fn apply(&mut self, o: &Orient, i: i32, j: i32, add: bool) {
        for (dc, runs) in &o.cols {
            let x = (i + dc + self.pad) as usize;
            let ymin = runs.iter().map(|r| r.0).min().unwrap_or(0);
            for &(a, b) in runs {
                for y in a..=b {
                    let k = x * self.ny + (j + y + self.pad) as usize;
                    if add {
                        self.cnt[k] += 1;
                        if self.cnt[k] == 2 {
                            self.overlapped += 1;
                        }
                    } else {
                        if self.cnt[k] == 2 {
                            self.overlapped -= 1;
                        }
                        self.cnt[k] -= 1;
                    }
                }
            }
            self.refresh_from(x, (j + ymin + self.pad) as usize);
        }
    }
    /// cost of the piece at (i,j) against what is currently in the grid; stops above `cap`
    #[inline]
    fn cost(&self, o: &Orient, i: i32, j: i32, cap: u64) -> u64 {
        let mut c = 0u64;
        for (dc, runs) in &o.cols {
            let b = (i + dc + self.pad) as usize * (self.ny + 1);
            for &(a, e) in runs {
                let lo = (j + a + self.pad) as usize;
                let hi = (j + e + self.pad) as usize + 1;
                c += (self.pre[b + hi] - self.pre[b + lo]) as u64;
            }
            if c > cap {
                return c;
            }
        }
        c
    }
    /// guided local search: raise weights of overlapped cells (x1.3+1), decay the rest (x0.95)
    fn bump(&mut self) {
        let nx = self.cnt.len() / self.ny;
        for x in 0..nx {
            let mut touched = false;
            for y in 0..self.ny {
                let k = x * self.ny + y;
                if self.cnt[k] >= 2 {
                    self.w[k] = ((self.w[k] as u32 * 13 / 10 + 1).min(60000)) as u16;
                    touched = true;
                } else if self.w[k] > 1 {
                    self.w[k] = ((self.w[k] as u32 * 19 / 20).max(1)) as u16;
                    touched = true;
                }
            }
            if touched {
                self.refresh(x);
                self.refresh_w(x);
            }
        }
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next() % n }
    }
}

impl<'a> Ctx<'a> {
    fn bounds(&self, o: &Orient) -> (i32, i32) {
        (((self.inst.l - o.bw) / self.p.h).floor() as i32, ((self.inst.w - o.bh) / self.p.h).floor() as i32)
    }

    /// best pose for type t by random sampling + coordinate descent (piece already removed)
    fn best_pose(&self, g: &OGrid, t: usize, cur: Option<&Placed>, rng: &mut Rng, samples: usize) -> Option<Placed> {
        self.best_pose2(g, t, cur, rng, samples, 0)
    }

    /// `samples` global samples + `local` samples within 35% of the piece size around `cur`
    fn best_pose2(&self, g: &OGrid, t: usize, cur: Option<&Placed>, rng: &mut Rng, samples: usize, local: usize) -> Option<Placed> {
        let os = &self.orients[t];
        let mut best: Option<(u64, Placed)> = None;
        let mut consider = |g: &OGrid, oi: usize, i: i32, j: i32, best: &mut Option<(u64, Placed)>| {
            let cap = best.as_ref().map_or(u64::MAX, |b| b.0);
            let c = g.cost(&os[oi], i, j, cap);
            if c < cap {
                *best = Some((c, Placed { t, o: oi, i, j }));
            }
        };
        if let Some(p) = cur {
            consider(g, p.o, p.i, p.j, &mut best);
        }
        for _ in 0..samples {
            let oi = rng.below(os.len() as u64) as usize;
            let (imax, jmax) = self.bounds(&os[oi]);
            if imax < 0 || jmax < 0 {
                continue;
            }
            let (i, j) = (rng.below(imax as u64 + 1) as i32, rng.below(jmax as u64 + 1) as i32);
            consider(g, oi, i, j, &mut best);
        }
        if let Some(p) = cur {
            let size = os[p.o].bw.max(os[p.o].bh) / self.p.h;
            let rad = (0.35 * size).max(2.0) as i64;
            for _ in 0..local {
                let oi = if rng.below(10) < 6 { p.o } else { rng.below(os.len() as u64) as usize };
                let (imax, jmax) = self.bounds(&os[oi]);
                if imax < 0 || jmax < 0 {
                    continue;
                }
                let i = (p.i as i64 + rng.below(2 * rad as u64 + 1) as i64 - rad).clamp(0, imax as i64) as i32;
                let j = (p.j as i64 + rng.below(2 * rad as u64 + 1) as i64 - rad).clamp(0, jmax as i64) as i32;
                consider(g, oi, i, j, &mut best);
            }
        }
        let (mut bc, mut bp) = best?;
        // coordinate descent
        let mut step = 64;
        while step >= 1 && bc > 0 {
            let mut improved = false;
            for (di, dj) in [(step, 0), (-step, 0), (0, step), (0, -step)] {
                let (imax, jmax) = self.bounds(&os[bp.o]);
                let (i, j) = (bp.i + di, bp.j + dj);
                if i < 0 || j < 0 || i > imax || j > jmax {
                    continue;
                }
                let c = g.cost(&os[bp.o], i, j, bc);
                if c < bc {
                    bc = c;
                    bp = Placed { t, o: bp.o, i, j };
                    improved = true;
                }
            }
            if !improved {
                step /= 2;
            }
        }
        Some(bp)
    }

    /// Try to reach a valid layout with `target` sets, starting from `start` (valid, fewer
    /// pieces). Returns the valid placements on success.
    fn separate_target(&self, start: &[Placed], target: usize, iters: usize, seed: u64) -> Option<Vec<Placed>> {
        let inst = self.inst;
        let nx = (inst.l / self.p.h).ceil() as usize + 2 * self.pad as usize + 2;
        let ny = (inst.w / self.p.h).ceil() as usize + 2 * self.pad as usize + 2;
        let mut g = OGrid::new(nx, ny, self.pad);
        let mut rng = Rng(seed | 1);
        let mut pcs: Vec<Placed> = start.iter().map(|p| Placed { t: p.t, o: p.o, i: p.i, j: p.j }).collect();
        for p in &pcs {
            g.apply(&self.orients[p.t][p.o], p.i, p.j, true);
        }
        // add missing copies at their cheapest sampled pose
        let mut have = vec![0usize; inst.types.len()];
        for p in &pcs {
            have[p.t] += 1;
        }
        let mut by_area: Vec<usize> = (0..inst.types.len()).collect();
        by_area.sort_by(|&a, &b| inst.types[b].area.total_cmp(&inst.types[a].area));
        for &t in &by_area {
            while have[t] < target * inst.types[t].quantity {
                let p = self.best_pose(&g, t, None, &mut rng, 400)?;
                g.apply(&self.orients[t][p.o], p.i, p.j, true);
                pcs.push(p);
                have[t] += 1;
            }
        }
        let start_ov = g.overlapped;
        let mut best_ov = g.overlapped;
        let mut best_pcs: Vec<Placed> = pcs.iter().map(|p| Placed { t: p.t, o: p.o, i: p.i, j: p.j }).collect();
        let (mut bad, mut strikes, mut sweeps) = (0usize, 0usize, 0usize);
        let patience = 25;
        while sweeps < iters && strikes < 3 {
            if g.overlapped == 0 {
                return Some(pcs);
            }
            // one sweep: move every overlapping piece once, random order
            let mut ord: Vec<usize> = (0..pcs.len()).filter(|&k| g.own_overlap(&self.orients[pcs[k].t][pcs[k].o], pcs[k].i, pcs[k].j) > 0).collect();
            for k in (1..ord.len()).rev() {
                let r = rng.below(k as u64 + 1) as usize;
                ord.swap(k, r);
            }
            for k in ord {
                let p = Placed { t: pcs[k].t, o: pcs[k].o, i: pcs[k].i, j: pcs[k].j };
                if g.own_overlap(&self.orients[p.t][p.o], p.i, p.j) == 0 {
                    continue;
                }
                g.apply(&self.orients[p.t][p.o], p.i, p.j, false);
                let np = self.best_pose2(&g, p.t, Some(&p), &mut rng, 40, 25).unwrap_or(p);
                g.apply(&self.orients[np.t][np.o], np.i, np.j, true);
                pcs[k] = np;
            }
            sweeps += 1;
            if g.overlapped == 0 {
                return Some(pcs);
            }
            if g.overlapped < best_ov {
                if (g.overlapped as f64) < 0.98 * best_ov as f64 {
                    bad = 0;
                }
                best_ov = g.overlapped;
                best_pcs = pcs.iter().map(|p| Placed { t: p.t, o: p.o, i: p.i, j: p.j }).collect();
            } else {
                bad += 1;
            }
            g.bump();
            if bad >= patience {
                // revert to the best state (keep learned weights)
                for p in &pcs {
                    g.apply(&self.orients[p.t][p.o], p.i, p.j, false);
                }
                pcs = best_pcs.iter().map(|p| Placed { t: p.t, o: p.o, i: p.i, j: p.j }).collect();
                for p in &pcs {
                    g.apply(&self.orients[p.t][p.o], p.i, p.j, true);
                }
                bad = 0;
                strikes += 1;
            }
        }
        if std::env::var("NEST_DEBUG").is_ok() {
            eprintln!("sep target={target} overlapped cells: start={start_ov} best={best_ov} end={}", g.overlapped);
        }
        if g.overlapped == 0 { Some(pcs) } else { None }
    }
}

/// recover raster poses from a solution produced by `to_solution` (same order)
fn placed_from_solution(ctx: &Ctx, sol: &Solution) -> Vec<Placed> {
    let h = ctx.p.h;
    sol.placements
        .iter()
        .map(|pl| {
            let t = ctx.inst.type_index(&pl.piece_id).unwrap();
            // find the orientation whose normalised shape matches, and the grid offset
            for (oi, o) in ctx.orients[t].iter().enumerate() {
                let (dx, dy) = match (&o.shape, &pl.vertices, &pl.center) {
                    (OShape::Poly(v), Some(w), _) => (w[0][0] - v[0][0], w[0][1] - v[0][1]),
                    (OShape::Circle(r), _, Some(c)) => (c[0] - r, c[1] - r),
                    _ => continue,
                };
                let (i, j) = ((dx / h).round(), (dy / h).round());
                if (i * h - dx).abs() > 1e-6 || (j * h - dy).abs() > 1e-6 {
                    continue;
                }
                if let (OShape::Poly(v), Some(w)) = (&o.shape, &pl.vertices) {
                    let k = v.len() / 2;
                    if (v[k][0] + dx - w[k][0]).abs() > 1e-6 || (v[k][1] + dy - w[k][1]).abs() > 1e-6 {
                        continue;
                    }
                }
                return Placed { t, o: oi, i: i as i32, j: j as i32 };
            }
            panic!("placement not on grid");
        })
        .collect()
}
