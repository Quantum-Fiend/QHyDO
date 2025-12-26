import json
import time
import random
import math
from typing import Dict, Any, List

class TelemetryLogger:
    def __init__(self, log_file: str = "qhydo_telemetry.jsonl"):
        self.log_file = log_file
        
    def log_run(self, run_id: str, problem_id: str, strategy: str, metrics: Dict[str, Any]):
        entry = {
            "timestamp": time.time(),
            "run_id": run_id,
            "problem_id": problem_id,
            "strategy": strategy,
            "metrics": metrics
        }
        with open(self.log_file, "a") as f:
            f.write(json.dumps(entry) + "\n")

class AdaptiveOptimizer:
    """
    Multi-Armed Bandit for Backend Selection.
    Context: Problem Size (Small, Medium, Large)
    Arms: 'quantum', 'classical'
    """
    def __init__(self, epsilon: float = 0.1):
        self.epsilon = epsilon
        # Q-Table: context -> arm -> (count, mean_reward)
        self.q_table: Dict[str, Dict[str, dict]] = {
            "small":  {"quantum": {"n": 0, "r": 0.0}, "classical": {"n": 0, "r": 0.0}},
            "medium": {"quantum": {"n": 0, "r": 0.0}, "classical": {"n": 0, "r": 0.0}},
            "large":  {"quantum": {"n": 0, "r": 0.0}, "classical": {"n": 0, "r": 0.0}},
        }

    def get_context(self, num_vars: int) -> str:
        if num_vars < 20: return "small"
        if num_vars < 100: return "medium"
        return "large"

    def select_strategy(self, num_vars: int) -> str:
        context = self.get_context(num_vars)
        
        # Explore
        if random.random() < self.epsilon:
            return random.choice(["quantum", "classical"])
        
        # Exploit
        arms = self.q_table[context]
        q_score = arms["quantum"]["r"]
        c_score = arms["classical"]["r"]
        
        if q_score > c_score:
            return "quantum"
        elif c_score > q_score:
            return "classical"
        else:
            return random.choice(["quantum", "classical"])

    def update(self, num_vars: int, strategy: str, reward: float):
        context = self.get_context(num_vars)
        arm_stats = self.q_table[context][strategy]
        
        n = arm_stats["n"]
        mean_r = arm_stats["r"]
        
        # Incremental mean update
        new_mean = (mean_r * n + reward) / (n + 1)
        
        arm_stats["n"] = n + 1
        arm_stats["r"] = new_mean
        
    def calculate_reward(self, time_taken: float, cost: float, success: bool) -> float:
        if not success:
            return -10.0
        # Minimize time and cost. Reward = 1 / (Time + Cost*Weight)
        # Using placeholder weights
        return 100.0 / (time_taken + cost * 10 + 0.1)
