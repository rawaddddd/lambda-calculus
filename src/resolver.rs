use std::collections::HashMap;

use crate::ast::{DeBruijnIndexed, Expression, Spanned, Statement, Variable};

type Environment<T> = HashMap<String, Expression<T>>;

pub fn resolve_statement(
    statement: Statement<Spanned>,
    environment: &mut Environment<DeBruijnIndexed>,
) -> Statement<DeBruijnIndexed> {
    match statement {
        Statement::Assignment(variable, expression) => {
            let expression = resolve_expression(expression, environment);
            environment.insert(variable.0.clone(), expression.clone());
            Statement::Assignment(variable, expression)
        }
        Statement::Expression(expression) => {
            Statement::Expression(resolve_expression(expression, environment))
        }
    }
}

pub fn resolve_expression(
    expression: Expression<Spanned>,
    environment: &Environment<DeBruijnIndexed>,
) -> Expression<DeBruijnIndexed> {
    fn resolve_helper(
        expression: Expression<Spanned>,
        depth: usize,
        variable_to_depth: &mut HashMap<String, usize>,
        environment: &Environment<DeBruijnIndexed>,
    ) -> Expression<DeBruijnIndexed> {
        match expression {
            Expression::Variable(_, ref variable @ Variable(ref name)) => {
                match variable_to_depth.get(name) {
                    Some(index) => Expression::Variable(depth - index.clone(), variable.clone()),
                    None => environment
                        .get(name)
                        .expect(&format!("Undefined variable {}", name))
                        .clone(),
                }
            }
            Expression::Abstraction(_, ref variable @ Variable(ref variable_name), expression) => {
                if let Some(_) = variable_to_depth.insert(variable_name.clone(), depth) {
                    panic!("Variable {} already defined", variable_name)
                };
                let expression =
                    resolve_helper(*expression, depth + 1, variable_to_depth, environment);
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
                )),
                Box::new(resolve_helper(
                    *parameter,
                    depth,
                    variable_to_depth,
                    environment,
                )),
            ),
        }
    }

    resolve_helper(expression, 0, &mut HashMap::new(), environment)
}
