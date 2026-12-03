use crate::ast::{Arena, Node};
use crate::errors::Error;
use crate::version::{Version, VersionError};

/// Parser configuration. Without a version, PHP 7.4 is assumed like in Go.
#[derive(Debug, Clone, Copy, Default)]
pub struct Config {
    pub version: Option<Version>,
}

/// Root node (absent only when the parser could not recover) and every lexer
/// and parser error, in the order they were reported.
#[derive(Debug)]
pub struct ParseResult<'a> {
    pub root: Option<Node<'a>>,
    pub errors: Vec<Error>,
}

/// Parse `source` into `arena` with the grammar of the configured PHP version: 5.0-5.6,
/// 7.0-7.4, or 8.0 and later.
pub fn parse<'a>(
    arena: &'a Arena,
    source: &'a [u8],
    config: Config,
) -> Result<ParseResult<'a>, VersionError> {
    let version = config.version.unwrap_or(Version::new(7, 4));

    if version.in_range(&Version::new(5, 0), &Version::new(5, 6)) {
        return Ok(crate::php5::parse(arena, source, version));
    }
    if version.in_range(&Version::new(7, 0), &Version::new(7, 4)) {
        return Ok(crate::php7::parse(arena, source, version));
    }
    if version.greater_or_equal(&Version::new(8, 0)) {
        return Ok(crate::php8::parse(arena, source, version));
    }
    Err(VersionError::Unsupported)
}
