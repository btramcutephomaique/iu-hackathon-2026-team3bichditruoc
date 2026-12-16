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

mod cell;
mod geom;
mod layout;
mod pblock;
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
/// Phien 4 (S4_E001): luong viec RIENG cua giai doan 1b (toi uu cot tuan hoan) o effort 1.0; o effort e dung sqrt(e) * WORK1B_FULL
/// (1b can ~1e8 work moi thu duoc vai %; tuyen tinh thi dev e0.1 chi co 4e7, khong thay tac dung).
const WORK1B_FULL: f64 = 4.0e8;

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
        let blocks = solve(&args, &pr, &mut ctx, &mut best);
        let tile_best = (best.n, best.items.clone());
        // S4_E003: giai doan 1c (o tuan hoan 2D tu do) thay 1b. CELL_MODE (chi de sang loc): 1b | both
        match std::env::var("CELL_MODE").as_deref() {
            Ok("1b") => stage1b(&args, &pr, &mut ctx, &mut best, &blocks),
            Ok("both") => {
                stage1c(&args, &pr, &mut ctx, &mut best, 0.5);
                stage1b(&args, &pr, &mut ctx, &mut best, &blocks);
            }
            _ => stage1c(&args, &pr, &mut ctx, &mut best, 1.0),
        }
        stage2(&args, &pr, &mut ctx, &mut best, &tile_best);
    }

    let cpu_s = cpu0.elapsed().as_secs_f64();
    eprintln!("n={} best_work={}", best.n, best.work);
    eprintln!("STATS {{\"work\":{},\"cpu_s\":{:.4},\"deadline_hit\":{},\"best_work\":{}}}", ctx.work, cpu_s, ctx.hit, best.work);
}

/// Tra ve cac khoi day du bo (loai 0/1) kem luoi, xep theo khoa giam dan: diem xuat phat giai doan 1b.
fn solve(args: &Args, pr: &Prob, ctx: &mut Ctx, best: &mut Best) -> Vec<((usize, usize), Vec<Item>, tile::Lattice)> {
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
    let mut blocks: Vec<((usize, usize), Vec<Item>, tile::Lattice)> = Vec::new();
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
            let Some((pool, lat)) = tile::best_tiling(pr, &blk, nb, ctx) else { continue };
            let k = if kind == 2 { key_big(&pool) } else { pr.key(&pool) };
            offer(args, pr, best, &pool, ctx.work);
            if kind < 2 {
                blocks.push((k, blk, lat));
            }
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
        let Some((pool, lat)) = tile::best_tiling(pr, &blk, nb, ctx) else { continue };
        let k = if kind == 2 { key_big(&pool) } else { pr.key(&pool) };
        offer(args, pr, best, &pool, ctx.work);
        if kind < 2 {
            blocks.push((k, blk, lat));
        }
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
    blocks.sort_by(|a, b| b.0.cmp(&a.0));
    blocks
}

fn hulls(pr: &Prob) -> Vec<f64> {
    (0..pr.qty.len())
        .map(|t| match &pr.orig[t] {
            Some(p) => hull_area(p),
            None => pr.area[t],
        })
        .collect()
}

/// Lat khoi (da chuan hoa) theo luoi voi 16 do dich, chon bo cuc co khoa lon nhat.
fn tile_best_offset(pr: &Prob, blk: &[Item], lat: &tile::Lattice, ctx: &mut Ctx) -> Vec<Item> {
    let mut bestp: Option<((usize, usize), Vec<Item>)> = None;
    for fx in [0.0, 0.25, 0.5, 0.75] {
        for fy in [0.0, 0.25, 0.5, 0.75] {
            let pool = tile::tile(pr, blk, lat, -fx * lat.ax, -fy * lat.by);
            ctx.work += (pool.len() / 4) as u64 + 1;
            let k = pr.key(&pool);
            if bestp.as_ref().is_none_or(|(bk, _)| k > *bk) {
                bestp = Some((k, pool));
            }
        }
    }
    bestp.map(|b| b.1).unwrap_or_default()
}

/// Giai doan 1b (S4_E001): thu nho o luoi cua khoi tot nhat tung buoc nho, tach chong lan co anh tuan hoan;
/// moi lan thanh cong thi lat lai, lap ria va offer. Ngan sach rieng effort * WORK1B_FULL.
fn stage1b(args: &Args, pr: &Prob, ctx: &mut Ctx, best: &mut Best, blocks: &[((usize, usize), Vec<Item>, tile::Lattice)]) {
    // PB_WORK: chi de sang loc (ghi de ngan sach giai doan 1b, don vi work); bench khong dat bien nay
    let mut budget = std::env::var("PB_WORK").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(args.effort.sqrt() * WORK1B_FULL).max(0.0) as u64;
    if std::env::var("CELL_MODE").as_deref() == Ok("both") {
        budget /= 2;
    }
    if budget == 0 || blocks.is_empty() {
        return;
    }
    let w_start = ctx.work;
    ctx.limit = ctx.work.saturating_add(budget);
    let poles = sep::make_poles(pr, &pr.orig);
    let hull = hulls(pr);
    let n0 = best.n;
    // cot cua toi da 4 khoi tot nhat (theo khoa): lat khoi len tam, lay cac manh co mep trai trong [x0, x0 + ax)
    // (tiling bat bien theo (ax, 0))
    let mut cols: Vec<(usize, Vec<Item>, f64)> = Vec::new();
    for (bi, (_, blk, lat)) in blocks.iter().take(4).enumerate() {
        let pool = tile_best_offset(pr, blk, lat, ctx);
        let bw = tile::block_bb(blk).w();
        let x0 = bw.min(pr.l - lat.ax - bw).max(0.0);
        let col: Vec<Item> = pool
            .iter()
            .filter(|it| it.bb.x0 >= x0 && it.bb.x0 < x0 + lat.ax)
            .map(|it| Item { t: it.t, r: it.r, x: it.x - x0, y: it.y, bb: it.bb.shift(-x0, 0.0) })
            .collect();
        if !col.is_empty() {
            cols.push((bi, col, lat.ax));
        }
    }
    // Chon 2 cot it manh nhat trong 4 khoi dau (sang loc: cot 240 manh an nua ngan sach ma chi thu 3,9 %, cot 40 manh thu 12 %).
    // PB_SEL (chi de sang loc): key = 2 khoi dau theo khoa; one = 1 cot it manh nhat
    let sel = std::env::var("PB_SEL").unwrap_or_else(|_| "small".to_string());
    if sel != "key" {
        cols.sort_by_key(|c| (c.1.len(), c.0));
    }
    let nblk = cols.len().min(if sel == "one" { 1 } else { 2 });
    for (bi, (_, col, p0)) in cols.iter().take(nblk).enumerate() {
        if ctx.stop() {
            break;
        }
        // moi cot mot phan ngan sach con lai
        let share = (ctx.limit - ctx.work) / (nblk - bi) as u64;
        let lim_save = ctx.limit;
        ctx.limit = ctx.work + share;
        let seed = args.seed.wrapping_mul(0x9E3779B97F4A7C15) ^ (0x5EED_1B00 + bi as u64);
        let mut pb = pblock::PB::new(pr, &poles, &hull, col, *p0, GAP, seed);
        let p0 = pb.p;
        let mut s = 0.01;
        let mut fails = 0;
        let mut ok_steps = 0;
        while !ctx.stop() && s >= 0.00099 {
            let save = (pb.items.clone(), pb.p);
            pb.shrink(s);
            if pb.separate(2, 30, ctx) {
                ok_steps += 1;
                fails = 0;
                let mut bestp: Option<((usize, usize), Vec<Item>)> = None;
                for k in 0..8 {
                    let pool = pb.tile_sheet(pb.p * k as f64 / 8.0);
                    ctx.work += (pool.len() / 4) as u64 + 1;
                    let kk = pr.key(&pool);
                    if bestp.as_ref().is_none_or(|(bk, _)| kk > *bk) {
                        bestp = Some((kk, pool));
                    }
                }
                let pool = bestp.unwrap().1;
                let items = tile::rim_fill(pr, &pool, 24, ctx);
                if std::env::var("SEP_DEBUG").is_ok() {
                    eprintln!("  1b ok: P={:.1} col={} pool={:?} rim={:?} work={}", pb.p, pb.items.len(), pr.key(&pool), pr.key(&items), ctx.work - w_start);
                }
                offer(args, pr, best, &items, ctx.work);
            } else {
                if std::env::var("SEP_DEBUG").is_ok() {
                    eprintln!("  1b fail: s={:.4} work={}", s, ctx.work - w_start);
                }
                pb.items = save.0;
                pb.p = save.1;
                fails += 1;
                if fails >= 2 {
                    s *= 0.5;
                    fails = 0;
                }
            }
        }
        eprintln!("stage1b blk {}: col={} P {:.1} -> {:.1} ({:.2}%), steps={} best={}", bi, pb.items.len(), p0, pb.p, 100.0 * (1.0 - pb.p / p0), ok_steps, best.n);
        ctx.limit = lim_save;
    }
    eprintln!("stage1b: n {} -> {} work={} t={:.2}s", n0, best.n, ctx.work - w_start, ctx.t0.elapsed().as_secs_f64());
}

/// Giai doan 1c (S4_E003): o tuan hoan 2D tu do chua k bo, dat ngau nhien, tach chong lan co anh, roi nen o
/// (co x / co y luan phien, buoc 1 % -> 0,1 %). Moi lan thanh cong: lat o len tam theo luoi, lap ria, offer.
/// Ngan sach = frac * sqrt(effort) * WORK1B_FULL (bang 1b).
fn stage1c(args: &Args, pr: &Prob, ctx: &mut Ctx, best: &mut Best, frac: f64) {
    let budget = (frac * std::env::var("PB_WORK").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(args.effort.sqrt() * WORK1B_FULL)).max(0.0) as u64;
    if budget == 0 {
        return;
    }
    let dbg = std::env::var("SEP_DEBUG").is_ok();
    let w_start = ctx.work;
    let lim_all = ctx.work.saturating_add(budget);
    let poles = sep::make_poles(pr, &pr.orig);
    let hull = hulls(pr);
    let n0 = best.n;
    let npc: usize = pr.qty.iter().sum();
    // CELL_CFG (chi de sang loc): danh sach cau hinh, "cK" = cot cao W chua K bo (tuan hoan theo x),
    // "pK" = o 2D tuan hoan chua K bo. Bo cau hinh co qua nhieu manh hoac o hep hon manh.
    let rho0: f64 = std::env::var("CELL_RHO").ok().and_then(|v| v.parse().ok()).unwrap_or(0.55);
    let dmin_w = (0..pr.qty.len()).map(|t| pr.forms[t].iter().map(|f| f.w).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
    let dmin_h = (0..pr.qty.len()).map(|t| pr.forms[t].iter().map(|f| f.h).fold(f64::MAX, f64::min)).fold(0.0, f64::max);
    // S4_E004: mac dinh "fit" = mot cot duy nhat, k chon theo do khop tam: k nao can mat do cot thap nhat de
    // co n+1 bo chi bang c cot lat (rong dich (L - lan)/c, c = ceil((n+1)/k)), dung toan bo ngan sach.
    let mut cfg_s = std::env::var("CELL_CFG").unwrap_or_else(|_| "fit".to_string());
    if cfg_s == "fit" {
        let mut bk: Option<(f64, usize)> = None;
        for k in 1..=6usize {
            if k > 1 && k * npc > 120 {
                break;
            }
            let c = (n0 + 1).div_ceil(k);
            let ax_t = (pr.l - dmin_w) / c as f64;
            if ax_t < 1.1 * dmin_w + GAP {
                continue;
            }
            let rho_t = k as f64 * pr.set_area() / (ax_t * pr.w);
            if dbg {
                eprintln!("  1c fit: k={} c={} ax_t={:.1} rho_t={:.3}", k, c, ax_t, rho_t);
            }
            if bk.is_none_or(|(r, _)| rho_t < r - 1e-9) {
                bk = Some((rho_t, k));
            }
        }
        cfg_s = match bk {
            Some((_, k)) => format!("c{}", k),
            None => String::new(),
        };
    }
    let cfgs: Vec<(bool, usize)> = cfg_s
        .split(',')
        .filter_map(|v| {
            let v = v.trim();
            let k: usize = v.get(1..)?.parse().ok()?;
            let col = v.starts_with('c');
            if k * npc > 120 && k > 1 {
                return None;
            }
            if col && k as f64 * pr.set_area() / rho0 / pr.w < 1.1 * dmin_w + GAP && k * npc <= 120 && std::env::var("CELL_CFG").is_ok() {
                return None;
            }
            Some((col, k))
        })
        .collect();
    for (ci, &(col, k)) in cfgs.iter().enumerate() {
        if ctx.work >= lim_all || ctx.hit {
            break;
        }
        let share = (lim_all - ctx.work) / (cfgs.len() - ci) as u64;
        ctx.limit = ctx.work + share;
        let ac = k as f64 * pr.set_area() / rho0;
        let (ax, by, wy) = if col {
            ((ac / pr.w).max(1.1 * dmin_w + GAP), 1.0e7, Some(pr.w))
        } else {
            let m = (pr.w / ac.sqrt()).round().max(1.0);
            let mut by = (pr.w / m).max(1.1 * dmin_h + GAP);
            let mut ax = ac / by;
            if ax < 1.1 * dmin_w + GAP {
                ax = 1.1 * dmin_w + GAP;
                by = (ac / ax).max(1.1 * dmin_h + GAP);
            }
            (ax, by, None)
        };
        let mut types = Vec::new();
        for _ in 0..k {
            for t in 0..pr.qty.len() {
                for _ in 0..pr.qty[t] {
                    types.push(t);
                }
            }
        }
        types.sort_by(|a, b| pr.area[*b].partial_cmp(&pr.area[*a]).unwrap());
        let seed = args.seed.wrapping_mul(0x9E3779B97F4A7C15) ^ (0xCE11_0000 + ci as u64);
        let mut c = cell::Cell::new(pr, &poles, &hull, &types, tile::Lattice { ax, bx: 0.0, by }, wy, GAP, seed);
        // tach ban dau; that bai thi no o 5 %
        let mut ok = false;
        for _ in 0..8 {
            if c.separate(2, 30, ctx) {
                ok = true;
                break;
            }
            if ctx.stop() {
                break;
            }
            c.transform(1.05, if col { 1.0 } else { 1.05 }, 0.0);
        }
        let a0 = c.area();
        if dbg {
            eprintln!("  1c col={} k={} init ok={} cell {:.0}x{:.0} rho={:.3} work={}", col, k, ok, c.lat.ax, c.lat.by, k as f64 * pr.set_area() / a0, ctx.work - w_start);
        }
        if !ok {
            continue;
        }
        let try_offer = |c: &cell::Cell, ctx: &mut Ctx, best: &mut Best| {
            let pool = c.tile_sheet(ctx);
            let items = tile::rim_fill(pr, &pool, 24, ctx);
            if dbg {
                eprintln!("  1c ok: cell {:.1}x{:.1} bx={:.1} rho={:.3} pool={:?} rim={:?}", c.lat.ax, c.lat.by, c.lat.bx, k as f64 * pr.set_area() / c.area(), pr.key(&pool), pr.key(&items));
            }
            offer(args, pr, best, &items, ctx.work);
        };
        // rong dich cua cot cho n+1 bo (chi tinh cot lat); con xa dich (> 8 %) thi bo qua offer (lat + lap ria ton work)
        let target = |c: &cell::Cell, n: usize| -> f64 {
            let x0 = c.items.iter().map(|it| it.bb.x0).fold(f64::MAX, f64::min);
            let x1 = c.items.iter().map(|it| it.bb.x1).fold(f64::MIN, f64::max);
            let over = (x1 - x0 - c.lat.ax).max(0.0);
            (pr.l - over) / (n + 1).div_ceil(k) as f64
        };
        try_offer(&c, ctx, best);
        let mut s = 0.03;
        let mut dir = 0usize;
        let mut fails = 0;
        let mut ok_steps = 0;
        while !ctx.stop() && s >= 0.00099 {
            let save = (c.items.clone(), c.lat);
            let (fx, fy) = if dir == 0 || col { (1.0 - s, 1.0) } else { (1.0, 1.0 - s) };
            // khong de o nho hon manh
            if c.lat.ax * fx < dmin_w + GAP || (!col && c.lat.by * fy < dmin_h + GAP) {
                fails += 1;
                dir ^= 1;
                if fails >= 2 {
                    s *= 0.5;
                    fails = 0;
                }
                continue;
            }
            c.transform(fx, fy, 0.0);
            if c.separate(2, 30, ctx) {
                ok_steps += 1;
                fails = 0;
                if !col || c.lat.ax <= 1.08 * target(&c, best.n) {
                    try_offer(&c, ctx, best);
                }
            } else {
                c.items = save.0;
                c.lat = save.1;
                fails += 1;
                if fails >= 2 {
                    s *= 0.5;
                    fails = 0;
                }
            }
            dir ^= 1;
        }
        eprintln!("stage1c col={} k={} target={:.0}: cell {:.0}x{:.0} rho {:.3} -> {:.3}, steps={} best={}", col, k, target(&c, best.n), c.lat.ax, c.lat.by, k as f64 * pr.set_area() / a0, k as f64 * pr.set_area() / c.area(), ok_steps, best.n);
    }
    ctx.limit = lim_all;
    eprintln!("stage1c: n {} -> {} work={} t={:.2}s", n0, best.n, ctx.work - w_start, ctx.t0.elapsed().as_secs_f64());
}

/// Giai doan 2 (phien 3): them bo n+1 vao bo cuc tot nhat roi tach chong lan kieu sparrow; thanh cong thi thu n+2.
/// Ngan sach rieng: effort * WORK2_FULL, tinh tu luc ket thuc giai doan 1 (khong lay cua tile).
/// S4_E001: `tile` = bo cuc tot nhat cua giai doan 1 truoc 1b (n, items). Lan thu chan xuat phat tu bo cuc tile
/// (giai doan 2 duoc thiet ke cho bo cuc nay; bo cuc 1b da nen chat, it cho chen), lan le tu bo cuc tot nhat.
/// Moi lan thu dem n rieng (cur_n), chi `offer` len best khi vuot best.n.
fn stage2(args: &Args, pr: &Prob, ctx: &mut Ctx, best: &mut Best, tile: &(usize, Vec<Item>)) {
    // S2_WORK: chi de go loi (ghi de ngan sach giai doan 2, don vi work); bench khong dat bien nay
    let budget = std::env::var("S2_WORK").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(args.effort * WORK2_FULL).max(1.0) as u64;
    ctx.limit = ctx.work.saturating_add(budget);
    let w_start = ctx.work;
    let poles = sep::make_poles(pr, &pr.orig);
    let hull = hulls(pr);
    let n0 = best.n;
    let mut attempt = 0u64;
    while !ctx.stop() {
        // diem xuat phat: bo cuc tile (lan chan) hoac tot nhat (lan le), moi loai giu toi da (n+1)*q manh (trai truoc)
        let from_tile = best.n > tile.0 && attempt % 2 == 0;
        let (mut cur_n, src) = if from_tile { (tile.0, &tile.1) } else { (best.n, &best.items) };
        let target = cur_n + 1;
        let mut by_t: Vec<Vec<Item>> = vec![vec![]; pr.qty.len()];
        for it in src {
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
            let goal = cur_n + 1;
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
            let (n_new, sel) = select(pr, &s.items);
            if n_new > cur_n && verify(pr, &sel) {
                cur_n = n_new;
                offer(args, pr, best, &s.items, ctx.work);
            } else {
                // S3_E002: kiem tra cuoi that bai du vong tach bao het chong: dung han giai doan 2 (truoc day lap lai toi han)
                eprintln!("stage2: offer khong tang n sau khi tach thanh cong, dung");
                return;
            }
        }
        eprintln!("stage2 attempt {} (from_tile={}): total={:.3} colliding={} cur={} best={} work={}", attempt, from_tile, s.total(), s.n_colliding(), cur_n, best.n, ctx.work - w_start);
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
