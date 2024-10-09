use crate::{
    ast::{DeBruijnIndexed, Expression, Statement, Variable},
    resolver::Environment,
};

pub fn normalize_statement(
    statement: Statement<DeBruijnIndexed>,
    eager: bool,
    deep: bool,
    environment: &mut Environment<DeBruijnIndexed>,
) -> Statement<DeBruijnIndexed> {
    match statement {
        Statement::Import(_, _) => statement,
        Statement::Print(_, Variable(ref name)) => {
            println!(
                "{} = {}",
                name,
                environment
                    .get(name)
                    .map(|(expression, _)| expression)
                    .unwrap()
            ); // can safely unwrap since the variable is checked during resolution
            statement
        }
        Statement::Assignment(_, variable, expression) => {
            let normalized_expression = normalize_expression(expression, eager, deep);
            let (_, is_local) = environment.get(&variable.0).unwrap();
            environment.insert(
                variable.0.clone(),
                (normalized_expression.clone(), *is_local),
            );
            Statement::Assignment((), variable, normalized_expression)
        }
        Statement::Expression(_, expression) => {
            Statement::Expression((), normalize_expression(expression, eager, deep))
        }
    }
}

pub fn normalize_expression(
    expression: Expression<DeBruijnIndexed>,
    eager: bool,
    deep: bool,
) -> Expression<DeBruijnIndexed> {
    fn walk(
        expression: Expression<DeBruijnIndexed>,
        eager: bool,
        deep: bool,
    ) -> Expression<DeBruijnIndexed> {
        match expression {
            Expression::Variable(_, _) => expression,
            Expression::Abstraction(_, variable, body) => {
                if deep {
                    let new_body = walk(*body, eager, deep);
                    Expression::Abstraction((), variable, Box::new(new_body))
                } else {
                    Expression::Abstraction((), variable, body)
                }
            }
            Expression::Application(_, function, parameter) => {
                let parameter = if eager {
                    walk(*parameter, eager, deep)
                } else {
                    *parameter
                };
                let function = walk(*function, eager, deep);
                match function {
                    Expression::Abstraction(_, _, body) => {
                        walk(substitute(parameter, *body), eager, deep)
                    }
                    _ => Expression::Application((), Box::new(function), Box::new(parameter)),
                }
            }
        }
    }
    walk(expression, eager, deep)
}

fn substitute(
    new_expression: Expression<DeBruijnIndexed>,
    expression: Expression<DeBruijnIndexed>,
) -> Expression<DeBruijnIndexed> {
    fn walk(
        index: usize,
        new_expression: Expression<DeBruijnIndexed>,
        expression: Expression<DeBruijnIndexed>,
    ) -> Expression<DeBruijnIndexed> {
        match expression {
            Expression::Variable(variable_index, _) if variable_index == index => {
                shift(index - 1, new_expression)
            }
            Expression::Variable(variable_index, name) if variable_index > index => {
                Expression::Variable(variable_index - 1, name)
            }
            Expression::Variable(_, _) => expression,
            Expression::Abstraction(_, variable, body) => Expression::Abstraction(
                (),
                variable,
                Box::new(walk(index + 1, new_expression, *body)),
            ),
            Expression::Application(_, function, parameter) => Expression::Application(
                (),
                Box::new(walk(index, new_expression.clone(), *function)),
                Box::new(walk(index, new_expression, *parameter)),
            ),
        }
    }
    walk(1, new_expression, expression)
}

fn shift(offset: usize, expression: Expression<DeBruijnIndexed>) -> Expression<DeBruijnIndexed> {
    fn walk(
        depth: usize,
        offset: usize,
        expression: Expression<DeBruijnIndexed>,
    ) -> Expression<DeBruijnIndexed> {
        match expression {
            Expression::Variable(index, variable) if index >= depth => {
                Expression::Variable(index + offset, variable)
            }
            Expression::Variable(_, _) => expression,
            Expression::Abstraction(_, variable, body) => {
                Expression::Abstraction((), variable, Box::new(walk(depth + 1, offset, *body)))
            }
            Expression::Application(_, function, parameter) => Expression::Application(
                (),
                Box::new(walk(depth, offset, *function)),
                Box::new(walk(depth, offset, *parameter)),
            ),
        }
    }
    walk(1, offset, expression)
}
