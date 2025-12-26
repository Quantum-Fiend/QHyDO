from typing import Dict, Any, List
import random

class BackendProfile:
    def __init__(self, name: str, t1: float, t2: float, gate_error: float):
        self.name = name
        self.t1 = t1 # Relaxation time (us)
        self.t2 = t2 # Dephasing time (us)
        self.gate_error = gate_error
    
    def simulate_noise(self, counts: Dict[str, int]) -> Dict[str, int]:
        """
        Simulate noise by flipping bits with probability proportional to gate_error.
        Very simplified model for demo.
        """
        noisy_counts = {}
        for bitstring, count in counts.items():
            for _ in range(count):
                # Apply noise per shot
                bits = list(bitstring)
                for i in range(len(bits)):
                    if random.random() < self.gate_error:
                        bits[i] = '1' if bits[i] == '0' else '0'
                
                noisy_bs = "".join(bits)
                noisy_counts[noisy_bs] = noisy_counts.get(noisy_bs, 0) + 1
        return noisy_counts

class NoiseRegistry:
    def __init__(self):
        self.profiles = {}
        # Add standard backends
        self.add(BackendProfile("ibmq_jakarta", t1=100.0, t2=80.0, gate_error=0.01))
        self.add(BackendProfile("ibmq_guadalupe", t1=120.0, t2=100.0, gate_error=0.008))
        # Ideal backend
        self.add(BackendProfile("simulator", t1=0.0, t2=0.0, gate_error=0.0))

    def add(self, profile: BackendProfile):
        self.profiles[profile.name] = profile
    
    def get(self, name: str) -> BackendProfile:
        return self.profiles.get(name, self.profiles["simulator"])
