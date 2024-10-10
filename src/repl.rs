use miette::GraphicalReportHandler;
use rustyline::{error::ReadlineError, DefaultEditor};

use crate::{
    ast::{self, DeBruijnIndexed},
    error, grammar,
    interpreter::normalize_statement,
    lexer::Lexer,
    resolver::{self, resolve_statement},
};

pub fn repl(environment: &mut resolver::Environment<DeBruijnIndexed>) {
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
    environment: &mut resolver::Environment<DeBruijnIndexed>,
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
