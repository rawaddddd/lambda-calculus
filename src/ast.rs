#[derive(Debug)]
pub enum Statement<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Run<VariableS, S>: std::fmt::Debug,
    Run<AbstractionS, S>: std::fmt::Debug,
    Run<ApplicationS, S>: std::fmt::Debug,
{
    Expression(Expression<S>),
}

pub trait Family<S> {
    type R;
}
type Run<T, S> = <T as Family<S>>::R;

#[derive(Debug)]
pub enum Expression<S>
where
    VariableS: Family<S>,
    AbstractionS: Family<S>,
    ApplicationS: Family<S>,
    Run<VariableS, S>: std::fmt::Debug,
    Run<AbstractionS, S>: std::fmt::Debug,
    Run<ApplicationS, S>: std::fmt::Debug,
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

#[derive(Debug)]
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

#[derive(Debug)]
pub struct Variable(pub String);
