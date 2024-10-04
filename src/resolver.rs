use std::collections::HashMap;

use crate::ast::{DeBruijnIndexed, Expression, Statement, Undecorated, Variable};

pub fn resolve_statement(statement: Statement<Undecorated>) -> Statement<DeBruijnIndexed> {
    match statement {
        Statement::Expression(expression) => Statement::Expression(resolve_expression(expression)),
    }
}

pub fn resolve_expression(expression: Expression<Undecorated>) -> Expression<DeBruijnIndexed> {
    fn resolve_helper(
        expression: Expression<Undecorated>,
        depth: usize,
        variable_to_depth: &mut HashMap<String, usize>,
    ) -> Expression<DeBruijnIndexed> {
        match expression {
            Expression::Variable(_, ref variable @ Variable(ref name)) => Expression::Variable(
                depth
                    - variable_to_depth
                        .get(name)
                        .expect(&format!("Undefined variable {}", name))
                        .clone(),
                variable.clone(),
            ),
            Expression::Abstraction(_, ref variable @ Variable(ref variable_name), expression) => {
                if let Some(_) = variable_to_depth.insert(variable_name.clone(), depth) {
                    panic!("Variable {} already defined", variable_name)
                };
                let expression = resolve_helper(*expression, depth + 1, variable_to_depth);
                variable_to_depth.remove(variable_name);
                Expression::Abstraction((), variable.clone(), Box::new(expression))
            }
            Expression::Application(function, parameter) => Expression::Application(
                Box::new(resolve_helper(*function, depth, variable_to_depth)),
                Box::new(resolve_helper(*parameter, depth, variable_to_depth)),
            ),
        }
    }

    resolve_helper(expression, 0, &mut HashMap::new())
}
