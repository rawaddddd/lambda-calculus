use ast::Statement;
use clap::Parser;
use interpreter::normalize;
use lalrpop_util::lalrpop_mod;
use resolver::resolve;

lalrpop_mod!(grammar);

mod ast;
mod interpreter;
mod resolver;

/// Lambda Calculus Interpreter
#[derive(Parser, Debug)]
struct Args {
    /// Lambda calculus source file path
    path: String,
}

fn main() {
    let args = Args::parse();
    let source_code =
        std::fs::read_to_string(args.path).expect("Error occurred while reading file.");

    let parser = grammar::ProgramParser::new();
    let ast = parser.parse(&source_code).unwrap();
    dbg!(&ast);
    println!("{}", ast.get(0).unwrap());

    let resolved_ast = ast
        .into_iter()
        .map(|statement| match statement {
            Statement::Expression(expression) => Statement::Expression(resolve(expression)),
        })
        .collect::<Vec<_>>();
    dbg!(&resolved_ast);
    println!("{}", resolved_ast.get(0).unwrap());

    let normalized_ast = resolved_ast
        .into_iter()
        .map(|statement| match statement {
            Statement::Expression(expression) => {
                Statement::Expression(normalize(expression, true, true))
            }
        })
        .collect::<Vec<_>>();
    dbg!(&normalized_ast);
    println!("{}", normalized_ast.get(0).unwrap());
}
