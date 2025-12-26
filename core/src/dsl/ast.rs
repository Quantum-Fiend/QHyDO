use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VarType {
    Binary,
    Integer { min: i64, max: i64 },
    Continuous { min: f64, max: f64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Variable {
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    Var(Variable),
    Constant(f64),
    Add(Box<Expression>, Box<Expression>),
    Mul(Box<Expression>, Box<Expression>),
    // Could add more like Pow etc.
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Inequality {
    Leq, // <=
    Eq,  // ==
    Geq, // >=
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Constraint {
    pub lhs: Expression,
    pub relation: Inequality,
    pub rhs: Expression,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Objective {
    pub expr: Expression,
    pub minimize: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    pub variables: Vec<(Variable, VarType)>,
    pub constraints: Vec<Constraint>,
    pub objective: Objective,
}
