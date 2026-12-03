//! PHP 7 parser.

mod build;
mod class;
mod expr;
mod lalr;
mod parser;
mod tables;

use crate::ast::Arena;
use crate::parser::ParseResult;
use crate::version::Version;

/// Parse `source` with the php7 grammar: the hand-written parser first, and
/// on a syntax error the table-driven one, which reports and recovers like Go.
pub fn parse<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> ParseResult<'a> {
    if let Some(result) = parser::parse(arena, source, version) {
        return result;
    }
    lalr::parse(arena, source, version)
}
