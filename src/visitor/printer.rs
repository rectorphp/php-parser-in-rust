//! Writes a tree back as PHP source, byte-identical to the Go printer.

use std::io::{self, Write};

use crate::ast::Node;
use crate::token::Token;

/// Whether the output is in inline HTML or inside PHP code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PrinterState {
    #[default]
    Html,
    Php,
}

/// Prints nodes into a writer. Missing tokens are printed with their default text.
pub struct Printer<W: Write> {
    out: W,
    state: PrinterState,
    /// Whether anything was written yet (Go: `last != nil`).
    has_last: bool,
    /// Last byte of the last written chunk.
    last_byte: u8,
    /// Whether the last written chunk ends with `?>` or `?>\n`.
    last_closes_php: bool,
    error: Option<io::Error>,
}

type Nodes<'a> = Option<Vec<Node<'a>>>;
type Tokens<'a> = Option<Vec<Token<'a>>>;

fn is_valid_var_name(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80
}

fn if_node(node: &Option<Node<'_>>, value: &'static [u8]) -> Option<&'static [u8]> {
    node.as_ref().map(|_| value)
}

fn if_list(nodes: &Nodes<'_>, value: &'static [u8]) -> Option<&'static [u8]> {
    nodes.as_ref().map(|_| value)
}

fn if_not_list(nodes: &Nodes<'_>, value: &'static [u8]) -> Option<&'static [u8]> {
    if nodes.is_some() { None } else { Some(value) }
}

fn if_tok(token: &Option<Token<'_>>, value: &'static [u8]) -> Option<&'static [u8]> {
    token.as_ref().map(|_| value)
}

fn if_not_tok(token: &Option<Token<'_>>, value: Option<&'static [u8]>) -> Option<&'static [u8]> {
    if token.is_some() { None } else { value }
}

impl<W: Write> Printer<W> {
    pub fn new(out: W) -> Self {
        Printer {
            out,
            state: PrinterState::Html,
            has_last: false,
            last_byte: 0,
            last_closes_php: false,
            error: None,
        }
    }

    pub fn with_state(mut self, state: PrinterState) -> Self {
        self.state = state;
        self
    }

    /// Print `node`; returns the first write error, if any.
    pub fn print(&mut self, node: &Node<'_>) -> io::Result<()> {
        self.print_node(node);
        match self.error.take() {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    /// The underlying writer.
    pub fn into_inner(self) -> W {
        self.out
    }

    fn emit(&mut self, content: &[u8]) {
        if self.error.is_none()
            && let Err(error) = self.out.write_all(content)
        {
            self.error = Some(error);
        }
    }

    fn set_last(&mut self, content: &[u8]) {
        self.has_last = true;
        self.last_byte = content[content.len() - 1];
        self.last_closes_php = content.ends_with(b"?>") || content.ends_with(b"?>\n");
    }

    fn write(&mut self, content: &[u8]) {
        if content.is_empty() {
            return;
        }

        if self.state == PrinterState::Html {
            // A shebang line can only open the very first line of a file; it is
            // written as is and the printer stays in HTML until the open tag.
            if !self.has_last && content.starts_with(b"#!") {
                self.set_last(content);
                self.emit(content);
                return;
            }

            if !content.starts_with(b"<?") {
                self.emit(b"<?php ");
            }
            self.state = PrinterState::Php;
        }

        if self.has_last && is_valid_var_name(self.last_byte) && is_valid_var_name(content[0]) {
            self.emit(b" ");
        }

        self.set_last(content);
        self.emit(content);
    }

    fn node(&mut self, node: &Option<Node<'_>>) {
        if let Some(node) = node {
            self.print_node(node);
        }
    }

    fn list(&mut self, nodes: &Nodes<'_>) {
        for node in nodes.iter().flatten() {
            self.print_node(node);
        }
    }

    fn sep_list(&mut self, nodes: &Nodes<'_>, separators: &Tokens<'_>, default: &[u8]) {
        let Some(nodes) = nodes else { return };
        let separators = separators.as_deref().unwrap_or(&[]);
        for (k, node) in nodes.iter().enumerate() {
            self.print_node(node);
            if let Some(separator) = separators.get(k) {
                self.print_token(separator);
            } else if k + 1 < nodes.len() {
                self.write(default);
            }
        }
    }

    fn print_token(&mut self, token: &Token<'_>) {
        for free_floating in token.free_floating.iter().flatten() {
            self.write(free_floating.bytes());
        }
        self.write(token.bytes());
    }

    /// Token, or `default` when it is missing.
    fn to(&mut self, token: &Option<Token<'_>>, default: Option<&[u8]>) {
        match token {
            Some(token) => self.print_token(token),
            None => {
                if let Some(default) = default {
                    self.write(default);
                }
            }
        }
    }

    fn t(&mut self, token: &Option<Token<'_>>, default: &[u8]) {
        self.to(token, Some(default));
    }

    fn t0(&mut self, token: &Option<Token<'_>>) {
        self.to(token, None);
    }

    /// Statement of an alternative-syntax block: a statement list prints
    /// without default braces when the colon token is set.
    fn alt_stmt(&mut self, stmt: &Option<Node<'_>>, colon: &Option<Token<'_>>) {
        if colon.is_some()
            && let Some(Node::StmtStmtList(list)) = stmt
        {
            self.t0(&list.open_curly_bracket_tkn);
            self.list(&list.stmts);
            self.t0(&list.close_curly_bracket_tkn);
            return;
        }
        self.node(stmt);
    }

    fn prefix(&mut self, token: &Option<Token<'_>>, default: &[u8], expr: &Option<Node<'_>>) {
        self.t(token, default);
        self.node(expr);
    }

    fn infix(
        &mut self,
        left: &Option<Node<'_>>,
        token: &Option<Token<'_>>,
        default: &[u8],
        right: &Option<Node<'_>>,
    ) {
        self.node(left);
        self.t(token, default);
        self.node(right);
    }

    fn print_node(&mut self, node: &Node<'_>) {
        match node {
            Node::Root(n) => {
                self.list(&n.stmts);
                self.t0(&n.end_tkn);
            }
            Node::Nullable(n) => self.prefix(&n.question_tkn, b"?", &n.expr),
            Node::Union(n) => self.sep_list(&n.types, &n.separator_tkns, b"|"),
            Node::Intersection(n) => {
                self.t0(&n.open_parenthesis_tkn);
                self.sep_list(&n.types, &n.separator_tkns, b"&");
                self.t0(&n.close_parenthesis_tkn);
            }
            Node::Parameter(n) => {
                self.list(&n.attr_groups);
                self.list(&n.modifiers);
                self.node(&n.r#type);
                self.t0(&n.ampersand_tkn);
                self.t0(&n.variadic_tkn);
                self.node(&n.var);
                self.to(&n.equal_tkn, if_node(&n.default_value, b"="));
                self.node(&n.default_value);
                self.to(&n.open_curly_bracket_tkn, if_list(&n.hooks, b"{"));
                self.list(&n.hooks);
                self.to(&n.close_curly_bracket_tkn, if_list(&n.hooks, b"}"));
            }
            Node::PropertyHook(n) => {
                self.list(&n.attr_groups);
                self.list(&n.modifiers);
                self.t0(&n.ampersand_tkn);
                self.node(&n.name);
                self.to(&n.open_parenthesis_tkn, if_list(&n.params, b"("));
                self.sep_list(&n.params, &n.separator_tkns, b",");
                self.to(&n.close_parenthesis_tkn, if_list(&n.params, b")"));
                self.to(&n.double_arrow_tkn, if_node(&n.expr, b"=>"));
                self.node(&n.expr);
                self.node(&n.stmt);
                if n.stmt.is_none() {
                    self.t(&n.semi_colon_tkn, b";");
                }
            }
            Node::Identifier(n) => self.to(&n.identifier_tkn, n.value.as_deref()),
            Node::Argument(n) => {
                self.node(&n.name);
                self.to(&n.colon_tkn, if_node(&n.name, b":"));
                self.t0(&n.variadic_tkn);
                self.t0(&n.placeholder_tkn);
                self.t0(&n.ampersand_tkn);
                self.node(&n.expr);
            }
            Node::Attribute(n) => {
                self.node(&n.name);
                self.to(&n.open_parenthesis_tkn, if_list(&n.args, b"("));
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.to(&n.close_parenthesis_tkn, if_list(&n.args, b")"));
            }
            Node::AttributeGroup(n) => {
                self.t(&n.open_attribute_tkn, b"#[");
                self.sep_list(&n.attrs, &n.separator_tkns, b",");
                self.t(&n.close_attribute_tkn, b"]");
            }
            Node::StmtBreak(n) => {
                self.prefix(&n.break_tkn, b"break", &n.expr);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtCase(n) => {
                self.prefix(&n.case_tkn, b"case", &n.cond);
                self.t(&n.case_separator_tkn, b":");
                self.list(&n.stmts);
            }
            Node::StmtCatch(n) => {
                self.t(&n.catch_tkn, b"catch");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.types, &n.separator_tkns, b"|");
                self.node(&n.var);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtClass(n) => {
                self.list(&n.attr_groups);
                self.list(&n.modifiers);
                self.t(&n.class_tkn, b"class");
                self.node(&n.name);
                self.to(&n.open_parenthesis_tkn, if_list(&n.args, b"("));
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.to(&n.close_parenthesis_tkn, if_list(&n.args, b")"));
                self.to(&n.extends_tkn, if_node(&n.extends, b"extends"));
                self.node(&n.extends);
                self.to(&n.implements_tkn, if_list(&n.implements, b"implements"));
                self.sep_list(&n.implements, &n.implements_separator_tkns, b",");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtClassConstList(n) => {
                self.list(&n.attr_groups);
                self.list(&n.modifiers);
                self.t(&n.const_tkn, b"const");
                self.node(&n.r#type);
                self.sep_list(&n.consts, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtClassMethod(n) => {
                self.list(&n.attr_groups);
                self.list(&n.modifiers);
                self.t(&n.function_tkn, b"function");
                self.t0(&n.ampersand_tkn);
                self.node(&n.name);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.params, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.to(&n.colon_tkn, if_node(&n.return_type, b":"));
                self.node(&n.return_type);
                self.node(&n.stmt);
            }
            Node::StmtConstList(n) => {
                self.t(&n.const_tkn, b"const");
                self.sep_list(&n.consts, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtConstant(n) => self.infix(&n.name, &n.equal_tkn, b"=", &n.expr),
            Node::StmtContinue(n) => {
                self.prefix(&n.continue_tkn, b"continue", &n.expr);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtDeclare(n) => {
                self.t(&n.declare_tkn, b"declare");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.consts, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
                self.to(&n.end_declare_tkn, if_tok(&n.colon_tkn, b"enddeclare"));
                self.to(&n.semi_colon_tkn, if_tok(&n.colon_tkn, b";"));
            }
            Node::StmtDefault(n) => {
                self.t(&n.default_tkn, b"default");
                self.t(&n.case_separator_tkn, b":");
                self.list(&n.stmts);
            }
            Node::StmtDo(n) => {
                self.prefix(&n.do_tkn, b"do", &n.stmt);
                self.t(&n.while_tkn, b"while");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.cond);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtEcho(n) => {
                self.t(&n.echo_tkn, b"echo");
                self.sep_list(&n.exprs, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtElse(n) => {
                self.t(&n.else_tkn, b"else");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
            }
            Node::StmtElseIf(n) => {
                self.t(&n.else_if_tkn, b"elseif");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.cond);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
            }
            Node::StmtExpression(n) => {
                self.node(&n.expr);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtFinally(n) => {
                self.t(&n.finally_tkn, b"finally");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtFor(n) => {
                self.t(&n.for_tkn, b"for");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.init, &n.init_separator_tkns, b",");
                self.t(&n.init_semi_colon_tkn, b";");
                self.sep_list(&n.cond, &n.cond_separator_tkns, b",");
                self.t(&n.cond_semi_colon_tkn, b";");
                self.sep_list(&n.r#loop, &n.loop_separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
                self.to(&n.end_for_tkn, if_tok(&n.colon_tkn, b"endfor"));
                self.to(&n.semi_colon_tkn, if_tok(&n.colon_tkn, b";"));
            }
            Node::StmtForeach(n) => {
                self.t(&n.foreach_tkn, b"foreach");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.expr);
                self.t(&n.as_tkn, b"as");
                self.node(&n.key);
                self.to(&n.double_arrow_tkn, if_node(&n.key, b"=>"));
                self.t0(&n.ampersand_tkn);
                self.node(&n.var);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
                self.to(&n.end_foreach_tkn, if_tok(&n.colon_tkn, b"endforeach"));
                self.to(&n.semi_colon_tkn, if_tok(&n.colon_tkn, b";"));
            }
            Node::StmtFunction(n) => {
                self.list(&n.attr_groups);
                self.t(&n.function_tkn, b"function");
                self.t0(&n.ampersand_tkn);
                self.node(&n.name);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.params, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.to(&n.colon_tkn, if_node(&n.return_type, b":"));
                self.node(&n.return_type);
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtGlobal(n) => {
                self.t(&n.global_tkn, b"global");
                self.sep_list(&n.vars, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtGoto(n) => {
                self.prefix(&n.goto_tkn, b"goto", &n.label);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtHaltCompiler(n) => {
                self.t(&n.halt_compiler_tkn, b"__halt_compiler");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.t(&n.close_parenthesis_tkn, b")");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtIf(n) => {
                self.t(&n.if_tkn, b"if");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.cond);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
                self.list(&n.else_if);
                self.node(&n.r#else);
                self.to(&n.end_if_tkn, if_tok(&n.colon_tkn, b"endif"));
                self.to(&n.semi_colon_tkn, if_tok(&n.colon_tkn, b";"));
            }
            Node::StmtInlineHtml(n) => {
                // Only open PHP code needs closing: not the start of a file, nor HTML.
                if self.state == PrinterState::Php && self.has_last && !self.last_closes_php {
                    self.write(b"?>");
                }
                // The HTML itself is written as is, without an open tag.
                self.state = PrinterState::Php;
                self.to(&n.inline_html_tkn, n.value.as_deref());
                self.state = PrinterState::Html;
            }
            Node::StmtEnum(n) => {
                self.list(&n.attr_groups);
                self.t(&n.enum_tkn, b"enum");
                self.node(&n.name);
                self.to(&n.colon_tkn, if_node(&n.r#type, b":"));
                self.node(&n.r#type);
                self.to(&n.implements_tkn, if_list(&n.implements, b"implements"));
                self.sep_list(&n.implements, &n.implements_separator_tkns, b",");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtEnumCase(n) => {
                self.list(&n.attr_groups);
                self.prefix(&n.case_tkn, b"case", &n.name);
                self.to(&n.equal_tkn, if_node(&n.expr, b"="));
                self.node(&n.expr);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtInterface(n) => {
                self.list(&n.attr_groups);
                self.prefix(&n.interface_tkn, b"interface", &n.name);
                self.to(&n.extends_tkn, if_list(&n.extends, b"extends"));
                self.sep_list(&n.extends, &n.extends_separator_tkns, b",");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtLabel(n) => {
                self.node(&n.name);
                self.t(&n.colon_tkn, b":");
            }
            Node::StmtNamespace(n) => {
                self.prefix(&n.ns_tkn, b"namespace", &n.name);
                self.to(&n.open_curly_bracket_tkn, if_list(&n.stmts, b"{"));
                self.list(&n.stmts);
                self.to(&n.close_curly_bracket_tkn, if_list(&n.stmts, b"}"));
                self.to(&n.semi_colon_tkn, if_not_list(&n.stmts, b";"));
            }
            Node::StmtNop(n) => self.t(&n.semi_colon_tkn, b";"),
            Node::StmtProperty(n) => {
                self.node(&n.var);
                self.to(&n.equal_tkn, if_node(&n.expr, b"="));
                self.node(&n.expr);
            }
            Node::StmtPropertyList(n) => {
                self.list(&n.attr_groups);
                self.list(&n.modifiers);
                self.node(&n.r#type);
                self.sep_list(&n.props, &n.separator_tkns, b",");
                self.to(&n.open_curly_bracket_tkn, if_list(&n.hooks, b"{"));
                self.list(&n.hooks);
                self.to(&n.close_curly_bracket_tkn, if_list(&n.hooks, b"}"));
                self.to(&n.semi_colon_tkn, if_not_list(&n.hooks, b";"));
            }
            Node::StmtReturn(n) => {
                self.prefix(&n.return_tkn, b"return", &n.expr);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtStatic(n) => {
                self.t(&n.static_tkn, b"static");
                self.sep_list(&n.vars, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtStaticVar(n) => {
                self.node(&n.var);
                self.to(&n.equal_tkn, if_node(&n.expr, b"="));
                self.node(&n.expr);
            }
            Node::StmtStmtList(n) => {
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtSwitch(n) => {
                self.t(&n.switch_tkn, b"switch");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.cond);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.to(
                    &n.open_curly_bracket_tkn,
                    if_not_tok(&n.colon_tkn, Some(b"{")),
                );
                self.t0(&n.case_separator_tkn);
                self.list(&n.cases);
                self.to(
                    &n.close_curly_bracket_tkn,
                    if_not_tok(&n.colon_tkn, Some(b"}")),
                );
                self.to(&n.end_switch_tkn, if_tok(&n.colon_tkn, b"endswitch"));
                self.to(&n.semi_colon_tkn, if_tok(&n.colon_tkn, b";"));
            }
            Node::StmtThrow(n) => {
                self.prefix(&n.throw_tkn, b"throw", &n.expr);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtTrait(n) => {
                self.list(&n.attr_groups);
                self.prefix(&n.trait_tkn, b"trait", &n.name);
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::StmtTraitUse(n) => {
                self.t(&n.use_tkn, b"use");
                self.sep_list(&n.traits, &n.separator_tkns, b",");
                self.to(&n.open_curly_bracket_tkn, if_list(&n.adaptations, b"{"));
                self.list(&n.adaptations);
                self.to(&n.close_curly_bracket_tkn, if_list(&n.adaptations, b"}"));
                let semi_colon =
                    if_not_tok(&n.open_curly_bracket_tkn, if_not_list(&n.adaptations, b";"));
                self.to(&n.semi_colon_tkn, semi_colon);
            }
            Node::StmtTraitUseAlias(n) => {
                self.node(&n.r#trait);
                self.to(&n.double_colon_tkn, if_node(&n.r#trait, b"::"));
                self.node(&n.method);
                self.t(&n.as_tkn, b"as");
                self.node(&n.modifier);
                self.node(&n.alias);
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtTraitUsePrecedence(n) => {
                self.node(&n.r#trait);
                self.to(&n.double_colon_tkn, if_node(&n.r#trait, b"::"));
                self.node(&n.method);
                self.t(&n.insteadof_tkn, b"insteadof");
                self.sep_list(&n.insteadof, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtTry(n) => {
                self.t(&n.try_tkn, b"try");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
                self.list(&n.catches);
                self.node(&n.finally);
            }
            Node::StmtUnset(n) => {
                self.t(&n.unset_tkn, b"unset");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.vars, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtUseList(n) => {
                self.prefix(&n.use_tkn, b"use", &n.r#type);
                self.sep_list(&n.uses, &n.separator_tkns, b",");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtGroupUseList(n) => {
                self.prefix(&n.use_tkn, b"use", &n.r#type);
                self.t0(&n.leading_ns_separator_tkn);
                self.node(&n.prefix);
                self.t(&n.ns_separator_tkn, b"\\");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.sep_list(&n.uses, &n.separator_tkns, b",");
                self.t(&n.close_curly_bracket_tkn, b"}");
                self.t(&n.semi_colon_tkn, b";");
            }
            Node::StmtUse(n) => {
                self.node(&n.r#type);
                self.t0(&n.ns_separator_tkn);
                self.node(&n.r#use);
                self.to(&n.as_tkn, if_node(&n.alias, b"as"));
                self.node(&n.alias);
            }
            Node::StmtWhile(n) => {
                self.t(&n.while_tkn, b"while");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.cond);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t0(&n.colon_tkn);
                self.alt_stmt(&n.stmt, &n.colon_tkn);
                self.to(&n.end_while_tkn, if_tok(&n.colon_tkn, b"endwhile"));
                self.to(&n.semi_colon_tkn, if_tok(&n.colon_tkn, b";"));
            }
            Node::ExprArray(n) => {
                let long = n.array_tkn.is_some();
                self.t0(&n.array_tkn);
                self.t(&n.open_bracket_tkn, if long { b"(" } else { b"[" });
                self.sep_list(&n.items, &n.separator_tkns, b",");
                self.t(&n.close_bracket_tkn, if long { b")" } else { b"]" });
            }
            Node::ExprArrayDimFetch(n) => {
                self.node(&n.var);
                self.t(&n.open_bracket_tkn, b"[");
                self.node(&n.dim);
                self.t(&n.close_bracket_tkn, b"]");
            }
            Node::ExprArrayItem(n) => {
                self.t0(&n.ellipsis_tkn);
                self.node(&n.key);
                self.to(&n.double_arrow_tkn, if_node(&n.key, b"=>"));
                self.t0(&n.ampersand_tkn);
                self.node(&n.val);
            }
            Node::ExprArrowFunction(n) => {
                self.list(&n.attr_groups);
                self.t0(&n.static_tkn);
                self.t(&n.fn_tkn, b"fn");
                self.t0(&n.ampersand_tkn);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.params, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.to(&n.colon_tkn, if_node(&n.return_type, b":"));
                self.node(&n.return_type);
                self.t(&n.double_arrow_tkn, b"=>");
                self.node(&n.expr);
            }
            Node::ExprBitwiseNot(n) => self.prefix(&n.tilda_tkn, b"~", &n.expr),
            Node::ExprBooleanNot(n) => self.prefix(&n.exclamation_tkn, b"!", &n.expr),
            Node::ExprBrackets(n) => {
                self.t0(&n.open_parenthesis_tkn);
                self.node(&n.expr);
                self.t0(&n.close_parenthesis_tkn);
            }
            Node::ExprClassConstFetch(n) => {
                self.node(&n.class);
                self.t(&n.double_colon_tkn, b"::");
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.r#const);
                self.t0(&n.close_curly_bracket_tkn);
            }
            Node::ExprClone(n) => self.prefix(&n.clone_tkn, b"clone", &n.expr),
            Node::ExprThrow(n) => self.prefix(&n.throw_tkn, b"throw", &n.expr),
            Node::ExprClosure(n) => {
                self.list(&n.attr_groups);
                self.t0(&n.static_tkn);
                self.t(&n.function_tkn, b"function");
                self.t0(&n.ampersand_tkn);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.params, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
                self.to(&n.use_tkn, if_list(&n.uses, b"use"));
                self.to(&n.use_open_parenthesis_tkn, if_list(&n.uses, b"("));
                self.sep_list(&n.uses, &n.use_separator_tkns, b",");
                self.to(&n.use_close_parenthesis_tkn, if_list(&n.uses, b")"));
                self.to(&n.colon_tkn, if_node(&n.return_type, b":"));
                self.node(&n.return_type);
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.list(&n.stmts);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::ExprClosureUse(n) => {
                self.t0(&n.ampersand_tkn);
                self.node(&n.var);
            }
            Node::ExprConstFetch(n) => self.node(&n.r#const),
            Node::ExprEmpty(n) => {
                self.t(&n.empty_tkn, b"empty");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.expr);
                self.t(&n.close_parenthesis_tkn, b")");
            }
            Node::ExprErrorSuppress(n) => self.prefix(&n.at_tkn, b"@", &n.expr),
            Node::ExprEval(n) => {
                self.t(&n.eval_tkn, b"eval");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.expr);
                self.t(&n.close_parenthesis_tkn, b")");
            }
            Node::ExprExit(n) => {
                self.t(&n.exit_tkn, b"exit");
                self.t0(&n.open_parenthesis_tkn);
                self.node(&n.expr);
                self.to(
                    &n.close_parenthesis_tkn,
                    if_tok(&n.open_parenthesis_tkn, b")"),
                );
            }
            Node::ExprFunctionCall(n) => {
                self.node(&n.function);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
            }
            Node::ExprInclude(n) => self.prefix(&n.include_tkn, b"include", &n.expr),
            Node::ExprIncludeOnce(n) => self.prefix(&n.include_once_tkn, b"include_once", &n.expr),
            Node::ExprInstanceOf(n) => {
                self.infix(&n.expr, &n.instance_of_tkn, b"instanceof", &n.class)
            }
            Node::ExprIsset(n) => {
                self.t(&n.isset_tkn, b"isset");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.vars, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
            }
            Node::ExprList(n) => {
                self.to(&n.list_tkn, if_not_tok(&n.open_bracket_tkn, Some(b"list")));
                self.t(&n.open_bracket_tkn, b"(");
                self.sep_list(&n.items, &n.separator_tkns, b",");
                self.t(&n.close_bracket_tkn, b")");
            }
            Node::ExprMethodCall(n) => {
                self.node(&n.var);
                self.t(&n.object_operator_tkn, b"->");
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.method);
                self.t0(&n.close_curly_bracket_tkn);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
            }
            Node::ExprNullsafeMethodCall(n) => {
                self.node(&n.var);
                self.t(&n.object_operator_tkn, b"?->");
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.method);
                self.t0(&n.close_curly_bracket_tkn);
                self.t(&n.open_parenthesis_tkn, b"(");
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.t(&n.close_parenthesis_tkn, b")");
            }
            Node::ExprNullsafePropertyFetch(n) => {
                self.node(&n.var);
                self.t(&n.object_operator_tkn, b"?->");
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.prop);
                self.t0(&n.close_curly_bracket_tkn);
            }
            Node::ExprNew(n) => {
                self.prefix(&n.new_tkn, b"new", &n.class);
                self.to(&n.open_parenthesis_tkn, if_list(&n.args, b"("));
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.to(&n.close_parenthesis_tkn, if_list(&n.args, b")"));
            }
            Node::ExprPostDec(n) => {
                self.node(&n.var);
                self.t(&n.dec_tkn, b"--");
            }
            Node::ExprPostInc(n) => {
                self.node(&n.var);
                self.t(&n.inc_tkn, b"++");
            }
            Node::ExprPreDec(n) => self.prefix(&n.dec_tkn, b"--", &n.var),
            Node::ExprPreInc(n) => self.prefix(&n.inc_tkn, b"++", &n.var),
            Node::ExprPrint(n) => self.prefix(&n.print_tkn, b"print", &n.expr),
            Node::ExprPropertyFetch(n) => {
                self.node(&n.var);
                self.t(&n.object_operator_tkn, b"->");
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.prop);
                self.t0(&n.close_curly_bracket_tkn);
            }
            Node::ExprRequire(n) => self.prefix(&n.require_tkn, b"require", &n.expr),
            Node::ExprRequireOnce(n) => self.prefix(&n.require_once_tkn, b"require_once", &n.expr),
            Node::ExprShellExec(n) => {
                self.t(&n.open_backtick_tkn, b"`");
                self.list(&n.parts);
                self.t(&n.close_backtick_tkn, b"`");
            }
            Node::ExprStaticCall(n) => {
                self.node(&n.class);
                self.t(&n.double_colon_tkn, b"::");
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.call);
                self.t0(&n.close_curly_bracket_tkn);
                self.to(&n.open_parenthesis_tkn, if_list(&n.args, b"("));
                self.sep_list(&n.args, &n.separator_tkns, b",");
                self.to(&n.close_parenthesis_tkn, if_list(&n.args, b")"));
            }
            Node::ExprStaticPropertyFetch(n) => {
                self.infix(&n.class, &n.double_colon_tkn, b"::", &n.prop)
            }
            Node::ExprTernary(n) => {
                self.infix(&n.cond, &n.question_tkn, b"?", &n.if_true);
                self.t(&n.colon_tkn, b":");
                self.node(&n.if_false);
            }
            Node::ExprMatch(n) => {
                self.t(&n.match_tkn, b"match");
                self.t(&n.open_parenthesis_tkn, b"(");
                self.node(&n.expr);
                self.t(&n.close_parenthesis_tkn, b")");
                self.t(&n.open_curly_bracket_tkn, b"{");
                self.sep_list(&n.arms, &n.separator_tkns, b",");
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::MatchArm(n) => {
                self.to(&n.default_tkn, if_not_list(&n.exprs, b"default"));
                self.sep_list(&n.exprs, &n.separator_tkns, b",");
                self.t(&n.double_arrow_tkn, b"=>");
                self.node(&n.return_expr);
            }
            Node::ExprUnaryMinus(n) => self.prefix(&n.minus_tkn, b"-", &n.expr),
            Node::ExprUnaryPlus(n) => self.prefix(&n.plus_tkn, b"+", &n.expr),
            Node::ExprVariable(n) => {
                self.t0(&n.dollar_tkn);
                self.t0(&n.open_curly_bracket_tkn);
                self.node(&n.name);
                self.t0(&n.close_curly_bracket_tkn);
            }
            Node::ExprYield(n) => {
                self.prefix(&n.yield_tkn, b"yield", &n.key);
                self.to(&n.double_arrow_tkn, if_node(&n.key, b"=>"));
                self.node(&n.val);
            }
            Node::ExprYieldFrom(n) => self.prefix(&n.yield_from_tkn, b"yield from", &n.expr),
            Node::ExprAssign(n) => self.infix(&n.var, &n.equal_tkn, b"=", &n.expr),
            Node::ExprAssignReference(n) => {
                self.node(&n.var);
                self.t(&n.equal_tkn, b"=");
                self.t(&n.ampersand_tkn, b"&");
                self.node(&n.expr);
            }
            Node::ExprAssignBitwiseAnd(n) => self.infix(&n.var, &n.equal_tkn, b"&=", &n.expr),
            Node::ExprAssignBitwiseOr(n) => self.infix(&n.var, &n.equal_tkn, b"|=", &n.expr),
            Node::ExprAssignBitwiseXor(n) => self.infix(&n.var, &n.equal_tkn, b"^=", &n.expr),
            Node::ExprAssignCoalesce(n) => self.infix(&n.var, &n.equal_tkn, b"??=", &n.expr),
            Node::ExprAssignConcat(n) => self.infix(&n.var, &n.equal_tkn, b".=", &n.expr),
            Node::ExprAssignDiv(n) => self.infix(&n.var, &n.equal_tkn, b"/=", &n.expr),
            Node::ExprAssignMinus(n) => self.infix(&n.var, &n.equal_tkn, b"-=", &n.expr),
            Node::ExprAssignMod(n) => self.infix(&n.var, &n.equal_tkn, b"%=", &n.expr),
            Node::ExprAssignMul(n) => self.infix(&n.var, &n.equal_tkn, b"*=", &n.expr),
            Node::ExprAssignPlus(n) => self.infix(&n.var, &n.equal_tkn, b"+=", &n.expr),
            Node::ExprAssignPow(n) => self.infix(&n.var, &n.equal_tkn, b"**=", &n.expr),
            Node::ExprAssignShiftLeft(n) => self.infix(&n.var, &n.equal_tkn, b"<<=", &n.expr),
            Node::ExprAssignShiftRight(n) => self.infix(&n.var, &n.equal_tkn, b">>=", &n.expr),
            Node::ExprBinaryBitwiseAnd(n) => self.infix(&n.left, &n.op_tkn, b"&", &n.right),
            Node::ExprBinaryBitwiseOr(n) => self.infix(&n.left, &n.op_tkn, b"|", &n.right),
            Node::ExprBinaryBitwiseXor(n) => self.infix(&n.left, &n.op_tkn, b"^", &n.right),
            Node::ExprBinaryBooleanAnd(n) => self.infix(&n.left, &n.op_tkn, b"&&", &n.right),
            Node::ExprBinaryBooleanOr(n) => self.infix(&n.left, &n.op_tkn, b"||", &n.right),
            Node::ExprBinaryCoalesce(n) => self.infix(&n.left, &n.op_tkn, b"??", &n.right),
            Node::ExprBinaryPipe(n) => self.infix(&n.left, &n.op_tkn, b"|>", &n.right),
            Node::ExprBinaryConcat(n) => self.infix(&n.left, &n.op_tkn, b".", &n.right),
            Node::ExprBinaryDiv(n) => self.infix(&n.left, &n.op_tkn, b"/", &n.right),
            Node::ExprBinaryEqual(n) => self.infix(&n.left, &n.op_tkn, b"==", &n.right),
            Node::ExprBinaryGreater(n) => self.infix(&n.left, &n.op_tkn, b">", &n.right),
            Node::ExprBinaryGreaterOrEqual(n) => self.infix(&n.left, &n.op_tkn, b">=", &n.right),
            Node::ExprBinaryIdentical(n) => self.infix(&n.left, &n.op_tkn, b"===", &n.right),
            Node::ExprBinaryLogicalAnd(n) => self.infix(&n.left, &n.op_tkn, b"and", &n.right),
            Node::ExprBinaryLogicalOr(n) => self.infix(&n.left, &n.op_tkn, b"or", &n.right),
            Node::ExprBinaryLogicalXor(n) => self.infix(&n.left, &n.op_tkn, b"xor", &n.right),
            Node::ExprBinaryMinus(n) => self.infix(&n.left, &n.op_tkn, b"-", &n.right),
            Node::ExprBinaryMod(n) => self.infix(&n.left, &n.op_tkn, b"%", &n.right),
            Node::ExprBinaryMul(n) => self.infix(&n.left, &n.op_tkn, b"*", &n.right),
            Node::ExprBinaryNotEqual(n) => self.infix(&n.left, &n.op_tkn, b"!=", &n.right),
            Node::ExprBinaryNotIdentical(n) => self.infix(&n.left, &n.op_tkn, b"!==", &n.right),
            Node::ExprBinaryPlus(n) => self.infix(&n.left, &n.op_tkn, b"+", &n.right),
            Node::ExprBinaryPow(n) => self.infix(&n.left, &n.op_tkn, b"**", &n.right),
            Node::ExprBinaryShiftLeft(n) => self.infix(&n.left, &n.op_tkn, b"<<", &n.right),
            Node::ExprBinaryShiftRight(n) => self.infix(&n.left, &n.op_tkn, b">>", &n.right),
            Node::ExprBinarySmaller(n) => self.infix(&n.left, &n.op_tkn, b"<", &n.right),
            Node::ExprBinarySmallerOrEqual(n) => self.infix(&n.left, &n.op_tkn, b"<=", &n.right),
            Node::ExprBinarySpaceship(n) => self.infix(&n.left, &n.op_tkn, b"<=>", &n.right),
            Node::ExprCastArray(n) => self.prefix(&n.cast_tkn, b"(array)", &n.expr),
            Node::ExprCastBool(n) => self.prefix(&n.cast_tkn, b"(bool)", &n.expr),
            Node::ExprCastDouble(n) => self.prefix(&n.cast_tkn, b"(float)", &n.expr),
            Node::ExprCastInt(n) => self.prefix(&n.cast_tkn, b"(int)", &n.expr),
            Node::ExprCastObject(n) => self.prefix(&n.cast_tkn, b"(object)", &n.expr),
            Node::ExprCastString(n) => self.prefix(&n.cast_tkn, b"(string)", &n.expr),
            Node::ExprCastUnset(n) => self.prefix(&n.cast_tkn, b"(unset)", &n.expr),
            Node::ExprCastVoid(n) => self.prefix(&n.cast_tkn, b"(void)", &n.expr),
            Node::ScalarDnumber(n) => self.to(&n.number_tkn, n.value.as_deref()),
            Node::ScalarEncapsed(n) => {
                self.t(&n.open_quote_tkn, b"\"");
                self.list(&n.parts);
                self.t(&n.close_quote_tkn, b"\"");
            }
            Node::ScalarEncapsedStringPart(n) => self.to(&n.encapsed_str_tkn, n.value.as_deref()),
            Node::ScalarEncapsedStringVar(n) => {
                self.prefix(&n.dollar_open_curly_bracket_tkn, b"${", &n.name);
                self.to(&n.open_square_bracket_tkn, if_node(&n.dim, b"["));
                self.node(&n.dim);
                self.to(&n.close_square_bracket_tkn, if_node(&n.dim, b"]"));
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::ScalarEncapsedStringBrackets(n) => {
                self.prefix(&n.open_curly_bracket_tkn, b"{", &n.var);
                self.t(&n.close_curly_bracket_tkn, b"}");
            }
            Node::ScalarHeredoc(n) => {
                self.t(&n.open_heredoc_tkn, b"<<<EOT\n");
                self.list(&n.parts);
                self.t(&n.close_heredoc_tkn, b"EOT");
            }
            Node::ScalarLnumber(n) => self.to(&n.number_tkn, n.value.as_deref()),
            Node::ScalarMagicConstant(n) => self.to(&n.magic_const_tkn, n.value.as_deref()),
            Node::ScalarString(n) => {
                self.t0(&n.minus_tkn);
                self.to(&n.string_tkn, n.value.as_deref());
            }
            Node::Name(n) => self.sep_list(&n.parts, &n.separator_tkns, b"\\"),
            Node::NameFullyQualified(n) => {
                self.t(&n.ns_separator_tkn, b"\\");
                self.sep_list(&n.parts, &n.separator_tkns, b"\\");
            }
            Node::NameRelative(n) => {
                self.t(&n.ns_tkn, b"namespace");
                self.t(&n.ns_separator_tkn, b"\\");
                self.sep_list(&n.parts, &n.separator_tkns, b"\\");
            }
            Node::NamePart(n) => self.to(&n.string_tkn, n.value.as_deref()),
        }
    }
}
