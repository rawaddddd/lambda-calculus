use lalrpop_util::ParseError as LalrpopError;
use miette::{Diagnostic, SourceSpan};
use thiserror::Error;

use crate::tokens::Token;

#[derive(Error, Debug, Diagnostic)]
pub enum ParsingError {
    #[error(transparent)]
    #[diagnostic(transparent)]
    ParseError(#[from] ParseError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    LexError(#[from] LexError),
}

#[derive(Error, Debug, Diagnostic)]
#[error("Lex error: {reason}")]
pub struct LexError {
    reason: String,
    #[label("Here")]
    location: SourceSpan,
    #[help]
    suggestion: Option<String>,
}

impl LexError {
    pub fn new(location: SourceSpan, reason: String, suggestion: Option<String>) -> Self {
        LexError {
            reason,
            location,
            suggestion,
        }
    }
}

#[derive(Error, Debug, Diagnostic)]
#[error("Parse error: {reason}")]
pub struct ParseError {
    reason: String,
    #[label("Here")]
    location: SourceSpan,
    #[help]
    suggestion: Option<String>,
}

impl ParseError {
    pub fn new(location: SourceSpan, reason: String, suggestion: Option<String>) -> Self {
        ParseError {
            reason,
            location,
            suggestion,
        }
    }
}

impl From<LalrpopError<usize, Token, LexError>> for ParsingError {
    fn from(err: LalrpopError<usize, Token, LexError>) -> Self {
        match err {
            LalrpopError::InvalidToken { location } => {
                let span = SourceSpan::from(location..location + 1);
                ParsingError::LexError(LexError::new(span, "Invalid token".into(), None))
            }
            LalrpopError::UnrecognizedToken { token, expected } => {
                let (start, token, _) = token;
                let span = SourceSpan::from(start..start + 1);
                let expected_msg = format!("Expected one of: {:?}", expected);
                ParsingError::ParseError(ParseError::new(
                    span,
                    format!("Unrecognized token {}", token),
                    Some(expected_msg),
                ))
            }
            LalrpopError::ExtraToken { token } => {
                let (start, _, _) = token;
                let span = SourceSpan::from(start..start + 1);
                ParsingError::ParseError(ParseError::new(span, "Unexpected token".into(), None))
            }
            LalrpopError::User { error } => ParsingError::LexError(error),
            LalrpopError::UnrecognizedEof { location, expected } => {
                let expected_msg = format!("Expected one of: {:?}", expected);
                ParsingError::ParseError(ParseError::new(
                    SourceSpan::from(location),
                    "Unrecognized EOF".into(),
                    Some(expected_msg),
                ))
            }
        }
    }
}

#[derive(Error, Debug, Diagnostic)]
#[error("Resolve error: {reason}")]
pub struct ResolveError {
    pub reason: String,
    #[label("Here")]
    pub location: SourceSpan,
    #[help]
    pub suggestion: Option<String>,
}
