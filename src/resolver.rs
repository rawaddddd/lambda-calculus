use std::{collections::HashMap, path::PathBuf};

use crate::{
    ast::{DeBruijnIndexed, Expression, Spanned, Statement, Variable},
    error::ResolveError,
    interpret_file,
};

// variable name -> (expression, is local)
pub type Environment<T> = HashMap<String, (Expression<T>, bool)>;

pub fn resolve_statement(
    statement: Statement<Spanned>,
    environment: &mut Environment<DeBruijnIndexed>,
    mut current_path: PathBuf,
) -> miette::Result<Statement<DeBruijnIndexed>> {
    Ok(match statement {
        Statement::Import(_, name) => {
            current_path.push(name.clone());
            current_path.set_extension("txt");
            let mut temp_environment: Environment<DeBruijnIndexed> = HashMap::new();
            interpret_file(current_path, &mut temp_environment)?;
            for (key, (expression, is_local)) in temp_environment.into_iter() {
                if is_local {
                    environment.insert(key, (expression, false));
                }
            }
            Statement::Import((), name)
        }
        Statement::Print(location, variable) => Statement::Print(
            environment
                .get(&variable.0)
                .map(|(expression, _)| expression)
                .ok_or(ResolveError {
                    reason: format!("Undefined variable {}", variable.0),
                    location: location.into(),
                    suggestion: Some(format!(
                        "Define the variable {} as an environment variable",
                        variable.0
                    )),
                })?
                .clone(),
            variable,
        ),
        Statement::Assignment(_, variable, expression) => {
            let expression = resolve_expression(expression, environment)?;
            environment.insert(variable.0.clone(), (expression.clone(), true));
            Statement::Assignment((), variable, expression)
        }
        Statement::Expression(_, expression) => {
            Statement::Expression((), resolve_expression(expression, environment)?)
        }
    })
}

pub fn resolve_expression(
    expression: Expression<Spanned>,
    environment: &Environment<DeBruijnIndexed>,
) -> miette::Result<Expression<DeBruijnIndexed>> {
    fn resolve_helper(
        expression: Expression<Spanned>,
        depth: usize,
        variable_to_depth: &mut HashMap<String, usize>,
        environment: &Environment<DeBruijnIndexed>,
    ) -> miette::Result<Expression<DeBruijnIndexed>> {
        Ok(match expression {
            Expression::Variable(location, ref variable @ Variable(ref name)) => {
                match variable_to_depth.get(name) {
                    Some(index) => Expression::Variable(depth - index.clone(), variable.clone()),
                    None => environment
                        .get(name)
                        .map(|(expression, _)| expression)
                        .ok_or(ResolveError{reason: format!("Undefined variable {}", name), location: location.into(), suggestion: Some(format!("Define the variable {} in a surrounding function or as an environment variable", name))})?
                        .clone(),
                }
            }
            Expression::Abstraction(location, ref variable @ Variable(ref variable_name), expression) => {
                if let Some(_) = variable_to_depth.insert(variable_name.clone(), depth) {
                    return Err(ResolveError{reason: format!("Variable {} already defined", variable_name), location: location.into(), suggestion: Some(format!("Change the name of the variable {}", variable_name))}.into())
                };
                let expression =
                    resolve_helper(*expression, depth + 1, variable_to_depth, environment)?;
                variable_to_depth.remove(variable_name);
                Expression::Abstraction((), variable.clone(), Box::new(expression))
            }
            Expression::Application(_, function, parameter) => Expression::Application(
                (),
                Box::new(resolve_helper(
                    *function,
                    depth,
                    variable_to_depth,
                    environment,
                )?),
                Box::new(resolve_helper(
                    *parameter,
                    depth,
                    variable_to_depth,
                    environment,
                )?),
            ),
        })
    }

    resolve_helper(expression, 0, &mut HashMap::new(), environment)
}
