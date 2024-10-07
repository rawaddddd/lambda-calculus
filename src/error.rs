use lalrpop_util::ParseError as LalrpopError;
use miette::{Diagnostic, SourceSpan};
use thiserror::Error;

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

impl<T: std::fmt::Display, S: Into<String>> From<LalrpopError<usize, T, S>> for ParseError {
    fn from(err: LalrpopError<usize, T, S>) -> Self {
        match err {
            LalrpopError::InvalidToken { location } => {
                let span = SourceSpan::from(location..location + 1);
                ParseError::new(span, "Invalid token".into(), None)
            }
            LalrpopError::UnrecognizedToken { token, expected } => {
                let (start, token, _) = token;
                let span = SourceSpan::from(start..start + 1);
                let expected_msg = format!("Expected one of: {:?}", expected);
                ParseError::new(
                    span,
                    format!("Unrecognized token {}", token),
                    Some(expected_msg),
                )
            }
            LalrpopError::ExtraToken { token } => {
                let (start, _, _) = token;
                let span = SourceSpan::from(start..start + 1);
                ParseError::new(span, "Unexpected token".into(), None)
            }
            LalrpopError::User { error } => {
                ParseError::new(SourceSpan::from(0..0), error.into(), None)
            }
            LalrpopError::UnrecognizedEof { location, expected } => {
                let expected_msg = format!("Expected one of: {:?}", expected);
                ParseError::new(
                    SourceSpan::from(location),
                    "Unrecognized EOF".into(),
                    Some(expected_msg),
                )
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
