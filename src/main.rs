use std::collections::HashMap;

use clap::Parser;
use interpreter::normalize_statement;
use lalrpop_util::lalrpop_mod;
use resolver::resolve_statement;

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
    println!(
        "{}",
        ast.iter()
            .map(|statement| statement.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );

    let mut environment = HashMap::new();

    let resolved_ast = ast
        .into_iter()
        .map(|statement| resolve_statement(statement, &mut environment))
        .collect::<Vec<_>>();
    dbg!(&resolved_ast);
    println!(
        "{}",
        resolved_ast
            .iter()
            .map(|statement| statement.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );

    let normalized_ast = resolved_ast
        .into_iter()
        .map(|statement| normalize_statement(statement, true, true))
        .collect::<Vec<_>>();
    dbg!(&normalized_ast);
    println!(
        "{}",
        normalized_ast
            .iter()
            .map(|statement| statement.to_string())
            .collect::<Vec<_>>()
            .join("\n")
    );
}
