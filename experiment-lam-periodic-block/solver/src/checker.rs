//! Independent validity checker + scorer, pure vector geometry (no raster).
//! Rules (from the brief): complete sets only, rigid motion (rotation, no flip),
//! same vertex order, inside [0,L]x[0,W], pairwise gap >= 1 mm.
use crate::geom::*;
use crate::model::*;
use std::collections::BTreeMap;

pub const GAP: f64 = 1.0;

#[derive(Debug, Clone)]
pub struct CheckReport {
    pub valid: bool,
    pub n: usize,
    pub errors: Vec<String>,
    pub min_gap: f64,
    pub max_shape_err: f64,
}

pub struct Score {
    pub set_area: f64,
    pub n_ub: usize,
    pub wa: f64,
}

pub fn score(inst: &Instance, n: usize) -> Score {
    let a = inst.set_area();
    Score { set_area: a, n_ub: inst.n_ub(), wa: inst.l * inst.w - n as f64 * a }
}

enum Geo {
    Poly(Vec<Pt>),
    Circ(Pt, f64),
}

/// `tol`: numeric tolerance (official checker: 1e-6 mm).
pub fn check(inst: &Instance, sol: &Solution, tol: f64) -> CheckReport {
    let mut errors: Vec<String> = vec![];
    let mut max_shape_err: f64 = 0.0;
    let mut geos: Vec<(Geo, BBox)> = vec![];
    let mut counts: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let nt = inst.types.len();
    for (k, p) in sol.placements.iter().enumerate() {
        let Some(t) = inst.type_index(&p.piece_id) else {
            errors.push(format!("#{k}: unknown piece_id {}", p.piece_id));
            continue;
        };
        counts.entry(p.set_id).or_insert_with(|| vec![0; nt])[t] += 1;
        let ty = &inst.types[t];
        let g = match (&ty.shape, &p.vertices, &p.center) {
            (Shape::Circle(r), _, Some(c)) => Geo::Circ(*c, *r),
            (Shape::Polygon(v), Some(w), _) => {
                if v.len() != w.len() {
                    errors.push(format!("#{k} ({}): {} vertices, expected {}", p.piece_id, w.len(), v.len()));
                    continue;
                }
                let e = rigid_error(v, w);
                max_shape_err = max_shape_err.max(e);
                if e > tol {
                    errors.push(format!("#{k} ({}): not a rotation+translation of input (err {e:.3e})", p.piece_id));
                }
                Geo::Poly(w.clone())
            }
            _ => {
                errors.push(format!("#{k} ({}): wrong geometry field", p.piece_id));
                continue;
            }
        };
        let bb = match &g {
            Geo::Poly(w) => BBox::of(w),
            Geo::Circ(c, r) => BBox::circle(*c, *r),
        };
        if bb.min[0] < -tol || bb.min[1] < -tol || bb.max[0] > inst.l + tol || bb.max[1] > inst.w + tol {
            errors.push(format!("#{k} ({}): outside fabric, bbox {:?}", p.piece_id, bb));
        }
        geos.push((g, bb));
    }
    // complete sets
    let mut n = 0;
    for (sid, c) in &counts {
        let ok = c.iter().zip(&inst.types).all(|(x, t)| *x == t.quantity);
        if ok {
            n += 1;
        } else {
            errors.push(format!("set {sid}: incomplete or overfull {:?}", c));
        }
    }
    // pairwise gap, sweep on x
    let mut idx: Vec<usize> = (0..geos.len()).collect();
    idx.sort_by(|&a, &b| geos[a].1.min[0].total_cmp(&geos[b].1.min[0]));
    let thr = GAP + 1.0; // resolve distances up to 2 mm for reporting
    let mut min_gap = f64::INFINITY;
    for ii in 0..idx.len() {
        let (ga, ba) = &geos[idx[ii]];
        for &j in &idx[ii + 1..] {
            let (gb, bb) = &geos[j];
            if bb.min[0] > ba.max[0] + thr {
                break;
            }
            if !ba.near(bb, thr) {
                continue;
            }
            let d = match (ga, gb) {
                (Geo::Poly(a), Geo::Poly(b)) => poly_poly_dist(a, ba, b, bb, thr),
                (Geo::Poly(a), Geo::Circ(c, r)) | (Geo::Circ(c, r), Geo::Poly(a)) => point_poly_dist(*c, a) - r,
                (Geo::Circ(c1, r1), Geo::Circ(c2, r2)) => {
                    ((c1[0] - c2[0]).powi(2) + (c1[1] - c2[1]).powi(2)).sqrt() - r1 - r2
                }
            };
            let d = d.max(0.0); // overlap depth is not a distance: report 0 like checker.py
            min_gap = min_gap.min(d);
            if d < GAP - tol {
                errors.push(format!("gap {d:.6} mm < 1 between placements {} and {}", idx[ii], j));
            }
        }
    }
    let valid = errors.is_empty();
    errors.truncate(20);
    CheckReport { valid, n: if valid { n } else { 0 }, errors, min_gap, max_shape_err }
}

/// max deviation of `w` from the best rigid (no flip) image of `v`, anchored on v[0].
fn rigid_error(v: &[Pt], w: &[Pt]) -> f64 {
    let far = (1..v.len())
        .max_by(|&a, &b| d2(v[a], v[0]).total_cmp(&d2(v[b], v[0])))
        .unwrap_or(0);
    let av = (v[far][1] - v[0][1]).atan2(v[far][0] - v[0][0]);
    let aw = (w[far][1] - w[0][1]).atan2(w[far][0] - w[0][0]);
    let (s, c) = (aw - av).sin_cos();
    let mut e: f64 = 0.0;
    for i in 0..v.len() {
        let dx = v[i][0] - v[0][0];
        let dy = v[i][1] - v[0][1];
        let px = w[0][0] + c * dx - s * dy;
        let py = w[0][1] + s * dx + c * dy;
        e = e.max(((px - w[i][0]).powi(2) + (py - w[i][1]).powi(2)).sqrt());
    }
    e
}
fn d2(a: Pt, b: Pt) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}
