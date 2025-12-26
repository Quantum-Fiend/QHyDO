import argparse
import sys
from .interface import Problem, load_problem
from .scheduler import DistributedScheduler, run_distributed_job
from .dashboard import DashboardGenerator
from .benchmarks import run_suite

def main():
    parser = argparse.ArgumentParser(
        description="QHyDO: Quantum Hybrid Distributed Optimizer CLI",
        epilog="Example: qhydo solve my_problem.dsl"
    )
    
    subparsers = parser.add_subparsers(dest="command", help="Available commands")
    
    # Solve Command
    solve_parser = subparsers.add_parser("solve", help="Solve an optimization problem")
    solve_parser.add_argument("file", help="Path to DSL file")
    solve_parser.add_argument("--cluster-size", type=int, default=20, help="Max variables per sub-problem")
    
    # Benchmark Command
    bench_parser = subparsers.add_parser("benchmark", help="Run benchmark suite")
    
    # Dashboard Command
    dash_parser = subparsers.add_parser("dashboard", help="Generate telemetry dashboard")
    dash_parser.add_argument("--output", default="dashboard.html", help="Output HTML file path")

    args = parser.parse_args()
    
    if args.command == "solve":
        print(f"🚀 Solving {args.file}...")
        try:
            result = run_distributed_job(args.file)
            print(f"✅ Success! Run ID: {result.get('run_id')}")
            print(f"🧩 Sub-problems: {result.get('subproblem_count')}")
            print(f"💡 Solution: {result.get('final_solution')}")
        except Exception as e:
            print(f"❌ Error: {e}")
            sys.exit(1)
            
    elif args.command == "benchmark":
        print("🧪 Running Benchmarks...")
        results = run_suite()
        print(results)
        
    elif args.command == "dashboard":
        print("📊 Generating Dashboard...")
        gen = DashboardGenerator()
        gen.generate_html(args.output)
        
    else:
        parser.print_help()

if __name__ == "__main__":
    main()
