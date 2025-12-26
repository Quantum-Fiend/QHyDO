use crate::decomposer::partition::SubProblem;

pub struct ExecutionCost {
    pub estimated_time_ms: u64,
    pub estimated_cost_usd: f64,
}

pub fn estimate_quantum_cost(subproblem: &SubProblem) -> ExecutionCost {
    // Fake estimation model
    let n = subproblem.variable_indices.len();
    ExecutionCost {
        estimated_time_ms: (n as u64) * 100 + 500, // Overhead + linear scaling (simplified)
        estimated_cost_usd: (n as f64) * 0.01 + 0.50,
    }
}

pub fn estimate_classical_cost(subproblem: &SubProblem) -> ExecutionCost {
    let n = subproblem.variable_indices.len();
    ExecutionCost {
        estimated_time_ms: (n as u64) * 10,
        estimated_cost_usd: 0.0, // Local compute is 'free' (or energy cost)
    }
}
