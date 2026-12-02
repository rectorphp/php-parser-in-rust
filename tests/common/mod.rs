//! Helpers shared by the printer and formatter tests.
#![allow(dead_code, unused_macros)]

use std::borrow::Cow;

use php_parser::Config;
use php_parser::ast::Node;
use php_parser::token::{Bytes, Token, TokenId};
use php_parser::version::Version;
use php_parser::visitor::printer::{Printer, PrinterState};

/// Builds a node: `n!(StmtEcho { exprs: ... })`, other fields defaulted.
macro_rules! n {
    ($ty:ident { $($field:ident : $value:expr),* $(,)? }) => {
        php_parser::ast::Node::from(php_parser::ast::$ty {
            $($field: $value,)*
            ..Default::default()
        })
    };
}

/// Byte value of a node field.
pub fn b(value: &'static str) -> Option<Bytes<'static>> {
    Some(Cow::Borrowed(value.as_bytes()))
}

/// Token with a value and no id.
pub fn t(value: &'static str) -> Token<'static> {
    Token {
        value: b(value),
        ..Default::default()
    }
}

/// Token with an id and a value.
pub fn tid(id: TokenId, value: &'static str) -> Token<'static> {
    Token {
        id,
        value: b(value),
        ..Default::default()
    }
}

/// Print `node` starting in `state`.
pub fn print(node: &Node<'_>, state: PrinterState) -> String {
    let mut out = Vec::new();
    Printer::new(&mut out)
        .with_state(state)
        .print(node)
        .unwrap();
    String::from_utf8(out).unwrap()
}

/// Parse `src` with `version` and print the tree back.
pub fn parse_and_print(src: &str, version: Version) -> String {
    let result = php_parser::parse(
        src.as_bytes(),
        Config {
            version: Some(version),
        },
    )
    .unwrap();
    print(&result.root.expect("root node"), PrinterState::Html)
}
