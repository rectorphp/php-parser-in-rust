//! Legacy lexer of the php5 and php7 parsers, sharing its implementation with the php8 lexer.
#![allow(dead_code)]

mod lexer;
mod new_lines;

pub(crate) use lexer::GenericLexer;

/// Port of Go `internal/scanner`.
pub(crate) type Lexer<'a> = GenericLexer<'a, false>;

#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod tokdump;
