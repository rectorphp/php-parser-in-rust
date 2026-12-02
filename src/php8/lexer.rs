//! PHP 8 lexer, a port of Go `internal/php8/scanner.rl`.
#![allow(dead_code)]

/// Port of the Go php8 `Lexer`; the implementation is shared with the legacy lexer.
pub(crate) type Lexer<'a> = crate::scanner::GenericLexer<'a, true>;

#[cfg(test)]
mod tests;
