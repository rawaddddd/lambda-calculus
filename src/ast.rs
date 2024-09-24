#[derive(Debug)]
pub enum Statement {
    Expression(Expression),
}

#[derive(Debug)]
pub enum Expression {
    Variable(Variable),
    Abstraction(Variable, Box<Expression>),
    Application(Box<Expression>, Box<Expression>),
}

#[derive(Debug)]
pub struct Variable(pub String);
