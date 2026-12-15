//! tile_solver: solver xep rap theo huong lat gach (tile), phien 2.
//!
//! Hop dong CLI (xem docs/PROTOCOL.md muc 2):
//!   tile_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]
//!   - --effort   he so luong viec toi da (1.0 = ban nop). Ngan sach tinh bang LUONG VIEC (so phep tinh khoang cach), khong bang giay.
//!   - --seed     hat giong ngau nhien; cung (input, effort, seed) cho cung output.
//!   - --deadline-s  han dong ho cung (mac dinh 100): het han thi ghi bo cuc tot nhat dang co roi thoat.
//!   Cuoi cung in ra stderr MOT dong:  STATS {"work":..,"cpu_s":..,"deadline_hit":..}
//!
//! Thuat toan (T0): voi moi do cao dai h: dung khoi 1 bo bang greedy -> tim vector lat (chia doi) ->
//! lat len tam, gom moi manh nam tron trong tam (ke ca tu khoi bi cat o bien) -> lap ria bang greedy cho bo n+1, n+2...

mod geom;
mod layout;
mod sep;
mod tile;

use cpu_time::ProcessTime;
use geom::{poly_area, Form, P};
use layout::{Ctx, Item, Layout, Unit};
use std::{env, fs, process};
use tile::Prob;

/// Khe dung khi dat (mm); kiem lai o 1.0002 truoc khi ghi.
const GAP: f64 = 1.0005;
const GAP_CHECK: f64 = 1.0002;
/// Luong viec ung voi effort 1.0 (hieu chinh o buoc 0).
const WORK_FULL: f64 = 7.0e8;
/// Phien 3: luong viec RIENG cua giai doan 2 (toi uu chong lan) o effort 1.0; giai doan 1 (tile) giu nguyen ngan sach E010.
const WORK2_FULL: f64 = 1.2e9;

struct Args {
    input: String,
    output: String,
    effort: f64,
    seed: u64,
    deadline_s: f64,
}

fn parse_args() -> Args {
    let argv: Vec<String> = env::args().skip(1).collect();
    let mut pos = Vec::new();
    let (mut effort, mut seed, mut deadline_s) = (1.0, 1u64, 100.0);
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--effort" => {
                effort = argv[i + 1].parse().expect("--effort");
                i += 2;
            }
            "--seed" => {
                seed = argv[i + 1].parse().expect("--seed");
                i += 2;
            }
            "--deadline-s" => {
                deadline_s = argv[i + 1].parse().expect("--deadline-s");
                i += 2;
            }
            _ => {
                pos.push(argv[i].clone());
                i += 1;
            }
        }
    }
    if pos.len() != 2 {
        eprintln!("cach dung: tile_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]");
        process::exit(2);
    }
    Args { input: pos[0].clone(), output: pos[1].clone(), effort, seed, deadline_s }
}

fn load(text: &str) -> Prob {
    let v: serde_json::Value = serde_json::from_str(text).expect("input khong phai JSON");
    let l = v["L"].as_f64().unwrap_or(6000.0);
    let w = v["W"].as_f64().unwrap_or(1500.0);
    let mut pr = Prob { l, w, ids: vec![], qty: vec![], area: vec![], circ: vec![], forms: vec![], orig: vec![] };
    for p in v["pieces"].as_array().expect("pieces") {
        let id = match &p["id"] {
            serde_json::Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let q = p["quantity"].as_u64().unwrap_or(1) as usize;
        if q == 0 {
            continue;
        }
        if let Some(r) = p.get("radius").and_then(|r| r.as_f64()) {
            pr.forms.push(vec![Form::circle(r)]);
            pr.area.push(std::f64::consts::PI * r * r);
            pr.circ.push(true);
            pr.orig.push(None);
        } else {
            let pts: Vec<P> = p["vertices"].as_array().expect("vertices").iter().map(|q| P { x: q[0].as_f64().unwrap(), y: q[1].as_f64().unwrap() }).collect();
            pr.area.push(poly_area(&pts));
            let mut fs: Vec<Form> = [0.0, 90.0, 180.0, 270.0].iter().map(|&a| Form::from_poly(&pts, a)).collect();
            // E010: them 4 huong theo goc hop bao nho nhat (neu lech goc vuong > 0.5 do)
            let phi = min_bbox_angle(&pts);
            if phi > 0.5 && phi < 89.5 {
                for k in 0..4 {
                    fs.push(Form::from_poly(&pts, phi + 90.0 * k as f64));
                }
            }
            pr.forms.push(fs);
            pr.circ.push(false);
            pr.orig.push(Some(pts));
        }
        pr.ids.push(id);
        pr.qty.push(q);
    }
    pr
}

/// Chon dung n*q_t manh moi loai (trai truoc), kiem tra lai toan bo (khe, trong tam).
fn select(pr: &Prob, items: &[Item]) -> (usize, Vec<Item>) {
    let n = pr.n_sets(&pr.counts(items));
    let mut by_t: Vec<Vec<Item>> = vec![vec![]; pr.qty.len()];
    for it in items {
        by_t[it.t].push(*it);
    }
    let mut out = Vec::new();
    for (t, v) in by_t.iter_mut().enumerate() {
        v.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
        out.extend(v.iter().take(n * pr.qty[t]).copied());
    }
    (n, out)
}

fn verify(pr: &Prob, items: &[Item]) -> bool {
    let mut ctx = Ctx::new(u64::MAX, f64::MAX, GAP_CHECK);
    let mut lay = Layout::new(pr.sheet(), items.len() + 16);
    let eps = 1e-7;
    for it in items {
        if it.bb.x0 < -eps || it.bb.y0 < -eps || it.bb.x1 > pr.l + eps || it.bb.y1 > pr.w + eps {
            return false;
        }
        if lay.collides(&pr.forms, &pr.forms[it.t][it.r], it.x, it.y, &mut ctx).is_some() {
            return false;
        }
        lay.add(*it);
    }
    true
}

fn write_out(path: &str, pr: &Prob, n: usize, items: &[Item]) {
    let mut s = String::from("{\"placements\":[\n");
    let mut seen = vec![0usize; pr.qty.len()];
    let mut first = true;
    for it in items {
        let set_id = seen[it.t] / pr.qty[it.t] + 1;
        seen[it.t] += 1;
        if set_id > n {
            continue;
        }
        if !first {
            s.push_str(",\n");
        }
        first = false;
        let f = &pr.forms[it.t][it.r];
        s.push_str(&format!("{{\"set_id\":{},\"piece_id\":{}", set_id, serde_json::Value::String(pr.ids[it.t].clone())));
        match &f.kind {
            geom::Kind::Circ(c, _) => s.push_str(&format!(",\"center\":[{:.10},{:.10}]}}", c.x + it.x, c.y + it.y)),
            geom::Kind::Poly(pts) => {
                s.push_str(",\"vertices\":[");
                for (k, p) in pts.iter().enumerate() {
                    if k > 0 {
                        s.push(',');
                    }
                    s.push_str(&format!("[{:.10},{:.10}]", p.x + it.x, p.y + it.y));
                }
                s.push_str("]}");
            }
        }
    }
    s.push_str("\n]}\n");
    let tmp = format!("{}.tmp", path);
    fs::write(&tmp, s).expect("khong ghi duoc output");
    fs::rename(&tmp, path).expect("khong doi ten output");
}

struct Best {
    n: usize,
    /// danh sach manh day du (truoc khi cat con n bo) cua bo cuc tot nhat: diem xuat phat giai doan 2
    items: Vec<Item>,
    /// luong viec luc tim duoc bo cuc tot nhat (de hieu chinh effort)
    work: u64,
}

fn offer(args: &Args, pr: &Prob, best: &mut Best, items: &[Item], work: u64) {
    let (n, sel) = select(pr, items);
    if n > best.n && verify(pr, &sel) {
        best.n = n;
        best.work = work;
        best.items = items.to_vec();
        write_out(&args.output, pr, n, &sel);
    }
}

fn main() {
    let cpu0 = ProcessTime::now();
    let args = parse_args();
    fs::write(&args.output, "{\"placements\":[]}\n").expect("khong ghi duoc output");
    let text = fs::read_to_string(&args.input).expect("khong doc duoc input");
    let pr = load(&text);
    let limit = (args.effort * WORK_FULL).max(1.0) as u64;
    let mut ctx = Ctx::new(limit, args.deadline_s, GAP);
    let mut best = Best { n: 0, items: Vec::new(), work: 0 };

    if !pr.qty.is_empty() {
        solve(&args, &pr, &mut ctx, &mut best);
        stage2(&args, &pr, &mut ctx, &mut best);
    }

    let cpu_s = cpu0.elapsed().as_secs_f64();
    eprintln!("n={} best_work={}", best.n, best.work);
    eprintln!("STATS {{\"work\":{},\"cpu_s\":{:.4},\"deadline_hit\":{},\"best_work\":{}}}", ctx.work, cpu_s, ctx.hit, best.work);
}

fn solve(args: &Args, pr: &Prob, ctx: &mut Ctx, best: &mut Best) {
    let g = ctx.g;
    // thu tu dat: dien tich giam dan
    let mut order: Vec<usize> = Vec::new();
    for t in 0..pr.qty.len() {
        for _ in 0..pr.qty[t] {
            order.push(t);
        }
    }
    order.sort_by(|a, b| pr.area[*b].partial_cmp(&pr.area[*a]).unwrap());

    // cac do cao dai cho khoi
    let hmin = (0..pr.qty.len()).map(|t| pr.forms[t].iter().map(|f| f.h).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
    let mut hs: Vec<f64> = (1..=8).map(|k| (pr.w - (k as f64 - 1.0) * g) / k as f64 - 1e-6).collect();
    let sa = pr.set_area().sqrt();
    for s in [1.0, 1.3, 1.7] {
        hs.push(s * sa);
    }
    hs.retain(|&h| h >= hmin && h <= pr.w);
    hs.sort_by(|a, b| b.partial_cmp(a).unwrap());
    let mut hd: Vec<f64> = Vec::new();
    for h in hs {
        if hd.last().is_none_or(|&p: &f64| (p - h) > 0.03 * p) {
            hd.push(h);
        }
    }

    let ny = 24;
    let nb = 8;
    // E002: khoi 2 bo, moi manh ghep cap voi ban xoay 180 do cua no (q cap moi loai).
    let pair_vars: Vec<Vec<Unit>> = (0..pr.qty.len()).map(|t| (0..pr.forms[t].len()).map(|r| tile::make_pair(pr, t, r, ctx)).collect()).collect();
    let mut pair_units: Vec<Vec<Unit>> = Vec::new();
    for &t in &order {
        pair_units.push(pair_vars[t].clone());
    }
    let limit1 = (ctx.limit as f64 * 0.35) as u64;
    // E004: khung = khoi cap 180 do chi gom manh lon (dien tich >= 0.2 x manh lon nhat); manh nho do buoc lap ria dat vao khe.
    let amax = pr.area.iter().cloned().fold(0.0, f64::max);
    let big: Vec<bool> = pr.area.iter().map(|&a| a >= 0.2 * amax).collect();
    let has_small = big.iter().any(|b| !b);
    let skel_order: Vec<usize> = order.iter().copied().filter(|&t| big[t]).collect();
    let key_big = |items: &[Item]| -> (usize, usize) {
        let c = pr.counts(items);
        let n = (0..pr.qty.len()).filter(|&t| big[t]).map(|t| c[t] / pr.qty[t]).min().unwrap_or(0);
        let prog = (0..pr.qty.len()).filter(|&t| big[t]).map(|t| c[t].min((n + 1) * pr.qty[t])).sum();
        (n, prog)
    };
    let nkinds = if has_small { 3 } else { 2 };
    let mut cands: Vec<((usize, usize), usize, Vec<Item>)> = Vec::new();
    for &h in &hd {
        if ctx.work > limit1 && !cands.is_empty() {
            break;
        }
        if ctx.stop() {
            break;
        }
        for kind in 0..nkinds {
            let blk = match kind {
                0 => tile::build_block(pr, &order, h, ny, ctx),
                1 => tile::build_block_units(pr, &pair_units, h, ny, ctx),
                _ => {
                    let su: Vec<Vec<Unit>> = skel_order.iter().map(|&t| pair_vars[t].clone()).collect();
                    tile::build_block_units(pr, &su, h, ny, ctx)
                }
            };
            let Some(blk) = blk else { continue };
            let Some((pool, _lat)) = tile::best_tiling(pr, &blk, nb, ctx) else { continue };
            let k = if kind == 2 { key_big(&pool) } else { pr.key(&pool) };
            offer(args, pr, best, &pool, ctx.work);
            cands.push((k, kind, pool));
        }
    }
    // Khoi dong lai ngau nhien (theo seed) khi con ngan sach giai doan 1: xao nhe thu tu, doi h va ny.
    let mut rng = Rng(args.seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03);
    while ctx.work < limit1 && !ctx.stop() && !hd.is_empty() {
        let mut ord = order.clone();
        for i in 0..ord.len().saturating_sub(1) {
            if rng.f() < 0.3 {
                ord.swap(i, i + 1);
            }
        }
        let h = hd[rng.below(hd.len())];
        let nyr = [12, 16, 24, 32][rng.below(4)];
        let kind = rng.below(nkinds);
        let blk = match kind {
            0 => tile::build_block(pr, &ord, h, nyr, ctx),
            1 => {
                let pu: Vec<Vec<Unit>> = ord.iter().map(|&t| pair_vars[t].clone()).collect();
                tile::build_block_units(pr, &pu, h, nyr, ctx)
            }
            _ => {
                let pu: Vec<Vec<Unit>> = ord.iter().filter(|&&t| big[t]).map(|&t| pair_vars[t].clone()).collect();
                tile::build_block_units(pr, &pu, h, nyr, ctx)
            }
        };
        let Some(blk) = blk else { continue };
        let Some((pool, _lat)) = tile::best_tiling(pr, &blk, nb, ctx) else { continue };
        let k = if kind == 2 { key_big(&pool) } else { pr.key(&pool) };
        offer(args, pr, best, &pool, ctx.work);
        cands.push((k, kind, pool));
    }
    eprintln!("stage1: cands={} work={} t={:.2}s best={}", cands.len(), ctx.work, ctx.t0.elapsed().as_secs_f64(), best.n);
    cands.sort_by(|a, b| b.0.cmp(&a.0));
    for (k0, kind, pool) in &cands {
        if ctx.stop() {
            break;
        }
        if *kind == 2 {
            // khung: chi giu manh lon cua N bo trai nhat (N = n tot nhat + 1, + 2) de nhuong cho cho manh nho
            for target in best.n + 1..=(best.n + 2).min(k0.0) {
                if ctx.stop() {
                    break;
                }
                let mut by_t: Vec<Vec<Item>> = vec![vec![]; pr.qty.len()];
                for it in pool {
                    by_t[it.t].push(*it);
                }
                let mut trunc = Vec::new();
                for (t, v) in by_t.iter_mut().enumerate() {
                    v.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
                    trunc.extend(v.iter().take(target * pr.qty[t]).copied());
                }
                let items = tile::rim_fill(pr, &trunc, ny, ctx);
                offer(args, pr, best, &items, ctx.work);
            }
        } else {
            let items = tile::rim_fill(pr, pool, ny, ctx);
            offer(args, pr, best, &items, ctx.work);
        }
    }
    eprintln!("rim: work={} t={:.2}s best={}", ctx.work, ctx.t0.elapsed().as_secs_f64(), best.n);
}

/// Giai doan 2 (phien 3): them bo n+1 vao bo cuc tot nhat roi tach chong lan kieu sparrow; thanh cong thi thu n+2.
/// Ngan sach rieng: effort * WORK2_FULL, tinh tu luc ket thuc giai doan 1 (khong lay cua tile).
fn stage2(args: &Args, pr: &Prob, ctx: &mut Ctx, best: &mut Best) {
    // S2_WORK: chi de go loi (ghi de ngan sach giai doan 2, don vi work); bench khong dat bien nay
    let budget = std::env::var("S2_WORK").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(args.effort * WORK2_FULL).max(1.0) as u64;
    ctx.limit = ctx.work.saturating_add(budget);
    let w_start = ctx.work;
    let poles = sep::make_poles(pr, &pr.orig);
    let hull: Vec<f64> = (0..pr.qty.len())
        .map(|t| match &pr.orig[t] {
            Some(p) => hull_area(p),
            None => pr.area[t],
        })
        .collect();
    let n0 = best.n;
    let mut attempt = 0u64;
    while !ctx.stop() {
        // diem xuat phat: bo cuc tot nhat, moi loai giu toi da (n+1)*q manh (trai truoc)
        let target = best.n + 1;
        let mut by_t: Vec<Vec<Item>> = vec![vec![]; pr.qty.len()];
        for it in &best.items {
            by_t[it.t].push(*it);
        }
        let mut start = Vec::new();
        for (t, v) in by_t.iter_mut().enumerate() {
            v.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
            start.extend(v.iter().take(target * pr.qty[t]).copied());
        }
        let seed = args.seed.wrapping_mul(0x9E3779B97F4A7C15) ^ (0xA5A5_0000 + attempt);
        let mut s = sep::Sep::new(pr, &poles, &hull, &start, GAP, seed);
        loop {
            let goal = best.n + 1;
            let cnt = pr.counts(&s.items);
            let mut need: Vec<usize> = Vec::new();
            for t in 0..pr.qty.len() {
                for _ in cnt[t]..(goal * pr.qty[t]).max(cnt[t]) {
                    need.push(t);
                }
            }
            need.sort_by(|a, b| pr.area[*b].partial_cmp(&pr.area[*a]).unwrap());
            for &t in &need {
                if ctx.stop() {
                    break;
                }
                if !s.insert(t, ctx) {
                    eprintln!("stage2: loai {} khong vua tam o huong nao, dung", t);
                    return;
                }
            }
            if ctx.stop() {
                break;
            }
            if !s.separate(3, 50, ctx) {
                break;
            }
            let before = best.n;
            offer(args, pr, best, &s.items, ctx.work);
            if best.n <= before {
                // S3_E002: kiem tra cuoi that bai du vong tach bao het chong: dung han giai doan 2 (truoc day lap lai toi han)
                eprintln!("stage2: offer khong tang n sau khi tach thanh cong, dung");
                return;
            }
        }
        eprintln!("stage2 attempt {}: total={:.3} colliding={} best={} work={}", attempt, s.total(), s.n_colliding(), best.n, ctx.work - w_start);
        attempt += 1;
    }
    eprintln!("stage2: n {} -> {} work={} t={:.2}s", n0, best.n, ctx.work - w_start, ctx.t0.elapsed().as_secs_f64());
}

fn hull_area(pts: &[P]) -> f64 {
    let mut v: Vec<P> = pts.to_vec();
    v.sort_by(|a, b| (a.x, a.y).partial_cmp(&(b.x, b.y)).unwrap());
    let cross = |o: P, a: P, b: P| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut h: Vec<P> = Vec::new();
    for &p in v.iter() {
        while h.len() >= 2 && cross(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
            h.pop();
        }
        h.push(p);
    }
    let lo = h.len() + 1;
    for &p in v.iter().rev().skip(1) {
        while h.len() >= lo && cross(h[h.len() - 2], h[h.len() - 1], p) <= 0.0 {
            h.pop();
        }
        h.push(p);
    }
    h.pop();
    poly_area(&h)
}

/// Goc (do, trong [0, 90)) can xoay da giac de hop bao truc toa do cua bao loi co dien tich nho nhat.
fn min_bbox_angle(pts: &[P]) -> f64 {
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

/// splitmix64: bo sinh so ngau nhien tat dinh theo seed.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    fn f(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
