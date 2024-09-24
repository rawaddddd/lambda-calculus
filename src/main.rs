use clap::Parser;
use lalrpop_util::lalrpop_mod;

lalrpop_mod!(grammar);

mod ast;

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
}
