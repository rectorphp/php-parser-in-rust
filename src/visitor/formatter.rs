//! Lays a tree out from scratch: replaces tokens and their free-floating
//! whitespace so the printer writes uniformly formatted code. Port of the Go formatter.

use std::vec::Vec;

use crate::ast::Vec as ArenaVec;
use crate::ast::*;
use crate::token::{Bytes, Token, TokenId};
use crate::visitor::Visitor;

/// Whether the formatter is in inline HTML or inside PHP code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormatterState {
    #[default]
    Html,
    Php,
}

/// Formatting visitor; run it with `node.accept(&mut formatter)`.
#[derive(Debug)]
pub struct Formatter<'a> {
    arena: &'a Arena,
    state: FormatterState,
    indent: usize,
    free_floating: Vec<Token<'a>>,
    /// Set after a heredoc's closing label: before PHP 7.3 nothing but a
    /// semicolon may follow it on its line.
    heredoc_closed: bool,
}

type Nodes<'a> = Option<ArenaVec<'a, Node<'a>>>;
type Tkn<'a> = Option<&'a Token<'a>>;

const SPACES: &[u8] = b"                                                                                                                                ";

const fn c(byte: u8) -> TokenId {
    TokenId::char(byte)
}

fn bytes<'a>(value: &'static [u8]) -> Option<Bytes<'a>> {
    Some(value)
}

/// Puts a body in braces where it ends with an if without an else, out of
/// braces, which an else after it would belong to.
fn brace_open_if<'a>(arena: &'a Arena, body: &mut Option<Node<'a>>) {
    if !opens_else(body.as_ref()) {
        return;
    }
    let inner = body.take().expect("opens_else implies a body");
    *body = Some(
        StmtStmtList {
            stmts: Some(bumpalo::vec![in arena; inner]),
            ..Default::default()
        }
        .node(arena),
    );
}

fn opens_else(stmt: Option<&Node<'_>>) -> bool {
    match stmt {
        Some(Node::StmtIf(statement)) => {
            if let Some(else_node) = &statement.r#else {
                return match else_node {
                    Node::StmtElse(else_stmt) => opens_else(else_stmt.stmt.as_ref()),
                    _ => false,
                };
            }
            if let Some(last) = statement.else_if.as_ref().and_then(|list| list.last()) {
                return match last {
                    Node::StmtElseIf(else_if) => opens_else(else_if.stmt.as_ref()),
                    _ => false,
                };
            }
            true
        }
        Some(Node::StmtWhile(statement)) => opens_else(statement.stmt.as_ref()),
        Some(Node::StmtFor(statement)) => opens_else(statement.stmt.as_ref()),
        Some(Node::StmtForeach(statement)) => opens_else(statement.stmt.as_ref()),
        Some(Node::StmtDeclare(statement)) => opens_else(statement.stmt.as_ref()),
        _ => false,
    }
}

/// Label an opening `<<<LABEL`, `<<<"LABEL"` or `<<<'LABEL'` token names, and
/// whether it opens a nowdoc: EOT without one.
fn heredoc_label(open: Option<&Token<'_>>) -> (Vec<u8>, bool) {
    let Some(open) = open else {
        return (b"EOT".to_vec(), false);
    };
    let value = open.bytes();
    let value = value.strip_prefix(b"<<<").unwrap_or(value);
    let start = value
        .iter()
        .position(|b| *b != b' ' && *b != b'\t')
        .unwrap_or(value.len());
    let mut value = &value[start..];
    while let [rest @ .., b'\r' | b'\n'] = value {
        value = rest;
    }
    let nowdoc = value.starts_with(b"'");
    while let [b'\'' | b'"', rest @ ..] = value {
        value = rest;
    }
    while let [rest @ .., b'\'' | b'"'] = value {
        value = rest;
    }
    if value.is_empty() {
        return (b"EOT".to_vec(), false);
    }
    (value.to_vec(), nowdoc)
}

/// `label`, or one made from it, that starts no line of the heredoc's body as
/// a whole word.
fn free_label(label: Vec<u8>, parts: &Nodes<'_>) -> Vec<u8> {
    let mut body = Vec::new();
    for part in parts.iter().flatten() {
        if let Node::ScalarEncapsedStringPart(text) = part {
            body.extend_from_slice(text.value.unwrap_or(&[]));
        }
    }
    let mut candidate = label.clone();
    let mut i = 1;
    while ends_heredoc(&body, &candidate) {
        candidate = label.clone();
        candidate.extend_from_slice(i.to_string().as_bytes());
        i += 1;
    }
    candidate
}

/// Whether a line of `body` would end a heredoc labelled `label`: it starts,
/// after indentation, with the label as a whole word.
fn ends_heredoc(body: &[u8], label: &[u8]) -> bool {
    for line in body.split(|b| *b == b'\n') {
        let start = line
            .iter()
            .position(|b| *b != b' ' && *b != b'\t')
            .unwrap_or(line.len());
        let Some(rest) = line[start..].strip_prefix(label) else {
            continue;
        };
        let Some(&next) = rest.first() else {
            return true;
        };
        if next != b'_' && !next.is_ascii_alphanumeric() && next < 0x80 {
            return true;
        }
    }
    false
}

fn is_identifier_or_variable(node: &Option<Node<'_>>) -> bool {
    matches!(node, Some(Node::Identifier(_) | Node::ExprVariable(_)))
}

impl<'a> Formatter<'a> {
    pub fn new(arena: &'a Arena) -> Self {
        Formatter {
            arena,
            state: FormatterState::default(),
            indent: 0,
            free_floating: Vec::new(),
            heredoc_closed: false,
        }
    }

    pub fn with_state(mut self, state: FormatterState) -> Self {
        self.state = state;
        self
    }

    pub fn with_indent(mut self, indent: usize) -> Self {
        self.indent = indent;
        self
    }

    fn add_free_floating(&mut self, id: TokenId, value: &'static [u8]) {
        self.free_floating.push(Token {
            id,
            value: bytes(value),
            ..Default::default()
        });
    }

    fn space(&mut self) {
        self.add_free_floating(TokenId::T_WHITESPACE, b" ");
    }

    fn newline(&mut self) {
        self.add_free_floating(TokenId::T_WHITESPACE, b"\n");
    }

    fn add_indent(&mut self) {
        if self.indent < 1 {
            return;
        }
        let width = self.indent * 4;
        let value = if width <= SPACES.len() {
            &SPACES[..width]
        } else {
            &*self.arena.alloc_slice_fill_copy(width, b' ')
        };
        self.free_floating.push(Token {
            id: TokenId::T_WHITESPACE,
            value: Some(value),
            ..Default::default()
        });
    }

    fn get_free_floating(&mut self) -> Option<&'a [Token<'a>]> {
        if self.state == FormatterState::Html {
            // The tag needs whitespace after it: a newline that follows will do.
            let after_newline = self
                .free_floating
                .first()
                .is_some_and(|t| t.id == TokenId::T_WHITESPACE && t.bytes().starts_with(b"\n"));
            let value: &'static [u8] = if after_newline { b"<?php" } else { b"<?php " };
            self.free_floating.insert(
                0,
                Token {
                    id: TokenId::T_OPEN_TAG,
                    value: bytes(value),
                    ..Default::default()
                },
            );
            self.state = FormatterState::Php;
        }

        if self.free_floating.is_empty() {
            None
        } else {
            let list = &*self.arena.alloc_slice_copy(&self.free_floating);
            self.free_floating.clear();
            Some(list)
        }
    }

    fn new_token(&mut self, id: TokenId, value: Option<Bytes<'a>>) -> Tkn<'a> {
        if self.heredoc_closed {
            self.heredoc_closed = false;
            if id != c(b';') {
                self.free_floating.insert(
                    0,
                    Token {
                        id: TokenId::T_WHITESPACE,
                        value: bytes(b"\n"),
                        ..Default::default()
                    },
                );
            }
        }

        let free_floating = self.get_free_floating();
        Some(self.arena.alloc(Token {
            id,
            value,
            position: None,
            free_floating,
        }))
    }

    fn tk(&mut self, id: TokenId, value: &'static [u8]) -> Tkn<'a> {
        self.new_token(id, bytes(value))
    }

    fn semi(&mut self) -> Tkn<'a> {
        self.tk(c(b';'), b";")
    }

    /// New token with the node's value, or the existing one taking the pending free-floating.
    fn value_token(&mut self, token: &mut Tkn<'a>, value: &Option<Bytes<'a>>) {
        match token {
            None => *token = self.new_token(TokenId::T_STRING, *value),
            Some(old) => {
                // Tokens are shared: store a modified copy.
                let free_floating = self.get_free_floating();
                *token = Some(self.arena.alloc(Token {
                    free_floating,
                    ..**old
                }));
            }
        }
    }

    fn accept(&mut self, node: &mut Option<Node<'a>>) {
        if let Some(node) = node {
            node.accept(self);
        }
    }

    fn accept_each(&mut self, nodes: &mut Nodes<'a>) {
        for node in nodes.iter_mut().flatten() {
            node.accept(self);
        }
    }

    fn accept_each_spaced(&mut self, nodes: &mut Nodes<'a>) {
        for node in nodes.iter_mut().flatten() {
            node.accept(self);
            self.space();
        }
    }

    fn format_list(
        &mut self,
        nodes: &mut Nodes<'a>,
        separator: &'static [u8],
    ) -> Option<ArenaVec<'a, &'a Token<'a>>> {
        let nodes = nodes.as_mut().filter(|nodes| !nodes.is_empty())?;
        let last = nodes.len() - 1;
        let mut separators = ArenaVec::with_capacity_in(last, self.arena);
        for (i, node) in nodes.iter_mut().enumerate() {
            node.accept(self);
            if i != last {
                separators.extend(self.tk(c(separator[0]), separator));
                self.space();
            }
        }
        Some(separators)
    }

    /// `format_list` for an optional list: none when the list is empty.
    fn format_args(
        &mut self,
        nodes: &mut Nodes<'a>,
        separator: &'static [u8],
    ) -> Option<ArenaVec<'a, &'a Token<'a>>> {
        if nodes.as_ref().is_some_and(|nodes| !nodes.is_empty()) {
            self.format_list(nodes, separator)
        } else {
            None
        }
    }

    fn format_stmts(&mut self, list: &mut Nodes<'a>) {
        let Some(list) = list else { return };
        let mut i = 0;
        while i < list.len() {
            if matches!(list[i], Node::StmtInlineHtml(_)) {
                // Only open PHP code needs closing: not the start of a file, nor more HTML.
                if self.state != FormatterState::Html {
                    let close = StmtNop {
                        semi_colon_tkn: Some(self.arena.alloc(Token {
                            value: bytes(b"?>"),
                            ..Default::default()
                        })),
                        ..Default::default()
                    };
                    list.insert(i, close.node(self.arena));
                    i += 1;
                }
            } else {
                self.newline();
                self.add_indent();
            }
            list[i].accept(self);
            i += 1;
        }
    }

    /// Indented statement block, closed on its own line when not empty.
    fn block(&mut self, stmts: &mut Nodes<'a>) {
        if stmts.as_ref().is_some_and(|stmts| !stmts.is_empty()) {
            self.indent += 1;
            self.format_stmts(stmts);
            self.indent -= 1;

            self.newline();
            self.add_indent();
        }
    }

    fn braced_block(&mut self, open: &mut Tkn<'a>, stmts: &mut Nodes<'a>, close: &mut Tkn<'a>) {
        *open = self.tk(c(b'{'), b"{");
        self.block(stmts);
        *close = self.tk(c(b'}'), b"}");
    }

    /// Lays out a property hook list as a block, one hook per line.
    fn format_hooks(&mut self, hooks: &mut Nodes<'a>) -> (Tkn<'a>, Tkn<'a>) {
        self.space();
        let open = self.tk(c(b'{'), b"{");

        if let Some(hooks) = hooks.as_mut().filter(|hooks| !hooks.is_empty()) {
            self.indent += 1;
            for hook in hooks.iter_mut() {
                self.newline();
                self.add_indent();
                hook.accept(self);
            }
            self.indent -= 1;

            self.newline();
            self.add_indent();
        }

        (open, self.tk(c(b'}'), b"}"))
    }

    /// Lays out the open tag of a file without statements, whose end token
    /// holds what it prints, comments alone: the formatter's open tag and a
    /// newline, then the rest without the whitespace before it.
    fn format_open_tag(&mut self, node: &mut Root<'a>) {
        let Some(end) = node.end_tkn else {
            return;
        };
        let Some(free_floating) = end.free_floating.filter(|list| !list.is_empty()) else {
            return;
        };
        let mut rest = Vec::with_capacity(free_floating.len() + 1);
        rest.push(Token {
            id: TokenId::T_OPEN_TAG,
            value: bytes(b"<?php\n"),
            ..Default::default()
        });
        for &token in free_floating {
            if token.id == TokenId::T_OPEN_TAG
                || (token.id == TokenId::T_WHITESPACE && rest.len() == 1)
            {
                continue;
            }
            rest.push(token);
        }
        // Tokens are shared: store a modified copy.
        node.end_tkn = Some(self.arena.alloc(Token {
            free_floating: Some(self.arena.alloc_slice_copy(&rest)),
            ..*end
        }));
    }

    /// Drops open tags left on the end token: the formatter turned the
    /// preceding `?>` into `;`, so an open tag there would print inside PHP code.
    fn drop_trailing_open_tag(&mut self, node: &mut Root<'a>) {
        let Some(end) = node.end_tkn else {
            return;
        };
        if let Some(Node::StmtInlineHtml(_)) = node.stmts.as_ref().and_then(|stmts| stmts.last()) {
            return;
        }
        let Some(list) = end.free_floating else {
            return;
        };
        let kept: Vec<Token<'a>> = list
            .iter()
            .copied()
            .filter(|token| token.id != TokenId::T_OPEN_TAG)
            .collect();
        let free_floating = if kept.is_empty() {
            None
        } else {
            Some(&*self.arena.alloc_slice_copy(&kept))
        };
        node.end_tkn = Some(self.arena.alloc(Token {
            free_floating,
            ..*end
        }));
    }

    /// Braces a variable name a dimension follows: PHP 5 reads `$$a['b']` as
    /// `${$a['b']}` and `$a->$b['c']` as `$a->{$b['c']}`.
    fn brace_dimension_base(&mut self, base: &mut Option<Node<'a>>) {
        let (open, close) = match base {
            Some(Node::ExprVariable(n)) if matches!(n.name, Some(Node::ExprVariable(_))) => (
                &mut n.open_curly_bracket_tkn,
                &mut n.close_curly_bracket_tkn,
            ),
            Some(Node::ExprPropertyFetch(n)) if matches!(n.prop, Some(Node::ExprVariable(_))) => (
                &mut n.open_curly_bracket_tkn,
                &mut n.close_curly_bracket_tkn,
            ),
            Some(Node::ExprNullsafePropertyFetch(n))
                if matches!(n.prop, Some(Node::ExprVariable(_))) =>
            {
                (
                    &mut n.open_curly_bracket_tkn,
                    &mut n.close_curly_bracket_tkn,
                )
            }
            _ => return,
        };
        *open = self.tk(c(b'{'), b"{");
        *close = self.tk(c(b'}'), b"}");
    }

    /// Curly braces around a member name that is not an identifier or a variable.
    fn member_braces(
        &mut self,
        member: &Option<Node<'a>>,
        open: &mut Tkn<'a>,
        close: &mut Tkn<'a>,
    ) {
        *open = None;
        *close = None;
        if !is_identifier_or_variable(member) {
            *open = self.tk(c(b'{'), b"{");
            *close = self.tk(c(b'}'), b"}");
        }
    }

    fn prefix(
        &mut self,
        token: &mut Tkn<'a>,
        id: TokenId,
        value: &'static [u8],
        expr: &mut Option<Node<'a>>,
    ) {
        *token = self.tk(id, value);
        self.accept(expr);
    }

    fn prefix_spaced(
        &mut self,
        token: &mut Tkn<'a>,
        id: TokenId,
        value: &'static [u8],
        expr: &mut Option<Node<'a>>,
    ) {
        *token = self.tk(id, value);
        self.space();
        self.accept(expr);
    }

    fn infix(
        &mut self,
        left: &mut Option<Node<'a>>,
        token: &mut Tkn<'a>,
        id: TokenId,
        value: &'static [u8],
        right: &mut Option<Node<'a>>,
    ) {
        self.accept(left);
        self.space();
        *token = self.tk(id, value);
        self.space();
        self.accept(right);
    }

    /// Names keep their separator tokens; new ones are made only for their free-floating.
    fn name_parts(&mut self, parts: &mut Nodes<'a>) {
        let Some(parts) = parts else { return };
        let last = parts.len().saturating_sub(1);
        for (i, part) in parts.iter_mut().enumerate() {
            part.accept(self);
            if i != last {
                self.tk(TokenId::T_NS_SEPARATOR, b"\\");
            }
        }
    }

    fn type_list(
        &mut self,
        types: &mut Nodes<'a>,
        id: TokenId,
        value: &'static [u8],
    ) -> Option<ArenaVec<'a, &'a Token<'a>>> {
        let len = types.as_ref().map_or(0, |list| list.len());
        let mut separators = ArenaVec::with_capacity_in(len.saturating_sub(1), self.arena);
        for (i, node) in types.iter_mut().flatten().enumerate() {
            node.accept(self);
            if i + 1 != len {
                separators.extend(self.tk(id, value));
            }
        }
        Some(separators)
    }
}

impl<'a> Visitor<'a> for Formatter<'a> {
    fn root(&mut self, node: &mut Root<'a>) {
        self.newline();
        self.add_indent();

        self.format_stmts(&mut node.stmts);
        if node.stmts.as_ref().is_none_or(|stmts| stmts.is_empty()) {
            self.format_open_tag(node);
            return;
        }
        self.drop_trailing_open_tag(node);
    }

    fn nullable(&mut self, node: &mut Nullable<'a>) {
        self.prefix(&mut node.question_tkn, c(b'?'), b"?", &mut node.expr);
    }

    fn union(&mut self, node: &mut Union<'a>) {
        node.separator_tkns = self.type_list(&mut node.types, c(b'|'), b"|");
    }

    fn intersection(&mut self, node: &mut Intersection<'a>) {
        node.separator_tkns = self.type_list(&mut node.types, c(b'&'), b"&");
    }

    fn parameter(&mut self, node: &mut Parameter<'a>) {
        self.accept_each_spaced(&mut node.modifiers);

        if node.r#type.is_some() {
            self.accept(&mut node.r#type);
            self.space();
        }

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        if node.variadic_tkn.is_some() {
            node.variadic_tkn = self.tk(TokenId::T_ELLIPSIS, b"...");
        }

        self.accept(&mut node.var);

        if node.default_value.is_some() {
            self.space();
            node.equal_tkn = self.tk(c(b'='), b"=");
            self.space();
            self.accept(&mut node.default_value);
        }

        if node.hooks.is_some() {
            (node.open_curly_bracket_tkn, node.close_curly_bracket_tkn) =
                self.format_hooks(&mut node.hooks);
        }
    }

    fn property_hook(&mut self, node: &mut PropertyHook<'a>) {
        self.accept_each_spaced(&mut node.modifiers);

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        self.accept(&mut node.name);

        if node.open_parenthesis_tkn.is_some()
            || node.params.as_ref().is_some_and(|p| !p.is_empty())
        {
            node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
            node.separator_tkns = self.format_args(&mut node.params, b",");
            node.close_parenthesis_tkn = self.tk(c(b')'), b")");
        }

        node.double_arrow_tkn = None;
        node.semi_colon_tkn = None;

        if node.expr.is_some() {
            self.space();
            node.double_arrow_tkn = self.tk(TokenId::T_DOUBLE_ARROW, b"=>");
            self.space();
            self.accept(&mut node.expr);
            node.semi_colon_tkn = self.semi();
        } else if node.stmt.is_some() {
            self.space();
            self.accept(&mut node.stmt);
        } else {
            node.semi_colon_tkn = self.semi();
        }
    }

    fn identifier(&mut self, node: &mut Identifier<'a>) {
        self.value_token(&mut node.identifier_tkn, &node.value);
    }

    fn argument(&mut self, node: &mut Argument<'a>) {
        if node.name.is_some() {
            self.accept(&mut node.name);
            node.colon_tkn = self.tk(c(b':'), b":");
            self.space();
        }

        if node.variadic_tkn.is_some() {
            node.variadic_tkn = self.tk(TokenId::T_ELLIPSIS, b"...");
        }

        if node.placeholder_tkn.is_some() {
            node.placeholder_tkn = self.tk(c(b'?'), b"?");
        }

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        self.accept(&mut node.expr);
    }

    fn attribute(&mut self, node: &mut Attribute<'a>) {
        self.accept(&mut node.name);
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.args, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn attribute_group(&mut self, node: &mut AttributeGroup<'a>) {
        node.open_attribute_tkn = self.tk(TokenId::T_ATTRIBUTE, b"#[");
        node.separator_tkns = self.format_args(&mut node.attrs, b",");
        node.close_attribute_tkn = self.tk(c(b']'), b"]");
    }

    fn stmt_break(&mut self, node: &mut StmtBreak<'a>) {
        node.break_tkn = self.tk(TokenId::T_BREAK, b"break");

        if node.expr.is_some() {
            self.space();
            self.accept(&mut node.expr);
        }

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_case(&mut self, node: &mut StmtCase<'a>) {
        self.prefix_spaced(&mut node.case_tkn, TokenId::T_CASE, b"case", &mut node.cond);

        node.case_separator_tkn = self.tk(c(b':'), b":");

        self.indent += 1;
        self.format_stmts(&mut node.stmts);
        self.indent -= 1;
    }

    fn stmt_catch(&mut self, node: &mut StmtCatch<'a>) {
        node.catch_tkn = self.tk(TokenId::T_CATCH, b"catch");

        self.space();
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");

        let len = node.types.as_ref().map_or(0, |list| list.len());
        let mut separators = ArenaVec::with_capacity_in(len.saturating_sub(1), self.arena);
        for (i, type_node) in node.types.iter_mut().flatten().enumerate() {
            type_node.accept(self);

            if i + 1 != len {
                self.space();
                separators.extend(self.tk(c(b'|'), b"|"));
                self.space();
            }
        }
        node.separator_tkns = Some(separators);

        self.space();

        self.accept(&mut node.var);

        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_class(&mut self, node: &mut StmtClass<'a>) {
        self.accept_each_spaced(&mut node.modifiers);

        node.class_tkn = self.tk(TokenId::T_CLASS, b"class");

        if node.name.is_some() {
            self.space();
            self.accept(&mut node.name);
        }

        node.open_parenthesis_tkn = None;
        node.close_parenthesis_tkn = None;
        if node.args.as_ref().is_some_and(|args| !args.is_empty()) {
            node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
            node.separator_tkns = self.format_list(&mut node.args, b",");
            node.close_parenthesis_tkn = self.tk(c(b')'), b")");
        }

        self.space();
        if node.extends.is_some() {
            node.extends_tkn = self.tk(TokenId::T_EXTENDS, b"extends");
            self.space();
            self.accept(&mut node.extends);
            self.space();
        }

        if node.implements.is_some() {
            node.implements_tkn = self.tk(TokenId::T_IMPLEMENTS, b"implements");
            self.space();
            node.implements_separator_tkns = self.format_list(&mut node.implements, b",");
            self.space();
        }

        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_class_const_list(&mut self, node: &mut StmtClassConstList<'a>) {
        self.accept_each_spaced(&mut node.modifiers);

        node.const_tkn = self.tk(TokenId::T_CONST, b"const");
        self.space();

        if node.r#type.is_some() {
            self.accept(&mut node.r#type);
            self.space();
        }

        node.separator_tkns = self.format_list(&mut node.consts, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_class_method(&mut self, node: &mut StmtClassMethod<'a>) {
        self.accept_each_spaced(&mut node.modifiers);

        node.function_tkn = self.tk(TokenId::T_FUNCTION, b"function");
        self.space();

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        self.accept(&mut node.name);

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.params, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        if node.return_type.is_some() {
            node.colon_tkn = self.tk(c(b':'), b":");
            self.space();
            self.accept(&mut node.return_type);
        }

        self.space();
        self.accept(&mut node.stmt);
    }

    fn stmt_const_list(&mut self, node: &mut StmtConstList<'a>) {
        node.const_tkn = self.tk(TokenId::T_CONST, b"const");
        self.space();

        node.separator_tkns = self.format_list(&mut node.consts, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_constant(&mut self, node: &mut StmtConstant<'a>) {
        self.infix(
            &mut node.name,
            &mut node.equal_tkn,
            c(b'='),
            b"=",
            &mut node.expr,
        );
    }

    fn stmt_continue(&mut self, node: &mut StmtContinue<'a>) {
        node.continue_tkn = self.tk(TokenId::T_CONTINUE, b"continue");

        if node.expr.is_some() {
            self.space();
            self.accept(&mut node.expr);
        }

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_declare(&mut self, node: &mut StmtDeclare<'a>) {
        node.colon_tkn = None;
        node.end_declare_tkn = None;
        node.semi_colon_tkn = None;

        node.declare_tkn = self.tk(TokenId::T_DECLARE, b"declare");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.consts, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.accept(&mut node.stmt);
    }

    fn stmt_default(&mut self, node: &mut StmtDefault<'a>) {
        node.default_tkn = self.tk(TokenId::T_DEFAULT, b"default");

        node.case_separator_tkn = self.tk(c(b':'), b":");

        self.indent += 1;
        self.format_stmts(&mut node.stmts);
        self.indent -= 1;
    }

    fn stmt_do(&mut self, node: &mut StmtDo<'a>) {
        self.prefix_spaced(&mut node.do_tkn, TokenId::T_DO, b"do", &mut node.stmt);
        self.space();

        node.while_tkn = self.tk(TokenId::T_WHILE, b"while");

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.cond);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_echo(&mut self, node: &mut StmtEcho<'a>) {
        node.echo_tkn = self.tk(TokenId::T_ECHO, b"echo");
        self.space();

        node.separator_tkns = self.format_args(&mut node.exprs, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_else(&mut self, node: &mut StmtElse<'a>) {
        node.colon_tkn = None;
        self.prefix_spaced(&mut node.else_tkn, TokenId::T_ELSE, b"else", &mut node.stmt);
    }

    fn stmt_else_if(&mut self, node: &mut StmtElseIf<'a>) {
        node.colon_tkn = None;

        node.else_if_tkn = self.tk(TokenId::T_ELSEIF, b"elseif");
        self.space();

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.cond);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.accept(&mut node.stmt);
    }

    fn stmt_expression(&mut self, node: &mut StmtExpression<'a>) {
        self.accept(&mut node.expr);
        node.semi_colon_tkn = self.semi();
    }

    fn stmt_finally(&mut self, node: &mut StmtFinally<'a>) {
        node.finally_tkn = self.tk(TokenId::T_FINALLY, b"finally");

        self.space();
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_for(&mut self, node: &mut StmtFor<'a>) {
        node.colon_tkn = None;
        node.end_for_tkn = None;
        node.semi_colon_tkn = None;

        node.for_tkn = self.tk(TokenId::T_FOR, b"for");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");

        node.init_separator_tkns = self.format_args(&mut node.init, b",");
        node.init_semi_colon_tkn = self.semi();
        self.space();

        node.cond_separator_tkns = self.format_args(&mut node.cond, b",");
        node.cond_semi_colon_tkn = self.semi();
        self.space();

        node.loop_separator_tkns = self.format_args(&mut node.r#loop, b",");

        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.accept(&mut node.stmt);
    }

    fn stmt_foreach(&mut self, node: &mut StmtForeach<'a>) {
        node.colon_tkn = None;
        node.end_foreach_tkn = None;
        node.semi_colon_tkn = None;

        node.foreach_tkn = self.tk(TokenId::T_FOREACH, b"foreach");

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");

        self.accept(&mut node.expr);

        self.space();
        node.as_tkn = self.tk(TokenId::T_AS, b"as");

        if node.key.is_some() {
            self.space();
            self.accept(&mut node.key);

            self.space();
            node.double_arrow_tkn = self.tk(TokenId::T_DOUBLE_ARROW, b"=>");
        }

        self.space();
        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }
        self.accept(&mut node.var);

        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.accept(&mut node.stmt);
    }

    fn stmt_function(&mut self, node: &mut StmtFunction<'a>) {
        node.function_tkn = self.tk(TokenId::T_FUNCTION, b"function");
        self.space();

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        self.accept(&mut node.name);

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.params, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        if node.return_type.is_some() {
            node.colon_tkn = self.tk(c(b':'), b":");
            self.space();
            self.accept(&mut node.return_type);
        }

        self.space();
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_global(&mut self, node: &mut StmtGlobal<'a>) {
        node.global_tkn = self.tk(TokenId::T_GLOBAL, b"global");
        self.space();

        node.separator_tkns = self.format_args(&mut node.vars, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_goto(&mut self, node: &mut StmtGoto<'a>) {
        self.prefix_spaced(
            &mut node.goto_tkn,
            TokenId::T_GOTO,
            b"goto",
            &mut node.label,
        );
        node.semi_colon_tkn = self.semi();
    }

    fn stmt_halt_compiler(&mut self, node: &mut StmtHaltCompiler<'a>) {
        node.halt_compiler_tkn = self.tk(TokenId::T_HALT_COMPILER, b"__halt_compiler");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
        node.semi_colon_tkn = self.semi();
    }

    fn stmt_if(&mut self, node: &mut StmtIf<'a>) {
        node.colon_tkn = None;
        node.end_if_tkn = None;
        node.semi_colon_tkn = None;

        // An else would bind into a body that ends with an if without one.
        let else_if_count = node.else_if.as_ref().map_or(0, |list| list.len());
        let has_else = node.r#else.is_some();
        if else_if_count > 0 || has_else {
            brace_open_if(self.arena, &mut node.stmt);
        }
        for (i, else_if) in node.else_if.iter_mut().flatten().enumerate() {
            if let Node::StmtElseIf(else_if) = else_if
                && (i + 1 < else_if_count || has_else)
            {
                brace_open_if(self.arena, &mut else_if.stmt);
            }
        }

        node.if_tkn = self.tk(TokenId::T_IF, b"if");
        self.space();

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.cond);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.accept(&mut node.stmt);

        if else_if_count > 0 {
            self.space();
            self.format_list(&mut node.else_if, b" ");
        }

        if has_else {
            self.space();
            self.accept(&mut node.r#else);
        }
    }

    fn stmt_inline_html(&mut self, node: &mut StmtInlineHtml<'a>) {
        // In HTML, layout whitespace would be output and needs no open tag.
        let free_floating = if self.state == FormatterState::Html || self.free_floating.is_empty() {
            None
        } else {
            Some(&*self.arena.alloc_slice_copy(&self.free_floating))
        };
        self.free_floating.clear();
        node.inline_html_tkn = Some(self.arena.alloc(Token {
            id: TokenId::T_INLINE_HTML,
            value: node.value,
            position: None,
            free_floating,
        }));
        self.state = FormatterState::Html;
    }

    fn stmt_enum(&mut self, node: &mut StmtEnum<'a>) {
        self.prefix_spaced(&mut node.enum_tkn, TokenId::T_ENUM, b"enum", &mut node.name);

        if node.r#type.is_some() {
            node.colon_tkn = self.tk(c(b':'), b":");
            self.accept(&mut node.r#type);
        }
        self.space();

        if node.implements.is_some() {
            node.implements_tkn = self.tk(TokenId::T_IMPLEMENTS, b"implements");
            self.space();
            node.implements_separator_tkns = self.format_list(&mut node.implements, b",");
            self.space();
        }

        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_enum_case(&mut self, node: &mut StmtEnumCase<'a>) {
        self.prefix_spaced(&mut node.case_tkn, TokenId::T_CASE, b"case", &mut node.name);

        if node.expr.is_some() {
            self.space();
            node.equal_tkn = self.tk(c(b'='), b"=");
            self.space();
            self.accept(&mut node.expr);
        }

        node.semi_colon_tkn = self.tk(c(b';'), b";");
    }

    fn stmt_interface(&mut self, node: &mut StmtInterface<'a>) {
        self.prefix_spaced(
            &mut node.interface_tkn,
            TokenId::T_INTERFACE,
            b"interface",
            &mut node.name,
        );
        self.space();

        if node.extends.is_some() {
            node.extends_tkn = self.tk(TokenId::T_EXTENDS, b"extends");
            self.space();
            node.extends_separator_tkns = self.format_list(&mut node.extends, b",");
            self.space();
        }

        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_label(&mut self, node: &mut StmtLabel<'a>) {
        self.accept(&mut node.name);
        node.colon_tkn = self.tk(c(b':'), b":");
    }

    fn stmt_namespace(&mut self, node: &mut StmtNamespace<'a>) {
        node.open_curly_bracket_tkn = None;
        node.close_curly_bracket_tkn = None;
        node.semi_colon_tkn = None;

        node.ns_tkn = self.tk(TokenId::T_NAMESPACE, b"namespace");

        if node.name.is_some() {
            self.space();
            self.accept(&mut node.name);
        }

        if node.stmts.as_ref().is_some_and(|stmts| !stmts.is_empty()) {
            self.space();
            self.braced_block(
                &mut node.open_curly_bracket_tkn,
                &mut node.stmts,
                &mut node.close_curly_bracket_tkn,
            );
        } else {
            node.semi_colon_tkn = self.semi();
        }
    }

    fn stmt_nop(&mut self, node: &mut StmtNop<'a>) {
        node.semi_colon_tkn = self.semi();
    }

    fn stmt_property(&mut self, node: &mut StmtProperty<'a>) {
        self.accept(&mut node.var);

        if node.expr.is_some() {
            self.space();
            node.equal_tkn = self.tk(c(b'='), b"=");
            self.space();
            self.accept(&mut node.expr);
        }
    }

    fn stmt_property_list(&mut self, node: &mut StmtPropertyList<'a>) {
        self.accept_each_spaced(&mut node.modifiers);

        if node.r#type.is_some() {
            self.accept(&mut node.r#type);
            self.space();
        }

        node.separator_tkns = self.format_list(&mut node.props, b",");

        if node.hooks.is_some() {
            (node.open_curly_bracket_tkn, node.close_curly_bracket_tkn) =
                self.format_hooks(&mut node.hooks);
            node.semi_colon_tkn = None;
            return;
        }

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_return(&mut self, node: &mut StmtReturn<'a>) {
        node.return_tkn = self.tk(TokenId::T_RETURN, b"return");

        if node.expr.is_some() {
            self.space();
            self.accept(&mut node.expr);
        }

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_static(&mut self, node: &mut StmtStatic<'a>) {
        node.static_tkn = self.tk(TokenId::T_STATIC, b"static");
        self.space();

        node.separator_tkns = self.format_args(&mut node.vars, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_static_var(&mut self, node: &mut StmtStaticVar<'a>) {
        self.accept(&mut node.var);

        if node.expr.is_some() {
            self.space();
            node.equal_tkn = self.tk(c(b'='), b"=");
            self.space();
            self.accept(&mut node.expr);
        }
    }

    fn stmt_stmt_list(&mut self, node: &mut StmtStmtList<'a>) {
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_switch(&mut self, node: &mut StmtSwitch<'a>) {
        node.case_separator_tkn = None;
        node.colon_tkn = None;
        node.end_switch_tkn = None;
        node.semi_colon_tkn = None;

        node.switch_tkn = self.tk(TokenId::T_SWITCH, b"switch");

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.cond);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.cases,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_throw(&mut self, node: &mut StmtThrow<'a>) {
        self.prefix_spaced(
            &mut node.throw_tkn,
            TokenId::T_THROW,
            b"throw",
            &mut node.expr,
        );
        node.semi_colon_tkn = self.semi();
    }

    fn stmt_trait(&mut self, node: &mut StmtTrait<'a>) {
        self.prefix_spaced(
            &mut node.trait_tkn,
            TokenId::T_TRAIT,
            b"trait",
            &mut node.name,
        );
        self.space();

        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn stmt_trait_use(&mut self, node: &mut StmtTraitUse<'a>) {
        node.use_tkn = self.tk(TokenId::T_USE, b"use");
        self.space();

        node.separator_tkns = self.format_list(&mut node.traits, b",");

        node.open_curly_bracket_tkn = None;
        node.close_curly_bracket_tkn = None;
        node.semi_colon_tkn = None;

        if node
            .adaptations
            .as_ref()
            .is_some_and(|list| !list.is_empty())
        {
            self.space();
            self.braced_block(
                &mut node.open_curly_bracket_tkn,
                &mut node.adaptations,
                &mut node.close_curly_bracket_tkn,
            );
        } else {
            node.semi_colon_tkn = self.tk(c(b';'), b";");
        }
    }

    fn stmt_trait_use_alias(&mut self, node: &mut StmtTraitUseAlias<'a>) {
        if node.r#trait.is_some() {
            self.accept(&mut node.r#trait);
            node.double_colon_tkn = self.tk(TokenId::T_PAAMAYIM_NEKUDOTAYIM, b"::");
        }

        self.accept(&mut node.method);
        self.space();
        node.as_tkn = self.tk(TokenId::T_AS, b"as");

        if node.modifier.is_some() {
            self.space();
            self.accept(&mut node.modifier);
        }

        if node.alias.is_some() {
            self.space();
            self.accept(&mut node.alias);
        }

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_trait_use_precedence(&mut self, node: &mut StmtTraitUsePrecedence<'a>) {
        if node.r#trait.is_some() {
            self.accept(&mut node.r#trait);
            node.double_colon_tkn = self.tk(TokenId::T_PAAMAYIM_NEKUDOTAYIM, b"::");
        }

        self.accept(&mut node.method);
        self.space();
        node.insteadof_tkn = self.tk(TokenId::T_INSTEADOF, b"insteadof");
        self.space();

        node.separator_tkns = self.format_list(&mut node.insteadof, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_try(&mut self, node: &mut StmtTry<'a>) {
        node.try_tkn = self.tk(TokenId::T_TRY, b"try");

        self.space();
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );

        for catch in node.catches.iter_mut().flatten() {
            self.space();
            catch.accept(self);
        }

        if node.finally.is_some() {
            self.space();
            self.accept(&mut node.finally);
        }
    }

    fn stmt_unset(&mut self, node: &mut StmtUnset<'a>) {
        node.unset_tkn = self.tk(TokenId::T_UNSET, b"unset");

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_list(&mut node.vars, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_use(&mut self, node: &mut StmtUseList<'a>) {
        node.use_tkn = self.tk(TokenId::T_USE, b"use");
        self.space();

        if node.r#type.is_some() {
            self.accept(&mut node.r#type);
            self.space();
        }

        node.separator_tkns = self.format_list(&mut node.uses, b",");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_group_use(&mut self, node: &mut StmtGroupUseList<'a>) {
        node.use_tkn = self.tk(TokenId::T_USE, b"use");
        self.space();

        if node.r#type.is_some() {
            self.accept(&mut node.r#type);
            self.space();
        }

        node.leading_ns_separator_tkn = None;

        self.accept(&mut node.prefix);
        node.ns_separator_tkn = self.tk(TokenId::T_NS_SEPARATOR, b"\\");

        node.open_curly_bracket_tkn = self.tk(c(b'{'), b"{");
        node.separator_tkns = self.format_list(&mut node.uses, b",");
        node.close_curly_bracket_tkn = self.tk(c(b'}'), b"}");

        node.semi_colon_tkn = self.semi();
    }

    fn stmt_use_declaration(&mut self, node: &mut StmtUse<'a>) {
        if node.r#type.is_some() {
            self.accept(&mut node.r#type);
            self.space();
        }

        node.ns_separator_tkn = None;

        self.accept(&mut node.r#use);

        if node.alias.is_some() {
            self.space();
            node.as_tkn = self.tk(TokenId::T_AS, b"as");
            self.space();
            self.accept(&mut node.alias);
        }
    }

    fn stmt_while(&mut self, node: &mut StmtWhile<'a>) {
        node.colon_tkn = None;
        node.end_while_tkn = None;
        node.semi_colon_tkn = None;

        node.while_tkn = self.tk(TokenId::T_WHILE, b"while");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.cond);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        self.space();
        self.accept(&mut node.stmt);
    }

    fn expr_array(&mut self, node: &mut ExprArray<'a>) {
        node.array_tkn = self.tk(TokenId::T_ARRAY, b"array");
        node.open_bracket_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_list(&mut node.items, b",");
        node.close_bracket_tkn = self.tk(c(b')'), b")");
    }

    fn expr_array_dim_fetch(&mut self, node: &mut ExprArrayDimFetch<'a>) {
        self.accept(&mut node.var);
        self.brace_dimension_base(&mut node.var);
        node.open_bracket_tkn = self.tk(c(b'['), b"[");
        self.accept(&mut node.dim);
        node.close_bracket_tkn = self.tk(c(b']'), b"]");
    }

    fn expr_array_item(&mut self, node: &mut ExprArrayItem<'a>) {
        if node.ellipsis_tkn.is_some() {
            node.ellipsis_tkn = self.tk(TokenId::T_ELLIPSIS, b"...");
        }

        if node.key.is_some() {
            self.accept(&mut node.key);
            self.space();
            node.double_arrow_tkn = self.tk(TokenId::T_DOUBLE_ARROW, b"=>");
            self.space();
        }

        self.accept(&mut node.val);
    }

    fn expr_arrow_function(&mut self, node: &mut ExprArrowFunction<'a>) {
        if node.static_tkn.is_some() {
            node.static_tkn = self.tk(TokenId::T_STATIC, b"static");
            self.space();
        }

        node.fn_tkn = self.tk(TokenId::T_FN, b"fn");

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.params, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        node.colon_tkn = None;
        if node.return_type.is_some() {
            node.colon_tkn = self.tk(c(b':'), b":");
            self.space();
            self.accept(&mut node.return_type);
        }

        self.space();
        node.double_arrow_tkn = self.tk(TokenId::T_DOUBLE_ARROW, b"=>");
        self.space();

        self.accept(&mut node.expr);
    }

    fn expr_bitwise_not(&mut self, node: &mut ExprBitwiseNot<'a>) {
        self.prefix(&mut node.tilda_tkn, c(b'~'), b"~", &mut node.expr);
    }

    fn expr_boolean_not(&mut self, node: &mut ExprBooleanNot<'a>) {
        self.prefix(&mut node.exclamation_tkn, c(b'!'), b"!", &mut node.expr);
    }

    fn expr_brackets(&mut self, node: &mut ExprBrackets<'a>) {
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.expr);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_class_const_fetch(&mut self, node: &mut ExprClassConstFetch<'a>) {
        self.accept(&mut node.class);
        node.double_colon_tkn = self.tk(TokenId::T_PAAMAYIM_NEKUDOTAYIM, b"::");

        node.open_curly_bracket_tkn = None;
        node.close_curly_bracket_tkn = None;
        if !matches!(node.r#const, Some(Node::Identifier(_))) {
            node.open_curly_bracket_tkn = self.tk(c(b'{'), b"{");
            node.close_curly_bracket_tkn = self.tk(c(b'}'), b"}");
        }

        self.accept(&mut node.r#const);
    }

    fn expr_clone(&mut self, node: &mut ExprClone<'a>) {
        self.prefix_spaced(
            &mut node.clone_tkn,
            TokenId::T_CLONE,
            b"clone",
            &mut node.expr,
        );
    }

    fn expr_throw(&mut self, node: &mut ExprThrow<'a>) {
        self.prefix_spaced(
            &mut node.throw_tkn,
            TokenId::T_THROW,
            b"throw",
            &mut node.expr,
        );
    }

    fn expr_closure(&mut self, node: &mut ExprClosure<'a>) {
        if node.static_tkn.is_some() {
            node.static_tkn = self.tk(TokenId::T_STATIC, b"static");
            self.space();
        }

        node.function_tkn = self.tk(TokenId::T_FN, b"function");

        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.params, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");

        node.use_tkn = None;
        node.use_open_parenthesis_tkn = None;
        node.use_close_parenthesis_tkn = None;
        node.use_separator_tkns = None;
        if node.uses.as_ref().is_some_and(|uses| !uses.is_empty()) {
            self.space();
            node.use_tkn = self.tk(TokenId::T_USE, b"use");
            node.use_open_parenthesis_tkn = self.tk(c(b'('), b"(");
            node.use_separator_tkns = self.format_list(&mut node.uses, b",");
            node.use_close_parenthesis_tkn = self.tk(c(b')'), b")");
        }

        node.colon_tkn = None;
        if node.return_type.is_some() {
            node.colon_tkn = self.tk(c(b':'), b":");
            self.space();
            self.accept(&mut node.return_type);
        }

        self.space();
        self.braced_block(
            &mut node.open_curly_bracket_tkn,
            &mut node.stmts,
            &mut node.close_curly_bracket_tkn,
        );
    }

    fn expr_closure_use(&mut self, node: &mut ExprClosureUse<'a>) {
        if node.ampersand_tkn.is_some() {
            node.ampersand_tkn = self.tk(c(b'&'), b"&");
        }

        self.accept(&mut node.var);
    }

    fn expr_const_fetch(&mut self, node: &mut ExprConstFetch<'a>) {
        self.accept(&mut node.r#const);
    }

    fn expr_empty(&mut self, node: &mut ExprEmpty<'a>) {
        node.empty_tkn = self.tk(TokenId::T_EMPTY, b"empty");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.expr);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_error_suppress(&mut self, node: &mut ExprErrorSuppress<'a>) {
        self.prefix(&mut node.at_tkn, c(b'@'), b"@", &mut node.expr);
    }

    fn expr_eval(&mut self, node: &mut ExprEval<'a>) {
        node.eval_tkn = self.tk(TokenId::T_EVAL, b"eval");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.expr);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_exit(&mut self, node: &mut ExprExit<'a>) {
        node.exit_tkn = self.tk(TokenId::T_EVAL, b"exit");

        node.open_parenthesis_tkn = None;
        node.close_parenthesis_tkn = None;
        if node.expr.is_some() {
            node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
            self.accept(&mut node.expr);
            node.close_parenthesis_tkn = self.tk(c(b')'), b")");
        }
    }

    fn expr_function_call(&mut self, node: &mut ExprFunctionCall<'a>) {
        self.accept(&mut node.function);
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.args, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_include(&mut self, node: &mut ExprInclude<'a>) {
        self.prefix_spaced(
            &mut node.include_tkn,
            TokenId::T_INCLUDE,
            b"include",
            &mut node.expr,
        );
    }

    fn expr_include_once(&mut self, node: &mut ExprIncludeOnce<'a>) {
        self.prefix_spaced(
            &mut node.include_once_tkn,
            TokenId::T_INCLUDE_ONCE,
            b"include_once",
            &mut node.expr,
        );
    }

    fn expr_instance_of(&mut self, node: &mut ExprInstanceOf<'a>) {
        self.infix(
            &mut node.expr,
            &mut node.instance_of_tkn,
            TokenId::T_INSTANCEOF,
            b"instanceof",
            &mut node.class,
        );
    }

    fn expr_isset(&mut self, node: &mut ExprIsset<'a>) {
        node.isset_tkn = self.tk(TokenId::T_ISSET, b"isset");
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_list(&mut node.vars, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_list(&mut self, node: &mut ExprList<'a>) {
        node.list_tkn = self.tk(TokenId::T_LIST, b"list");
        node.open_bracket_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_list(&mut node.items, b",");
        node.close_bracket_tkn = self.tk(c(b')'), b")");
    }

    fn expr_method_call(&mut self, node: &mut ExprMethodCall<'a>) {
        self.accept(&mut node.var);
        node.object_operator_tkn = self.tk(TokenId::T_OBJECT_OPERATOR, b"->");

        self.member_braces(
            &node.method,
            &mut node.open_curly_bracket_tkn,
            &mut node.close_curly_bracket_tkn,
        );

        self.accept(&mut node.method);

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.args, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_nullsafe_method_call(&mut self, node: &mut ExprNullsafeMethodCall<'a>) {
        self.accept(&mut node.var);
        node.object_operator_tkn = self.tk(TokenId::T_NULLSAFE_OBJECT_OPERATOR, b"?->");

        self.member_braces(
            &node.method,
            &mut node.open_curly_bracket_tkn,
            &mut node.close_curly_bracket_tkn,
        );

        self.accept(&mut node.method);

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.args, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_nullsafe_property_fetch(&mut self, node: &mut ExprNullsafePropertyFetch<'a>) {
        self.accept(&mut node.var);
        node.object_operator_tkn = self.tk(TokenId::T_NULLSAFE_OBJECT_OPERATOR, b"?->");

        self.member_braces(
            &node.prop,
            &mut node.open_curly_bracket_tkn,
            &mut node.close_curly_bracket_tkn,
        );

        self.accept(&mut node.prop);
    }

    fn expr_new(&mut self, node: &mut ExprNew<'a>) {
        self.prefix_spaced(&mut node.new_tkn, TokenId::T_NEW, b"new", &mut node.class);

        node.separator_tkns = None;
        node.open_parenthesis_tkn = None;
        node.close_parenthesis_tkn = None;
        if node.args.as_ref().is_some_and(|args| !args.is_empty()) {
            node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
            node.separator_tkns = self.format_list(&mut node.args, b",");
            node.close_parenthesis_tkn = self.tk(c(b')'), b")");
        }
    }

    fn expr_post_dec(&mut self, node: &mut ExprPostDec<'a>) {
        self.accept(&mut node.var);
        node.dec_tkn = self.tk(TokenId::T_DEC, b"--");
    }

    fn expr_post_inc(&mut self, node: &mut ExprPostInc<'a>) {
        self.accept(&mut node.var);
        node.inc_tkn = self.tk(TokenId::T_INC, b"++");
    }

    fn expr_pre_dec(&mut self, node: &mut ExprPreDec<'a>) {
        self.prefix(&mut node.dec_tkn, TokenId::T_DEC, b"--", &mut node.var);
    }

    fn expr_pre_inc(&mut self, node: &mut ExprPreInc<'a>) {
        self.prefix(&mut node.inc_tkn, TokenId::T_INC, b"++", &mut node.var);
    }

    fn expr_print(&mut self, node: &mut ExprPrint<'a>) {
        self.prefix_spaced(
            &mut node.print_tkn,
            TokenId::T_PRINT,
            b"print",
            &mut node.expr,
        );
    }

    fn expr_property_fetch(&mut self, node: &mut ExprPropertyFetch<'a>) {
        self.accept(&mut node.var);
        node.object_operator_tkn = self.tk(TokenId::T_OBJECT_OPERATOR, b"->");

        self.member_braces(
            &node.prop,
            &mut node.open_curly_bracket_tkn,
            &mut node.close_curly_bracket_tkn,
        );

        self.accept(&mut node.prop);
    }

    fn expr_require(&mut self, node: &mut ExprRequire<'a>) {
        self.prefix_spaced(
            &mut node.require_tkn,
            TokenId::T_REQUIRE,
            b"require",
            &mut node.expr,
        );
    }

    fn expr_require_once(&mut self, node: &mut ExprRequireOnce<'a>) {
        self.prefix_spaced(
            &mut node.require_once_tkn,
            TokenId::T_REQUIRE_ONCE,
            b"require_once",
            &mut node.expr,
        );
    }

    fn expr_shell_exec(&mut self, node: &mut ExprShellExec<'a>) {
        node.open_backtick_tkn = self.tk(c(b'`'), b"`");
        self.accept_each(&mut node.parts);
        node.close_backtick_tkn = self.tk(c(b'`'), b"`");
    }

    fn expr_static_call(&mut self, node: &mut ExprStaticCall<'a>) {
        self.accept(&mut node.class);
        node.double_colon_tkn = self.tk(TokenId::T_PAAMAYIM_NEKUDOTAYIM, b"::");

        self.member_braces(
            &node.call,
            &mut node.open_curly_bracket_tkn,
            &mut node.close_curly_bracket_tkn,
        );

        self.accept(&mut node.call);

        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        node.separator_tkns = self.format_args(&mut node.args, b",");
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
    }

    fn expr_static_property_fetch(&mut self, node: &mut ExprStaticPropertyFetch<'a>) {
        self.accept(&mut node.class);
        node.double_colon_tkn = self.tk(TokenId::T_PAAMAYIM_NEKUDOTAYIM, b"::");
        self.accept(&mut node.prop);
    }

    fn expr_ternary(&mut self, node: &mut ExprTernary<'a>) {
        self.accept(&mut node.cond);
        self.space();
        node.question_tkn = self.tk(c(b'?'), b"?");
        if node.if_true.is_some() {
            self.space();
            self.accept(&mut node.if_true);
            self.space();
        }
        node.colon_tkn = self.tk(c(b':'), b":");
        self.space();
        self.accept(&mut node.if_false);
    }

    fn expr_match(&mut self, node: &mut ExprMatch<'a>) {
        node.match_tkn = self.tk(TokenId::T_MATCH, b"match");
        self.space();
        node.open_parenthesis_tkn = self.tk(c(b'('), b"(");
        self.accept(&mut node.expr);
        node.close_parenthesis_tkn = self.tk(c(b')'), b")");
        self.space();
        node.open_curly_bracket_tkn = self.tk(c(b'{'), b"{");
        node.separator_tkns = self.format_args(&mut node.arms, b",");
        node.close_curly_bracket_tkn = self.tk(c(b'}'), b"}");
    }

    fn match_arm(&mut self, node: &mut MatchArm<'a>) {
        if node.default_tkn.is_some() {
            node.default_tkn = self.tk(TokenId::T_DEFAULT, b"default");
        } else {
            node.separator_tkns = self.format_args(&mut node.exprs, b",");
        }

        self.space();
        node.double_arrow_tkn = self.tk(TokenId::T_DOUBLE_ARROW, b"=>");
        self.space();
        self.accept(&mut node.return_expr);
    }

    fn expr_unary_minus(&mut self, node: &mut ExprUnaryMinus<'a>) {
        self.prefix(&mut node.minus_tkn, c(b'-'), b"-", &mut node.expr);
    }

    fn expr_unary_plus(&mut self, node: &mut ExprUnaryPlus<'a>) {
        self.prefix(&mut node.plus_tkn, c(b'+'), b"+", &mut node.expr);
    }

    fn expr_variable(&mut self, node: &mut ExprVariable<'a>) {
        if !matches!(node.name, Some(Node::Identifier(_))) {
            node.dollar_tkn = self.tk(c(b'$'), b"$");
        }

        self.member_braces(
            &node.name,
            &mut node.open_curly_bracket_tkn,
            &mut node.close_curly_bracket_tkn,
        );

        self.accept(&mut node.name);
    }

    fn expr_yield(&mut self, node: &mut ExprYield<'a>) {
        node.yield_tkn = self.tk(TokenId::T_YIELD, b"yield");
        self.space();

        if node.key.is_some() {
            self.accept(&mut node.key);
            self.space();
            node.double_arrow_tkn = self.tk(TokenId::T_DOUBLE_ARROW, b"=>");
            self.space();
        }

        self.accept(&mut node.val);
    }

    fn expr_yield_from(&mut self, node: &mut ExprYieldFrom<'a>) {
        self.prefix_spaced(
            &mut node.yield_from_tkn,
            TokenId::T_YIELD_FROM,
            b"yield from",
            &mut node.expr,
        );
    }

    fn expr_assign(&mut self, node: &mut ExprAssign<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            c(b'='),
            b"=",
            &mut node.expr,
        );
    }

    fn expr_assign_reference(&mut self, node: &mut ExprAssignReference<'a>) {
        self.accept(&mut node.var);

        self.space();
        node.equal_tkn = self.tk(c(b'='), b"=");
        node.ampersand_tkn = self.tk(c(b'&'), b"&");
        self.space();

        self.accept(&mut node.expr);
    }

    fn expr_assign_bitwise_and(&mut self, node: &mut ExprAssignBitwiseAnd<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_AND_EQUAL,
            b"&=",
            &mut node.expr,
        );
    }

    fn expr_assign_bitwise_or(&mut self, node: &mut ExprAssignBitwiseOr<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_OR_EQUAL,
            b"|=",
            &mut node.expr,
        );
    }

    fn expr_assign_bitwise_xor(&mut self, node: &mut ExprAssignBitwiseXor<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_XOR_EQUAL,
            b"^=",
            &mut node.expr,
        );
    }

    fn expr_assign_coalesce(&mut self, node: &mut ExprAssignCoalesce<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_COALESCE_EQUAL,
            b"??=",
            &mut node.expr,
        );
    }

    fn expr_assign_concat(&mut self, node: &mut ExprAssignConcat<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_CONCAT_EQUAL,
            b".=",
            &mut node.expr,
        );
    }

    fn expr_assign_div(&mut self, node: &mut ExprAssignDiv<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_DIV_EQUAL,
            b"/=",
            &mut node.expr,
        );
    }

    fn expr_assign_minus(&mut self, node: &mut ExprAssignMinus<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_MINUS_EQUAL,
            b"-=",
            &mut node.expr,
        );
    }

    fn expr_assign_mod(&mut self, node: &mut ExprAssignMod<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_MOD_EQUAL,
            b"%=",
            &mut node.expr,
        );
    }

    fn expr_assign_mul(&mut self, node: &mut ExprAssignMul<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_MUL_EQUAL,
            b"*=",
            &mut node.expr,
        );
    }

    fn expr_assign_plus(&mut self, node: &mut ExprAssignPlus<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_PLUS_EQUAL,
            b"+=",
            &mut node.expr,
        );
    }

    fn expr_assign_pow(&mut self, node: &mut ExprAssignPow<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_POW_EQUAL,
            b"**=",
            &mut node.expr,
        );
    }

    fn expr_assign_shift_left(&mut self, node: &mut ExprAssignShiftLeft<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_SL_EQUAL,
            b"<<=",
            &mut node.expr,
        );
    }

    fn expr_assign_shift_right(&mut self, node: &mut ExprAssignShiftRight<'a>) {
        self.infix(
            &mut node.var,
            &mut node.equal_tkn,
            TokenId::T_SR_EQUAL,
            b">>=",
            &mut node.expr,
        );
    }

    fn expr_binary_bitwise_and(&mut self, node: &mut ExprBinaryBitwiseAnd<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'&'),
            b"&",
            &mut node.right,
        );
    }

    fn expr_binary_bitwise_or(&mut self, node: &mut ExprBinaryBitwiseOr<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'|'),
            b"|",
            &mut node.right,
        );
    }

    fn expr_binary_bitwise_xor(&mut self, node: &mut ExprBinaryBitwiseXor<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'^'),
            b"^",
            &mut node.right,
        );
    }

    fn expr_binary_boolean_and(&mut self, node: &mut ExprBinaryBooleanAnd<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_BOOLEAN_AND,
            b"&&",
            &mut node.right,
        );
    }

    fn expr_binary_boolean_or(&mut self, node: &mut ExprBinaryBooleanOr<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_BOOLEAN_OR,
            b"||",
            &mut node.right,
        );
    }

    fn expr_binary_coalesce(&mut self, node: &mut ExprBinaryCoalesce<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_COALESCE,
            b"??",
            &mut node.right,
        );
    }

    fn expr_binary_pipe(&mut self, node: &mut ExprBinaryPipe<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_PIPE,
            b"|>",
            &mut node.right,
        );
    }

    fn expr_binary_concat(&mut self, node: &mut ExprBinaryConcat<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'.'),
            b".",
            &mut node.right,
        );
    }

    fn expr_binary_div(&mut self, node: &mut ExprBinaryDiv<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'/'),
            b"/",
            &mut node.right,
        );
    }

    fn expr_binary_equal(&mut self, node: &mut ExprBinaryEqual<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_IS_EQUAL,
            b"==",
            &mut node.right,
        );
    }

    fn expr_binary_greater(&mut self, node: &mut ExprBinaryGreater<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'>'),
            b">",
            &mut node.right,
        );
    }

    fn expr_binary_greater_or_equal(&mut self, node: &mut ExprBinaryGreaterOrEqual<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_IS_GREATER_OR_EQUAL,
            b">=",
            &mut node.right,
        );
    }

    fn expr_binary_identical(&mut self, node: &mut ExprBinaryIdentical<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_IS_IDENTICAL,
            b"===",
            &mut node.right,
        );
    }

    fn expr_binary_logical_and(&mut self, node: &mut ExprBinaryLogicalAnd<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_LOGICAL_AND,
            b"and",
            &mut node.right,
        );
    }

    fn expr_binary_logical_or(&mut self, node: &mut ExprBinaryLogicalOr<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_LOGICAL_OR,
            b"or",
            &mut node.right,
        );
    }

    fn expr_binary_logical_xor(&mut self, node: &mut ExprBinaryLogicalXor<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_LOGICAL_XOR,
            b"xor",
            &mut node.right,
        );
    }

    fn expr_binary_minus(&mut self, node: &mut ExprBinaryMinus<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'-'),
            b"-",
            &mut node.right,
        );
    }

    fn expr_binary_mod(&mut self, node: &mut ExprBinaryMod<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'%'),
            b"%",
            &mut node.right,
        );
    }

    fn expr_binary_mul(&mut self, node: &mut ExprBinaryMul<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'*'),
            b"*",
            &mut node.right,
        );
    }

    fn expr_binary_not_equal(&mut self, node: &mut ExprBinaryNotEqual<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_IS_NOT_EQUAL,
            b"!=",
            &mut node.right,
        );
    }

    fn expr_binary_not_identical(&mut self, node: &mut ExprBinaryNotIdentical<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_IS_NOT_IDENTICAL,
            b"!==",
            &mut node.right,
        );
    }

    fn expr_binary_plus(&mut self, node: &mut ExprBinaryPlus<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'+'),
            b"+",
            &mut node.right,
        );
    }

    fn expr_binary_pow(&mut self, node: &mut ExprBinaryPow<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_POW,
            b"**",
            &mut node.right,
        );
    }

    fn expr_binary_shift_left(&mut self, node: &mut ExprBinaryShiftLeft<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_SL,
            b"<<",
            &mut node.right,
        );
    }

    fn expr_binary_shift_right(&mut self, node: &mut ExprBinaryShiftRight<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_SR,
            b">>",
            &mut node.right,
        );
    }

    fn expr_binary_smaller(&mut self, node: &mut ExprBinarySmaller<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            c(b'<'),
            b"<",
            &mut node.right,
        );
    }

    fn expr_binary_smaller_or_equal(&mut self, node: &mut ExprBinarySmallerOrEqual<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_IS_SMALLER_OR_EQUAL,
            b"<=",
            &mut node.right,
        );
    }

    fn expr_binary_spaceship(&mut self, node: &mut ExprBinarySpaceship<'a>) {
        self.infix(
            &mut node.left,
            &mut node.op_tkn,
            TokenId::T_SPACESHIP,
            b"<=>",
            &mut node.right,
        );
    }

    fn expr_cast_array(&mut self, node: &mut ExprCastArray<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_ARRAY_CAST,
            b"(array)",
            &mut node.expr,
        );
    }

    fn expr_cast_bool(&mut self, node: &mut ExprCastBool<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_BOOL_CAST,
            b"(bool)",
            &mut node.expr,
        );
    }

    fn expr_cast_double(&mut self, node: &mut ExprCastDouble<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_DOUBLE_CAST,
            b"(float)",
            &mut node.expr,
        );
    }

    fn expr_cast_int(&mut self, node: &mut ExprCastInt<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_INT_CAST,
            b"(int)",
            &mut node.expr,
        );
    }

    fn expr_cast_object(&mut self, node: &mut ExprCastObject<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_OBJECT_CAST,
            b"(object)",
            &mut node.expr,
        );
    }

    fn expr_cast_string(&mut self, node: &mut ExprCastString<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_STRING_CAST,
            b"(string)",
            &mut node.expr,
        );
    }

    fn expr_cast_unset(&mut self, node: &mut ExprCastUnset<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_UNSET_CAST,
            b"(unset)",
            &mut node.expr,
        );
    }

    fn expr_cast_void(&mut self, node: &mut ExprCastVoid<'a>) {
        self.prefix(
            &mut node.cast_tkn,
            TokenId::T_VOID_CAST,
            b"(void)",
            &mut node.expr,
        );
    }

    fn scalar_dnumber(&mut self, node: &mut ScalarDnumber<'a>) {
        self.value_token(&mut node.number_tkn, &node.value);
    }

    fn scalar_encapsed(&mut self, node: &mut ScalarEncapsed<'a>) {
        node.open_quote_tkn = self.tk(c(b'"'), b"\"");
        self.accept_each(&mut node.parts);
        node.close_quote_tkn = self.tk(c(b'"'), b"\"");
    }

    fn scalar_encapsed_string_part(&mut self, node: &mut ScalarEncapsedStringPart<'a>) {
        self.value_token(&mut node.encapsed_str_tkn, &node.value);
    }

    fn scalar_encapsed_string_var(&mut self, node: &mut ScalarEncapsedStringVar<'a>) {
        node.dollar_open_curly_bracket_tkn = self.tk(TokenId::T_DOLLAR_OPEN_CURLY_BRACES, b"${");
        self.accept(&mut node.name);
        node.open_square_bracket_tkn = None;
        node.close_square_bracket_tkn = None;
        if node.dim.is_some() {
            node.open_square_bracket_tkn = self.tk(c(b'['), b"[");
            self.accept(&mut node.dim);
            node.close_square_bracket_tkn = self.tk(c(b']'), b"]");
        }
        node.close_curly_bracket_tkn = self.tk(c(b'}'), b"}");
    }

    fn scalar_encapsed_string_brackets(&mut self, node: &mut ScalarEncapsedStringBrackets<'a>) {
        self.prefix(
            &mut node.open_curly_bracket_tkn,
            c(b'{'),
            b"{",
            &mut node.var,
        );
        node.close_curly_bracket_tkn = self.tk(c(b'}'), b"}");
    }

    /// Keeps the label a heredoc was written with, and whether it is a nowdoc,
    /// whose body is not interpolated; a label the body holds at the start of
    /// a line would end it there.
    fn scalar_heredoc(&mut self, node: &mut ScalarHeredoc<'a>) {
        let (label, nowdoc) = heredoc_label(node.open_heredoc_tkn);
        let label = free_label(label, &node.parts);
        let mut open = Vec::with_capacity(label.len() + 6);
        open.extend_from_slice(b"<<<");
        if nowdoc {
            open.push(b'\'');
            open.extend_from_slice(&label);
            open.push(b'\'');
        } else {
            open.extend_from_slice(&label);
        }
        open.push(b'\n');
        node.open_heredoc_tkn = self.new_token(
            TokenId::T_START_HEREDOC,
            Some(self.arena.alloc_slice_copy(&open)),
        );
        self.accept_each(&mut node.parts);
        node.close_heredoc_tkn = self.new_token(
            TokenId::T_END_HEREDOC,
            Some(self.arena.alloc_slice_copy(&label)),
        );
        self.heredoc_closed = true;
    }

    fn scalar_lnumber(&mut self, node: &mut ScalarLnumber<'a>) {
        self.value_token(&mut node.number_tkn, &node.value);
    }

    fn scalar_magic_constant(&mut self, node: &mut ScalarMagicConstant<'a>) {
        self.value_token(&mut node.magic_const_tkn, &node.value);
    }

    fn scalar_string(&mut self, node: &mut ScalarString<'a>) {
        self.value_token(&mut node.string_tkn, &node.value);
    }

    fn name_name(&mut self, node: &mut Name<'a>) {
        self.name_parts(&mut node.parts);
    }

    fn name_fully_qualified(&mut self, node: &mut NameFullyQualified<'a>) {
        node.ns_separator_tkn = self.tk(TokenId::T_NS_SEPARATOR, b"\\");
        self.name_parts(&mut node.parts);
    }

    fn name_relative(&mut self, node: &mut NameRelative<'a>) {
        node.ns_tkn = self.tk(TokenId::T_NAMESPACE, b"namespace");
        node.ns_separator_tkn = self.tk(TokenId::T_NS_SEPARATOR, b"\\");
        self.name_parts(&mut node.parts);
    }

    fn name_name_part(&mut self, node: &mut NamePart<'a>) {
        self.value_token(&mut node.string_tkn, &node.value);
    }
}
