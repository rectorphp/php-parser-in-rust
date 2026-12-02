pub(crate) mod lexer;

use crate::parser::ParseResult;
use crate::version::Version;

/// Parse `source` with the php8 grammar.
pub fn parse(source: &[u8], version: Version) -> ParseResult<'_> {
    let _ = (source, version);
    todo!("php8 parser")
}
