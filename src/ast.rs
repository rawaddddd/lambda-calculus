use std::{fmt::Debug, ops::Range, path::PathBuf};

pub trait Family<S> {
    type R;
}

type Run<T, S> = <T as Family<S>>::R;

#[derive(Debug)]
pub struct Spanned;

#[derive(Debug, Clone)]
pub struct DeBruijnIndexed;

pub enum Statement<S>
where
    ImportS: Family<S>,
    PrintS: Family<S>,
    AssignmentS: Family<S>,
    ExpressionS: Family<S>,
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
{
    Import(Run<ImportS, S>, PathBuf),
    Print(Run<PrintS, S>, Variable),
    Assignment(Run<AssignmentS, S>, Variable, Expression<S>),
    Expression(Run<ExpressionS, S>, Expression<S>),
}

pub struct ImportS;
pub struct PrintS;
pub struct AssignmentS;
pub struct ExpressionS;

impl Family<Spanned> for ImportS {
    type R = Range<usize>;
}

impl Family<Spanned> for PrintS {
    type R = Range<usize>;
}

impl Family<Spanned> for AssignmentS {
    type R = Range<usize>;
}

impl Family<Spanned> for ExpressionS {
    type R = Range<usize>;
}

impl Family<DeBruijnIndexed> for ImportS {
    type R = ();
}

impl Family<DeBruijnIndexed> for PrintS {
    type R = Expression<DeBruijnIndexed>;
}

impl Family<DeBruijnIndexed> for AssignmentS {
    type R = ();
}

impl Family<DeBruijnIndexed> for ExpressionS {
    type R = ();
}

pub enum Expression<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
{
    Variable(Run<VariableS, S>, Variable),
    Abstraction(Run<AbstractionS, S>, Variable, Box<Expression<S>>),
    Application(Run<ApplicationS, S>, Box<Expression<S>>, Box<Expression<S>>),
}

pub struct VariableS;
pub struct AbstractionS;
pub struct ApplicationS;

impl Family<Spanned> for VariableS {
    type R = Range<usize>;
}

impl Family<Spanned> for AbstractionS {
    type R = Range<usize>;
}

impl Family<Spanned> for ApplicationS {
    type R = Range<usize>;
}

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
    ImportS: Family<S>,
    PrintS: Family<S>,
    AssignmentS: Family<S>,
    ExpressionS: Family<S>,
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Run<ImportS, S>: std::fmt::Debug,
    Run<PrintS, S>: std::fmt::Debug,
    Run<AssignmentS, S>: std::fmt::Debug,
    Run<ExpressionS, S>: std::fmt::Debug,
    Run<VariableS, S>: std::fmt::Debug,
    Run<AbstractionS, S>: std::fmt::Debug,
    Run<ApplicationS, S>: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Import(arg0, arg1) => f.debug_tuple("Import").field(arg0).field(arg1).finish(),
            Self::Print(arg0, arg1) => f.debug_tuple("Print").field(arg0).field(arg1).finish(),
            Self::Assignment(arg0, arg1, arg2) => f
                .debug_tuple("Assignment")
                .field(arg0)
                .field(arg1)
                .field(arg2)
                .finish(),
            Self::Expression(arg0, arg1) => {
                f.debug_tuple("Expression").field(arg0).field(arg1).finish()
            }
        }
    }
}

impl<S> std::fmt::Display for Statement<S>
where
    ImportS: Family<S>,
    PrintS: Family<S>,
    AssignmentS: Family<S>,
    ExpressionS: Family<S>,
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Expression<S>: std::fmt::Display,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Statement::Import(_, name) => write!(f, "import {:?}", name),
            Statement::Print(_, Variable(variable)) => write!(f, "print {}", variable),
            Statement::Assignment(_, Variable(variable), expression) => {
                write!(f, "{} = {};", variable, expression)
            }
            Statement::Expression(_, expression) => write!(f, "{};", expression),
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
            Self::Variable(arg0, arg1) => Self::Variable(arg0.clone(), arg1.clone()),
            Self::Abstraction(arg0, arg1, arg2) => {
                Self::Abstraction(arg0.clone(), arg1.clone(), arg2.clone())
            }
            Self::Application(arg0, arg1, arg2) => {
                Self::Application(arg0.clone(), arg1.clone(), arg2.clone())
            }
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
            Self::Variable(arg0, arg1) => {
                f.debug_tuple("Variable").field(arg0).field(arg1).finish()
            }
            Self::Abstraction(arg0, arg1, arg2) => f
                .debug_tuple("Abstraction")
                .field(arg0)
                .field(arg1)
                .field(arg2)
                .finish(),
            Self::Application(arg0, arg1, arg2) => f
                .debug_tuple("Application")
                .field(arg0)
                .field(arg1)
                .field(arg2)
                .finish(),
        }
    }
}

impl std::fmt::Display for Expression<Spanned> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Variable(_, Variable(name)) => write!(f, "{}", name),
            Expression::Abstraction(_, Variable(variable), expression) => {
                write!(f, "λ{}.{}", variable, expression)
            }
            Expression::Application(_, expression, expression1) => {
                write!(
                    f,
                    "{} {}",
                    match **expression {
                        Expression::Abstraction(_, _, _) => format!("({})", expression),
                        _ => format!("{}", expression),
                    },
                    match **expression1 {
                        Expression::Variable(_, _) => format!("{}", expression1),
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
            Expression::Variable(variable, _) => write!(f, "{}", variable),
            Expression::Abstraction(_, _, expression) => {
                write!(f, "λ{}", expression)
            }
            Expression::Application(_, expression, expression1) => {
                write!(
                    f,
                    "{} {}",
                    match **expression {
                        Expression::Abstraction(_, _, _) => format!("({})", expression),
                        _ => format!("{}", expression),
                    },
                    match **expression1 {
                        Expression::Variable(_, _) => format!("{}", expression1),
                        _ => format!("({})", expression1),
                    }
                )
            }
        }
    }
}
