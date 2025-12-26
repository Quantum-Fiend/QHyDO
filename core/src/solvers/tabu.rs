use crate::ir::definitions::{OptimizationIR, Solution, VarId};
use crate::solvers::Solver;
use anyhow::Result;
use rand::Rng;
use std::collections::{HashMap, VecDeque};

pub struct TabuSearch {
    pub max_iter: usize,
    pub tabu_tenure: usize,
}

impl TabuSearch {
    pub fn new(max_iter: usize, tabu_tenure: usize) -> Self {
        Self { max_iter, tabu_tenure }
    }
}

impl Solver for TabuSearch {
    fn solve(&self, problem: &OptimizationIR) -> Result<Solution> {
        let mut rng = rand::thread_rng();
        let vars: Vec<VarId> = problem.variables.keys().cloned().collect();
        
        // Initial random solution (assuming binary for now)
        let mut current_sol: Solution = vars.iter()
            .map(|v| (*v, if rng.gen_bool(0.5) { 1.0 } else { 0.0 }))
            .collect();
        
        let mut best_sol = current_sol.clone();
        let mut best_val = problem.evaluate(&best_sol);
        let mut current_val = best_val;

        let mut tabu_list: VecDeque<VarId> = VecDeque::new();
        
        for _ in 0..self.max_iter {
            let mut best_neighbor_val = f64::INFINITY;
            let mut best_move = None;
            let mut best_neighbor = HashMap::new();

            // Evaluate neighbors (flip 1 bit)
            for v_id in &vars {
                if !tabu_list.contains(v_id) {
                    let mut neighbor = current_sol.clone();
                    // Flip
                    let old_val = neighbor[v_id];
                    let new_val = if old_val > 0.5 { 0.0 } else { 1.0 };
                    neighbor.insert(*v_id, new_val);
                    
                    let val = problem.evaluate(&neighbor);
                    
                    // Minimize
                    if val < best_neighbor_val {
                        best_neighbor_val = val;
                        best_move = Some(*v_id);
                        best_neighbor = neighbor;
                    }
                }
            }

            // Move
            if let Some(v_move) = best_move {
                current_sol = best_neighbor;
                current_val = best_neighbor_val;
                
                // Update Tabu
                tabu_list.push_back(v_move);
                if tabu_list.len() > self.tabu_tenure {
                    tabu_list.pop_front();
                }

                if current_val < best_val {
                    best_val = current_val;
                    best_sol = current_sol.clone();
                }
            } else {
                // No valid moves (all tabu or local optimum trapped?)
                break; 
            }
        }
        
        Ok(best_sol)
    }
}
