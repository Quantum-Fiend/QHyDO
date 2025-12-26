use crate::dsl::ast::{self, Expression, Problem};
use crate::ir::definitions::{ConstraintType, IRConstraint, IRNode, OptimizationIR, VarId};
use std::collections::HashMap;

pub fn compile_problem(problem: &Problem) -> Result<OptimizationIR, String> {
    let mut ir = OptimizationIR::new();
    let mut name_to_id: HashMap<String, VarId> = HashMap::new();

    // 1. Register Variables
    for (var, vtype) in &problem.variables {
        let id = ir.add_variable(var.name.clone(), vtype.clone());
        name_to_id.insert(var.name.clone(), id);
    }

    // 2. Compile Objective
    let (lin, quad, constant) = flatten_expression(&problem.objective.expr, &name_to_id)?;
    ir.objective_linear = lin;
    ir.objective_quadratic = quad;
    ir.objective_constant = constant;
    ir.minimize = problem.objective.minimize;

    // 3. Compile Constraints
    for (i, c) in problem.constraints.iter().enumerate() {
        // Move everything to LHS: lhs - rhs relation 0
        // But for simplicity, let's just flatten LHS and RHS separately
        let (lhs_lin, lhs_quad, lhs_const) = flatten_expression(&c.lhs, &name_to_id)?;
        let (rhs_lin, rhs_quad, rhs_const) = flatten_expression(&c.rhs, &name_to_id)?;
        
        // Combine: (lhs - rhs) relation 0
        // New LHS = lhs - rhs
        // New Constant = rhs_const - lhs_const (if we move constant to RHS)
        
        let mut final_lin = lhs_lin;
        for (v, coeff) in rhs_lin {
            *final_lin.entry(v).or_insert(0.0) -= coeff;
        }

        let mut final_quad = lhs_quad;
        for (k, coeff) in rhs_quad {
            *final_quad.entry(k).or_insert(0.0) -= coeff;
        }

        let new_rhs = rhs_const - lhs_const;

        ir.constraints.push(IRConstraint {
            id: i,
            terms: final_lin,
            quadratic_terms: final_quad,
            constant: 0.0, // We moved it to RHS
            relation: c.relation.clone(),
            rhs: new_rhs,
        });
    }

    Ok(ir)
}

fn flatten_expression(
    expr: &Expression,
    vars: &HashMap<String, VarId>,
) -> Result<(HashMap<VarId, f64>, HashMap<(VarId, VarId), f64>, f64), String> {
    // Returns (LinearMap, QuadraticMap, Constant)
    match expr {
        Expression::Constant(c) => Ok((HashMap::new(), HashMap::new(), *c)),
        Expression::Var(v) => {
            let id = vars.get(&v.name)
                .ok_or_else(|| format!("Undefined variable: {}", v.name))?;
            let mut lin = HashMap::new();
            lin.insert(*id, 1.0);
            Ok((lin, HashMap::new(), 0.0))
        }
        Expression::Add(left, right) => {
            let (l_lin, l_quad, l_c) = flatten_expression(left, vars)?;
            let (r_lin, r_quad, r_c) = flatten_expression(right, vars)?;
            
            let mut lin = l_lin;
            for (k, v) in r_lin {
                *lin.entry(k).or_insert(0.0) += v;
            }
            
            let mut quad = l_quad;
            for (k, v) in r_quad {
                *quad.entry(k).or_insert(0.0) += v;
            }
            
            Ok((lin, quad, l_c + r_c))
        }
        Expression::Mul(left, right) => {
            // This is tricky. We support:
            // Constant * Expr
            // Expr * Constant
            // Linear * Linear (produces Quadratic)
            
            let (l_lin, l_quad, l_c) = flatten_expression(left, vars)?;
            let (r_lin, r_quad, r_c) = flatten_expression(right, vars)?;

            // If any side has quadratic, we can't multiply (Generic non-linear not supported yet)
            if !l_quad.is_empty() || !r_quad.is_empty() {
                return Err("Higher order terms (>2) not supported yet".into());
            }

            let mut final_lin = HashMap::new();
            let mut final_quad = HashMap::new();
            let mut final_const = 0.0;

            // (L + C1) * (R + C2) = L*R + L*C2 + R*C1 + C1*C2
            
            // 1. C1 * C2
            final_const += l_c * r_c;

            // 2. L * C2
            for (v, coeff) in &l_lin {
                *final_lin.entry(*v).or_insert(0.0) += coeff * r_c;
            }

            // 3. R * C1
            for (v, coeff) in &r_lin {
                *final_lin.entry(*v).or_insert(0.0) += coeff * l_c;
            }

            // 4. L * R (Quadratic)
            for (v1, c1) in &l_lin {
                for (v2, c2) in &r_lin {
                    // Normalize key order
                    let k = if v1.0 <= v2.0 { (*v1, *v2) } else { (*v2, *v1) };
                    *final_quad.entry(k).or_insert(0.0) += c1 * c2;
                }
            }

            Ok((final_lin, final_quad, final_const))
        }
    }
}
