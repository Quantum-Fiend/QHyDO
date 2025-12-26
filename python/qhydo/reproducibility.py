from typing import Dict, Any
import json
import hashlib
import time

class Manifest:
    def __init__(self, run_id: str, config: Dict[str, Any]):
        self.run_id = run_id
        self.config = config
        self.timestamp = time.time()
        self.environment = {
            "version": "0.1.0",
            # "python_version": sys.version, # etc
        }
    
    def hash(self) -> str:
        s = json.dumps(self.config, sort_keys=True)
        return hashlib.sha256(s.encode()).hexdigest()
    
    def save(self, path: str):
        data = {
            "run_id": self.run_id,
            "timestamp": self.timestamp,
            "config_hash": self.hash(),
            "config": self.config,
            "environment": self.environment
        }
        with open(path, "w") as f:
            json.dump(data, f, indent=2)

def load_config(path: str) -> Dict[str, Any]:
    with open(path, "r") as f:
        return json.load(f)
