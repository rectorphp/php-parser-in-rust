//! Helpers shared by the printer and formatter tests.
#![allow(dead_code, unused_macros)]

use php_parser::Config;
use php_parser::ast::{Arena, Node};
use php_parser::token::{Bytes, Token, TokenId};
use php_parser::version::Version;
use php_parser::visitor::printer::{Printer, PrinterState};

/// Builds a node: `n!(StmtEcho { exprs: ... })`, other fields defaulted.
macro_rules! n {
    ($ty:ident { $($field:ident : $value:expr),* $(,)? }) => {
        php_parser::ast::IntoNode::node(
            php_parser::ast::$ty {
                $($field: $value,)*
                ..Default::default()
            },
            $crate::common::arena(),
        )
    };
}

/// Arena of the current test thread, never freed.
pub fn arena() -> &'static Arena {
    thread_local! {
        static ARENA: &'static Arena = Box::leak(Box::default());
    }
    ARENA.with(|arena| *arena)
}

/// Arena list: `list![a, b]`.
macro_rules! list {
    ($($item:expr),* $(,)?) => {
        php_parser::ast::Vec::from_iter_in([$($item),*], $crate::common::arena())
    };
}

/// Free-floating tokens: `ff![a, b]`.
macro_rules! ff {
    ($($item:expr),* $(,)?) => {
        &*$crate::common::arena().alloc_slice_copy(&[$(*$item),*])
    };
}

/// Byte value of a node field.
pub fn b(value: &'static str) -> Option<Bytes<'static>> {
    Some(value.as_bytes())
}

/// Token with a value and no id.
pub fn t(value: &'static str) -> &'static Token<'static> {
    arena().alloc(Token {
        value: b(value),
        ..Default::default()
    })
}

/// Token with an id and a value.
pub fn tid(id: TokenId, value: &'static str) -> &'static Token<'static> {
    arena().alloc(Token {
        id,
        value: b(value),
        ..Default::default()
    })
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
        arena(),
        src.as_bytes(),
        Config {
            version: Some(version),
        },
    )
    .unwrap();
    print(&result.root.expect("root node"), PrinterState::Html)
}
