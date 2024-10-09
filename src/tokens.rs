use logos::Logos;

#[derive(Default, Debug, Clone, PartialEq)]
pub enum LexicalError {
    #[default]
    InvalidToken,
}

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"\s*",
skip r"//[^\n\r]*[\n\r]*",
skip r"/\*[^*]*\*+(?:[^/*][^*]*\*+)*/",
error = LexicalError)]
pub enum Token {
    #[token("import")]
    KeywordImport,
    #[token("print")]
    KeywordPrint,

    #[regex("[_0-9a-zA-Z]+", |lex| lex.slice().to_string())]
    Identifier(String),

    #[token("/")]
    Slash,
    #[token("λ")]
    #[token("\\")]
    Lambda,
    #[token(".")]
    Dot,
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("=")]
    Assign,
    #[token(";")]
    Semicolon,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
