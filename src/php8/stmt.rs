//! Statements: `top_statement`, `inner_statement` and `statement` of the grammar.

use crate::ast::*;
use crate::pos_builder as pos;
use crate::token::{Token, TokenId};

use super::*;

/// `ParserSeparatedList` of the Go parser.
#[derive(Default)]
pub(super) struct SepList<'a> {
    pub(super) items: Option<Vec<'a, Node<'a>>>,
    pub(super) seps: Option<Vec<'a, Token<'a>>>,
}

impl<'a> SepList<'a> {
    #[inline]
    pub(super) fn one(arena: &'a Arena, item: Node<'a>) -> Self {
        SepList {
            items: Some(bumpalo::vec![in arena; item]),
            seps: None,
        }
    }

    #[inline]
    pub(super) fn push(&mut self, arena: &'a Arena, item: Node<'a>) {
        self.items
            .get_or_insert_with(|| Vec::new_in(arena))
            .push(item);
    }

    #[inline]
    pub(super) fn push_sep(&mut self, arena: &'a Arena, sep: Token<'a>) {
        push_sep(arena, &mut self.seps, sep);
    }
}

#[inline]
pub(super) fn push_sep<'a>(
    arena: &'a Arena,
    seps: &mut Option<Vec<'a, Token<'a>>>,
    sep: Token<'a>,
) {
    seps.get_or_insert_with(|| Vec::new_in(arena)).push(sep);
}

impl<'a> Parser<'a> {
    /// `top_statement` or `inner_statement`.
    pub(super) fn statement_in_list(&mut self, top: bool) -> PResult<Node<'a>> {
        let kind = self.kind;
        match kind {
            TokenId::T_HALT_COMPILER => {
                let halt = self.bump();
                let open = self.expect(LPAREN)?;
                let close = self.expect(RPAREN)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtHaltCompiler {
                    position: pos::tokens(&halt, &semi),
                    halt_compiler_tkn: Some(halt),
                    open_parenthesis_tkn: Some(open),
                    close_parenthesis_tkn: Some(close),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_ATTRIBUTE => {
                let attrs = self.attributes()?;
                let kind = self.kind;
                match kind {
                    TokenId::T_FUNCTION if self.is_function_declaration() => {
                        self.function_declaration(Some(attrs))
                    }
                    TokenId::T_FUNCTION | TokenId::T_FN | TokenId::T_STATIC => {
                        let closure = self.inline_function_with(Some(attrs))?;
                        let expr = self.infix(closure, 0)?;
                        self.expression_statement(expr)
                    }
                    _ => self.attributed_declaration(Some(attrs)),
                }
            }
            TokenId::T_FUNCTION if self.is_function_declaration() => {
                self.function_declaration(None)
            }
            TokenId::T_ABSTRACT
            | TokenId::T_FINAL
            | TokenId::T_READONLY
            | TokenId::T_CLASS
            | TokenId::T_TRAIT
            | TokenId::T_INTERFACE
            | TokenId::T_ENUM => self.attributed_declaration(None),
            TokenId::T_USE if top => self.use_statement(),
            TokenId::T_CONST if top => self.const_statement(),
            TokenId::T_NAMESPACE if top => self.namespace_statement(),
            _ => self.statement(),
        }
    }

    /// `function_declaration_statement` follows: `function [&] name`.
    fn is_function_declaration(&mut self) -> bool {
        match self.peek(0) {
            TokenId::T_STRING => true,
            AMP | TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG => {
                self.peek(1) == TokenId::T_STRING
            }
            _ => false,
        }
    }

    /// `attributed_statement` other than a function.
    fn attributed_declaration(&mut self, attrs: Option<Vec<'a, Node<'a>>>) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_FUNCTION => self.function_declaration(attrs),
            TokenId::T_ABSTRACT | TokenId::T_FINAL | TokenId::T_READONLY | TokenId::T_CLASS => {
                self.class_declaration(attrs)
            }
            TokenId::T_TRAIT => self.trait_declaration(attrs),
            TokenId::T_INTERFACE => self.interface_declaration(attrs),
            TokenId::T_ENUM => self.enum_declaration(attrs),
            _ => self.error(),
        }
    }

    /// The `statement` nonterminal.
    pub(super) fn statement(&mut self) -> PResult<Node<'a>> {
        let kind = self.kind;
        match kind {
            LBRACE => {
                let open = self.bump();
                let mut stmts = Vec::new_in(self.arena);
                self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
                let close = self.expect(RBRACE)?;
                Ok(StmtStmtList {
                    position: pos::tokens(&open, &close),
                    open_curly_bracket_tkn: Some(open),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_IF => self.if_statement(),
            TokenId::T_WHILE => self.while_statement(),
            TokenId::T_DO => self.do_statement(),
            TokenId::T_FOR => self.for_statement(),
            TokenId::T_FOREACH => self.foreach_statement(),
            TokenId::T_SWITCH => self.switch_statement(),
            TokenId::T_DECLARE => self.declare_statement(),
            TokenId::T_TRY => self.try_statement(),
            TokenId::T_BREAK => {
                let tkn = self.bump();
                let expr = self.optional_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtBreak {
                    position: pos::tokens(&tkn, &semi),
                    break_tkn: Some(tkn),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_CONTINUE => {
                let tkn = self.bump();
                let expr = self.optional_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtContinue {
                    position: pos::tokens(&tkn, &semi),
                    continue_tkn: Some(tkn),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_RETURN => {
                let tkn = self.bump();
                let expr = self.optional_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtReturn {
                    position: pos::tokens(&tkn, &semi),
                    return_tkn: Some(tkn),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_GLOBAL => {
                let tkn = self.bump();
                let mut vars = bumpalo::vec![in self.arena; self.simple_variable()?];
                let mut seps = None;
                while let Some(comma) = self.eat(COMMA) {
                    push_sep(self.arena, &mut seps, comma);
                    vars.push(self.simple_variable()?);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtGlobal {
                    position: pos::tokens(&tkn, &semi),
                    global_tkn: Some(tkn),
                    vars: Some(vars),
                    separator_tkns: seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_STATIC if self.peek(0) == TokenId::T_VARIABLE => {
                let tkn = self.bump();
                let mut vars = bumpalo::vec![in self.arena; self.static_var()?];
                let mut seps = None;
                while let Some(comma) = self.eat(COMMA) {
                    push_sep(self.arena, &mut seps, comma);
                    vars.push(self.static_var()?);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtStatic {
                    position: pos::tokens(&tkn, &semi),
                    static_tkn: Some(tkn),
                    vars: Some(vars),
                    separator_tkns: seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_ECHO => {
                let tkn = self.bump();
                let mut exprs = bumpalo::vec![in self.arena; self.expr()?];
                let mut seps = None;
                while let Some(comma) = self.eat(COMMA) {
                    push_sep(self.arena, &mut seps, comma);
                    exprs.push(self.expr()?);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtEcho {
                    position: pos::tokens(&tkn, &semi),
                    echo_tkn: Some(tkn),
                    exprs: Some(exprs),
                    separator_tkns: seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_INLINE_HTML => {
                let tkn = self.bump();
                Ok(StmtInlineHtml {
                    position: pos::token(&tkn),
                    value: tkn.value,
                    inline_html_tkn: Some(tkn),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_VOID_CAST => {
                let cast = self.bump();
                let expr = self.expr()?;
                let semi = self.expect(SEMI)?;
                let position = pos::tokens(&cast, &semi);
                let void = ExprCastVoid {
                    position: pos::token_node(&cast, Some(&expr)),
                    cast_tkn: Some(cast),
                    expr: Some(expr),
                    ..Default::default()
                };
                Ok(StmtExpression {
                    position,
                    expr: Some(void.node(self.arena)),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_UNSET => {
                let tkn = self.bump();
                let open = self.expect(LPAREN)?;
                let mut vars = bumpalo::vec![in self.arena; self.variable()?];
                let mut seps = None;
                while let Some(comma) = self.eat(COMMA) {
                    push_sep(self.arena, &mut seps, comma);
                    if self.at(RPAREN) {
                        break;
                    }
                    vars.push(self.variable()?);
                }
                let close = self.expect(RPAREN)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtUnset {
                    position: pos::tokens(&tkn, &semi),
                    unset_tkn: Some(tkn),
                    open_parenthesis_tkn: Some(open),
                    vars: Some(vars),
                    separator_tkns: seps,
                    close_parenthesis_tkn: Some(close),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            SEMI => {
                let semi = self.bump();
                Ok(StmtNop {
                    position: pos::token(&semi),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_THROW => {
                let tkn = self.bump();
                let expr = self.expr_bp(super::expr::PREC_THROW)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtThrow {
                    position: pos::tokens(&tkn, &semi),
                    throw_tkn: Some(tkn),
                    expr: Some(expr),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_GOTO => {
                let tkn = self.bump();
                let label = self.expect(TokenId::T_STRING)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtGoto {
                    position: pos::tokens(&tkn, &semi),
                    goto_tkn: Some(tkn),
                    label: Some(Self::ident(self.arena, label)),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_STRING if self.peek(0) == COLON => {
                let name = self.bump();
                let colon = self.bump();
                Ok(StmtLabel {
                    position: pos::tokens(&name, &colon),
                    name: Some(Self::ident(self.arena, name)),
                    colon_tkn: Some(colon),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let expr = self.expr()?;
                self.expression_statement(expr)
            }
        }
    }

    fn expression_statement(&mut self, expr: Node<'a>) -> PResult<Node<'a>> {
        let semi = self.expect(SEMI)?;
        Ok(StmtExpression {
            position: pos::node_token(Some(&expr), &semi),
            expr: Some(expr),
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn static_var(&mut self) -> PResult<Node<'a>> {
        let var = self.expect(TokenId::T_VARIABLE)?;
        let var_pos = pos::token(&var);
        let var_node = Self::variable_node(self.arena, var);
        if let Some(equal) = self.eat(EQ) {
            let expr = self.expr()?;
            return Ok(StmtStaticVar {
                position: end_at_node(var_pos, &expr),
                var: Some(var_node),
                equal_tkn: Some(equal),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(StmtStaticVar {
            position: var_pos,
            var: Some(var_node),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `ExprVariable` of a T_VARIABLE token.
    #[inline]
    pub(super) fn variable_node(arena: &'a Arena, var: Token<'a>) -> Node<'a> {
        ExprVariable {
            position: pos::token(&var),
            name: Some(Self::ident(arena, var)),
            ..Default::default()
        }
        .node(arena)
    }

    pub(super) fn optional_expr(&mut self) -> PResult<Option<Node<'a>>> {
        if is_expr_start(self.kind) {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    /// `'(' expr ')'` of the control structures.
    fn paren_expr(&mut self) -> PResult<(Token<'a>, Node<'a>, Token<'a>)> {
        let open = self.expect(LPAREN)?;
        let expr = self.expr()?;
        let close = self.expect(RPAREN)?;
        Ok((open, expr, close))
    }

    fn stmt_list_node(arena: &'a Arena, stmts: Vec<'a, Node<'a>>) -> Node<'a> {
        StmtStmtList {
            position: pos::node_list(Some(&stmts)),
            stmts: Some(stmts),
            ..Default::default()
        }
        .node(arena)
    }

    /// `':' inner_statement_list T_ENDxxx ';'` of the alternative syntax. The list stays
    /// on the goyacc stack until the `;`, so an error there resumes the list.
    fn alt_block(
        &mut self,
        terms: Terms,
        end: TokenId,
    ) -> PResult<(Vec<'a, Node<'a>>, Token<'a>, Token<'a>)> {
        let mut stmts = Vec::new_in(self.arena);
        let mut recovering = false;
        loop {
            self.stmt_list(&mut stmts, terms, false, recovering)?;
            let end_tkn = self.expect(end)?;
            match self.expect(SEMI) {
                Ok(semi) => return Ok((stmts, end_tkn, semi)),
                Err(unwind) => {
                    if self.aborted {
                        return Err(unwind);
                    }
                    recovering = true;
                }
            }
        }
    }

    fn if_statement(&mut self) -> PResult<Node<'a>> {
        let if_tkn = self.bump();
        let (open, cond, close) = self.paren_expr()?;
        if self.at(COLON) {
            return self.alt_if_statement(if_tkn, open, cond, close);
        }
        let stmt = self.statement()?;
        let mut node = StmtIf {
            position: pos::token_node(&if_tkn, Some(&stmt)),
            if_tkn: Some(if_tkn),
            open_parenthesis_tkn: Some(open),
            cond: Some(cond),
            close_parenthesis_tkn: Some(close),
            stmt: Some(stmt),
            ..Default::default()
        };
        while self.at(TokenId::T_ELSEIF) {
            let elseif = self.bump();
            let (open, cond, close) = self.paren_expr()?;
            let stmt = self.statement()?;
            let start = node.position.unwrap_or_default();
            let end = stmt.position().unwrap_or_else(minus_one);
            node.position = Some(crate::position::Position::new(
                start.start_line,
                end.end_line,
                start.start_pos,
                end.end_pos,
            ));
            node.else_if
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(
                    StmtElseIf {
                        position: pos::token_node(&elseif, Some(&stmt)),
                        else_if_tkn: Some(elseif),
                        open_parenthesis_tkn: Some(open),
                        cond: Some(cond),
                        close_parenthesis_tkn: Some(close),
                        stmt: Some(stmt),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
        }
        if self.at(TokenId::T_ELSE) {
            let else_tkn = self.bump();
            let stmt = self.statement()?;
            let start = node.position.unwrap_or_default();
            let end = stmt.position().unwrap_or_else(minus_one);
            node.position = Some(crate::position::Position::new(
                start.start_line,
                end.end_line,
                start.start_pos,
                end.end_pos,
            ));
            node.r#else = Some(
                StmtElse {
                    position: pos::token_node(&else_tkn, Some(&stmt)),
                    else_tkn: Some(else_tkn),
                    stmt: Some(stmt),
                    ..Default::default()
                }
                .node(self.arena),
            );
        }
        Ok(node.node(self.arena))
    }

    fn alt_if_statement(
        &mut self,
        if_tkn: Token<'a>,
        open: Token<'a>,
        cond: Node<'a>,
        close: Token<'a>,
    ) -> PResult<Node<'a>> {
        let colon = self.bump();
        let mut stmts = Vec::new_in(self.arena);
        self.stmt_list(&mut stmts, TERM_ALT_IF, false, false)?;
        let mut node = StmtIf {
            position: pos::token_node_list(&if_tkn, Some(&stmts)),
            if_tkn: Some(if_tkn),
            open_parenthesis_tkn: Some(open),
            cond: Some(cond),
            close_parenthesis_tkn: Some(close),
            colon_tkn: Some(colon),
            stmt: Some(Self::stmt_list_node(self.arena, stmts)),
            ..Default::default()
        };
        while self.at(TokenId::T_ELSEIF) {
            let elseif = self.bump();
            let (open, cond, close) = self.paren_expr()?;
            let colon = self.expect(COLON)?;
            let mut stmts = Vec::new_in(self.arena);
            self.stmt_list(&mut stmts, TERM_ALT_IF, false, false)?;
            node.else_if
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(
                    StmtElseIf {
                        position: pos::token_node_list(&elseif, Some(&stmts)),
                        else_if_tkn: Some(elseif),
                        open_parenthesis_tkn: Some(open),
                        cond: Some(cond),
                        close_parenthesis_tkn: Some(close),
                        colon_tkn: Some(colon),
                        stmt: Some(Self::stmt_list_node(self.arena, stmts)),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
        }
        let (endif, semi) = if self.at(TokenId::T_ELSE) {
            let else_tkn = self.bump();
            let colon = self.expect(COLON)?;
            let (stmts, endif, semi) = self.alt_block(TERM_ENDIF, TokenId::T_ENDIF)?;
            node.r#else = Some(
                StmtElse {
                    position: pos::token_node_list(&else_tkn, Some(&stmts)),
                    else_tkn: Some(else_tkn),
                    colon_tkn: Some(colon),
                    stmt: Some(Self::stmt_list_node(self.arena, stmts)),
                    ..Default::default()
                }
                .node(self.arena),
            );
            (endif, semi)
        } else {
            let endif = self.expect(TokenId::T_ENDIF)?;
            let semi = self.expect(SEMI)?;
            (endif, semi)
        };
        let start = node.position.unwrap_or_default();
        let end = semi.position.unwrap_or_default();
        node.position = Some(crate::position::Position::new(
            start.start_line,
            end.end_line,
            start.start_pos,
            end.end_pos,
        ));
        node.end_if_tkn = Some(endif);
        node.semi_colon_tkn = Some(semi);
        Ok(node.node(self.arena))
    }

    fn while_statement(&mut self) -> PResult<Node<'a>> {
        let while_tkn = self.bump();
        let (open, cond, close) = self.paren_expr()?;
        let mut node = if self.at(COLON) {
            let colon = self.bump();
            let (stmts, end, semi) = self.alt_block(TERM_ENDWHILE, TokenId::T_ENDWHILE)?;
            StmtWhile {
                position: pos::tokens(&colon, &semi),
                colon_tkn: Some(colon),
                stmt: Some(Self::stmt_list_node(self.arena, stmts)),
                end_while_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtWhile {
                position: pos::node(Some(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = end_at(&while_tkn, node.position);
        node.while_tkn = Some(while_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.cond = Some(cond);
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn do_statement(&mut self) -> PResult<Node<'a>> {
        let do_tkn = self.bump();
        let stmt = self.statement()?;
        let while_tkn = self.expect(TokenId::T_WHILE)?;
        let (open, cond, close) = self.paren_expr()?;
        let semi = self.expect(SEMI)?;
        Ok(StmtDo {
            position: pos::tokens(&do_tkn, &semi),
            do_tkn: Some(do_tkn),
            stmt: Some(stmt),
            while_tkn: Some(while_tkn),
            open_parenthesis_tkn: Some(open),
            cond: Some(cond),
            close_parenthesis_tkn: Some(close),
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `for_exprs`.
    fn for_exprs(&mut self) -> PResult<SepList<'a>> {
        let mut list = SepList::default();
        if !is_expr_start(self.kind) && !self.at(TokenId::T_VOID_CAST) {
            return Ok(list);
        }
        loop {
            let item = if self.at(TokenId::T_VOID_CAST) {
                let cast = self.bump();
                let expr = self.expr()?;
                ExprCastVoid {
                    position: pos::token_node(&cast, Some(&expr)),
                    cast_tkn: Some(cast),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena)
            } else {
                self.expr()?
            };
            list.push(self.arena, item);
            match self.eat(COMMA) {
                Some(comma) => list.push_sep(self.arena, comma),
                None => return Ok(list),
            }
        }
    }

    fn for_statement(&mut self) -> PResult<Node<'a>> {
        let for_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let init = self.for_exprs()?;
        let init_semi = self.expect(SEMI)?;
        let cond = self.for_exprs()?;
        let cond_semi = self.expect(SEMI)?;
        let loop_exprs = self.for_exprs()?;
        let close = self.expect(RPAREN)?;
        let mut node = if self.at(COLON) {
            let colon = self.bump();
            let (stmts, end, semi) = self.alt_block(TERM_ENDFOR, TokenId::T_ENDFOR)?;
            StmtFor {
                position: pos::tokens(&colon, &semi),
                colon_tkn: Some(colon),
                stmt: Some(Self::stmt_list_node(self.arena, stmts)),
                end_for_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtFor {
                position: pos::node(Some(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = end_at(&for_tkn, node.position);
        node.for_tkn = Some(for_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.init = init.items;
        node.init_separator_tkns = init.seps;
        node.init_semi_colon_tkn = Some(init_semi);
        node.cond = cond.items;
        node.cond_separator_tkns = cond.seps;
        node.cond_semi_colon_tkn = Some(cond_semi);
        node.r#loop = loop_exprs.items;
        node.loop_separator_tkns = loop_exprs.seps;
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    /// `foreach_variable`; a by-reference variable comes back with its `&`.
    fn foreach_variable(&mut self) -> PResult<(Option<Token<'a>>, Node<'a>, bool)> {
        match self.kind {
            AMP => {
                let amp = self.bump();
                let var = self.variable()?;
                Ok((Some(amp), var, false))
            }
            TokenId::T_LIST => {
                let list = self.list_construct()?;
                Ok((None, list, false))
            }
            LBRACKET => {
                let (node, is_variable) = self.short_list_or_variable()?;
                Ok((None, node, is_variable))
            }
            _ => {
                let var = self.variable()?;
                Ok((None, var, true))
            }
        }
    }

    fn foreach_statement(&mut self) -> PResult<Node<'a>> {
        let foreach_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let expr = self.expr()?;
        let as_tkn = self.expect(TokenId::T_AS)?;
        let (mut amp, mut var, is_variable) = self.foreach_variable()?;
        let mut key = None;
        let mut double_arrow = None;
        if self.at(TokenId::T_DOUBLE_ARROW) {
            if amp.is_some() || !is_variable {
                return self.error();
            }
            double_arrow = Some(self.bump());
            key = Some(var);
            let (value_amp, value, _) = self.foreach_variable()?;
            amp = value_amp;
            var = value;
        }
        let close = self.expect(RPAREN)?;
        let mut node = if self.at(COLON) {
            let colon = self.bump();
            let (stmts, end, semi) = self.alt_block(TERM_ENDFOREACH, TokenId::T_ENDFOREACH)?;
            StmtForeach {
                position: pos::tokens(&colon, &semi),
                colon_tkn: Some(colon),
                stmt: Some(Self::stmt_list_node(self.arena, stmts)),
                end_foreach_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtForeach {
                position: pos::node(Some(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = end_at(&foreach_tkn, node.position);
        node.foreach_tkn = Some(foreach_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.expr = Some(expr);
        node.as_tkn = Some(as_tkn);
        node.key = key;
        node.double_arrow_tkn = double_arrow;
        node.ampersand_tkn = amp;
        node.var = Some(var);
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn switch_statement(&mut self) -> PResult<Node<'a>> {
        let switch_tkn = self.bump();
        let (open, cond, close) = self.paren_expr()?;
        let mut node = match self.kind {
            LBRACE => {
                let open_curly = self.bump();
                let case_separator = self.eat(SEMI);
                let cases = self.case_list()?;
                let close_curly = self.expect(RBRACE)?;
                StmtSwitch {
                    position: pos::tokens(&open_curly, &close_curly),
                    open_curly_bracket_tkn: Some(open_curly),
                    case_separator_tkn: case_separator,
                    cases,
                    close_curly_bracket_tkn: Some(close_curly),
                    ..Default::default()
                }
            }
            COLON => {
                let colon = self.bump();
                let case_separator = self.eat(SEMI);
                let cases = self.case_list()?;
                let end = self.expect(TokenId::T_ENDSWITCH)?;
                let semi = self.expect(SEMI)?;
                StmtSwitch {
                    position: pos::tokens(&colon, &semi),
                    colon_tkn: Some(colon),
                    case_separator_tkn: case_separator,
                    cases,
                    end_switch_tkn: Some(end),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
            }
            _ => return self.error(),
        };
        node.position = end_at(&switch_tkn, node.position);
        node.switch_tkn = Some(switch_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.cond = Some(cond);
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn case_list(&mut self) -> PResult<Option<Vec<'a, Node<'a>>>> {
        let mut cases: Option<Vec<'a, Node<'a>>> = None;
        loop {
            let case = match self.kind {
                TokenId::T_CASE => {
                    let case_tkn = self.bump();
                    let cond = self.expr()?;
                    let separator = self.case_separator()?;
                    let mut stmts = Vec::new_in(self.arena);
                    self.stmt_list(&mut stmts, TERM_CASE, false, false)?;
                    StmtCase {
                        position: pos::token_node_list(&case_tkn, Some(&stmts)),
                        case_tkn: Some(case_tkn),
                        cond: Some(cond),
                        case_separator_tkn: Some(separator),
                        stmts: Some(stmts),
                        ..Default::default()
                    }
                    .node(self.arena)
                }
                TokenId::T_DEFAULT => {
                    let default_tkn = self.bump();
                    let separator = self.case_separator()?;
                    let mut stmts = Vec::new_in(self.arena);
                    self.stmt_list(&mut stmts, TERM_CASE, false, false)?;
                    StmtDefault {
                        position: pos::token_node_list(&default_tkn, Some(&stmts)),
                        default_tkn: Some(default_tkn),
                        case_separator_tkn: Some(separator),
                        stmts: Some(stmts),
                        ..Default::default()
                    }
                    .node(self.arena)
                }
                _ => return Ok(cases),
            };
            cases
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(case);
        }
    }

    fn case_separator(&mut self) -> PResult<Token<'a>> {
        match self.kind {
            COLON | SEMI => Ok(self.bump()),
            _ => self.error(),
        }
    }

    /// `const_list` of `declare` and `const`: `T_STRING '=' expr`.
    fn const_list(&mut self) -> PResult<SepList<'a>> {
        let mut list = SepList::one(self.arena, self.const_decl()?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            list.push(self.arena, self.const_decl()?);
        }
        Ok(list)
    }

    fn const_decl(&mut self) -> PResult<Node<'a>> {
        let name = self.expect(TokenId::T_STRING)?;
        let equal = self.expect(EQ)?;
        let expr = self.expr()?;
        Ok(StmtConstant {
            position: pos::token_node(&name, Some(&expr)),
            name: Some(Self::ident(self.arena, name)),
            equal_tkn: Some(equal),
            expr: Some(expr),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn declare_statement(&mut self) -> PResult<Node<'a>> {
        let declare_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let consts = self.const_list()?;
        let close = self.expect(RPAREN)?;
        let mut node = if self.at(COLON) {
            let colon = self.bump();
            let (stmts, end, semi) = self.alt_block(TERM_ENDDECLARE, TokenId::T_ENDDECLARE)?;
            StmtDeclare {
                position: pos::tokens(&colon, &semi),
                colon_tkn: Some(colon),
                stmt: Some(Self::stmt_list_node(self.arena, stmts)),
                end_declare_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtDeclare {
                position: pos::node(Some(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = end_at(&declare_tkn, node.position);
        node.declare_tkn = Some(declare_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.consts = consts.items;
        node.separator_tkns = consts.seps;
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    /// `T_TRY '{' inner_statement_list '}' catch_list finally_statement`. The body
    /// list stays on the goyacc stack until the statement ends, so an error in a
    /// catch or finally header resumes the body.
    fn try_statement(&mut self) -> PResult<Node<'a>> {
        let try_tkn = self.bump();
        let open = self.expect(LBRACE)?;
        let mut stmts = Vec::new_in(self.arena);
        let mut recovering = false;
        let (close, catches, finally) = loop {
            self.stmt_list(&mut stmts, TERM_RBRACE, false, recovering)?;
            let close = self.expect(RBRACE)?;
            match self.catches_and_finally() {
                Ok((catches, finally)) => break (close, catches, finally),
                Err(unwind) => {
                    if self.aborted {
                        return Err(unwind);
                    }
                    recovering = true;
                }
            }
        };
        let position = match &finally {
            Some(finally) => pos::token_node(&try_tkn, Some(finally)),
            None => pos::token_node_list(&try_tkn, Some(&catches)),
        };
        Ok(StmtTry {
            position,
            try_tkn: Some(try_tkn),
            open_curly_bracket_tkn: Some(open),
            stmts: Some(stmts),
            close_curly_bracket_tkn: Some(close),
            catches: Some(catches),
            finally,
            ..Default::default()
        }
        .node(self.arena))
    }

    #[allow(clippy::type_complexity)]
    fn catches_and_finally(&mut self) -> PResult<(Vec<'a, Node<'a>>, Option<Node<'a>>)> {
        let mut catches = Vec::new_in(self.arena);
        while self.at(TokenId::T_CATCH) {
            let catch_tkn = self.bump();
            let open = self.expect(LPAREN)?;
            let mut types = bumpalo::vec![in self.arena; self.name()?];
            let mut seps = None;
            while let Some(pipe) = self.eat(PIPE) {
                push_sep(self.arena, &mut seps, pipe);
                types.push(self.name()?);
            }
            let var = self
                .eat(TokenId::T_VARIABLE)
                .map(|var| Self::variable_node(self.arena, var));
            let close = self.expect(RPAREN)?;
            let open_curly = self.expect(LBRACE)?;
            let mut stmts = Vec::new_in(self.arena);
            self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
            let close_curly = self.expect(RBRACE)?;
            catches.push(
                StmtCatch {
                    position: pos::tokens(&catch_tkn, &close_curly),
                    catch_tkn: Some(catch_tkn),
                    open_parenthesis_tkn: Some(open),
                    types: Some(types),
                    separator_tkns: seps,
                    var,
                    close_parenthesis_tkn: Some(close),
                    open_curly_bracket_tkn: Some(open_curly),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close_curly),
                    ..Default::default()
                }
                .node(self.arena),
            );
        }
        let finally = if self.at(TokenId::T_FINALLY) {
            let finally_tkn = self.bump();
            let open = self.expect(LBRACE)?;
            let mut stmts = Vec::new_in(self.arena);
            self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
            let close = self.expect(RBRACE)?;
            Some(
                StmtFinally {
                    position: pos::tokens(&finally_tkn, &close),
                    finally_tkn: Some(finally_tkn),
                    open_curly_bracket_tkn: Some(open),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena),
            )
        } else {
            None
        };
        Ok((catches, finally))
    }

    // ---- top statements ----

    fn const_statement(&mut self) -> PResult<Node<'a>> {
        let const_tkn = self.bump();
        let list = self.const_list()?;
        let semi = self.expect(SEMI)?;
        Ok(StmtConstList {
            position: pos::tokens(&const_tkn, &semi),
            const_tkn: Some(const_tkn),
            consts: list.items,
            separator_tkns: list.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn namespace_statement(&mut self) -> PResult<Node<'a>> {
        let ns_tkn = self.bump();
        if self.at(LBRACE) {
            let open = self.bump();
            let mut stmts = Vec::new_in(self.arena);
            self.stmt_list(&mut stmts, TERM_RBRACE, true, false)?;
            let close = self.expect(RBRACE)?;
            return Ok(StmtNamespace {
                position: pos::tokens(&ns_tkn, &close),
                ns_tkn: Some(ns_tkn),
                open_curly_bracket_tkn: Some(open),
                stmts: Some(stmts),
                close_curly_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena));
        }
        let list = match self.kind {
            TokenId::T_NAME_QUALIFIED => {
                let name = Self::name_qualified(self.arena, self.bump());
                SepList {
                    items: name.parts,
                    seps: name.separator_tkns,
                }
            }
            kind if is_identifier(kind) => {
                SepList::one(self.arena, Self::name_part(self.arena, self.bump()))
            }
            _ => return self.error(),
        };
        let name: Node<'a> = Name {
            position: pos::node_list(list.items.as_deref()),
            parts: list.items,
            separator_tkns: list.seps,
            ..Default::default()
        }
        .node(self.arena);
        match self.kind {
            SEMI => {
                let semi = self.bump();
                Ok(StmtNamespace {
                    position: pos::tokens(&ns_tkn, &semi),
                    ns_tkn: Some(ns_tkn),
                    name: Some(name),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            LBRACE => {
                let open = self.bump();
                let mut stmts = Vec::new_in(self.arena);
                self.stmt_list(&mut stmts, TERM_RBRACE, true, false)?;
                let close = self.expect(RBRACE)?;
                Ok(StmtNamespace {
                    position: pos::tokens(&ns_tkn, &close),
                    ns_tkn: Some(ns_tkn),
                    name: Some(name),
                    open_curly_bracket_tkn: Some(open),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.error(),
        }
    }

    /// `use_type`: `function` or `const` as an Identifier.
    fn use_type(&mut self) -> Option<Node<'a>> {
        match self.kind {
            TokenId::T_FUNCTION | TokenId::T_CONST => Some(Self::ident(self.arena, self.bump())),
            _ => None,
        }
    }

    /// `namespace_name`: T_STRING or T_NAME_QUALIFIED.
    fn namespace_name(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_STRING => Ok(Self::name_from_string(self.arena, self.bump())),
            TokenId::T_NAME_QUALIFIED => {
                Ok(Self::name_qualified(self.arena, self.bump()).node(self.arena))
            }
            _ => self.error(),
        }
    }

    /// `unprefixed_use_declaration`: `namespace_name [T_AS T_STRING]`.
    fn unprefixed_use(&mut self) -> PResult<StmtUse<'a>> {
        let name = self.namespace_name()?;
        self.use_alias(name)
    }

    fn use_alias(&mut self, name: Node<'a>) -> PResult<StmtUse<'a>> {
        if let Some(as_tkn) = self.eat(TokenId::T_AS) {
            let alias = self.expect(TokenId::T_STRING)?;
            return Ok(StmtUse {
                position: pos::node_token(Some(&name), &alias),
                r#use: Some(name),
                as_tkn: Some(as_tkn),
                alias: Some(Self::ident(self.arena, alias)),
                ..Default::default()
            });
        }
        Ok(StmtUse {
            position: pos::node(Some(&name)),
            r#use: Some(name),
            ..Default::default()
        })
    }

    /// `use_declaration`, its `legacy_namespace_name` already parsed unless it
    /// starts with a separate `\`.
    fn use_declaration(&mut self, name: Option<Node<'a>>) -> PResult<Node<'a>> {
        let name = match name {
            Some(name) => name,
            None => {
                if self.at(TokenId::T_NS_SEPARATOR) {
                    let separator = self.bump();
                    let mut decl = self.unprefixed_use()?;
                    decl.position = Some(position_from(&separator, decl.position));
                    decl.ns_separator_tkn = Some(separator);
                    return Ok(decl.node(self.arena));
                }
                self.legacy_namespace_name()?
            }
        };
        let mut decl = self.use_alias(name)?;
        if let Some(Node::NameFullyQualified(_)) = decl.r#use {
            let Some(Node::NameFullyQualified(fq)) = decl.r#use.take() else {
                unreachable!()
            };
            decl.ns_separator_tkn = fq.ns_separator_tkn;
            let mut position = fq.position;
            if let Some(position) = &mut position {
                position.start_pos += 1;
            }
            decl.r#use = Some(
                Name {
                    position,
                    parts: fq.parts.take(),
                    separator_tkns: fq.separator_tkns.take(),
                    ..Default::default()
                }
                .node(self.arena),
            );
        }
        Ok(decl.node(self.arena))
    }

    /// `legacy_namespace_name`: `namespace_name` or T_NAME_FULLY_QUALIFIED.
    fn legacy_namespace_name(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_NAME_FULLY_QUALIFIED => {
                Ok(Self::name_fully_qualified(self.arena, self.bump()).node(self.arena))
            }
            _ => self.namespace_name(),
        }
    }

    fn use_statement(&mut self) -> PResult<Node<'a>> {
        let use_tkn = self.bump();
        let use_type = self.use_type();
        let first = if self.at(TokenId::T_NS_SEPARATOR) {
            None
        } else {
            let prefix = self.legacy_namespace_name()?;
            if self.at(TokenId::T_NS_SEPARATOR) {
                return self.group_use(use_tkn, use_type, prefix);
            }
            Some(prefix)
        };
        let mut list = SepList::one(self.arena, self.use_declaration(first)?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            list.push(self.arena, self.use_declaration(None)?);
        }
        let semi = self.expect(SEMI)?;
        Ok(StmtUseList {
            position: pos::tokens(&use_tkn, &semi),
            use_tkn: Some(use_tkn),
            r#type: use_type,
            uses: list.items,
            separator_tkns: list.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `group_use_declaration` (with a `use_type`) or `mixed_group_use_declaration`.
    fn group_use(
        &mut self,
        use_tkn: Token<'a>,
        use_type: Option<Node<'a>>,
        prefix: Node<'a>,
    ) -> PResult<Node<'a>> {
        let ns_separator = self.bump();
        let open = self.expect(LBRACE)?;
        let mixed = use_type.is_none();
        let mut list = SepList::one(self.arena, self.group_use_item(mixed)?);
        let mut close = None;
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            if self.at(RBRACE) {
                close = Some(self.bump());
                break;
            }
            list.push(self.arena, self.group_use_item(mixed)?);
        }
        let close = match close {
            Some(close) => close,
            None => self.expect(RBRACE)?,
        };
        let semi = self.expect(SEMI)?;
        let mut node = StmtGroupUseList {
            position: pos::tokens(&use_tkn, &semi),
            use_tkn: Some(use_tkn),
            r#type: use_type,
            ns_separator_tkn: Some(ns_separator),
            open_curly_bracket_tkn: Some(open),
            uses: list.items,
            separator_tkns: list.seps,
            close_curly_bracket_tkn: Some(close),
            semi_colon_tkn: Some(semi),
            ..Default::default()
        };
        match prefix {
            Node::NameFullyQualified(fq) => {
                node.leading_ns_separator_tkn = fq.ns_separator_tkn;
                let mut position = fq.position;
                if let Some(position) = &mut position {
                    position.start_pos += 1;
                }
                node.prefix = Some(
                    Name {
                        position,
                        parts: fq.parts.take(),
                        separator_tkns: fq.separator_tkns.take(),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
            }
            prefix => node.prefix = Some(prefix),
        }
        Ok(node.node(self.arena))
    }

    /// `inline_use_declaration` (mixed) or `unprefixed_use_declaration`.
    fn group_use_item(&mut self, mixed: bool) -> PResult<Node<'a>> {
        if mixed && let Some(use_type) = self.use_type() {
            let mut decl = self.unprefixed_use()?;
            let decl_node = StmtNop {
                position: decl.position,
                ..Default::default()
            }
            .node(self.arena);
            decl.position = pos::nodes(Some(&use_type), Some(&decl_node));
            decl.r#type = Some(use_type);
            return Ok(decl.node(self.arena));
        }
        Ok(self.unprefixed_use()?.node(self.arena))
    }
}

/// Position from the start of `token` to the end of `end`, Go `NewTokenNodePosition`.
fn position_from(
    token: &Token<'_>,
    end: Option<crate::position::Position>,
) -> crate::position::Position {
    let start = token.position.unwrap_or_default();
    let end = end.unwrap_or_else(minus_one);
    crate::position::Position::new(start.start_line, end.end_line, start.start_pos, end.end_pos)
}

/// `NewTokenNodePosition(token, node)` where the node's position is `end`.
fn end_at(
    token: &Token<'_>,
    end: Option<crate::position::Position>,
) -> Option<crate::position::Position> {
    Some(position_from(token, end))
}

fn minus_one() -> crate::position::Position {
    crate::position::Position::new(-1, -1, -1, -1)
}

/// `NewTokenNodePosition` from a token position to the end of `node`.
fn end_at_node(
    start: Option<crate::position::Position>,
    node: &Node<'_>,
) -> Option<crate::position::Position> {
    let start = start.unwrap_or_default();
    let end = node.position().unwrap_or_else(minus_one);
    Some(crate::position::Position::new(
        start.start_line,
        end.end_line,
        start.start_pos,
        end.end_pos,
    ))
}
