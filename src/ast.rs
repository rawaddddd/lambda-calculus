pub enum Statement<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
{
    Expression(Expression<S>),
}

pub trait Family<S> {
    type R;
}
type Run<T, S> = <T as Family<S>>::R;

pub enum Expression<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
{
    Variable(Run<VariableS, S>),
    Abstraction(Run<AbstractionS, S>, Box<Expression<S>>),
    Application(Box<Expression<S>>, Box<Expression<S>>),
}

pub struct VariableS;
pub struct AbstractionS;
pub struct ApplicationS;

#[derive(Debug)]
pub struct Undecorated;

impl Family<Undecorated> for VariableS {
    type R = Variable;
}

impl Family<Undecorated> for AbstractionS {
    type R = Variable;
}

impl Family<Undecorated> for ApplicationS {
    type R = ();
}

#[derive(Debug, Clone)]
pub struct DeBruijnIndexed;

impl Family<DeBruijnIndexed> for VariableS {
    type R = usize;
}

impl Family<DeBruijnIndexed> for AbstractionS {
    type R = ();
}

impl Family<DeBruijnIndexed> for ApplicationS {
    type R = ();
}

#[derive(Debug, Clone)]
pub struct Variable(pub String);

impl<S: std::fmt::Debug> std::fmt::Debug for Statement<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Run<VariableS, S>: std::fmt::Debug,
    Run<AbstractionS, S>: std::fmt::Debug,
    Run<ApplicationS, S>: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Expression(arg0) => f.debug_tuple("Expression").field(arg0).finish(),
        }
    }
}

impl<S> std::fmt::Display for Statement<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Expression<S>: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Statement::Expression(expression) => write!(f, "{};", expression),
        }
    }
}

impl<S: Clone> Clone for Expression<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Run<VariableS, S>: Clone,
    Run<AbstractionS, S>: Clone,
    Run<ApplicationS, S>: Clone,
{
    fn clone(&self) -> Self {
        match self {
            Self::Variable(arg0) => Self::Variable(arg0.clone()),
            Self::Abstraction(arg0, arg1) => Self::Abstraction(arg0.clone(), arg1.clone()),
            Self::Application(arg0, arg1) => Self::Application(arg0.clone(), arg1.clone()),
        }
    }
}

impl<S: std::fmt::Debug> std::fmt::Debug for Expression<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Run<VariableS, S>: std::fmt::Debug,
    Run<AbstractionS, S>: std::fmt::Debug,
    Run<ApplicationS, S>: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Variable(arg0) => f.debug_tuple("Variable").field(arg0).finish(),
            Self::Abstraction(arg0, arg1) => f
                .debug_tuple("Abstraction")
                .field(arg0)
                .field(arg1)
                .finish(),
            Self::Application(arg0, arg1) => f
                .debug_tuple("Application")
                .field(arg0)
                .field(arg1)
                .finish(),
        }
    }
}

impl std::fmt::Display for Expression<Undecorated> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Variable(Variable(name)) => write!(f, "{}", name),
            Expression::Abstraction(Variable(variable), expression) => {
                write!(f, "λ{}.{}", variable, expression)
            }
            Expression::Application(expression, expression1) => {
                write!(
                    f,
                    "{} {}",
                    match **expression {
                        Expression::Abstraction(_, _) => format!("({})", expression),
                        _ => format!("{}", expression),
                    },
                    match **expression1 {
                        Expression::Variable(_) => format!("{}", expression1),
                        _ => format!("({})", expression1),
                    }
                )
            }
        }
    }
}

impl std::fmt::Display for Expression<DeBruijnIndexed> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Variable(variable) => write!(f, "{}", variable),
            Expression::Abstraction(_, expression) => {
                write!(f, "λ{}", expression)
            }
            Expression::Application(expression, expression1) => {
                write!(
                    f,
                    "{} {}",
                    match **expression {
                        Expression::Abstraction(_, _) => format!("({})", expression),
                        _ => format!("{}", expression),
                    },
                    match **expression1 {
                        Expression::Variable(_) => format!("{}", expression1),
                        _ => format!("({})", expression1),
                    }
                )
            }
        }
    }
}
