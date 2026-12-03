//! Splitting of the T_NAME_* tokens into name parts, ports of the Go
//! `parseNameToken`, `parseNameRelativeToken` and `parseNameFullyQualifiedToken`.

use crate::ast::{Arena, IntoNode, Name, NameFullyQualified, NamePart, NameRelative, Node, Vec};
use crate::pos_builder as pos;
use crate::position::Position;
use crate::token::{Token, TokenId};

use super::Parser;

/// Builds the parts and separators of `value[offset..]`, the first part taking
/// `free_floating`.
fn split<'a>(
    arena: &'a Arena,
    name: &Token<'a>,
    mut offset: usize,
    mut free_floating: Option<&'a [Token<'a>]>,
    parts: &mut Vec<'a, Node<'a>>,
    separators: &mut Option<Vec<'a, &'a Token<'a>>>,
) {
    let bytes = name.bytes();
    let name_pos = name.position.unwrap_or_default();
    let base = name_pos.start_pos as usize;
    let at = |start: usize, end: usize| {
        Position::new(
            name_pos.start_line,
            name_pos.end_line,
            (base + start) as i32,
            (base + end) as i32,
        )
    };
    loop {
        let end = match bytes[offset..].iter().position(|&c| c == b'\\') {
            Some(i) => offset + i,
            None => bytes.len(),
        };
        let part_value = &bytes[offset..end];
        parts.push(
            NamePart {
                position: Some(at(offset, end)),
                string_tkn: Some(arena.alloc(Token {
                    id: TokenId::T_STRING,
                    value: Some(part_value),
                    position: Some(at(offset, end)),
                    free_floating: free_floating.take(),
                })),
                value: Some(part_value),
                ..Default::default()
            }
            .node(arena),
        );
        if end == bytes.len() {
            return;
        }
        separators
            .get_or_insert_with(|| Vec::new_in(arena))
            .push(arena.alloc(Token {
                id: TokenId::T_NS_SEPARATOR,
                value: Some(&bytes[end..end + 1]),
                position: Some(at(end, end + 1)),
                free_floating: None,
            }));
        offset = end + 1;
    }
}

impl<'a> Parser<'a> {
    /// `Name` of a single T_STRING.
    pub(super) fn name_from_string(arena: &'a Arena, tok: &'a Token<'a>) -> Node<'a> {
        let position = pos::token(tok);
        Name {
            position,
            parts: Some(bumpalo::vec![in arena; Self::name_part(arena, tok)]),
            ..Default::default()
        }
        .node(arena)
    }

    pub(super) fn name_part(arena: &'a Arena, tok: &'a Token<'a>) -> Node<'a> {
        NamePart {
            position: pos::token(tok),
            value: tok.value,
            string_tkn: Some(tok),
            ..Default::default()
        }
        .node(arena)
    }

    /// Go `parseNameToken` of a T_NAME_QUALIFIED.
    pub(super) fn name_qualified(arena: &'a Arena, tok: &'a Token<'a>) -> Name<'a> {
        let mut parts = Vec::with_capacity_in(2, arena);
        let mut separators = None;
        let free_floating = tok.free_floating;
        split(arena, tok, 0, free_floating, &mut parts, &mut separators);
        Name {
            position: pos::token(tok),
            parts: Some(parts),
            separator_tkns: separators,
            ..Default::default()
        }
    }

    pub(super) fn name_fully_qualified(
        arena: &'a Arena,
        tok: &'a Token<'a>,
    ) -> NameFullyQualified<'a> {
        let name_pos = tok.position.unwrap_or_default();
        let value = tok.bytes();
        let ns_separator = Token {
            id: TokenId::T_NS_SEPARATOR,
            value: Some(&value[0..1]),
            position: Some(Position::new(
                name_pos.start_line,
                name_pos.end_line,
                name_pos.start_pos,
                name_pos.start_pos + 1,
            )),
            free_floating: tok.free_floating,
        };
        let mut parts = Vec::with_capacity_in(2, arena);
        let mut separators = None;
        split(arena, tok, 1, None, &mut parts, &mut separators);
        NameFullyQualified {
            position: pos::token(tok),
            ns_separator_tkn: Some(arena.alloc(ns_separator)),
            parts: Some(parts),
            separator_tkns: separators,
            ..Default::default()
        }
    }

    pub(super) fn name_relative(arena: &'a Arena, tok: &'a Token<'a>) -> NameRelative<'a> {
        let name_pos = tok.position.unwrap_or_default();
        let value = tok.bytes();
        let at = |start: i32, end: i32| {
            Some(Position::new(
                name_pos.start_line,
                name_pos.end_line,
                name_pos.start_pos + start,
                name_pos.start_pos + end,
            ))
        };
        let ns = Token {
            id: TokenId::T_NAMESPACE,
            value: Some(&value[0..9]),
            position: at(0, 9),
            free_floating: tok.free_floating,
        };
        let ns_separator = Token {
            id: TokenId::T_NS_SEPARATOR,
            value: Some(&value[9..10]),
            position: at(9, 10),
            free_floating: None,
        };
        let mut parts = Vec::with_capacity_in(2, arena);
        let mut separators = None;
        split(arena, tok, 10, None, &mut parts, &mut separators);
        NameRelative {
            position: pos::token(tok),
            ns_tkn: Some(arena.alloc(ns)),
            ns_separator_tkn: Some(arena.alloc(ns_separator)),
            parts: Some(parts),
            separator_tkns: separators,
            ..Default::default()
        }
    }

    /// `name`: the current T_STRING or T_NAME_* token.
    pub(super) fn name(&mut self) -> crate::php8::PResult<Node<'a>> {
        match self.kind {
            TokenId::T_STRING => Ok(Self::name_from_string(self.arena, self.bump())),
            TokenId::T_NAME_QUALIFIED => {
                Ok(Self::name_qualified(self.arena, self.bump()).node(self.arena))
            }
            TokenId::T_NAME_FULLY_QUALIFIED => {
                Ok(Self::name_fully_qualified(self.arena, self.bump()).node(self.arena))
            }
            TokenId::T_NAME_RELATIVE => {
                Ok(Self::name_relative(self.arena, self.bump()).node(self.arena))
            }
            _ => self.error(),
        }
    }
}

#[inline]
pub(super) fn is_name(kind: TokenId) -> bool {
    matches!(
        kind,
        TokenId::T_STRING
            | TokenId::T_NAME_QUALIFIED
            | TokenId::T_NAME_FULLY_QUALIFIED
            | TokenId::T_NAME_RELATIVE
    )
}
