//! Input / output data model (JSON format of the contest).
use crate::geom::{signed_area, Pt};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

#[derive(Deserialize, Clone, Debug)]
struct RawPiece {
    id: String,
    #[serde(default = "one")]
    quantity: usize,
    vertices: Option<Vec<Pt>>,
    radius: Option<f64>,
}
fn one() -> usize {
    1
}

#[derive(Deserialize)]
struct RawInstance {
    #[serde(rename = "L")]
    l: f64,
    #[serde(rename = "W")]
    w: f64,
    pieces: Vec<RawPiece>,
}

#[derive(Clone, Debug)]
pub enum Shape {
    Polygon(Vec<Pt>),
    Circle(f64),
}

#[derive(Clone, Debug)]
pub struct PieceType {
    pub id: String,
    pub quantity: usize,
    pub shape: Shape,
    pub area: f64,
}

#[derive(Clone, Debug)]
pub struct Instance {
    pub l: f64,
    pub w: f64,
    pub types: Vec<PieceType>,
}

impl Instance {
    pub fn load(path: &str) -> Result<Instance, String> {
        let s = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        let raw: RawInstance = serde_json::from_str(&s).map_err(|e| format!("{path}: {e}"))?;
        let mut types = vec![];
        for p in raw.pieces {
            let shape = match (p.vertices, p.radius) {
                (_, Some(r)) => Shape::Circle(r),
                (Some(v), None) => Shape::Polygon(v),
                _ => return Err(format!("piece {} has neither vertices nor radius", p.id)),
            };
            let area = match &shape {
                Shape::Circle(r) => std::f64::consts::PI * r * r,
                Shape::Polygon(v) => signed_area(v).abs(),
            };
            types.push(PieceType { id: p.id, quantity: p.quantity, shape, area });
        }
        Ok(Instance { l: raw.l, w: raw.w, types })
    }
    /// A: area of one complete set
    pub fn set_area(&self) -> f64 {
        self.types.iter().map(|t| t.area * t.quantity as f64).sum()
    }
    pub fn pieces_per_set(&self) -> usize {
        self.types.iter().map(|t| t.quantity).sum()
    }
    pub fn max_vertices(&self) -> usize {
        self.types
            .iter()
            .map(|t| match &t.shape {
                Shape::Polygon(v) => v.len(),
                Shape::Circle(_) => 0,
            })
            .max()
            .unwrap_or(0)
    }
    /// trivial area upper bound on the number of sets
    pub fn n_ub(&self) -> usize {
        (self.l * self.w / self.set_area()).floor() as usize
    }
    pub fn type_index(&self, id: &str) -> Option<usize> {
        self.types.iter().position(|t| t.id == id)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Placement {
    pub set_id: usize,
    pub piece_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vertices: Option<Vec<Pt>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub center: Option<Pt>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Solution {
    pub placements: Vec<Placement>,
}

impl Solution {
    pub fn load(path: &str) -> Result<Solution, String> {
        let s = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
        serde_json::from_str(&s).map_err(|e| format!("{path}: {e}"))
    }
    /// Writes coordinates with exactly 10 decimals (contest asks for >= 9).
    pub fn to_json(&self) -> String {
        let mut s = String::from("{\n  \"placements\": [\n");
        for (k, p) in self.placements.iter().enumerate() {
            write!(s, "    {{\"set_id\": {}, \"piece_id\": {}", p.set_id, serde_json::to_string(&p.piece_id).unwrap()).unwrap();
            if let Some(c) = p.center {
                write!(s, ", \"center\": [{:.10}, {:.10}]", c[0], c[1]).unwrap();
            }
            if let Some(v) = &p.vertices {
                s.push_str(", \"vertices\": [");
                for (i, q) in v.iter().enumerate() {
                    if i > 0 {
                        s.push(',');
                    }
                    write!(s, "[{:.10},{:.10}]", q[0], q[1]).unwrap();
                }
                s.push(']');
            }
            s.push('}');
            if k + 1 < self.placements.len() {
                s.push(',');
            }
            s.push('\n');
        }
        s.push_str("  ]\n}\n");
        s
    }
    pub fn save(&self, path: &str) -> Result<(), String> {
        std::fs::write(path, self.to_json()).map_err(|e| format!("{path}: {e}"))
    }
}
