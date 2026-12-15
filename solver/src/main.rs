//! tile_solver: khung (stub) cua solver Rust. CHUA giai bai toan; chi thuc hien hop dong CLI de bench chay duoc.
//!
//! Hop dong CLI (xem docs/PROTOCOL.md muc 2):
//!   tile_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]
//!   - --effort   he so luong viec toi da (1.0 = ban nop). Ngan sach tinh bang LUONG VIEC, khong bang giay.
//!   - --seed     hat giong ngau nhien; cung (input, effort, seed) phai cho cung output.
//!   - --deadline-s  han dong ho cung (mac dinh 100): het han thi ghi bo cuc tot nhat dang co roi thoat.
//!   Cuoi cung in ra stderr dung MOT dong:  STATS {"work":..,"cpu_s":..,"deadline_hit":..}
//!
//! Hien tai: doc input, ghi output rong hop le (n = 0).

use cpu_time::ProcessTime;
use std::{env, fs, process};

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
            "--effort" => { effort = argv[i + 1].parse().expect("--effort"); i += 2; }
            "--seed" => { seed = argv[i + 1].parse().expect("--seed"); i += 2; }
            "--deadline-s" => { deadline_s = argv[i + 1].parse().expect("--deadline-s"); i += 2; }
            _ => { pos.push(argv[i].clone()); i += 1; }
        }
    }
    if pos.len() != 2 {
        eprintln!("cach dung: tile_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]");
        process::exit(2);
    }
    Args { input: pos[0].clone(), output: pos[1].clone(), effort, seed, deadline_s }
}

fn main() {
    let cpu0 = ProcessTime::now();
    let args = parse_args();
    let text = fs::read_to_string(&args.input).expect("khong doc duoc input");
    let problem: serde_json::Value = serde_json::from_str(&text).expect("input khong phai JSON");
    let _n_types = problem["pieces"].as_array().map(|a| a.len()).unwrap_or(0);
    let _ = (args.effort, args.seed, args.deadline_s);

    // TODO (E001): xay khoi, tim vector lat, lat len tam, xu ly rim.
    fs::write(&args.output, "{\"placements\":[]}\n").expect("khong ghi duoc output");

    let cpu_s = cpu0.elapsed().as_secs_f64();
    eprintln!("STATS {{\"work\":0,\"cpu_s\":{:.4},\"deadline_hit\":false}}", cpu_s);
}
