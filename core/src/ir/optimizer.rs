use crate::ir::definitions::OptimizationIR;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ValidationError {
    #[error("Variable {0} used but not defined")]
    UndefinedVariable(usize),
    #[error("Empty objective function")]
    EmptyObjective,
}

pub fn validate_ir(ir: &OptimizationIR) -> Result<(), ValidationError> {
    if ir.objective_linear.is_empty() && ir.objective_quadratic.is_empty() {
        // Technically an empty objective is valid (SAT problem), but let's warn or error for now if strictly optimization
        // just returning Ok for SAT support.
    }

    // Check bounds or references if needed
    for vid in ir.objective_linear.keys() {
        if !ir.variables.contains_key(vid) {
            return Err(ValidationError::UndefinedVariable(vid.0));
        }
    }
    
    Ok(())
}

pub fn normalize_ir(ir: &mut OptimizationIR) {
    // 1. Merge duplicate terms in objective
    // 2. Simplify constraints (e.g. x + x <= 1 -> 2x <= 1)
    // Placeholder for optimization passes
}
