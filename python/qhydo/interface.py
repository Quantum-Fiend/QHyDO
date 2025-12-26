from .qhydo import PyProblem, decompose_problem, estimate_cost
from typing import List, Dict, Any

class Problem:
    def __init__(self, dsl_string: str):
        self._inner = PyProblem.from_string(dsl_string)
    
    @property
    def num_variables(self) -> int:
        return self._inner.num_variables()
    
    def decompose(self, max_cluster_size: int = 10) -> List[Dict[str, Any]]:
        subprobs = decompose_problem(self._inner, max_cluster_size)
        results = []
        for sp in subprobs:
            cost = estimate_cost(sp)
            results.append({
                "id": sp.id,
                "indices": sp.variable_indices,
                "is_quantum": sp.is_quantum,
                "estimated_time_ms": cost.time_ms,
                "estimated_cost_usd": cost.cost_usd
            })
        return results

# Example usage helper
def load_problem(file_path: str) -> Problem:
    with open(file_path, 'r') as f:
        content = f.read()
    return Problem(content)
