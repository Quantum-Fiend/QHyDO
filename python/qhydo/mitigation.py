from typing import Dict, Any, List
import numpy as np

def calculate_confidence_score(counts: Dict[str, int]) -> float:
    """
    Calculate confidence based on the sharpness of the result distribution.
    Higher entropy -> Lower confidence.
    """
    total_shots = sum(counts.values())
    if total_shots == 0:
        return 0.0
    
    probs = np.array(list(counts.values())) / total_shots
    # Entropy
    entropy = -np.sum(probs * np.log2(probs + 1e-9))
    
    # Normalize entropy (max entropy is log2(N))
    n_states = len(counts)
    max_entropy = np.log2(n_states) if n_states > 1 else 1.0
    
    # Confidence is inverse of normalized entropy
    confidence = 1.0 - (entropy / max_entropy) if max_entropy > 0 else 1.0
    return max(0.0, min(1.0, confidence))

def mitigate_readout_errors(counts: Dict[str, int], backend_info: Dict[str, Any] = None) -> Dict[str, float]:
    """
    Apply simple readout error mitigation (e.g., matrix inversion placeholder).
    """
    # Placeholder: In a real system, we'd use a calibration matrix.
    # Here just return normalized counts
    total = sum(counts.values())
    return {k: v / total for k, v in counts.items()}
