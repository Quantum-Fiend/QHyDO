from abc import ABC, abstractmethod
from typing import Dict, List, Any
import random

# Abstract Interface
class QuantumBackend(ABC):
    @abstractmethod
    def run(self, problem_data: Dict[str, Any], shots: int = 1000) -> Dict[str, Any]:
        """
        Run the optimization problem on the backend.
        problem_data: Dictionary containing 'indices', 'weights', etc.
        """
        pass

# Qiskit Implementation (Placeholder for actual QAOA)
class QiskitBackend(QuantumBackend):
    def __init__(self, token: str = None):
        self.token = token
        # try:
        #     from qiskit import QuantumCircuit, transpile
        #     from qiskit.providers.aer import AerSimulator
        # except ImportError:
        #     print("Qiskit not installed.")
    
    def run(self, problem_data: Dict[str, Any], shots: int = 100) -> Dict[str, Any]:
        # Simulating a quantum result for now to avoid dependency hell in this environment
        indices = problem_data.get("indices", [])
        
        # Fake distribution
        result = {}
        for _ in range(5):
            bitstring = "".join([str(random.choice([0, 1])) for _ in indices])
            result[bitstring] = random.randint(1, shots // 5)
            
        return {
            "backend": "qiskit_simulator",
            "counts": result,
            "best_solution": max(result, key=result.get)
        }

# Simulated Annealing (Classical Fallback)
class SimulatedAnnealingBackend(QuantumBackend):
    def run(self, problem_data: Dict[str, Any], shots: int = 1) -> Dict[str, Any]:
        # Simple random search placeholder
        indices = problem_data.get("indices", [])
        best_sol = "".join([str(random.choice([0, 1])) for _ in indices])
        
        return {
            "backend": "classical_sa",
            "best_solution": best_sol,
            "energy": -1.0 # Placeholder
        }

def get_backend(name: str) -> QuantumBackend:
    if name == "qiskit":
        return QiskitBackend()
    elif name == "sa":
        return SimulatedAnnealingBackend()
    else:
        raise ValueError(f"Unknown backend: {name}")
