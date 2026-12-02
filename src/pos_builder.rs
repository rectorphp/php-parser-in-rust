#![allow(dead_code)]
//! Position helpers the parsers use to span nodes over tokens and children,
//! a port of the Go `internal/position` builder including its `-1` fallbacks.

use crate::ast::Node;
use crate::position::Position;
use crate::token::Token;

#[inline]
fn token_pos(token: &Token<'_>) -> Position {
    token.position.unwrap_or_default()
}

#[inline]
fn node_start(node: Option<&Node<'_>>) -> (i32, i32) {
    match node.and_then(|node| node.position()) {
        Some(pos) => (pos.start_line, pos.start_pos),
        None => (-1, -1),
    }
}

#[inline]
fn node_end(node: Option<&Node<'_>>) -> (i32, i32) {
    match node.and_then(|node| node.position()) {
        Some(pos) => (pos.end_line, pos.end_pos),
        None => (-1, -1),
    }
}

#[inline]
fn list_start(list: Option<&[Node<'_>]>) -> (i32, i32) {
    node_start(list.and_then(|list| list.first()))
}

#[inline]
fn list_end(list: Option<&[Node<'_>]>) -> (i32, i32) {
    node_end(list.and_then(|list| list.last()))
}

#[inline]
fn make(start: (i32, i32), end: (i32, i32)) -> Option<Position> {
    Some(Position::new(start.0, end.0, start.1, end.1))
}

#[inline]
fn token_start(token: &Token<'_>) -> (i32, i32) {
    let pos = token_pos(token);
    (pos.start_line, pos.start_pos)
}

#[inline]
fn token_end(token: &Token<'_>) -> (i32, i32) {
    let pos = token_pos(token);
    (pos.end_line, pos.end_pos)
}

pub(crate) fn node_list(list: Option<&[Node<'_>]>) -> Option<Position> {
    make(list_start(list), list_end(list))
}

pub(crate) fn node(node: Option<&Node<'_>>) -> Option<Position> {
    make(node_start(node), node_end(node))
}

pub(crate) fn token(token: &Token<'_>) -> Option<Position> {
    Some(token_pos(token))
}

pub(crate) fn tokens(start: &Token<'_>, end: &Token<'_>) -> Option<Position> {
    make(token_start(start), token_end(end))
}

pub(crate) fn token_node(token: &Token<'_>, node: Option<&Node<'_>>) -> Option<Position> {
    make(token_start(token), node_end(node))
}

pub(crate) fn node_token(node: Option<&Node<'_>>, token: &Token<'_>) -> Option<Position> {
    make(node_start(node), token_end(token))
}

pub(crate) fn nodes(start: Option<&Node<'_>>, end: Option<&Node<'_>>) -> Option<Position> {
    make(node_start(start), node_end(end))
}

pub(crate) fn node_list_token(list: Option<&[Node<'_>]>, token: &Token<'_>) -> Option<Position> {
    make(list_start(list), token_end(token))
}

pub(crate) fn token_node_list(token: &Token<'_>, list: Option<&[Node<'_>]>) -> Option<Position> {
    make(token_start(token), list_end(list))
}

pub(crate) fn node_node_list(
    node: Option<&Node<'_>>,
    list: Option<&[Node<'_>]>,
) -> Option<Position> {
    make(node_start(node), list_end(list))
}

pub(crate) fn node_list_node(
    list: Option<&[Node<'_>]>,
    node: Option<&Node<'_>>,
) -> Option<Position> {
    make(list_start(list), node_end(node))
}

/// Starts at the first list node, or at `token` when the list is nil.
pub(crate) fn optional_list_tokens(
    list: Option<&[Node<'_>]>,
    token: &Token<'_>,
    end: &Token<'_>,
) -> Option<Position> {
    match list {
        None => make(token_start(token), token_end(end)),
        Some(_) => make(list_start(list), token_end(end)),
    }
}

#[cfg(test)]
mod tests;
