use std::{collections::HashMap, path::PathBuf};

use ast::DeBruijnIndexed;
use clap::Parser;
use interpreter::normalize_statement;
use lalrpop_util::lalrpop_mod;
use lexer::Lexer;
use resolver::resolve_statement;

lalrpop_mod!(grammar);

mod ast;
mod error;
mod interpreter;
mod lexer;
mod repl;
mod resolver;
mod tokens;

/// Lambda Calculus Interpreter
#[derive(Parser, Debug)]
struct Args {
    /// Lambda calculus source file path
    path: Option<PathBuf>,
}

fn main() -> miette::Result<()> {
    let args = Args::parse();
    let mut environment = HashMap::new();
    match args.path {
        Some(path) => {
            interpret_file(path, &mut environment)?;
        }
        None => {
            repl::repl(&mut environment);
        }
    };
    Ok(())
}

fn interpret_file(
    path: PathBuf,
    environment: &mut resolver::Environment<DeBruijnIndexed>,
) -> Result<(), miette::Error> {
    let source_code =
        std::fs::read_to_string(path.clone()).expect("Error occurred while reading file.");
    let lexer = Lexer::new(&source_code);
    let parser = grammar::ProgramParser::new();
    let ast = match parser.parse(lexer) {
        Ok(ast) => ast,
        Err(err) => {
            let error: error::ParsingError = err.into();
            return Err(miette::Report::new(error).with_source_code(source_code));
        }
    };

    let resolved_ast = ast
        .into_iter()
        .map(|statement| {
            resolve_statement(
                statement,
                environment,
                path.parent()
                    .expect("Error occurred while getting working directory.")
                    .to_path_buf()
                    .clone(),
            )
        })
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| err.with_source_code(source_code))?;

    let normalized_ast = resolved_ast
        .into_iter()
        .map(|statement| normalize_statement(statement, true, true, environment))
        .collect::<Vec<_>>();
    Ok(())
}
