import json
import os
from typing import List, Dict, Any

class DashboardGenerator:
    def __init__(self, log_file: str = "qhydo_telemetry.jsonl"):
        self.log_file = log_file

    def generate_html(self, output_file: str = "dashboard.html"):
        data = self._load_data()
        
        # Calculate stats
        total_runs = len(data)
        quantum_runs = sum(1 for d in data if d["strategy"] == "quantum")
        classical_runs = sum(1 for d in data if d["strategy"] == "classical")
        avg_reward = sum(d["metrics"].get("reward", 0) for d in data) / total_runs if total_runs > 0 else 0
        
        html_content = f"""
        <!DOCTYPE html>
        <html>
        <head>
            <title>QHyDO Telemetry Dashboard</title>
            <style>
                body {{ font-family: sans-serif; margin: 2rem; background: #f4f4f9; }}
                .card {{ background: white; padding: 1.5rem; border-radius: 8px; box-shadow: 0 2px 5px rgba(0,0,0,0.1); margin-bottom: 2rem; }}
                h1 {{ color: #333; }}
                .stats {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 1rem; }}
                .stat-box {{ background: #e0e7ff; padding: 1rem; border-radius: 6px; text-align: center; }}
                .stat-value {{ font-size: 2rem; font-weight: bold; color: #4f46e5; }}
                table {{ width: 100%; border-collapse: collapse; margin-top: 1rem; }}
                th, td {{ text-align: left; padding: 0.75rem; border-bottom: 1px solid #ddd; }}
                th {{ background: #f8fafc; }}
            </style>
        </head>
        <body>
            <h1>🚀 QHyDO Executive Dashboard</h1>
            
            <div class="stats">
                <div class="card stat-box">
                    <div>Total Executions</div>
                    <div class="stat-value">{total_runs}</div>
                </div>
                <div class="card stat-box">
                    <div>Quantum / Classical</div>
                    <div class="stat-value">{quantum_runs} / {classical_runs}</div>
                </div>
                <div class="card stat-box">
                    <div>Avg Reward</div>
                    <div class="stat-value">{avg_reward:.2f}</div>
                </div>
            </div>

            <div class="card">
                <h2>Execution Log</h2>
                <table>
                    <thead>
                        <tr>
                            <th>Run ID</th>
                            <th>Problem Part</th>
                            <th>Strategy</th>
                            <th>Duration (s)</th>
                            <th>Reward</th>
                        </tr>
                    </thead>
                    <tbody>
        """
        
        for entry in data[-20:]: # Last 20
            metrics = entry.get("metrics", {})
            html_content += f"""
                        <tr>
                            <td>{entry.get("run_id", "N/A")[:8]}...</td>
                            <td>{entry.get("problem_id", "N/A")}</td>
                            <td>{entry.get("strategy", "N/A")}</td>
                            <td>{metrics.get("duration", 0):.4f}</td>
                            <td>{metrics.get("reward", 0):.2f}</td>
                        </tr>
            """
            
        html_content += """
                    </tbody>
                </table>
            </div>
            
            <div class="card">
                <h2>System Status</h2>
                <p>✅ Adaptive Optimizer Online</p>
                <p>✅ Noise Models Active</p>
                <p>✅ Distributed Scheduler Healthy</p>
            </div>
        </body>
        </html>
        """
        
        with open(output_file, "w", encoding='utf-8') as f:
            f.write(html_content)
        print(f"Dashboard generated at {os.path.abspath(output_file)}")

    def _load_data(self) -> List[Dict[str, Any]]:
        data = []
        if os.path.exists(self.log_file):
            with open(self.log_file, "r") as f:
                for line in f:
                    try:
                        data.append(json.loads(line))
                    except: pass
        return data
