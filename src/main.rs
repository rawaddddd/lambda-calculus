use std::{collections::HashMap, path::PathBuf};

use ast::DeBruijnIndexed;
use clap::Parser;
use interpreter::normalize_statement;
use lalrpop_util::lalrpop_mod;
use lexer::Lexer;
use miette::GraphicalReportHandler;
use resolver::resolve_statement;
use rustyline::{error::ReadlineError, DefaultEditor};

lalrpop_mod!(grammar);

mod ast;
mod error;
mod interpreter;
mod lexer;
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
            repl(&mut environment);
        }
    };
    Ok(())
}

fn interpret_file(
    path: PathBuf,
    environment: &mut HashMap<String, ast::Expression<DeBruijnIndexed>>,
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

fn repl(environment: &mut HashMap<String, ast::Expression<DeBruijnIndexed>>) {
    let mut rl = DefaultEditor::new().unwrap();
    loop {
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                if let Err(report) = interpret_line(&line, environment) {
                    let mut string = String::new();
                    GraphicalReportHandler::new()
                        .render_report(&mut string, &*report.with_source_code(line + " "))
                        .expect("Error occurred while printing error report.");
                    println!("{}", string);
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("Exited with CTRL-C");
                break;
            }
            Err(ReadlineError::Eof) => {
                println!("Exited with CTRL-D");
                break;
            }
            Err(err) => {
                println!("Error: {:?}", err);
                break;
            }
        }
    }
}

fn interpret_line(
    line: &String,
    environment: &mut HashMap<String, ast::Expression<DeBruijnIndexed>>,
) -> miette::Result<()> {
    let current_path =
        std::env::current_dir().expect("Error occurred while getting working directory.");
    let lexer = Lexer::new(&line);
    let parser = grammar::StatementParser::new();
    let statement = parser
        .parse(lexer)
        .map_err(|err| miette::Report::new(error::ParsingError::from(err)))?;

    let resolved_statement = resolve_statement(statement, environment, current_path)?;

    let normalized_statement = normalize_statement(resolved_statement, true, true, environment);
    if matches!(normalized_statement, ast::Statement::Expression(_, _)) {
        println!("{}", normalized_statement)
    };
    Ok(())
}
