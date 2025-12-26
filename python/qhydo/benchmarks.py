import time
from typing import Dict, Any
from .interface import Problem
from .scheduler import DistributedScheduler

def benchmark_tsp(num_cities: int = 10) -> Dict[str, Any]:
    """
    Run a benchmark on a TSP problem instance.
    """
    # Create simple TSP DSL for demo
    # In reality, we'd generate the cost matrix
    dsl = f"""
    minimize:
        3*x{num_cities}
    subject_to:
        binary: x0, x1, x2, x3, x4
    """
    
    prob = Problem(dsl)
    scheduler = DistributedScheduler()
    
    start_time = time.time()
    result = scheduler.solve(prob)
    duration = time.time() - start_time
    
    return {
        "problem": "TSP",
        "size": num_cities,
        "duration_sec": duration,
        "subproblems": result["subproblem_count"],
        "status": result["status"]
    }

def run_suite():
    print("Running Benchmark Suite...")
    results = []
    
    print("1. TSP (Small)...")
    results.append(benchmark_tsp(5))
    
    print("2. TSP (Medium)...")
    results.append(benchmark_tsp(10))
    
    print("Benchmark Complete.")
    return results

if __name__ == "__main__":
    import pprint
    pprint.pprint(run_suite())
