//! Solvers. Every solver returns a Solution; validity is always re-checked by `checker`.
pub mod raster_blf;

use crate::model::{Instance, Solution};

pub trait Solver {
    fn name(&self) -> String;
    fn solve(&self, inst: &Instance) -> Solution;
}
