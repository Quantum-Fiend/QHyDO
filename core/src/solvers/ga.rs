use crate::ir::definitions::{OptimizationIR, Solution, VarId};
use crate::solvers::Solver;
use anyhow::Result;
use rand::Rng;

pub struct GeneticAlgorithm {
    pub max_generations: usize,
    pub population_size: usize,
    pub mutation_rate: f64,
}

impl GeneticAlgorithm {
    pub fn new(max_generations: usize, population_size: usize, mutation_rate: f64) -> Self {
        Self { max_generations, population_size, mutation_rate }
    }
}

impl Solver for GeneticAlgorithm {
    fn solve(&self, problem: &OptimizationIR) -> Result<Solution> {
        let mut rng = rand::thread_rng();
        let vars: Vec<VarId> = problem.variables.keys().cloned().collect();
        
        // Init population
        let mut population: Vec<Solution> = (0..self.population_size).map(|_| {
            vars.iter()
                .map(|v| (*v, if rng.gen_bool(0.5) { 1.0 } else { 0.0 }))
                .collect()
        }).collect();

        let mut best_sol = population[0].clone();
        let mut best_val = problem.evaluate(&best_sol);

        for _ in 0..self.max_generations {
            let mut new_population = Vec::with_capacity(self.population_size);
            
            // Selection (Tournament)
            // Crossover & Mutation
            while new_population.len() < self.population_size {
                let p1 = tournament_select(&population, problem, &mut rng);
                let p2 = tournament_select(&population, problem, &mut rng);
                
                let mut child = crossover(&p1, &p2, &vars, &mut rng);
                mutate(&mut child, &vars, self.mutation_rate, &mut rng);
                
                let val = problem.evaluate(&child);
                if val < best_val {
                    best_val = val;
                    best_sol = child.clone();
                }
                new_population.push(child);
            }
            population = new_population;
        }

        Ok(best_sol)
    }
}

fn tournament_select<'a, R: Rng>(pop: &'a [Solution], problem: &OptimizationIR, rng: &mut R) -> &'a Solution {
    let k = 3;
    let mut best: Option<&Solution> = None;
    let mut best_val = f64::INFINITY;
    
    for _ in 0..k {
        let candidate = &pop[rng.gen_range(0..pop.len())];
        let val = problem.evaluate(candidate);
        if val < best_val {
            best_val = val;
            best = Some(candidate);
        }
    }
    best.unwrap()
}

fn crossover<R: Rng>(p1: &Solution, p2: &Solution, vars: &[VarId], rng: &mut R) -> Solution {
    let split = rng.gen_range(0..vars.len());
    let mut child = Solution::new();
    for (i, v) in vars.iter().enumerate() {
        if i < split {
            child.insert(*v, p1[v]);
        } else {
            child.insert(*v, p2[v]);
        }
    }
    child
}

fn mutate<R: Rng>(sol: &mut Solution, vars: &[VarId], rate: f64, rng: &mut R) {
    for v in vars {
        if rng.gen_bool(rate) {
            let val = sol[v];
            sol.insert(*v, if val > 0.5 { 0.0 } else { 1.0 });
        }
    }
}
