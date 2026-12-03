//! Port of Go `internal/position/position_test.go`.

use super::*;
use crate::ast::{Arena, Identifier, IntoNode};

fn pos(start_line: i32, end_line: i32, start_pos: i32, end_pos: i32) -> Position {
    Position::new(start_line, end_line, start_pos, end_pos)
}

fn tkn(position: Position) -> Token<'static> {
    Token {
        value: Some(b"foo"),
        position: Some(position),
        ..Token::default()
    }
}

fn ident(position: Position) -> Node<'static> {
    // the arena has to outlive the test
    let arena: &'static Arena = Box::leak(Box::default());
    Identifier {
        position: Some(position),
        ..Identifier::default()
    }
    .node(arena)
}

#[test]
fn new_token_position() {
    let token = tkn(pos(1, 1, 0, 3));
    assert_eq!(Some(pos(1, 1, 0, 3)), super::token(&token));
}

#[test]
fn new_tokens_position() {
    let token1 = tkn(pos(1, 1, 0, 3));
    let token2 = tkn(pos(2, 2, 4, 6));
    assert_eq!(Some(pos(1, 2, 0, 6)), tokens(&token1, &token2));
}

#[test]
fn new_node_position() {
    let n = ident(pos(1, 1, 0, 3));
    assert_eq!(Some(pos(1, 1, 0, 3)), node(Some(&n)));
}

#[test]
fn new_token_node_position() {
    let token = tkn(pos(1, 1, 0, 3));
    let n = ident(pos(2, 2, 4, 12));
    assert_eq!(Some(pos(1, 2, 0, 12)), token_node(&token, Some(&n)));
}

#[test]
fn new_node_token_position() {
    let n = ident(pos(1, 1, 0, 9));
    let token = tkn(pos(2, 2, 10, 12));
    assert_eq!(Some(pos(1, 2, 0, 12)), node_token(Some(&n), &token));
}

#[test]
fn new_node_list_position() {
    let list = [ident(pos(1, 1, 0, 9)), ident(pos(2, 2, 10, 19))];
    assert_eq!(Some(pos(1, 2, 0, 19)), node_list(Some(&list)));
}

#[test]
fn new_nodes_position() {
    let n = ident(pos(1, 1, 0, 9));
    let value = ident(pos(2, 2, 10, 19));
    assert_eq!(Some(pos(1, 2, 0, 19)), nodes(Some(&n), Some(&value)));
}

#[test]
fn new_node_list_token_position() {
    let list = [ident(pos(1, 1, 0, 9)), ident(pos(2, 2, 10, 19))];
    let token = tkn(pos(3, 3, 20, 22));
    assert_eq!(Some(pos(1, 3, 0, 22)), node_list_token(Some(&list), &token));
}

#[test]
fn new_token_node_list_position() {
    let token = tkn(pos(1, 1, 0, 2));
    let list = [ident(pos(2, 2, 3, 10)), ident(pos(3, 3, 11, 20))];
    assert_eq!(Some(pos(1, 3, 0, 20)), token_node_list(&token, Some(&list)));
}

#[test]
fn new_node_node_list_position() {
    let n = ident(pos(1, 1, 0, 8));
    let list = [ident(pos(2, 2, 9, 17)), ident(pos(3, 3, 18, 26))];
    assert_eq!(
        Some(pos(1, 3, 0, 26)),
        node_node_list(Some(&n), Some(&list))
    );
}

#[test]
fn new_node_list_node_position() {
    let list = [ident(pos(1, 1, 0, 8)), ident(pos(2, 2, 9, 17))];
    let n = ident(pos(3, 3, 18, 26));
    assert_eq!(
        Some(pos(1, 3, 0, 26)),
        node_list_node(Some(&list), Some(&n))
    );
}

#[test]
fn new_optional_list_tokens_position() {
    let token1 = tkn(pos(1, 1, 0, 3));
    let token2 = tkn(pos(2, 2, 4, 6));
    assert_eq!(
        Some(pos(1, 2, 0, 6)),
        optional_list_tokens(None, &token1, &token2)
    );
}

#[test]
fn new_optional_list_tokens_position2() {
    let list = [ident(pos(2, 2, 9, 17)), ident(pos(3, 3, 18, 26))];
    let token1 = tkn(pos(4, 4, 27, 29));
    let token2 = tkn(pos(5, 5, 30, 32));
    assert_eq!(
        Some(pos(2, 5, 9, 32)),
        optional_list_tokens(Some(&list), &token1, &token2)
    );
}

#[test]
fn nil_node_pos() {
    assert_eq!(Some(pos(-1, -1, -1, -1)), nodes(None, None));
}

#[test]
fn nil_node_list_pos() {
    let n = ident(pos(1, 1, 0, 8));
    assert_eq!(Some(pos(1, -1, 0, -1)), node_node_list(Some(&n), None));
}

#[test]
fn nil_node_list_token_pos() {
    let token = tkn(pos(1, 1, 0, 3));
    assert_eq!(Some(pos(-1, 1, -1, 3)), node_list_token(None, &token));
}

#[test]
fn empty_node_list_pos() {
    let n = ident(pos(1, 1, 0, 8));
    assert_eq!(Some(pos(1, -1, 0, -1)), node_node_list(Some(&n), Some(&[])));
}

#[test]
fn empty_node_list_token_pos() {
    let token = tkn(pos(1, 1, 0, 3));
    assert_eq!(Some(pos(-1, 1, -1, 3)), node_list_token(Some(&[]), &token));
}
