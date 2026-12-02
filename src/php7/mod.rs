//! PHP 7 parser.

mod build;
mod lalr;
mod tables;

use crate::parser::ParseResult;
use crate::version::Version;

/// Parse `source` with the php7 grammar.
pub fn parse(source: &[u8], version: Version) -> ParseResult<'_> {
    lalr::parse(source, version)
}
