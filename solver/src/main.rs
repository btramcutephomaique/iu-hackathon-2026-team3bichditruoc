//! tile_solver: solver xep rap theo huong lat gach (tile), phien 2.
//!
//! Hop dong CLI (xem docs/PROTOCOL.md muc 2):
//!   tile_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]
//!   - --effort   he so luong viec toi da (1.0 = ban nop). Ngan sach tinh bang LUONG VIEC (so phep tinh khoang cach), khong bang giay.
//!   - --seed     hat giong ngau nhien; cung (input, effort, seed) cho cung output.
//!   - --threads  so luong song song (mac dinh 2, env THREADS), moi luong mot seed, lay tot nhat.
//!   - --deadline-s  han dong ho cung (mac dinh 100): het han thi ghi bo cuc tot nhat dang co roi thoat.
//!   Cuoi cung in ra stderr MOT dong:  STATS {"work":..,"cpu_s":..,"deadline_hit":..}
//!
//! Thuat toan (T0): voi moi do cao dai h: dung khoi 1 bo bang greedy -> tim vector lat (chia doi) ->
//! lat len tam, gom moi manh nam tron trong tam (ke ca tu khoi bi cat o bien) -> lap ria bang greedy cho bo n+1, n+2...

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

#[derive(Clone)]
struct Args {
    input: String,
    output: String,
    effort: f64,
    seed: u64,
    deadline_s: f64,
    threads: usize,
}

fn parse_args() -> Args {
    let argv: Vec<String> = env::args().skip(1).collect();
    let mut pos = Vec::new();
    let (mut effort, mut seed, mut deadline_s) = (1.0, 1u64, 100.0);
    // S4_E006: so luong chay song song (moi luong mot seed, lay luong tot nhat); env THREADS ghi de
    let mut threads: usize = env::var("THREADS").ok().and_then(|v| v.parse().ok()).unwrap_or(2);
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--effort" => {
                effort = argv[i + 1].parse().expect("--effort");
                i += 2;
            }
            "--threads" => {
                threads = argv[i + 1].parse().expect("--threads");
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
    Args { input: pos[0].clone(), output: pos[1].clone(), effort, seed, deadline_s, threads: threads.max(1) }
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

/// S4_E006: so bo cua file output dang ghi (dung chung giua cac luong).
static WRITTEN: std::sync::Mutex<usize> = std::sync::Mutex::new(0);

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
        // S4_E006: nhieu luong cung ghi; chi ghi khi vuot moi luong khac (khoa chung)
        let mut g = WRITTEN.lock().unwrap();
        if n > *g {
            *g = n;
            write_out(&args.output, pr, n, &sel);
        }
    }
}

fn main() {
    let cpu0 = ProcessTime::now();
    let args = parse_args();
    fs::write(&args.output, "{\"placements\":[]}\n").expect("khong ghi duoc output");
    let text = fs::read_to_string(&args.input).expect("khong doc duoc input");
    let pr = load(&text);
    // S4_E008: pha A - T luong doc lap chay tile + 1b (luong k seed rieng, luong 0 = --seed); lay bo cuc tot nhat.
    // Pha B - giai doan 2 HOP TAC: moi vong, T luong cung thu chen bo tu CHUNG bo cuc tot nhat (seed khac nhau),
    // het vong lay ket qua tot nhat lam diem xuat phat chung. T = 1 trung hoan toan S4_E001.
    let res: Vec<(Best, (usize, Vec<Item>), Ctx)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..args.threads)
            .map(|k| {
                let mut a = args.clone();
                if k > 0 {
                    a.seed = args.seed.wrapping_mul(0x2545F4914F6CDD1D) ^ (0x7A11_0000 + k as u64);
                }
                let pr = &pr;
                sc.spawn(move || run_a(&a, pr))
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut bi = 0;
    for (k, r) in res.iter().enumerate() {
        if r.0.n > res[bi].0.n {
            bi = k;
        }
    }
    let mut ctxs: Vec<Ctx> = Vec::new();
    let mut best = Best { n: 0, items: Vec::new(), work: 0 };
    let mut tile = (0usize, Vec::new());
    for (k, (b, t, c)) in res.into_iter().enumerate() {
        if k == bi {
            best = b;
            tile = t;
        }
        ctxs.push(c);
    }
    if best.n > 0 {
        let (n, sel) = select(&pr, &best.items);
        write_out(&args.output, &pr, n, &sel);
    }
    if !pr.qty.is_empty() && best.n > 0 {
        stage2_coop(&args, &pr, &mut ctxs, &mut best, &tile);
    }
    let work: u64 = ctxs.iter().map(|c| c.work).sum();
    let hit = ctxs.iter().any(|c| c.hit);
    let cpu_s = cpu0.elapsed().as_secs_f64();
    eprintln!("n={} best_work={} stage1_thread={}", best.n, best.work, bi);
    eprintln!("STATS {{\"work\":{},\"cpu_s\":{:.4},\"deadline_hit\":{},\"best_work\":{}}}", work, cpu_s, hit, best.work);
}

/// Pha A cua mot luong: tile -> 1b. Tra ve bo cuc tot nhat, bo cuc tile (diem xuat phat giai doan 2) va Ctx.
fn run_a(args: &Args, pr: &Prob) -> (Best, (usize, Vec<Item>), Ctx) {
    let limit = (args.effort * WORK_FULL).max(1.0) as u64;
    let mut ctx = Ctx::new(limit, args.deadline_s, GAP);
    let mut best = Best { n: 0, items: Vec::new(), work: 0 };
    let mut tile_best = (0usize, Vec::new());
    if !pr.qty.is_empty() {
        let blocks = solve(args, pr, &mut ctx, &mut best);
        tile_best = (best.n, best.items.clone());
        stage1b(args, pr, &mut ctx, &mut best, &blocks);
    }
    (best, tile_best, ctx)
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
    // S4_E009: khoi m bo tu cap 180 do (m = 2, 3: 4 / 6 bo), thu tu dien tich giam dan tron lan giua cac bo.
    // Chan doan dev e0.1: mat do luoi 0,776 (cap 1 lan) -> 0,788 / 0,793; doi lai luong tu hoa tho hon o mep tam.
    let multi_units: Vec<Vec<Vec<Unit>>> = [2usize, 3]
        .iter()
        .map(|&m| {
            let mut o: Vec<usize> = Vec::new();
            for _ in 0..m {
                o.extend(order.iter().copied());
            }
            o.sort_by(|a, b| pr.area[*b].partial_cmp(&pr.area[*a]).unwrap());
            o.iter().map(|&t| pair_vars[t].clone()).collect()
        })
        .collect();
    let kinds_all = nkinds + multi_units.len();
    let mut cands: Vec<((usize, usize), usize, Vec<Item>)> = Vec::new();
    let mut blocks: Vec<((usize, usize), Vec<Item>, tile::Lattice)> = Vec::new();
    for &h in &hd {
        if ctx.work > limit1 && !cands.is_empty() {
            break;
        }
        if ctx.stop() {
            break;
        }
        for kind0 in 0..kinds_all {
            // khoi nhieu cap (kind0 >= nkinds) xu ly nhu khoi day du (kind 1)
            let kind = if kind0 >= nkinds { 1 } else { kind0 };
            let blk = match kind0 {
                0 => tile::build_block(pr, &order, h, ny, ctx),
                1 => tile::build_block_units(pr, &pair_units, h, ny, ctx),
                k if k >= nkinds => tile::build_block_units(pr, &multi_units[k - nkinds], h, ny, ctx),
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
    let budget = std::env::var("PB_WORK").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(args.effort.sqrt() * WORK1B_FULL).max(0.0) as u64;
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

/// Giai doan 2 (phien 3): them bo n+1 vao bo cuc tot nhat roi tach chong lan kieu sparrow; thanh cong thi thu n+2.
/// Ngan sach rieng: effort * WORK2_FULL, tinh tu luc ket thuc giai doan 1 (khong lay cua tile).
/// S4_E001: `tile` = bo cuc tot nhat cua giai doan 1 truoc 1b (n, items). Lan thu chan xuat phat tu bo cuc tile
/// (giai doan 2 duoc thiet ke cho bo cuc nay; bo cuc 1b da nen chat, it cho chen), lan le tu bo cuc tot nhat.
/// Moi lan thu dem n rieng (cur_n), chi `offer` len best khi vuot best.n.
fn stage2_coop(args: &Args, pr: &Prob, ctxs: &mut Vec<Ctx>, best: &mut Best, tile: &(usize, Vec<Item>)) {
    // S2_WORK: chi de go loi (ghi de ngan sach giai doan 2 MOI LUONG, don vi work); bench khong dat bien nay
    let budget = std::env::var("S2_WORK").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(args.effort * WORK2_FULL).max(1.0) as u64;
    for c in ctxs.iter_mut() {
        c.limit = c.work.saturating_add(budget);
    }
    let poles = sep::make_poles(pr, &pr.orig);
    let hull = hulls(pr);
    let n0 = best.n;
    let t = ctxs.len();
    let mut done = vec![false; t];
    let mut round = 0u64;
    loop {
        let active: Vec<usize> = (0..t).filter(|&k| !done[k] && !ctxs[k].stop()).collect();
        if active.is_empty() {
            break;
        }
        let snap = (best.n, best.items.clone());
        // moi luong mot lan thu; danh so lan thu toan cuc = round * t + k (T = 1: trung S4_E001)
        let outs: Vec<(usize, Option<(usize, Vec<Item>)>, bool)> = std::thread::scope(|sc| {
            let hs: Vec<_> = ctxs
                .iter_mut()
                .enumerate()
                .filter(|(k, _)| active.contains(k))
                .map(|(k, ctx)| {
                    let (poles, hull, snap) = (&poles, &hull, &snap);
                    let attempt = round * t as u64 + k as u64;
                    sc.spawn(move || {
                        let (r, stop_all) = attempt2(args, pr, ctx, poles, hull, snap, tile, attempt);
                        (k, r, stop_all)
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        for (k, r, stop_all) in outs {
            if stop_all {
                done[k] = true;
            }
            if let Some((n, items)) = r {
                if n > best.n {
                    offer(args, pr, best, &items, ctxs[k].work);
                }
            }
        }
        round += 1;
    }
    eprintln!("stage2: n {} -> {} rounds={}", n0, best.n, round);
}

/// Mot lan thu giai doan 2 (than vong lap cua S4_E001): xuat phat tu tile (lan chan, neu best > tile) hoac tu bo cuc tot nhat,
/// chen bo n+1, tach; thanh cong thi tiep n+2... Tra ve (bo cuc tot nhat lan thu nay neu tang n, co dung han luong nay).
fn attempt2(args: &Args, pr: &Prob, ctx: &mut Ctx, poles: &sep::Poles, hull: &[f64], best: &(usize, Vec<Item>), tile: &(usize, Vec<Item>), attempt: u64) -> (Option<(usize, Vec<Item>)>, bool) {
    let from_tile = best.0 > tile.0 && attempt % 2 == 0;
    let (mut cur_n, src) = if from_tile { (tile.0, &tile.1) } else { (best.0, &best.1) };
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
    let mut s = sep::Sep::new(pr, poles, hull, &start, GAP, seed);
    let mut got: Option<(usize, Vec<Item>)> = None;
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
                return (got, true);
            }
        }
        if ctx.stop() || !s.separate(3, 50, ctx) {
            return (got, false);
        }
        let (n_new, sel) = select(pr, &s.items);
        if n_new > cur_n && verify(pr, &sel) {
            cur_n = n_new;
            if cur_n > best.0 {
                got = Some((cur_n, s.items.clone()));
            }
        } else {
            // S3_E002: kiem tra cuoi that bai du vong tach bao het chong: luong nay dung giai doan 2
            return (got, true);
        }
    }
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
