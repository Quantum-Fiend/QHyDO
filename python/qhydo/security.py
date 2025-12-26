from typing import Dict

class SecurityManager:
    def __init__(self, quotas: Dict[str, int]):
        self.quotas = quotas
        self.usage: Dict[str, int] = {}
        
    def check_quota(self, user_id: str, cost: int) -> bool:
        limit = self.quotas.get(user_id, 0)
        used = self.usage.get(user_id, 0)
        return (used + cost) <= limit

    def consume(self, user_id: str, cost: int):
        self.usage[user_id] = self.usage.get(user_id, 0) + cost

    def validate_token(self, token: str) -> bool:
        # Placeholder
        return token.startswith("qhydo_")
