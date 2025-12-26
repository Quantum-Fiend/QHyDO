use crate::dsl::ast::Problem;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SubProblem {
    pub id: usize,
    pub variable_indices: Vec<usize>,
    pub is_quantum_suitable: bool,
}

pub fn partition_problem(problem: &Problem, max_cluster_size: usize) -> Vec<SubProblem> {
    // Simple heuristic: 
    // 1. If problem size < max_cluster_size, return 1 quantum chunk.
    // 2. Else, split naively (in a real app, use metis or spectral clustering).
    
    let num_vars = problem.variables.len();
    if num_vars <= max_cluster_size {
        return vec![SubProblem {
            id: 0,
            variable_indices: (0..num_vars).collect(),
            is_quantum_suitable: true,
        }];
    }

    // Naive split into chunks
    let mut chunks = Vec::new();
    let mut current_idx = 0;
    let mut chunk_id = 0;

    while current_idx < num_vars {
        let end = std::cmp::min(current_idx + max_cluster_size, num_vars);
        let indices: Vec<usize> = (current_idx..end).collect();
        
        // Alternate suitability for demo purposes or based on some criteria
        let is_quantum = indices.len() <= 20; // Example threshold

        chunks.push(SubProblem {
            id: chunk_id,
            variable_indices: indices,
            is_quantum_suitable: is_quantum,
        });

        current_idx = end;
        chunk_id += 1;
    }

    chunks
}
