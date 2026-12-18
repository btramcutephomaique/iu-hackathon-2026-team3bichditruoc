//! CLI:
//!   nesting solve <input.json> <output.json> [--h 1.0] [--angles 4] [--svg out.svg]
//!   nesting check <input.json> <output.json>
//!   nesting bench <list.txt> [--out results.csv] [--svg-dir dir] [--sol-dir dir] [--h ..] [--angles ..]
use nesting::checker::{check, score};
use nesting::model::*;
use nesting::solver::raster_blf::{Params, RasterBlf};
use nesting::solver::Solver;
use rayon::prelude::*;
use std::time::Instant;

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

fn params(args: &[String]) -> Params {
    let mut p = Params::default();
    if let Some(h) = flag(args, "--h") {
        p.h = h.parse().expect("--h");
    }
    if args.iter().any(|a| a == "--exact-cells") {
        p.exact_cells = true;
    }
    if let Some(c) = flag(args, "--fallback-angles") {
        p.fallback_angles = c.parse().expect("--fallback-angles");
    }
    if let Some(c) = flag(args, "--ls-iters") {
        p.ls_iters = c.parse().expect("--ls-iters");
    }
    if let Some(c) = flag(args, "--block") {
        p.block_max = c.parse().expect("--block");
    }
    if let Some(c) = flag(args, "--sep-iters") {
        p.sep_iters = c.parse().expect("--sep-iters");
    }
    if let Some(c) = flag(args, "--configs") {
        p.configs = c.parse().expect("--configs");
    }
    if let Some(a) = flag(args, "--angles") {
        p.n_angles = a.parse().expect("--angles");
    }
    p
}

struct Row {
    file: String,
    types: usize,
    pieces: usize,
    maxv: usize,
    set_area: f64,
    n_ub: usize,
    n: usize,
    valid: bool,
    min_gap: f64,
    secs: f64,
    err: String,
}

fn run_one(path: &str, solver: &RasterBlf, svg: Option<String>, sol_out: Option<String>) -> Row {
    let inst = match Instance::load(path) {
        Ok(i) => i,
        Err(e) => {
            return Row { file: path.into(), types: 0, pieces: 0, maxv: 0, set_area: 0.0, n_ub: 0, n: 0, valid: false, min_gap: 0.0, secs: 0.0, err: e }
        }
    };
    let t0 = Instant::now();
    let sol = solver.solve(&inst);
    let secs = t0.elapsed().as_secs_f64();
    // re-parse the written JSON so rounding to 10 decimals is part of the check
    let json = sol.to_json();
    let sol2: Solution = serde_json::from_str(&json).expect("own output must parse");
    let rep = check(&inst, &sol2, 1e-6);
    if let Some(p) = sol_out {
        std::fs::write(p, &json).unwrap();
    }
    if let Some(p) = svg {
        let sc = score(&inst, rep.n);
        let title = format!("{path}  n={} n_ub={} WA={:.0} valid={}", rep.n, sc.n_ub, sc.wa, rep.valid);
        std::fs::write(p, nesting::svg::render(&inst, &sol2, &title)).unwrap();
    }
    Row {
        file: path.into(),
        types: inst.types.len(),
        pieces: inst.pieces_per_set(),
        maxv: inst.max_vertices(),
        set_area: inst.set_area(),
        n_ub: inst.n_ub(),
        n: rep.n,
        valid: rep.valid,
        min_gap: rep.min_gap,
        secs,
        err: rep.errors.first().cloned().unwrap_or_default(),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("");
    match cmd {
        "solve" => {
            let solver = RasterBlf { p: params(&args) };
            let r = run_one(&args[2], &solver, flag(&args, "--svg"), Some(args[3].clone()));
            println!("n={} n_ub={} valid={} min_gap={:.4} time={:.2}s {}", r.n, r.n_ub, r.valid, r.min_gap, r.secs, r.err);
        }
        "check" => {
            let inst = Instance::load(&args[2]).unwrap();
            let sol = Solution::load(&args[3]).unwrap();
            let rep = check(&inst, &sol, 1e-6);
            let sc = score(&inst, rep.n);
            println!("valid={} n={} n_ub={} A={:.3} WA={:.3} min_gap={:.6} shape_err={:.2e}", rep.valid, rep.n, sc.n_ub, sc.set_area, sc.wa, rep.min_gap, rep.max_shape_err);
            for e in &rep.errors {
                println!("  {e}");
            }
            if let Some(p) = flag(&args, "--svg") {
                let util = 100.0 * rep.n as f64 * sc.set_area / (inst.l * inst.w);
                let title = format!("{}  n={} n_ub={} vai dung {:.2}% valid={}", flag(&args, "--title").unwrap_or(args[2].clone()), rep.n, sc.n_ub, util, rep.valid);
                std::fs::write(p, nesting::svg::render(&inst, &sol, &title)).unwrap();
            }
            std::process::exit(if rep.valid { 0 } else { 1 });
        }
        "bench" => {
            let list = std::fs::read_to_string(&args[2]).unwrap();
            let files: Vec<String> = list.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
            let solver = RasterBlf { p: params(&args) };
            let svg_dir = flag(&args, "--svg-dir");
            let sol_dir = flag(&args, "--sol-dir");
            for d in [&svg_dir, &sol_dir].into_iter().flatten() {
                std::fs::create_dir_all(d).unwrap();
            }
            let stem = |f: &str| std::path::Path::new(f).file_stem().unwrap().to_string_lossy().to_string();
            let rows: Vec<Row> = files
                .par_iter()
                .map(|f| {
                    let svg = svg_dir.as_ref().map(|d| format!("{d}/{}.svg", stem(f)));
                    let so = sol_dir.as_ref().map(|d| format!("{d}/{}.json", stem(f)));
                    run_one(f, &solver, svg, so)
                })
                .collect();
            let mut csv = String::from("file,types,pieces,max_vertices,set_area,n_ub,n,n_over_ub,util_pct,valid,min_gap,secs,error\n");
            println!("{:<28} {:>3} {:>4} {:>4} {:>11} {:>5} {:>5} {:>6} {:>6} {:>5} {:>7} {:>7}", "file", "typ", "pcs", "maxv", "A(mm2)", "n_ub", "n", "n/ub", "util%", "ok", "gap", "secs");
            for r in &rows {
                let ratio = if r.n_ub > 0 { r.n as f64 / r.n_ub as f64 } else { 0.0 };
                let util = 100.0 * r.n as f64 * r.set_area / (6000.0 * 1500.0);
                println!("{:<28} {:>3} {:>4} {:>4} {:>11.0} {:>5} {:>5} {:>6.3} {:>6.2} {:>5} {:>7.4} {:>7.2} {}", stem(&r.file), r.types, r.pieces, r.maxv, r.set_area, r.n_ub, r.n, ratio, util, r.valid, r.min_gap, r.secs, r.err);
                csv.push_str(&format!("{},{},{},{},{:.3},{},{},{:.4},{:.3},{},{:.6},{:.3},\"{}\"\n", r.file, r.types, r.pieces, r.maxv, r.set_area, r.n_ub, r.n, ratio, util, r.valid, r.min_gap, r.secs, r.err.replace('"', "'")));
            }
            let nv = rows.iter().filter(|r| !r.valid).count();
            let mean_ratio: f64 = rows.iter().map(|r| r.n as f64 / r.n_ub.max(1) as f64).sum::<f64>() / rows.len() as f64;
            let mean_util: f64 = rows.iter().map(|r| 100.0 * r.n as f64 * r.set_area / (6000.0 * 1500.0)).sum::<f64>() / rows.len() as f64;
            let mean_n: f64 = rows.iter().map(|r| r.n as f64).sum::<f64>() / rows.len() as f64;
            let mut t: Vec<f64> = rows.iter().map(|r| r.secs).collect();
            t.sort_by(|a, b| a.total_cmp(b));
            let p = |q: f64| t[((t.len() - 1) as f64 * q).round() as usize];
            println!("\nfiles={} invalid={} mean_n={:.2} mean_n/n_ub={:.4} mean_util={:.2}% time median={:.2}s p95={:.2}s max={:.2}s", rows.len(), nv, mean_n, mean_ratio, mean_util, p(0.5), p(0.95), p(1.0));
            if let Some(o) = flag(&args, "--out") {
                std::fs::write(o, csv).unwrap();
            }
        }
        _ => eprintln!("usage: nesting solve|check|bench ... (see src/main.rs)"),
    }
}
