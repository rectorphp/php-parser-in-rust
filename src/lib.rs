//! PHP parser: lexes and parses PHP 5, 7 and 8 source into an AST.

pub mod ast;
pub mod errors;
#[doc(hidden)]
pub mod meta;
pub mod parser;
pub mod position;
pub mod token;
pub mod typescope;
pub mod version;
pub mod visitor;

pub(crate) mod php5;
pub(crate) mod php7;
pub(crate) mod php8;
pub(crate) mod pos_builder;

pub use parser::{Config, ParseResult, parse};
