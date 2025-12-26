use std::collections::HashMap;
use serde::{Deserialize, Serialize};

// Edge weights could represent coefficients.
// Nodes represent variables or operations.
// For now, let's look at a simpler Graph IR where nodes are variables and edges comprise interactions (quadratic terms).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VarId(pub usize);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConstraintType {
    Linear,
    Quadratic, // e.g. x * y
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRNode {
    pub id: VarId,
    pub name: String,
    pub var_type: crate::dsl::ast::VarType,
    // Metadata for telemetry/optimization
    pub heat: f32, // How often this variable participates in conflicts
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IRConstraint {
    pub id: usize,
    pub terms: HashMap<VarId, f64>, // Linear coefficients: 3x + 2y ...
    pub quadratic_terms: HashMap<(VarId, VarId), f64>, // Interaction: 5xy ...
    pub constant: f64,
    pub relation: crate::dsl::ast::Inequality,
    pub rhs: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OptimizationIR {
    pub variables: HashMap<VarId, IRNode>,
    pub constraints: Vec<IRConstraint>,
    pub objective_linear: HashMap<VarId, f64>,
    pub objective_quadratic: HashMap<(VarId, VarId), f64>,
    pub objective_constant: f64,
    pub minimize: bool,
}

pub type Solution = HashMap<VarId, f64>;

impl OptimizationIR {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn evaluate(&self, solution: &Solution) -> f64 {
        let mut value = self.objective_constant;
        
        for (v, coeff) in &self.objective_linear {
            if let Some(val) = solution.get(v) {
                value += coeff * val;
            }
        }
        
        for ((v1, v2), coeff) in &self.objective_quadratic {
            let val1 = solution.get(v1).unwrap_or(&0.0);
            let val2 = solution.get(v2).unwrap_or(&0.0);
            value += coeff * val1 * val2;
        }

        // Add penalty for violated constraints (Simple penalty method)
        // In a real solver, we'd handle this more gracefully
        let penalty_weight = 1000.0; 
        for c in &self.constraints {
            let mut lhs_val = c.constant; // Should be 0 based on compiler
            for (v, coeff) in &c.terms {
                lhs_val += coeff * solution.get(v).unwrap_or(&0.0);
            }
            for ((v1, v2), coeff) in &c.quadratic_terms {
                 let val1 = solution.get(v1).unwrap_or(&0.0);
                 let val2 = solution.get(v2).unwrap_or(&0.0);
                 lhs_val += coeff * val1 * val2;
            }

            let violation = match c.relation {
                crate::dsl::ast::Inequality::Leq => (lhs_val - c.rhs).max(0.0),
                crate::dsl::ast::Inequality::Geq => (c.rhs - lhs_val).max(0.0),
                crate::dsl::ast::Inequality::Eq => (lhs_val - c.rhs).abs(),
            };
            
            if violation > 1e-6 {
                value += violation * penalty_weight;
            }
        }

        value
    }


    pub fn add_variable(&mut self, name: String, vtype: crate::dsl::ast::VarType) -> VarId {
        let id = VarId(self.variables.len());
        self.variables.insert(id, IRNode {
            id,
            name,
            var_type: vtype,
            heat: 0.0,
        });
        id
    }
}
