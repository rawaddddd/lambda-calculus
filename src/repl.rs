use std::borrow::Cow::{self, Owned};

use miette::GraphicalReportHandler;
use rustyline::{
    completion::{Completer, FilenameCompleter, Pair},
    error::ReadlineError,
    highlight::Highlighter,
    hint::HistoryHinter,
    CompletionType, Config, Editor,
};
use rustyline_derive::{Completer, Helper, Hinter, Validator};

use crate::{
    ast::{self, DeBruijnIndexed},
    error, grammar,
    interpreter::normalize_statement,
    lexer::Lexer,
    resolver::{self, resolve_statement},
    tokens::Token,
};

struct MyCompleter {
    file_completer: FilenameCompleter,
    identifiers: Vec<String>,
}

impl Completer for MyCompleter {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &rustyline::Context<'_>,
    ) -> Result<(usize, Vec<Self::Candidate>), ReadlineError> {
        if matches!(
            Lexer::new(line).next(),
            Some(Ok((_, Token::KeywordImport, _)))
        ) {
            self.file_completer.complete(line, pos, _ctx)
        } else {
            let mut matches = Vec::new();
            let Some(Ok((start, Token::Identifier(name), _))) = Lexer::new(line).last() else {
                return Ok((pos, matches));
            };
            for id in &self.identifiers {
                if id.starts_with(&name) {
                    matches.push(Pair {
                        display: id.clone(),
                        replacement: id.clone(),
                    });
                }
            }
            Ok((start, matches))
        }
    }
}

#[derive(Helper, Completer, Hinter, Validator)]
struct MyHelper {
    #[rustyline(Completer)]
    completer: MyCompleter,
    #[rustyline(Hinter)]
    hinter: HistoryHinter,
}

impl Highlighter for MyHelper {
    fn highlight_hint<'h>(&self, hint: &'h str) -> Cow<'h, str> {
        Owned("\x1b[2m".to_owned() + hint + "\x1b[m")
    }
}

pub fn repl(environment: &mut resolver::Environment<DeBruijnIndexed>) {
    let config = Config::builder()
        .history_ignore_space(true)
        .completion_type(CompletionType::List)
        .build();
    let helper = MyHelper {
        completer: MyCompleter {
            file_completer: FilenameCompleter::new(),
            identifiers: vec![],
        },
        hinter: HistoryHinter::new(),
    };
    let mut rl = Editor::with_config(config).unwrap();

    rl.set_helper(Some(helper));

    if rl.load_history("history.txt").is_ok() {
        println!("Loaded previous history.");
    }

    loop {
        rl.helper_mut().unwrap().completer.identifiers = environment.keys().cloned().collect();
        let readline = rl.readline(">> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str()).unwrap();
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
    rl.save_history("history.txt").unwrap();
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
