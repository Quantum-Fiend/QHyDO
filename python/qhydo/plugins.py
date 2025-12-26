from abc import ABC, abstractmethod
from typing import Dict, Any, Type

class Plugin(ABC):
    @abstractmethod
    def name(self) -> str: pass
    
    @abstractmethod
    def initialize(self, config: Dict[str, Any]): pass

class BackendPlugin(Plugin):
    @abstractmethod
    def execute(self, job_data: Dict[str, Any]) -> Dict[str, Any]: pass

_REGISTRY: Dict[str, Type[Plugin]] = {}

def register_plugin(cls: Type[Plugin]):
    _REGISTRY[cls().name()] = cls
    return cls

def get_plugin(name: str) -> Type[Plugin]:
    return _REGISTRY.get(name)

# Example Usage
# @register_plugin
# class MyCustomSolver(BackendPlugin): ...
