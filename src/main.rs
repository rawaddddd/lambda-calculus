use std::collections::HashMap;

use clap::Parser;
use interpreter::normalize_statement;
use lalrpop_util::lalrpop_mod;
use miette::GraphicalReportHandler;
use resolver::resolve_statement;
use rustyline::{error::ReadlineError, DefaultEditor};

lalrpop_mod!(grammar);

mod ast;
mod error;
mod interpreter;
mod resolver;

/// Lambda Calculus Interpreter
#[derive(Parser, Debug)]
struct Args {
    /// Lambda calculus source file path
    path: Option<String>,
}

fn main() -> miette::Result<()> {
    let args = Args::parse();
    match args.path {
        Some(path) => {
            let source_code =
                std::fs::read_to_string(path).expect("Error occurred while reading file.");

            let parser = grammar::ProgramParser::new();
            let ast = match parser.parse(&source_code) {
                Ok(ast) => ast,
                Err(err) => {
                    let error: error::ParseError = err.into();
                    return Err(miette::Report::new(error).with_source_code(source_code));
                }
            };
            // dbg!(&ast);
            // println!(
            //     "{}",
            //     ast.iter()
            //         .map(|statement| statement.to_string())
            //         .collect::<Vec<_>>()
            //         .join("\n")
            // );

            let mut environment = HashMap::new();

            let resolved_ast = ast
                .into_iter()
                .map(|statement| resolve_statement(statement, &mut environment))
                .collect::<Result<Vec<_>, _>>()
                .map_err(|err| err.with_source_code(source_code))?;
            // dbg!(&resolved_ast);
            // println!(
            //     "{}",
            //     resolved_ast
            //         .iter()
            //         .map(|statement| statement.to_string())
            //         .collect::<Vec<_>>()
            //         .join("\n")
            // );

            let normalized_ast = resolved_ast
                .into_iter()
                .map(|statement| normalize_statement(statement, true, true, &mut environment))
                .collect::<Vec<_>>();
            // dbg!(&normalized_ast);
            // println!(
            //     "{}",
            //     normalized_ast
            //         .iter()
            //         .map(|statement| statement.to_string())
            //         .collect::<Vec<_>>()
            //         .join("\n")
            // );
        }
        None => {
            let mut rl = DefaultEditor::new().unwrap();
            let parser = grammar::StatementParser::new();
            let mut environment = HashMap::new();
            loop {
                let readline = rl.readline(">> ");
                match readline {
                    Ok(line) => {
                        let statement = parser
                            .parse(&line)
                            .map_err(|err| miette::Report::new(error::ParseError::from(err)));

                        let resolved_statement = statement
                            .and_then(|statement| resolve_statement(statement, &mut environment));
                        let resolved_statement = match resolved_statement {
                            Ok(resolved_statement) => resolved_statement,
                            Err(error) => {
                                let mut string = String::new();
                                GraphicalReportHandler::new()
                                    .render_report(
                                        &mut string,
                                        &*error.with_source_code(line + " "),
                                    )
                                    .expect("Error occurred while printing error report.");
                                println!("{}", string);
                                continue;
                            }
                        };

                        let normalized_statement =
                            normalize_statement(resolved_statement, true, true, &mut environment);

                        if matches!(normalized_statement, ast::Statement::Expression(_, _)) {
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
    };
    Ok(())
}
