use lalrpop_util::lalrpop_mod;

lalrpop_mod!(grammar);

mod ast;

fn main() {
    let parser = grammar::ProgramParser::new();
    let ast = parser.parse(r"λx.\y.y").unwrap();
    dbg!(&ast);
}
