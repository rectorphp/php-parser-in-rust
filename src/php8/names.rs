//! Splitting of the T_NAME_* tokens into name parts, ports of the Go
//! `parseNameToken`, `parseNameRelativeToken` and `parseNameFullyQualifiedToken`.

use std::borrow::Cow;

use crate::ast::{Name, NameFullyQualified, NamePart, NameRelative, Node};
use crate::pos_builder as pos;
use crate::position::Position;
use crate::token::{Bytes, Token, TokenId};

use super::Parser;

#[inline]
fn slice<'a>(value: &Bytes<'a>, start: usize, end: usize) -> Bytes<'a> {
    match value {
        Cow::Borrowed(bytes) => Cow::Borrowed(&bytes[start..end]),
        Cow::Owned(bytes) => Cow::Owned(bytes[start..end].to_vec()),
    }
}

/// Builds the parts and separators of `value[offset..]`, the first part taking
/// `free_floating`.
fn split<'a>(
    name: &Token<'a>,
    mut offset: usize,
    mut free_floating: Option<Vec<Token<'a>>>,
    parts: &mut Vec<Node<'a>>,
    separators: &mut Option<Vec<Token<'a>>>,
) {
    let value = name.value.clone().unwrap_or_default();
    let bytes: &[u8] = &value;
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
        let part_value = slice(&value, offset, end);
        parts.push(
            NamePart {
                position: Some(at(offset, end)),
                string_tkn: Some(Token {
                    id: TokenId::T_STRING,
                    value: Some(part_value.clone()),
                    position: Some(at(offset, end)),
                    free_floating: free_floating.take(),
                }),
                value: Some(part_value),
                ..Default::default()
            }
            .into(),
        );
        if end == bytes.len() {
            return;
        }
        separators.get_or_insert_with(Vec::new).push(Token {
            id: TokenId::T_NS_SEPARATOR,
            value: Some(slice(&value, end, end + 1)),
            position: Some(at(end, end + 1)),
            free_floating: None,
        });
        offset = end + 1;
    }
}

impl<'a> Parser<'a> {
    /// `Name` of a single T_STRING.
    pub(super) fn name_from_string(tok: Token<'a>) -> Node<'a> {
        let position = pos::token(&tok);
        Name {
            position,
            parts: Some(vec![Self::name_part(tok)]),
            ..Default::default()
        }
        .into()
    }

    pub(super) fn name_part(tok: Token<'a>) -> Node<'a> {
        NamePart {
            position: pos::token(&tok),
            value: tok.value.clone(),
            string_tkn: Some(tok),
            ..Default::default()
        }
        .into()
    }

    /// Go `parseNameToken` of a T_NAME_QUALIFIED.
    pub(super) fn name_qualified(mut tok: Token<'a>) -> Name<'a> {
        let mut parts = Vec::with_capacity(2);
        let mut separators = None;
        let free_floating = tok.free_floating.take();
        split(&tok, 0, free_floating, &mut parts, &mut separators);
        Name {
            position: pos::token(&tok),
            parts: Some(parts),
            separator_tkns: separators,
            ..Default::default()
        }
    }

    pub(super) fn name_fully_qualified(mut tok: Token<'a>) -> NameFullyQualified<'a> {
        let name_pos = tok.position.unwrap_or_default();
        let value = tok.value.clone().unwrap_or_default();
        let ns_separator = Token {
            id: TokenId::T_NS_SEPARATOR,
            value: Some(slice(&value, 0, 1)),
            position: Some(Position::new(
                name_pos.start_line,
                name_pos.end_line,
                name_pos.start_pos,
                name_pos.start_pos + 1,
            )),
            free_floating: tok.free_floating.take(),
        };
        let mut parts = Vec::with_capacity(2);
        let mut separators = None;
        split(&tok, 1, None, &mut parts, &mut separators);
        NameFullyQualified {
            position: pos::token(&tok),
            ns_separator_tkn: Some(ns_separator),
            parts: Some(parts),
            separator_tkns: separators,
            ..Default::default()
        }
    }

    pub(super) fn name_relative(mut tok: Token<'a>) -> NameRelative<'a> {
        let name_pos = tok.position.unwrap_or_default();
        let value = tok.value.clone().unwrap_or_default();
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
            value: Some(slice(&value, 0, 9)),
            position: at(0, 9),
            free_floating: tok.free_floating.take(),
        };
        let ns_separator = Token {
            id: TokenId::T_NS_SEPARATOR,
            value: Some(slice(&value, 9, 10)),
            position: at(9, 10),
            free_floating: None,
        };
        let mut parts = Vec::with_capacity(2);
        let mut separators = None;
        split(&tok, 10, None, &mut parts, &mut separators);
        NameRelative {
            position: pos::token(&tok),
            ns_tkn: Some(ns),
            ns_separator_tkn: Some(ns_separator),
            parts: Some(parts),
            separator_tkns: separators,
            ..Default::default()
        }
    }

    /// `name`: the current T_STRING or T_NAME_* token.
    pub(super) fn name(&mut self) -> crate::php8::PResult<Node<'a>> {
        match self.kind {
            TokenId::T_STRING => Ok(Self::name_from_string(self.bump())),
            TokenId::T_NAME_QUALIFIED => Ok(Self::name_qualified(self.bump()).into()),
            TokenId::T_NAME_FULLY_QUALIFIED => Ok(Self::name_fully_qualified(self.bump()).into()),
            TokenId::T_NAME_RELATIVE => Ok(Self::name_relative(self.bump()).into()),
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
