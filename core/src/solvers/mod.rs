use crate::ir::definitions::{OptimizationIR, Solution};
use anyhow::Result;

pub mod tabu;
pub mod ga;

pub trait Solver {
    fn solve(&self, problem: &OptimizationIR) -> Result<Solution>;
}
