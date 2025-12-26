use pyo3::prelude::*;
use qhydo_core::dsl::parser;
use qhydo_core::decomposer::partition;
use qhydo_core::decomposer::estimator;
use qhydo_core::dsl::ast::Problem;
use qhydo_core::dsl::compiler;
use qhydo_core::solvers::{Solver, tabu::TabuSearch, ga::GeneticAlgorithm};
use std::collections::HashMap;

#[pyclass]
struct PyProblem {
    inner: Problem,
}

#[pymethods]
impl PyProblem {
    #[staticmethod]
    fn from_string(input: &str) -> PyResult<Self> {
        match parser::parse_problem(input) {
            Ok((_, problem)) => Ok(PyProblem { inner: problem }),
            Err(e) => Err(pyo3::exceptions::PyValueError::new_err(format!("Parse error: {:?}", e))),
        }
    }

    fn num_variables(&self) -> usize {
        self.inner.variables.len()
    }
    
    fn num_constraints(&self) -> usize {
        self.inner.constraints.len()
    }
}

#[pyclass]
struct PySubProblem {
    #[pyo3(get)]
    id: usize,
    #[pyo3(get)]
    variable_indices: Vec<usize>,
    #[pyo3(get)]
    is_quantum: bool,
}

#[pyfunction]
fn decompose_problem(problem: &PyProblem, max_cluster_size: usize) -> PyResult<Vec<PySubProblem>> {
    let subproblems = partition::partition_problem(&problem.inner, max_cluster_size);
    
    Ok(subproblems.into_iter().map(|sp| PySubProblem {
        id: sp.id,
        variable_indices: sp.variable_indices,
        is_quantum: sp.is_quantum_suitable,
    }).collect())
}

#[pyclass]
struct PyExecutionCost {
    #[pyo3(get)]
    time_ms: u64,
    #[pyo3(get)]
    cost_usd: f64,
}

#[pyfunction]
fn estimate_cost(subproblem: &PySubProblem) -> PyResult<PyExecutionCost> {
    // Reconstruct internal subproblem (simplified for demo, ideally share ref)
    let sp = partition::SubProblem {
        id: subproblem.id,
        variable_indices: subproblem.variable_indices.clone(),
        is_quantum_suitable: subproblem.is_quantum, 
    };
    
    let cost = if sp.is_quantum_suitable {
        estimator::estimate_quantum_cost(&sp)
    } else {
        estimator::estimate_classical_cost(&sp)
    };
    
    Ok(PyExecutionCost {
        time_ms: cost.estimated_time_ms,
        cost_usd: cost.estimated_cost_usd,
    })
}

    })
}

#[pyfunction]
fn solve_classical(problem: &PyProblem, method: &str, params: HashMap<String, usize>) -> PyResult<HashMap<String, f64>> {
    // 1. Compile to IR
    let ir = compiler::compile_problem(&problem.inner)
        .map_err(|e| pyo3::exceptions::PyValueError::new_err(e))?;

    // 2. Select Solver
    let solution = match method {
        "tabu" => {
            let max_iter = *params.get("max_iter").unwrap_or(&1000);
            let tenure = *params.get("tabu_tenure").unwrap_or(&10);
            let solver = TabuSearch::new(max_iter, tenure);
            solver.solve(&ir).map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?
        },
        "ga" => {
            let max_gen = *params.get("max_generations").unwrap_or(&100);
            let pop_size = *params.get("population_size").unwrap_or(&50);
            // Handling float in params map (simplified for demo, usually use specific Py types or kwargs)
            // Assuming simplified integer params for now or convert map logic
            let solver = GeneticAlgorithm::new(max_gen, pop_size, 0.01);
            solver.solve(&ir).map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(e.to_string()))?
        },
        _ => return Err(pyo3::exceptions::PyValueError::new_err("Unknown method")),
    };

    // 3. Map back (VarId -> Name)? 
    // IR compilation lost the generic mapping unless we stored it. 
    // For now returning var index as string.
    // In real app, Compiler should return IR + SymbolTable.
    
    let mut result = HashMap::new();
    for (vid, val) in solution {
        // Need to reverse lookup? Or just trust IR ids match creation order?
        // OptimizationIR vars are created in order of iteration over map (stable?) No.
        // We need the symbol table.
        // For this demo, let's just return IDs.
        result.insert(format!("{}", vid.0), val);
    }
    
    Ok(result)
}

#[pymodule]
fn qhydo(_py: Python, m: &PyModule) -> PyResult<()> {
    m.add_class::<PyProblem>()?;
    m.add_class::<PySubProblem>()?;
    m.add_class::<PyExecutionCost>()?;
    m.add_function(wrap_pyfunction!(decompose_problem, m)?)?;
    m.add_function(wrap_pyfunction!(estimate_cost, m)?)?;
    m.add_function(wrap_pyfunction!(solve_classical, m)?)?;
    Ok(())
}

