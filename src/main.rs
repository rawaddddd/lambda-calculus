use std::collections::HashMap;

use clap::Parser;
use interpreter::normalize_statement;
use lalrpop_util::lalrpop_mod;
use resolver::resolve_statement;
use rustyline::{error::ReadlineError, DefaultEditor};

lalrpop_mod!(grammar);

mod ast;
mod interpreter;
mod resolver;

/// Lambda Calculus Interpreter
#[derive(Parser, Debug)]
struct Args {
    /// Lambda calculus source file path
    path: Option<String>,
}

fn main() {
    let args = Args::parse();
    match args.path {
        Some(path) => {
            let source_code =
                std::fs::read_to_string(path).expect("Error occurred while reading file.");

            let parser = grammar::ProgramParser::new();
            let ast = parser.parse(&source_code).unwrap();
            // dbg!(&ast);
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
            // dbg!(&resolved_ast);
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
            // dbg!(&normalized_ast);
            println!(
                "{}",
                normalized_ast
                    .iter()
                    .map(|statement| statement.to_string())
                    .collect::<Vec<_>>()
                    .join("\n")
            );
        }
        None => {
            let mut rl = DefaultEditor::new().unwrap();
            let parser = grammar::StatementParser::new();
            let mut environment = HashMap::new();
            loop {
                let readline = rl.readline(">> ");
                match readline {
                    Ok(line) => {
                        let statement = parser.parse(&line).unwrap();

                        let resolved_statement = resolve_statement(statement, &mut environment);

                        let normalized_statement =
                            normalize_statement(resolved_statement, true, true);

                        if matches!(normalized_statement, ast::Statement::Expression(_)) {
                            println!("{}", normalized_statement)
                        };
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
    }
}
