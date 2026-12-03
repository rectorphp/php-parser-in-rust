//! PHP 5 parser: recursive descent for statements and precedence climbing for
//! expressions, building the same tree as the Go goyacc grammar.
//!
//! Input with syntax errors is parsed again following the Go parser's error
//! recovery, which [`recognizer`] replays from the Go parse tables.

mod expr;
mod parser;
mod recognizer;
mod scalar;
mod stmt;
mod tables;

use crate::ast::Arena;
use crate::errors::Error;
use crate::parser::ParseResult;
use crate::version::Version;

use parser::Parser;

/// Parse `source` with the php5 grammar.
pub fn parse<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> ParseResult<'a> {
    let mut parser = Parser::new(arena, source, version, None);
    if let Ok(root) = parser.parse_root() {
        let semantic = std::mem::take(&mut parser.semantic);
        let lexer_errors = parser.into_lexer_errors();
        let errors = if semantic.is_empty() {
            lexer_errors
        } else {
            merge_lexer(lexer_errors, semantic)
        };
        return ParseResult {
            root: Some(root),
            errors,
        };
    }

    let mut guide = recognizer::recognize(arena, source, version);
    let errors = std::mem::take(&mut guide.errors);
    if guide.aborted {
        return ParseResult {
            root: None,
            errors: errors.into_iter().map(|(_, e)| e).collect(),
        };
    }
    let mut parser = Parser::new(arena, source, version, Some(guide));
    let root = parser.parse_root().ok();
    let semantic = std::mem::take(&mut parser.semantic);
    let mut merged = Vec::with_capacity(errors.len() + semantic.len());
    let mut semantic = semantic.into_iter().peekable();
    for (index, error) in errors {
        while let Some((_, _, e)) = semantic.next_if(|(_, idx, _)| *idx <= index) {
            merged.push(e);
        }
        merged.push(error);
    }
    merged.extend(semantic.map(|(_, _, e)| e));
    ParseResult {
        root,
        errors: merged,
    }
}

/// Insert action errors among lexer errors at the count recorded with them.
fn merge_lexer(lexer: Vec<Error>, semantic: Vec<(usize, u32, Error)>) -> Vec<Error> {
    let mut merged = Vec::with_capacity(lexer.len() + semantic.len());
    let mut semantic = semantic.into_iter().peekable();
    for (i, error) in lexer.into_iter().enumerate() {
        while let Some((_, _, e)) = semantic.next_if(|(count, _, _)| *count <= i) {
            merged.push(e);
        }
        merged.push(error);
    }
    merged.extend(semantic.map(|(_, _, e)| e));
    merged
}
