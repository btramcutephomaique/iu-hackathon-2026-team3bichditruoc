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
const WORK_FULL: f64 = 4.0e8;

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
    let mut pr = Prob { l, w, ids: vec![], qty: vec![], area: vec![], circ: vec![], forms: vec![] };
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
        } else {
            let pts: Vec<P> = p["vertices"].as_array().expect("vertices").iter().map(|q| P { x: q[0].as_f64().unwrap(), y: q[1].as_f64().unwrap() }).collect();
            pr.area.push(poly_area(&pts));
            pr.forms.push([0.0, 90.0, 180.0, 270.0].iter().map(|&a| Form::from_poly(&pts, a)).collect());
            pr.circ.push(false);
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
    /// luong viec luc tim duoc bo cuc tot nhat (de hieu chinh effort)
    work: u64,
}

fn offer(args: &Args, pr: &Prob, best: &mut Best, items: &[Item], work: u64) {
    let (n, sel) = select(pr, items);
    if n > best.n && verify(pr, &sel) {
        best.n = n;
        best.work = work;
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
    let mut best = Best { n: 0, work: 0 };

    if !pr.qty.is_empty() {
        solve(&args, &pr, &mut ctx, &mut best);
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
    // ung vien: (khoa, loai khoi 0 = 1 bo / 1 = cap 180, cach lat)
    let mut cands: Vec<((usize, usize), usize, tile::Tiling)> = Vec::new();
    for &h in &hd {
        if ctx.work > limit1 && !cands.is_empty() {
            break;
        }
        if ctx.stop() {
            break;
        }
        for kind in 0..2 {
            let blk = if kind == 0 { tile::build_block(pr, &order, h, ny, ctx) } else { tile::build_block_units(pr, &pair_units, h, ny, ctx) };
            let Some(blk) = blk else { continue };
            let Some(til) = tile::best_tiling(pr, &blk, nb, ctx) else { continue };
            let k = pr.key(&til.pool);
            offer(args, pr, best, &til.pool, ctx.work);
            cands.push((k, kind, til));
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
        let kind = rng.below(2);
        let blk = if kind == 0 {
            tile::build_block(pr, &ord, h, nyr, ctx)
        } else {
            let pu: Vec<Vec<Unit>> = ord.iter().map(|&t| pair_vars[t].clone()).collect();
            tile::build_block_units(pr, &pu, h, nyr, ctx)
        };
        let Some(blk) = blk else { continue };
        let Some(til) = tile::best_tiling(pr, &blk, nb, ctx) else { continue };
        let k = pr.key(&til.pool);
        offer(args, pr, best, &til.pool, ctx.work);
        cands.push((k, kind, til));
    }
    eprintln!("stage1: cands={} work={} t={:.2}s best={}", cands.len(), ctx.work, ctx.t0.elapsed().as_secs_f64(), best.n);
    cands.sort_by(|a, b| b.0.cmp(&a.0));
    let mut rim_cands: Vec<((usize, usize), Vec<Item>)> = cands.iter().map(|(k, _, t)| (*k, t.pool.clone())).collect();

    // E003: ghep hai luoi theo chieu dai giua cac cach lat tot nhat (tot nhat moi loai khoi + tot nhat chung, toi da 4).
    let mut top: Vec<usize> = Vec::new();
    for kind in 0..2 {
        if let Some(i) = cands.iter().position(|c| c.1 == kind) {
            top.push(i);
        }
    }
    for i in 0..cands.len() {
        if top.len() >= 4 {
            break;
        }
        if !top.contains(&i) {
            top.push(i);
        }
    }
    let limit2 = (ctx.limit as f64 * 0.5) as u64;
    let others: Vec<&tile::Tiling> = cands.iter().map(|c| &c.2).collect();
    for &i in &top {
        if ctx.work > limit2 || ctx.stop() {
            break;
        }
        if let Some((items, k)) = tile::compose(pr, &cands[i].2, &others, ctx) {
            offer(args, pr, best, &items, ctx.work);
            rim_cands.push((k, items));
        }
    }
    eprintln!("compose: work={} t={:.2}s best={}", ctx.work, ctx.t0.elapsed().as_secs_f64(), best.n);
    rim_cands.sort_by(|a, b| b.0.cmp(&a.0));
    for (_, pool) in &rim_cands {
        if ctx.stop() {
            break;
        }
        let items = tile::rim_fill(pr, pool, ny, ctx);
        offer(args, pr, best, &items, ctx.work);
    }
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
