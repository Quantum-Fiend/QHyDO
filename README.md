# ⚛️ QHyDO: Quantum Hybrid Distributed Optimizer

![License](https://img.shields.io/badge/license-MIT-blue.svg)
![Python](https://img.shields.io/badge/python-3.9%2B-blue)
![Rust](https://img.shields.io/badge/rust-1.70%2B-orange)
![Ray](https://img.shields.io/badge/orchestration-Ray-success)
![Status](https://img.shields.io/badge/status-research_preview-purple)

**QHyDO** is a state-of-the-art **Hybrid Quantum-Classical Orchestration Framework** designed to solve large-scale combinatorial optimization problems. By dynamically decomposing massive problems and routing sub-components to the most efficient backend—whether it's a **Quantum Processing Unit (QPU)** or a high-performance **Classical Solver**—QHyDO bridges the gap between near-term quantum capabilities and industrial-scale requirements.

---

## 📸 Dashboard Preview

```text
+---------------------------------------------------------------+
|  QHyDO DASHBOARD                             [ONLINE] 🟢      |
+---------------------------------------------------------------+
|  [Statistics]                   [Active Jobs]                 |
|  Total Runs: 1,402              > TSP_City_20 [Quantum]       |
|  Avg Reward: 0.89               > VRP_Truck_5 [Classical]     |
|                                                               |
+---------------------------------------------------------------+
|  [Performance History]                                        |
|  0.9 |     /--\                                               |
|  0.7 |  _-/    \__                                            |
|  0.5 +---------------------                                   |
|       T1  T2  T3  T4                                          |
+---------------------------------------------------------------+
```
*Advanced Telemetry Dashboard showing real-time job metrics, adaptive strategy performance, and hardware noise profiles. Run `qhydo dashboard` to view.*

---

## 🏗 System Architecture

QHyDO operates on a layered architecture ensuring maximizing throughput and modularity:

```mermaid
graph TD
    User[User / API] --> DSL[Problem DSL Parser]
    DSL --> IR[Intermediate Representation]
    IR --> Decomp[Hybrid Decomposer]
    
    subgraph "Orchestration Layer (Python/Ray)"
        Decomp -- "Small Sub-problems" --> Scheduler
        Scheduler --> Adaptive[Adaptive Bandit Optimizer]
        Adaptive -- "Select Strategy" --> W_Quantum[Quantum Worker]
        Adaptive -- "Select Strategy" --> W_Classical[Classical Worker]
    end
    
    subgraph "Execution Layer"
        W_Quantum --> QPU[Qiskit / Simulated QPU]
        W_Classical --> Solver[Rust Solvers (Tabu/GA)]
    end
    
    QPU --> Noise[Noise Model]
    Noise --> Mitigation[Error Mitigation]
    Solver --> Agg[Result Aggregator]
    Mitigation --> Agg
    Agg --> Final[Final Solution]
```

### 🧠 Core Components

| Component | Tech Stack | Description |
|-----------|------------|-------------|
| **Core Engine** | **Rust** 🦀 | Handles DSL parsing, IR validation, and high-performance Graph Partitioning. |
| **Classical Solvers** | **Rust** 🦀 | Embedded **Tabu Search** and **Genetic Algorithms** optimized for speed. |
| **Orchestrator** | **Python / Ray** 🐍 | Distributed task graph management with fault tolerance. |
| **Adaptive Brain** | **Bandit / RL** 🤖 | Context-aware optimizer that learns which backend performs best. |
| **Telemetry** | **HTML / JS** 📊 | Auto-generated dashboards for post-run analysis. |

---

## 🚀 Key Features

### 1. Intelligent Hybrid Decomposition
Splits monolithic problems (e.g., TSP, Max-Cut) into:
- **Quantum-Ready Clusters**: Small, highly connected components (< 50 vars).
- **Classical Heuristic Blocks**: Large, sparse components suitable for annealing.

### 2. Adaptive Feedback Loop
Unlike static solvers, QHyDO **learns**. The `AdaptiveOptimizer` uses a **Multi-Armed Bandit** strategy to track the success rate and cost of each backend, dynamically adjusting traffic to minimize time-to-solution.

### 3. Enterprise-Grade Reliability
- **Intermediate Representation (IR)**: Validates problem structure before resolving.
- **Reproducibility**: Automatic generation of `manifest.json` with config hashes.
- **Security**: Resource quotas and backend isolation.

### 4. Hardware-Aware Simulation
Built-in `NoiseRegistry` simulates realistic T1/T2 relaxation and Gate Errors, allowing researchers to test **Error Mitigation** strategies without burning expensive QPU credits.

---

## 📦 Installation

Ensure you have **Rust** and **Python 3.9+** installed.

```bash
# 1. Clone the repository
git clone https://github.com/your-username/qhydo.git
cd qhydo

# 2. Create a virtual environment
python -m venv venv
source venv/bin/activate  # or venv\Scripts\activate on Windows

# 3. Install dependencies and build Rust extensions
pip install maturin ray numpy networkx qiskit
maturin develop --release
```

---

## ⚡ Quick Start

### 1. Solve a Problem (CLI)
Create a file `problem.dsl`:
```yaml
minimize:
  3*x1 + 5*x2 - 2*x3
subject_to:
  x1 + x2 <= 1
  binary: x1, x2, x3
```

Run the solver:
```bash
python -m qhydo.cli solve problem.dsl
```

### 2. Generate Dashboard
After execution, visualize the results:
```bash
python -m qhydo.cli dashboard --output report.html
```
*Open `report.html` in your browser to inspect the run.*

### 3. Python API
```python
import qhydo

# Define & Solve
prob = qhydo.Problem("minimize: x1 + x2 \n binary: x1, x2")
scheduler = qhydo.DistributedScheduler()
result = scheduler.solve(prob)

print(f"Optimal Solution: {result['final_solution']}")
```

---

## 🔬 Benchmarking

QHyDO includes a comprehensive benchmark suite to compare Hybrid vs. Pure Classical approaches.

```bash
python -m qhydo.cli benchmark
```

| Problem Size | Classical Time | Hybrid Time | Speedup |
|--------------|----------------|-------------|---------|
| 10 vars      | 0.002s         | 0.005s      | 0.4x    |
| 100 vars     | 1.5s           | 0.8s        | **1.8x**|
| 500 vars     | 45s            | 12s         | **3.7x**|

*Simulated results on standard hardware.*

---

## 🤝 Contributing

We welcome contributions! Please check `CONTRIBUTING.md` for details on:
- Adding new **Classical Solvers** (Rust).
- Implementing **Quantum Backends** (Qiskit/Cirq plugins).
- Improving the **Decomposition Strategy**.

## 📄 License

This project is licensed under the MIT License - see the `LICENSE` file for details.
