import ray
import uuid
import time
from typing import List, Dict, Any
from .interface import Problem
from .backend import get_backend
from .telemetry import TelemetryLogger, AdaptiveOptimizer

@ray.remote
class Worker:
    def __init__(self, backend_name: str):
        self.backend = get_backend(backend_name)
    
    def execute(self, problem_data: Dict[str, Any]) -> Dict[str, Any]:
        return self.backend.run(problem_data)

class DistributedScheduler:
    def __init__(self):
        if not ray.is_initialized():
            ray.init(ignore_reinit_error=True)
        self.telemetry = TelemetryLogger()
        self.optimizer = AdaptiveOptimizer(epsilon=0.2) # High exploration for demo
    
    def solve(self, problem: Problem) -> Dict[str, Any]:
        run_id = str(uuid.uuid4())
        
        # 1. Decompose
        # We could also adapt cluster size based on something, but let's stick to simple
        subproblems = problem.decompose(max_cluster_size=20) # forced small chunks
        
        futures = []
        task_meta = [] # Store metadata to update bandit later

        for sp in subproblems:
            n_vars = len(sp["indices"])
            
            # Select Strategy using Bandit
            # Override "is_quantum" flag from decomposer if we want full adaptation
            # or use it as a hint. Let's let the bandit decide for now to demonstrate adaptation.
            strategy = self.optimizer.select_strategy(n_vars)
            
            if strategy == "quantum":
                worker_name = "qiskit"
            else:
                worker_name = "sa" # Simulated Annealing
            
            worker = Worker.options(num_cpus=1).remote(worker_name)
            prob_data = {"indices": sp["indices"], "id": sp["id"]}
            
            start_t = time.time()
            future = worker.execute.remote(prob_data)
            
            futures.append(future)
            task_meta.append({
                "start_time": start_t,
                "strategy": strategy,
                "n_vars": n_vars,
                "id": sp["id"]
            })
            
        # 3. Aggregation (Wait for all)
        results = ray.get(futures)
        
        final_solution = {}
        
        # 4. Process Results and Update Bandit
        for i, res in enumerate(results):
            meta = task_meta[i]
            duration = time.time() - meta["start_time"]
            cost = 0.0 # Placeholder cost model
            success = True # Assume success unless error handling says otherwise
            
            # Calculate Reward
            reward = self.optimizer.calculate_reward(duration, cost, success)
            
            # Update Bandit
            self.optimizer.update(meta["n_vars"], meta["strategy"], reward)
            
            # Log Telemetry
            self.telemetry.log_run(
                run_id=run_id,
                problem_id=f"part_{meta['id']}",
                strategy=meta["strategy"],
                metrics={"duration": duration, "reward": reward}
            )

            best = res.get("best_solution", "")
            final_solution[f"part_{res.get('backend')}"] = best
            
        return {
            "status": "success",
            "run_id": run_id,
            "subproblem_count": len(subproblems),
            "final_solution": final_solution
        }

def run_distributed_job(dsl_file: str) -> Dict[str, Any]:
    from .interface import load_problem
    prob = load_problem(dsl_file)
    scheduler = DistributedScheduler()
    return scheduler.solve(prob)
