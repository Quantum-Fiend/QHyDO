use crate::dsl::ast::*;
use nom::{
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::complete::{char, digit1, multispace0, multispace1, space0},
    combinator::{map, map_res, opt, recognize},
    multi::{separated_list0, separated_list1},
    sequence::{delimited, pair, preceded, separated_pair, tuple},
    IResult,
};
use std::str::FromStr;

fn identifier(input: &str) -> IResult<&str, String> {
    map(
        take_while1(|c: char| c.is_alphanumeric() || c == '_'),
        String::from,
    )(input)
}

fn number(input: &str) -> IResult<&str, f64> {
    map_res(
        recognize(pair(
            opt(char('-')),
            pair(digit1, opt(pair(char('.'), digit1))),
        )),
        f64::from_str,
    )(input)
}

fn variable(input: &str) -> IResult<&str, Expression> {
    map(identifier, |name| Expression::Var(Variable { name }))(input)
}

fn constant(input: &str) -> IResult<&str, Expression> {
    map(number, Expression::Constant)(input)
}

fn term(input: &str) -> IResult<&str, Expression> {
    alt((
        map(pair(number, preceded(pair(char('*'), space0), identifier)), |(c, v)| {
            Expression::Mul(
                Box::new(Expression::Constant(c)),
                Box::new(Expression::Var(Variable { name: v })),
            )
        }),
        variable,
        constant,
    ))(input)
}

// Simplified expression parser (just sums of terms for now to handle linear expressions easily)
// A real parser would handle operator precedence properly.
fn expression(input: &str) -> IResult<&str, Expression> {
    let (input, first) = term(input)?;
    let (input, rest) = separated_list0(
        preceded(space0, char('+')),
        preceded(space0, term),
    )(input)?;

    let expr = rest.into_iter().fold(first, |acc, val| {
        Expression::Add(Box::new(acc), Box::new(val))
    });
    Ok((input, expr))
}

fn inequality(input: &str) -> IResult<&str, Inequality> {
    alt((
        map(tag("<="), |_| Inequality::Leq),
        map(tag(">="), |_| Inequality::Geq),
        map(tag("="), |_| Inequality::Eq),
    ))(input)
}

fn constraint(input: &str) -> IResult<&str, Constraint> {
    let (input, lhs) = expression(input)?;
    let (input, _) = space0(input)?;
    let (input, relation) = inequality(input)?;
    let (input, _) = space0(input)?;
    let (input, rhs) = expression(input)?;
    Ok((input, Constraint { lhs, relation, rhs }))
}

fn var_decl(input: &str) -> IResult<&str, (Vec<String>, VarType)> {
    let (input, type_tag) = alt((
        tag("binary"),
        tag("integer"),
        tag("continuous"),
    ))(input)?;
    let (input, _) = pair(char(':'), space0)(input)?;
    let (input, vars) = separated_list1(
        preceded(space0, char(',')),
        preceded(space0, identifier),
    )(input)?;
    
    let vtype = match type_tag {
        "binary" => VarType::Binary,
        "integer" => VarType::Integer { min: i64::MIN, max: i64::MAX }, // Default
        "continuous" => VarType::Continuous { min: f64::MIN, max: f64::MAX }, // Default
        _ => unreachable!(),
    };

    Ok((input, (vars, vtype)))
}

fn objective(input: &str) -> IResult<&str, Objective> {
    let (input, goal) = alt((tag("minimize"), tag("maximize")))(input)?;
    let (input, _) = pair(char(':'), multispace0)(input)?;
    let (input, expr) = expression(input)?;
    Ok((input, Objective {
        expr,
        minimize: goal == "minimize",
    }))
}

pub fn parse_problem(input: &str) -> IResult<&str, Problem> {
    let (input, obj) = preceeded_ws(objective)(input)?;
    let (input, _) = preceeded_ws(tag("subject_to:"))(input)?;
    let (input, constraints) = separated_list0(multispace1, constraint)(input)?;
    // Var declarations
    let (input, _) = multispace0(input)?;
    let (input, var_decls) = separated_list0(multispace1, var_decl)(input)?;

    let mut variables = Vec::new();
    for (names, vtype) in var_decls {
        for name in names {
            variables.push((Variable { name }, vtype.clone()));
        }
    }

    Ok((input, Problem {
        objective: obj,
        constraints,
        variables,
    }))
}

fn preceeded_ws<'a, F, O>(parser: F) -> impl FnMut(&'a str) -> IResult<&'a str, O>
where
    F: FnMut(&'a str) -> IResult<&'a str, O>,
{
    preceded(multispace0, parser)
}
