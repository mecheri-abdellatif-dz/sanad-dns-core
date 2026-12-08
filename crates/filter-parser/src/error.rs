//! Parser Error Types

use thiserror::Error;

#[derive(Error, Debug)]
pub enum ParserError {
    #[error("Invalid rule syntax: {0}")]
    InvalidSyntax(String),
    #[error("Unsupported rule type: {0}")]
    UnsupportedType(String),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Regex error: {0}")]
    Regex(#[from] regex::Error),
    #[error("UTF-8 error: {0}")]
    Utf8(#[from] std::str::Utf8Error),
}
