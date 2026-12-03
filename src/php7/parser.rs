//! Hand-written recursive descent parser of the php7 grammar: token cursor,
//! statements and names. It accepts exactly the language of `php7.y` and
//! builds the same tree; on a syntax error it gives up and the table-driven
//! parser takes over to report and recover like Go.

use std::collections::VecDeque;
use std::mem::replace;

use super::build::*;
use crate::ast::*;
use crate::errors::Error;
use crate::parser::ParseResult;
use crate::scanner::Lexer;
use crate::token::{Token, TokenId};
use crate::version::Version;

/// A syntax error; the caller falls back to the table-driven parser.
pub(super) struct Fail;

pub(super) type R<T> = Result<T, Fail>;

pub(super) const EOF: TokenId = TokenId(0);
pub(super) const SEMI: TokenId = TokenId::char(b';');
pub(super) const COLON: TokenId = TokenId::char(b':');
pub(super) const COMMA: TokenId = TokenId::char(b',');
pub(super) const LPAREN: TokenId = TokenId::char(b'(');
pub(super) const RPAREN: TokenId = TokenId::char(b')');
pub(super) const LBRACKET: TokenId = TokenId::char(b'[');
pub(super) const RBRACKET: TokenId = TokenId::char(b']');
pub(super) const LBRACE: TokenId = TokenId::char(b'{');
pub(super) const RBRACE: TokenId = TokenId::char(b'}');
pub(super) const DOLLAR: TokenId = TokenId::char(b'$');
pub(super) const AMP: TokenId = TokenId::char(b'&');
pub(super) const EQ: TokenId = TokenId::char(b'=');
pub(super) const QUESTION: TokenId = TokenId::char(b'?');
pub(super) const PIPE: TokenId = TokenId::char(b'|');
pub(super) const CARET: TokenId = TokenId::char(b'^');
pub(super) const PLUS: TokenId = TokenId::char(b'+');
pub(super) const MINUS: TokenId = TokenId::char(b'-');
pub(super) const STAR: TokenId = TokenId::char(b'*');
pub(super) const SLASH: TokenId = TokenId::char(b'/');
pub(super) const PERCENT: TokenId = TokenId::char(b'%');
pub(super) const LT: TokenId = TokenId::char(b'<');
pub(super) const GT: TokenId = TokenId::char(b'>');
pub(super) const DOT: TokenId = TokenId::char(b'.');
pub(super) const BANG: TokenId = TokenId::char(b'!');
pub(super) const TILDE: TokenId = TokenId::char(b'~');
pub(super) const AT: TokenId = TokenId::char(b'@');
pub(super) const DQUOTE: TokenId = TokenId::char(b'"');
pub(super) const BACKTICK: TokenId = TokenId::char(b'`');

pub(super) struct Parser<'a> {
    pub arena: &'a Arena,
    lexer: Lexer<'a>,
    /// Current token.
    pub tok: &'a Token<'a>,
    ahead: VecDeque<&'a Token<'a>>,
    pub errors: std::vec::Vec<Error>,
}

/// Parse `source`, or `None` on a syntax error.
pub(super) fn parse<'a>(
    arena: &'a Arena,
    source: &'a [u8],
    version: Version,
) -> Option<ParseResult<'a>> {
    let mut parser = Parser::new(arena, source, version);
    let stmts = parser.top_statement_list(false).ok()?;
    if parser.id() != EOF {
        return None;
    }
    let end = arena.alloc(Token {
        value: None,
        ..*parser.tok
    });
    Some(ParseResult {
        root: Some(
            Root {
                position: list(&stmts),
                stmts,
                end_tkn: Some(end),
                ..Default::default()
            }
            .node(arena),
        ),
        errors: parser.errors,
    })
}

impl<'a> Parser<'a> {
    fn new(arena: &'a Arena, source: &'a [u8], version: Version) -> Self {
        let mut lexer = Lexer::new(arena, source, version);
        let tok = lexer.lex();
        let errors = std::mem::take(&mut lexer.errors);
        Parser {
            arena,
            lexer,
            tok,
            ahead: VecDeque::with_capacity(4),
            errors,
        }
    }

    #[inline]
    fn lex(&mut self) -> &'a Token<'a> {
        let token = self.lexer.lex();
        if !self.lexer.errors.is_empty() {
            self.errors.append(&mut self.lexer.errors);
        }
        token
    }

    #[inline(always)]
    pub fn id(&self) -> TokenId {
        self.tok.id
    }

    /// Consume the current token.
    #[inline]
    pub fn bump(&mut self) -> &'a Token<'a> {
        let next = match self.ahead.pop_front() {
            Some(token) => token,
            None => self.lex(),
        };
        replace(&mut self.tok, next)
    }

    /// Id of the `n`-th token after the current one.
    #[inline]
    pub fn peek(&mut self, n: usize) -> TokenId {
        while self.ahead.len() < n {
            let token = self.lex();
            self.ahead.push_back(token);
        }
        self.ahead[n - 1].id
    }

    #[inline]
    pub fn expect(&mut self, id: TokenId) -> R<&'a Token<'a>> {
        if self.tok.id == id {
            Ok(self.bump())
        } else {
            Err(Fail)
        }
    }

    #[inline]
    pub fn eat(&mut self, id: TokenId) -> Option<&'a Token<'a>> {
        if self.tok.id == id {
            Some(self.bump())
        } else {
            None
        }
    }

    // ----- statement lists -----

    /// `top_statement_list`, up to EOF or, inside a namespace block, `}`.
    fn top_statement_list(&mut self, block: bool) -> R<Option<Vec<'a, Node<'a>>>> {
        let mut stmts = Vec::new_in(self.arena);
        loop {
            match self.id() {
                EOF => break,
                RBRACE if block => break,
                _ => stmts.push(self.top_statement()?),
            }
        }
        Ok(Some(stmts))
    }

    /// `inner_statement_list`, up to a token no inner statement starts with.
    pub fn inner_statement_list(&mut self) -> R<Option<Vec<'a, Node<'a>>>> {
        let mut stmts = Vec::new_in(self.arena);
        loop {
            match self.id() {
                EOF
                | RBRACE
                | TokenId::T_ENDIF
                | TokenId::T_ELSE
                | TokenId::T_ELSEIF
                | TokenId::T_ENDWHILE
                | TokenId::T_ENDFOR
                | TokenId::T_ENDFOREACH
                | TokenId::T_ENDDECLARE
                | TokenId::T_ENDSWITCH
                | TokenId::T_CASE
                | TokenId::T_DEFAULT => break,
                _ => stmts.push(self.inner_statement()?),
            }
        }
        Ok(Some(stmts))
    }

    fn top_statement(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_NAMESPACE if self.peek(1) != TokenId::T_NS_SEPARATOR => self.namespace(),
            TokenId::T_USE => self.use_statement(),
            TokenId::T_CONST => {
                let k = self.bump();
                let consts = self.const_list()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtConstList {
                    position: toks(k, semi),
                    const_tkn: Some(k),
                    consts: consts.items,
                    separator_tkns: consts.seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.inner_statement(),
        }
    }

    fn inner_statement(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_FUNCTION => {
                let next = self.peek(1);
                if next == TokenId::T_STRING || (next == AMP && self.peek(2) == TokenId::T_STRING) {
                    self.function_declaration()
                } else {
                    self.statement()
                }
            }
            TokenId::T_ABSTRACT | TokenId::T_FINAL | TokenId::T_CLASS => self.class_declaration(),
            TokenId::T_TRAIT => self.trait_declaration(),
            TokenId::T_INTERFACE => self.interface_declaration(),
            TokenId::T_HALT_COMPILER => {
                let h = self.bump();
                let o = self.expect(LPAREN)?;
                let c = self.expect(RPAREN)?;
                let s = self.expect(SEMI)?;
                Ok(StmtHaltCompiler {
                    position: toks(h, s),
                    halt_compiler_tkn: Some(h),
                    open_parenthesis_tkn: Some(o),
                    close_parenthesis_tkn: Some(c),
                    semi_colon_tkn: Some(s),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.statement(),
        }
    }

    // ----- statements -----

    pub fn statement(&mut self) -> R<Node<'a>> {
        match self.id() {
            LBRACE => {
                let o = self.bump();
                let stmts = self.inner_statement_list()?;
                let c = self.expect(RBRACE)?;
                Ok(StmtStmtList {
                    position: toks(o, c),
                    open_curly_bracket_tkn: Some(o),
                    stmts,
                    close_curly_bracket_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_IF => self.if_statement(),
            TokenId::T_WHILE => self.while_statement(),
            TokenId::T_DO => {
                let d = self.bump();
                let stmt = self.statement()?;
                let w = self.expect(TokenId::T_WHILE)?;
                let o = self.expect(LPAREN)?;
                let cond = self.expr()?;
                let c = self.expect(RPAREN)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtDo {
                    position: toks(d, semi),
                    do_tkn: Some(d),
                    stmt: Some(stmt),
                    while_tkn: Some(w),
                    open_parenthesis_tkn: Some(o),
                    cond: Some(cond),
                    close_parenthesis_tkn: Some(c),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_FOR => self.for_statement(),
            TokenId::T_SWITCH => self.switch_statement(),
            TokenId::T_BREAK => {
                let k = self.bump();
                let expr = self.optional_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtBreak {
                    position: toks(k, semi),
                    break_tkn: Some(k),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_CONTINUE => {
                let k = self.bump();
                let expr = self.optional_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtContinue {
                    position: toks(k, semi),
                    continue_tkn: Some(k),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_RETURN => {
                let k = self.bump();
                let expr = self.optional_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtReturn {
                    position: toks(k, semi),
                    return_tkn: Some(k),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_GLOBAL => {
                let k = self.bump();
                let mut vars = bumpalo::vec![in self.arena; self.simple_variable()?];
                let mut seps = None;
                while self.id() == COMMA {
                    push_tok(self.arena, &mut seps, self.bump());
                    vars.push(self.simple_variable()?);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtGlobal {
                    position: toks(k, semi),
                    global_tkn: Some(k),
                    vars: Some(vars),
                    separator_tkns: seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_STATIC if self.peek(1) == TokenId::T_VARIABLE => {
                let k = self.bump();
                let mut vars = bumpalo::vec![in self.arena; self.static_var()?];
                let mut seps = None;
                while self.id() == COMMA {
                    push_tok(self.arena, &mut seps, self.bump());
                    vars.push(self.static_var()?);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtStatic {
                    position: toks(k, semi),
                    static_tkn: Some(k),
                    vars: Some(vars),
                    separator_tkns: seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_ECHO => {
                let k = self.bump();
                let mut exprs = bumpalo::vec![in self.arena; self.expr()?];
                let mut seps = None;
                while self.id() == COMMA {
                    push_tok(self.arena, &mut seps, self.bump());
                    exprs.push(self.expr()?);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtEcho {
                    position: toks(k, semi),
                    echo_tkn: Some(k),
                    exprs: Some(exprs),
                    separator_tkns: seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_INLINE_HTML => Ok(inline_html(self.arena, self.bump())),
            TokenId::T_UNSET => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let mut vars = bumpalo::vec![in self.arena; self.variable()?];
                let mut seps = None;
                while self.id() == COMMA {
                    push_tok(self.arena, &mut seps, self.bump());
                    if self.id() == RPAREN {
                        break;
                    }
                    vars.push(self.variable()?);
                }
                let c = self.expect(RPAREN)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtUnset {
                    position: toks(k, semi),
                    unset_tkn: Some(k),
                    open_parenthesis_tkn: Some(o),
                    vars: Some(vars),
                    separator_tkns: seps,
                    close_parenthesis_tkn: Some(c),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_FOREACH => self.foreach_statement(),
            TokenId::T_DECLARE => self.declare_statement(),
            SEMI => Ok(nop(self.arena, self.bump())),
            TokenId::T_TRY => self.try_statement(),
            TokenId::T_THROW => {
                let k = self.bump();
                let expr = self.expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtThrow {
                    position: toks(k, semi),
                    throw_tkn: Some(k),
                    expr: Some(expr),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_GOTO => {
                let k = self.bump();
                let label = self.expect(TokenId::T_STRING)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtGoto {
                    position: toks(k, semi),
                    goto_tkn: Some(k),
                    label: Some(ident(self.arena, label)),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_STRING if self.peek(1) == COLON => {
                let label = self.bump();
                let colon = self.bump();
                Ok(StmtLabel {
                    position: toks(label, colon),
                    name: Some(ident(self.arena, label)),
                    colon_tkn: Some(colon),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let expr = self.expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtExpression {
                    position: node_tok(expr.position(), semi),
                    expr: Some(expr),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    fn static_var(&mut self) -> R<Node<'a>> {
        let v = self.expect(TokenId::T_VARIABLE)?;
        if self.id() == EQ {
            let eq = self.bump();
            let expr = self.expr()?;
            Ok(StmtStaticVar {
                position: tok_node(v, expr.position()),
                var: Some(var(self.arena, v)),
                equal_tkn: Some(eq),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena))
        } else {
            Ok(StmtStaticVar {
                position: tok(v),
                var: Some(var(self.arena, v)),
                ..Default::default()
            }
            .node(self.arena))
        }
    }

    /// Statements of an alternative syntax body ended by `end` and `;`:
    /// `(colon, stmts, end, semi)`.
    #[allow(clippy::type_complexity)]
    fn alt_body(
        &mut self,
        end: TokenId,
    ) -> R<(
        &'a Token<'a>,
        Option<Vec<'a, Node<'a>>>,
        &'a Token<'a>,
        &'a Token<'a>,
    )> {
        let colon = self.bump();
        let stmts = self.inner_statement_list()?;
        let end = self.expect(end)?;
        let semi = self.expect(SEMI)?;
        Ok((colon, stmts, end, semi))
    }

    fn if_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let cond = self.expr()?;
        let c = self.expect(RPAREN)?;
        if self.id() == COLON {
            let colon = self.bump();
            let stmts = self.inner_statement_list()?;
            let mut stmt = StmtIf {
                position: tok_list(k, &stmts),
                if_tkn: Some(k),
                open_parenthesis_tkn: Some(o),
                cond: Some(cond),
                close_parenthesis_tkn: Some(c),
                colon_tkn: Some(colon),
                stmt: Some(stmt_list(self.arena, stmts)),
                ..Default::default()
            };
            while self.id() == TokenId::T_ELSEIF {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let cond = self.expr()?;
                let c = self.expect(RPAREN)?;
                let colon = self.expect(COLON)?;
                let stmts = self.inner_statement_list()?;
                push_node(
                    self.arena,
                    &mut stmt.else_if,
                    StmtElseIf {
                        position: tok_list(k, &stmts),
                        else_if_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        cond: Some(cond),
                        close_parenthesis_tkn: Some(c),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(self.arena, stmts)),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
            }
            if self.id() == TokenId::T_ELSE {
                let k = self.bump();
                let colon = self.expect(COLON)?;
                let stmts = self.inner_statement_list()?;
                stmt.r#else = Some(
                    StmtElse {
                        position: tok_list(k, &stmts),
                        else_tkn: Some(k),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(self.arena, stmts)),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
            }
            let end = self.expect(TokenId::T_ENDIF)?;
            let semi = self.expect(SEMI)?;
            stmt.position = node_tok(stmt.position, semi);
            stmt.end_if_tkn = Some(end);
            stmt.semi_colon_tkn = Some(semi);
            return Ok(stmt.node(self.arena));
        }
        let body = self.statement()?;
        let mut stmt = StmtIf {
            position: tok_node(k, body.position()),
            if_tkn: Some(k),
            open_parenthesis_tkn: Some(o),
            cond: Some(cond),
            close_parenthesis_tkn: Some(c),
            stmt: Some(body),
            ..Default::default()
        };
        while self.id() == TokenId::T_ELSEIF {
            let k = self.bump();
            let o = self.expect(LPAREN)?;
            let cond = self.expr()?;
            let c = self.expect(RPAREN)?;
            let body = self.statement()?;
            let end = body.position();
            push_node(
                self.arena,
                &mut stmt.else_if,
                StmtElseIf {
                    position: tok_node(k, end),
                    else_if_tkn: Some(k),
                    open_parenthesis_tkn: Some(o),
                    cond: Some(cond),
                    close_parenthesis_tkn: Some(c),
                    stmt: Some(body),
                    ..Default::default()
                }
                .node(self.arena),
            );
            stmt.position = nodes(stmt.position, end);
        }
        if self.id() == TokenId::T_ELSE {
            let k = self.bump();
            let body = self.statement()?;
            let end = body.position();
            stmt.r#else = Some(
                StmtElse {
                    position: tok_node(k, end),
                    else_tkn: Some(k),
                    stmt: Some(body),
                    ..Default::default()
                }
                .node(self.arena),
            );
            stmt.position = nodes(stmt.position, end);
        }
        Ok(stmt.node(self.arena))
    }

    fn while_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let cond = self.expr()?;
        let c = self.expect(RPAREN)?;
        let mut stmt = StmtWhile {
            while_tkn: Some(k),
            open_parenthesis_tkn: Some(o),
            cond: Some(cond),
            close_parenthesis_tkn: Some(c),
            ..Default::default()
        };
        let k = stmt.while_tkn.as_ref().unwrap();
        if self.id() == COLON {
            let (colon, stmts, end, semi) = self.alt_body(TokenId::T_ENDWHILE)?;
            stmt.position = toks(k, semi);
            stmt.colon_tkn = Some(colon);
            stmt.stmt = Some(stmt_list(self.arena, stmts));
            stmt.end_while_tkn = Some(end);
            stmt.semi_colon_tkn = Some(semi);
        } else {
            let body = self.statement()?;
            stmt.position = tok_node(k, body.position());
            stmt.stmt = Some(body);
        }
        Ok(stmt.node(self.arena))
    }

    /// `for_exprs`.
    fn for_exprs(&mut self) -> R<SepList<'a>> {
        let mut exprs = SepList::default();
        if !self.starts_expr() {
            return Ok(exprs);
        }
        exprs.items = Some(bumpalo::vec![in self.arena; self.expr()?]);
        while self.id() == COMMA {
            let sep = self.bump();
            let expr = self.expr()?;
            exprs.push(self.arena, sep, expr);
        }
        Ok(exprs)
    }

    fn for_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let init = self.for_exprs()?;
        let s1 = self.expect(SEMI)?;
        let cond = self.for_exprs()?;
        let s2 = self.expect(SEMI)?;
        let lp = self.for_exprs()?;
        let c = self.expect(RPAREN)?;
        let mut stmt = StmtFor {
            open_parenthesis_tkn: Some(o),
            init: init.items,
            init_separator_tkns: init.seps,
            init_semi_colon_tkn: Some(s1),
            cond: cond.items,
            cond_separator_tkns: cond.seps,
            cond_semi_colon_tkn: Some(s2),
            r#loop: lp.items,
            loop_separator_tkns: lp.seps,
            close_parenthesis_tkn: Some(c),
            ..Default::default()
        };
        if self.id() == COLON {
            let (colon, stmts, end, semi) = self.alt_body(TokenId::T_ENDFOR)?;
            stmt.position = toks(k, semi);
            stmt.colon_tkn = Some(colon);
            stmt.stmt = Some(stmt_list(self.arena, stmts));
            stmt.end_for_tkn = Some(end);
            stmt.semi_colon_tkn = Some(semi);
        } else {
            let body = self.statement()?;
            stmt.position = tok_node(k, body.position());
            stmt.stmt = Some(body);
        }
        stmt.for_tkn = Some(k);
        Ok(stmt.node(self.arena))
    }

    fn switch_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let cond = self.expr()?;
        let c = self.expect(RPAREN)?;
        let mut stmt = StmtSwitch {
            open_parenthesis_tkn: Some(o),
            cond: Some(cond),
            close_parenthesis_tkn: Some(c),
            ..Default::default()
        };
        match self.id() {
            LBRACE => {
                let open = self.bump();
                stmt.case_separator_tkn = self.eat(SEMI);
                stmt.cases = self.case_list()?;
                let close = self.expect(RBRACE)?;
                stmt.position = toks(k, close);
                stmt.open_curly_bracket_tkn = Some(open);
                stmt.close_curly_bracket_tkn = Some(close);
            }
            COLON => {
                let colon = self.bump();
                stmt.case_separator_tkn = self.eat(SEMI);
                stmt.cases = self.case_list()?;
                let end = self.expect(TokenId::T_ENDSWITCH)?;
                let semi = self.expect(SEMI)?;
                stmt.position = toks(k, semi);
                stmt.colon_tkn = Some(colon);
                stmt.end_switch_tkn = Some(end);
                stmt.semi_colon_tkn = Some(semi);
            }
            _ => return Err(Fail),
        }
        stmt.switch_tkn = Some(k);
        Ok(stmt.node(self.arena))
    }

    fn case_list(&mut self) -> R<Option<Vec<'a, Node<'a>>>> {
        let mut cases = None;
        loop {
            match self.id() {
                TokenId::T_CASE => {
                    let k = self.bump();
                    let cond = self.expr()?;
                    let sep = self.case_separator()?;
                    let stmts = self.inner_statement_list()?;
                    push_node(
                        self.arena,
                        &mut cases,
                        StmtCase {
                            position: tok_list(k, &stmts),
                            case_tkn: Some(k),
                            cond: Some(cond),
                            case_separator_tkn: Some(sep),
                            stmts,
                            ..Default::default()
                        }
                        .node(self.arena),
                    );
                }
                TokenId::T_DEFAULT => {
                    let k = self.bump();
                    let sep = self.case_separator()?;
                    let stmts = self.inner_statement_list()?;
                    push_node(
                        self.arena,
                        &mut cases,
                        StmtDefault {
                            position: tok_list(k, &stmts),
                            default_tkn: Some(k),
                            case_separator_tkn: Some(sep),
                            stmts,
                            ..Default::default()
                        }
                        .node(self.arena),
                    );
                }
                _ => return Ok(cases),
            }
        }
    }

    #[inline]
    fn case_separator(&mut self) -> R<&'a Token<'a>> {
        match self.id() {
            COLON | SEMI => Ok(self.bump()),
            _ => Err(Fail),
        }
    }

    fn foreach_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let expr = self.expr()?;
        let as_tkn = self.expect(TokenId::T_AS)?;
        let mut stmt = StmtForeach {
            open_parenthesis_tkn: Some(o),
            expr: Some(expr),
            as_tkn: Some(as_tkn),
            ..Default::default()
        };
        let (amp, target, is_variable) = self.foreach_variable()?;
        if self.id() == TokenId::T_DOUBLE_ARROW {
            if !is_variable {
                return Err(Fail);
            }
            stmt.key = Some(target);
            stmt.double_arrow_tkn = Some(self.bump());
            let (amp, target, _) = self.foreach_variable()?;
            stmt.ampersand_tkn = amp;
            stmt.var = Some(target);
        } else {
            stmt.ampersand_tkn = amp;
            stmt.var = Some(target);
        }
        stmt.close_parenthesis_tkn = Some(self.expect(RPAREN)?);
        if self.id() == COLON {
            let (colon, stmts, end, semi) = self.alt_body(TokenId::T_ENDFOREACH)?;
            stmt.position = toks(k, semi);
            stmt.colon_tkn = Some(colon);
            stmt.stmt = Some(stmt_list(self.arena, stmts));
            stmt.end_foreach_tkn = Some(end);
            stmt.semi_colon_tkn = Some(semi);
        } else {
            let body = self.statement()?;
            stmt.position = tok_node(k, body.position());
            stmt.stmt = Some(body);
        }
        stmt.foreach_tkn = Some(k);
        Ok(stmt.node(self.arena))
    }

    /// `foreach_variable`: `(ampersand, target, is a plain variable)`.
    fn foreach_variable(&mut self) -> R<(Option<&'a Token<'a>>, Node<'a>, bool)> {
        match self.id() {
            AMP => {
                let amp = self.bump();
                Ok((Some(amp), self.variable()?, false))
            }
            TokenId::T_LIST => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let pairs = self.array_pair_list()?;
                let c = self.expect(RPAREN)?;
                Ok((None, expr_list(self.arena, Some(k), o, pairs, c), false))
            }
            LBRACKET => {
                let o = self.bump();
                let pairs = self.array_pair_list()?;
                let c = self.expect(RBRACKET)?;
                if self.id() == RPAREN {
                    return Ok((None, expr_list(self.arena, None, o, pairs, c), false));
                }
                let array = expr_array(self.arena, None, o, pairs, c);
                let (node, kind) = self.postfix(array, super::expr::Kind::D)?;
                if kind != super::expr::Kind::V {
                    return Err(Fail);
                }
                Ok((None, node, true))
            }
            _ => Ok((None, self.variable()?, true)),
        }
    }

    fn declare_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let consts = self.const_list()?;
        let c = self.expect(RPAREN)?;
        let mut stmt = StmtDeclare {
            open_parenthesis_tkn: Some(o),
            consts: consts.items,
            separator_tkns: consts.seps,
            close_parenthesis_tkn: Some(c),
            ..Default::default()
        };
        if self.id() == COLON {
            let (colon, stmts, end, semi) = self.alt_body(TokenId::T_ENDDECLARE)?;
            stmt.position = toks(k, semi);
            stmt.colon_tkn = Some(colon);
            stmt.stmt = Some(stmt_list(self.arena, stmts));
            stmt.end_declare_tkn = Some(end);
            stmt.semi_colon_tkn = Some(semi);
        } else {
            let body = self.statement()?;
            stmt.position = tok_node(k, body.position());
            stmt.stmt = Some(body);
        }
        stmt.declare_tkn = Some(k);
        Ok(stmt.node(self.arena))
    }

    fn try_statement(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let o = self.expect(LBRACE)?;
        let stmts = self.inner_statement_list()?;
        let c = self.expect(RBRACE)?;
        let mut catches = Vec::new_in(self.arena);
        while self.id() == TokenId::T_CATCH {
            let ck = self.bump();
            let co = self.expect(LPAREN)?;
            let mut types = bumpalo::vec![in self.arena; self.name()?];
            let mut seps = None;
            while self.id() == PIPE {
                push_tok(self.arena, &mut seps, self.bump());
                types.push(self.name()?);
            }
            let v = self.expect(TokenId::T_VARIABLE)?;
            let cc = self.expect(RPAREN)?;
            let oc = self.expect(LBRACE)?;
            let body = self.inner_statement_list()?;
            let ccb = self.expect(RBRACE)?;
            catches.push(
                StmtCatch {
                    position: toks(ck, ccb),
                    catch_tkn: Some(ck),
                    open_parenthesis_tkn: Some(co),
                    types: Some(types),
                    separator_tkns: seps,
                    var: Some(var(self.arena, v)),
                    close_parenthesis_tkn: Some(cc),
                    open_curly_bracket_tkn: Some(oc),
                    stmts: body,
                    close_curly_bracket_tkn: Some(ccb),
                    ..Default::default()
                }
                .node(self.arena),
            );
        }
        let catches = Some(catches);
        let finally: Option<Node<'a>> = if self.id() == TokenId::T_FINALLY {
            let fk = self.bump();
            let fo = self.expect(LBRACE)?;
            let body = self.inner_statement_list()?;
            let fc = self.expect(RBRACE)?;
            Some(
                StmtFinally {
                    position: toks(fk, fc),
                    finally_tkn: Some(fk),
                    open_curly_bracket_tkn: Some(fo),
                    stmts: body,
                    close_curly_bracket_tkn: Some(fc),
                    ..Default::default()
                }
                .node(self.arena),
            )
        } else {
            None
        };
        let position = if finally.is_some() {
            tok_node(k, np(&finally))
        } else {
            tok_list(k, &catches)
        };
        Ok(StmtTry {
            position,
            try_tkn: Some(k),
            open_curly_bracket_tkn: Some(o),
            stmts,
            close_curly_bracket_tkn: Some(c),
            catches,
            finally,
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `const_list` of `T_STRING '=' expr` declarations.
    fn const_list(&mut self) -> R<SepList<'a>> {
        let mut consts = SepList::one(self.arena, self.const_decl(false)?);
        while self.id() == COMMA {
            let sep = self.bump();
            let decl = self.const_decl(false)?;
            consts.push(self.arena, sep, decl);
        }
        Ok(consts)
    }

    /// `const_decl`, or with `identifier` names `class_const_decl`.
    pub fn const_decl(&mut self, identifier: bool) -> R<Node<'a>> {
        let name = if identifier {
            self.identifier()?
        } else {
            self.expect(TokenId::T_STRING)?
        };
        let eq = self.expect(EQ)?;
        let expr = self.expr()?;
        Ok(StmtConstant {
            position: tok_node(name, expr.position()),
            name: Some(ident(self.arena, name)),
            equal_tkn: Some(eq),
            expr: Some(expr),
            ..Default::default()
        }
        .node(self.arena))
    }

    // ----- namespaces and use -----

    fn namespace(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        if self.id() == LBRACE {
            let o = self.bump();
            let stmts = self.top_statement_list(true)?;
            let c = self.expect(RBRACE)?;
            return Ok(StmtNamespace {
                position: toks(k, c),
                ns_tkn: Some(k),
                open_curly_bracket_tkn: Some(o),
                stmts,
                close_curly_bracket_tkn: Some(c),
                ..Default::default()
            }
            .node(self.arena));
        }
        let parts = self.namespace_name(false)?;
        let mut stmt = StmtNamespace {
            name: Some(name(self.arena, parts)),
            ..Default::default()
        };
        match self.id() {
            SEMI => {
                let semi = self.bump();
                stmt.position = toks(k, semi);
                stmt.semi_colon_tkn = Some(semi);
            }
            LBRACE => {
                let o = self.bump();
                stmt.stmts = self.top_statement_list(true)?;
                let c = self.expect(RBRACE)?;
                stmt.position = toks(k, c);
                stmt.open_curly_bracket_tkn = Some(o);
                stmt.close_curly_bracket_tkn = Some(c);
            }
            _ => return Err(Fail),
        }
        stmt.ns_tkn = Some(k);
        Ok(stmt.node(self.arena))
    }

    #[inline]
    fn use_type(&mut self) -> Option<Node<'a>> {
        match self.id() {
            TokenId::T_FUNCTION | TokenId::T_CONST => Some(ident(self.arena, self.bump())),
            _ => None,
        }
    }

    fn use_statement(&mut self) -> R<Node<'a>> {
        let u = self.bump();
        let ty = self.use_type();
        let lead = self.eat(TokenId::T_NS_SEPARATOR);
        let prefix = self.namespace_name(true)?;
        if self.id() == TokenId::T_NS_SEPARATOR {
            let sep = self.bump();
            let open = self.expect(LBRACE)?;
            let mut uses = SepList::one(self.arena, self.inline_use(ty.is_none())?);
            while self.id() == COMMA {
                let comma = self.bump();
                if self.id() == RBRACE {
                    push_tok(self.arena, &mut uses.seps, comma);
                    break;
                }
                let decl = self.inline_use(ty.is_none())?;
                uses.push(self.arena, comma, decl);
            }
            let close = self.expect(RBRACE)?;
            let semi = self.expect(SEMI)?;
            return Ok(StmtGroupUseList {
                position: toks(u, semi),
                use_tkn: Some(u),
                r#type: ty,
                leading_ns_separator_tkn: lead,
                prefix: Some(name(self.arena, prefix)),
                ns_separator_tkn: Some(sep),
                open_curly_bracket_tkn: Some(open),
                uses: uses.items,
                separator_tkns: uses.seps,
                close_curly_bracket_tkn: Some(close),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
            .node(self.arena));
        }
        let first = self.unprefixed_use(prefix)?;
        let first = match lead {
            Some(lead) => with_ns_separator(lead, first),
            None => first,
        };
        let mut uses = SepList::one(self.arena, first);
        while self.id() == COMMA {
            let comma = self.bump();
            let lead = self.eat(TokenId::T_NS_SEPARATOR);
            let parts = self.namespace_name(false)?;
            let decl = self.unprefixed_use(parts)?;
            let decl = match lead {
                Some(lead) => with_ns_separator(lead, decl),
                None => decl,
            };
            uses.push(self.arena, comma, decl);
        }
        let semi = self.expect(SEMI)?;
        Ok(StmtUseList {
            position: toks(u, semi),
            use_tkn: Some(u),
            r#type: ty,
            uses: uses.items,
            separator_tkns: uses.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `inline_use_declaration` (`typed`) or `unprefixed_use_declaration`.
    fn inline_use(&mut self, typed: bool) -> R<Node<'a>> {
        let ty = if typed { self.use_type() } else { None };
        let parts = self.namespace_name(false)?;
        let decl = self.unprefixed_use(parts)?;
        match (ty, decl) {
            (Some(ty), Node::StmtUse(decl)) => {
                decl.position = nodes(ty.position(), decl.position);
                decl.r#type = Some(ty);
                Ok(Node::StmtUse(decl))
            }
            (_, decl) => Ok(decl),
        }
    }

    /// `unprefixed_use_declaration` after its name.
    fn unprefixed_use(&mut self, parts: SepList<'a>) -> R<Node<'a>> {
        if self.id() == TokenId::T_AS {
            let as_tkn = self.bump();
            let alias = self.expect(TokenId::T_STRING)?;
            return Ok(StmtUse {
                position: list_tok(&parts.items, alias),
                r#use: Some(name(self.arena, parts)),
                as_tkn: Some(as_tkn),
                alias: Some(ident(self.arena, alias)),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(StmtUse {
            position: list(&parts.items),
            r#use: Some(name(self.arena, parts)),
            ..Default::default()
        }
        .node(self.arena))
    }

    // ----- names -----

    /// `namespace_name`; with `group` it stops before `\{`.
    pub fn namespace_name(&mut self, group: bool) -> R<SepList<'a>> {
        let first = self.expect(TokenId::T_STRING)?;
        let mut parts = SepList::one(self.arena, name_part(self.arena, first));
        while self.id() == TokenId::T_NS_SEPARATOR {
            if group && self.peek(1) == LBRACE {
                break;
            }
            let sep = self.bump();
            let part = self.expect(TokenId::T_STRING)?;
            parts.push(self.arena, sep, name_part(self.arena, part));
        }
        Ok(parts)
    }

    /// `name`.
    pub fn name(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_STRING => Ok(name(self.arena, self.namespace_name(false)?)),
            TokenId::T_NAMESPACE => {
                let ns = self.bump();
                let sep = self.expect(TokenId::T_NS_SEPARATOR)?;
                let parts = self.namespace_name(false)?;
                Ok(NameRelative {
                    position: tok_list(ns, &parts.items),
                    ns_tkn: Some(ns),
                    ns_separator_tkn: Some(sep),
                    parts: parts.items,
                    separator_tkns: parts.seps,
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_NS_SEPARATOR => {
                let sep = self.bump();
                let parts = self.namespace_name(false)?;
                Ok(NameFullyQualified {
                    position: tok_list(sep, &parts.items),
                    ns_separator_tkn: Some(sep),
                    parts: parts.items,
                    separator_tkns: parts.seps,
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => Err(Fail),
        }
    }

    /// `name_list`.
    pub fn name_list(&mut self) -> R<SepList<'a>> {
        let mut names = SepList::one(self.arena, self.name()?);
        while self.id() == COMMA {
            let sep = self.bump();
            let name = self.name()?;
            names.push(self.arena, sep, name);
        }
        Ok(names)
    }

    /// `identifier`: `T_STRING` or a semi-reserved keyword.
    #[inline]
    pub fn identifier(&mut self) -> R<&'a Token<'a>> {
        if self.id() == TokenId::T_STRING || is_semi_reserved(self.id()) {
            Ok(self.bump())
        } else {
            Err(Fail)
        }
    }
}

/// `use_declaration: T_NS_SEPARATOR unprefixed_use_declaration`.
fn with_ns_separator<'a>(sep: &'a Token<'a>, decl: Node<'a>) -> Node<'a> {
    match decl {
        Node::StmtUse(decl) => {
            decl.position = tok_node(sep, decl.position);
            decl.ns_separator_tkn = Some(sep);
            Node::StmtUse(decl)
        }
        decl => decl,
    }
}

/// `reserved_non_modifiers`.
#[inline]
pub(super) fn is_reserved_non_modifier(id: TokenId) -> bool {
    matches!(
        id,
        TokenId::T_INCLUDE
            | TokenId::T_INCLUDE_ONCE
            | TokenId::T_EVAL
            | TokenId::T_REQUIRE
            | TokenId::T_REQUIRE_ONCE
            | TokenId::T_LOGICAL_OR
            | TokenId::T_LOGICAL_XOR
            | TokenId::T_LOGICAL_AND
            | TokenId::T_INSTANCEOF
            | TokenId::T_NEW
            | TokenId::T_CLONE
            | TokenId::T_EXIT
            | TokenId::T_IF
            | TokenId::T_ELSEIF
            | TokenId::T_ELSE
            | TokenId::T_ENDIF
            | TokenId::T_ECHO
            | TokenId::T_DO
            | TokenId::T_WHILE
            | TokenId::T_ENDWHILE
            | TokenId::T_FOR
            | TokenId::T_ENDFOR
            | TokenId::T_FOREACH
            | TokenId::T_ENDFOREACH
            | TokenId::T_DECLARE
            | TokenId::T_ENDDECLARE
            | TokenId::T_AS
            | TokenId::T_TRY
            | TokenId::T_CATCH
            | TokenId::T_FINALLY
            | TokenId::T_THROW
            | TokenId::T_USE
            | TokenId::T_INSTEADOF
            | TokenId::T_GLOBAL
            | TokenId::T_VAR
            | TokenId::T_UNSET
            | TokenId::T_ISSET
            | TokenId::T_EMPTY
            | TokenId::T_CONTINUE
            | TokenId::T_GOTO
            | TokenId::T_FUNCTION
            | TokenId::T_CONST
            | TokenId::T_RETURN
            | TokenId::T_PRINT
            | TokenId::T_YIELD
            | TokenId::T_LIST
            | TokenId::T_SWITCH
            | TokenId::T_ENDSWITCH
            | TokenId::T_CASE
            | TokenId::T_DEFAULT
            | TokenId::T_BREAK
            | TokenId::T_ARRAY
            | TokenId::T_CALLABLE
            | TokenId::T_EXTENDS
            | TokenId::T_IMPLEMENTS
            | TokenId::T_NAMESPACE
            | TokenId::T_TRAIT
            | TokenId::T_INTERFACE
            | TokenId::T_CLASS
            | TokenId::T_CLASS_C
            | TokenId::T_TRAIT_C
            | TokenId::T_FUNC_C
            | TokenId::T_METHOD_C
            | TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_DIR
            | TokenId::T_NS_C
            | TokenId::T_FN
    )
}

/// `member_modifier`.
#[inline]
pub(super) fn is_member_modifier(id: TokenId) -> bool {
    matches!(
        id,
        TokenId::T_STATIC
            | TokenId::T_ABSTRACT
            | TokenId::T_FINAL
            | TokenId::T_PRIVATE
            | TokenId::T_PROTECTED
            | TokenId::T_PUBLIC
    )
}

/// `semi_reserved`.
#[inline]
pub(super) fn is_semi_reserved(id: TokenId) -> bool {
    is_reserved_non_modifier(id) || is_member_modifier(id)
}
