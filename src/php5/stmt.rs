//! Statements, declarations and class members.

use crate::ast::*;
use crate::token::{Token, TokenId};

use super::parser::*;

fn is_alt_if_end(id: TokenId) -> bool {
    matches!(id, TokenId::T_ELSEIF | TokenId::T_ELSE | TokenId::T_ENDIF)
}

fn is_case_end(id: TokenId) -> bool {
    matches!(
        id,
        TokenId::T_CASE | TokenId::T_DEFAULT | RBRACE | TokenId::T_ENDSWITCH
    )
}

fn is_member_modifier(id: TokenId) -> bool {
    matches!(
        id,
        TokenId::T_PUBLIC
            | TokenId::T_PROTECTED
            | TokenId::T_PRIVATE
            | TokenId::T_STATIC
            | TokenId::T_ABSTRACT
            | TokenId::T_FINAL
    )
}

/// `foreach_variable`: a variable, possibly by reference.
enum ForeachVar<'a> {
    Plain(Node<'a>),
    Ref(&'a Token<'a>, Node<'a>),
}

impl<'a> Parser<'a> {
    pub fn parse_root(&mut self) -> PResult<Node<'a>> {
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        self.top_list_into(&mut stmts, depth, EOF)?;
        self.depth -= 1;
        // The end token carries no value: store a modified copy.
        let end: &'a Token<'a> = self.arena.alloc(Token {
            value: None,
            ..*self.tok
        });
        let position = span(stmts.first().and_then(pos), stmts.last().and_then(pos));
        Ok(Root {
            position,
            stmts: Some(stmts),
            end_tkn: Some(end),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn top_list_into(
        &mut self,
        stmts: &mut Vec<'a, Node<'a>>,
        depth: u32,
        end: TokenId,
    ) -> PResult<()> {
        loop {
            if self.cur == end {
                return Ok(());
            }
            match self.top_statement() {
                Ok(node) => stmts.push(node),
                Err(e) => {
                    if !self.recover(depth) {
                        return Err(e);
                    }
                }
            }
        }
    }

    /// Statements of an `inner_statement_list` until `end` matches.
    pub fn list_into(
        &mut self,
        stmts: &mut Vec<'a, Node<'a>>,
        depth: u32,
        end: impl Fn(TokenId) -> bool,
    ) -> PResult<()> {
        loop {
            if end(self.cur) {
                return Ok(());
            }
            match self.inner_statement() {
                Ok(node) => stmts.push(node),
                Err(e) => {
                    if !self.recover(depth) {
                        return Err(e);
                    }
                }
            }
        }
    }

    /// An `inner_statement_list` whose rule is reduced right after it ends.
    pub fn inner_list(&mut self, end: impl Fn(TokenId) -> bool) -> PResult<Vec<'a, Node<'a>>> {
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        let result = self.list_into(&mut stmts, depth, end);
        self.depth -= 1;
        result.map(|_| stmts)
    }

    /// `'{' inner_statement_list '}'`.
    pub fn block(&mut self) -> PResult<(&'a Token<'a>, Vec<'a, Node<'a>>, &'a Token<'a>)> {
        let open = self.expect(LBRACE)?;
        let stmts = self.inner_list(|id| id == RBRACE)?;
        let close = self.expect(RBRACE)?;
        Ok((open, stmts, close))
    }

    fn top_statement(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_NAMESPACE => {
                let ns = self.bump();
                match self.cur {
                    TokenId::T_STRING => {
                        let first = self.bump();
                        let name = self.namespace_name(first)?;
                        let name_node = Name {
                            position: span(
                                first_pos(name.items.as_ref()),
                                last_pos(name.items.as_ref()),
                            ),
                            parts: name.items,
                            separator_tkns: name.seps,
                            ..Default::default()
                        }
                        .node(self.arena);
                        if self.cur == LBRACE {
                            let open = self.bump();
                            let stmts = self.namespace_body()?;
                            let close = self.expect(RBRACE)?;
                            Ok(StmtNamespace {
                                position: span(ns.position, close.position),
                                ns_tkn: Some(ns),
                                name: Some(name_node),
                                open_curly_bracket_tkn: Some(open),
                                stmts: Some(stmts),
                                close_curly_bracket_tkn: Some(close),
                                ..Default::default()
                            }
                            .node(self.arena))
                        } else {
                            let semi = self.expect(SEMI)?;
                            Ok(StmtNamespace {
                                position: span(ns.position, semi.position),
                                ns_tkn: Some(ns),
                                name: Some(name_node),
                                semi_colon_tkn: Some(semi),
                                ..Default::default()
                            }
                            .node(self.arena))
                        }
                    }
                    LBRACE => {
                        let open = self.bump();
                        let stmts = self.namespace_body()?;
                        let close = self.expect(RBRACE)?;
                        Ok(StmtNamespace {
                            position: span(ns.position, close.position),
                            ns_tkn: Some(ns),
                            open_curly_bracket_tkn: Some(open),
                            stmts: Some(stmts),
                            close_curly_bracket_tkn: Some(close),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    _ => {
                        let operand = self.primary_from_namespace(ns)?;
                        self.expr_statement_from(operand)
                    }
                }
            }
            TokenId::T_USE => self.use_statement(),
            TokenId::T_CONST => {
                let mut list = self.const_list()?;
                let semi = self.expect(SEMI)?;
                list.position = span(list.position, semi.position);
                list.semi_colon_tkn = Some(semi);
                Ok(list.node(self.arena))
            }
            _ => self.inner_statement(),
        }
    }

    fn namespace_body(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        let result = self.top_list_into(&mut stmts, depth, RBRACE);
        self.depth -= 1;
        result.map(|_| stmts)
    }

    fn const_list(&mut self) -> PResult<StmtConstList<'a>> {
        let const_tkn = self.bump();
        let constant = self.constant()?;
        let mut list = StmtConstList {
            position: span(const_tkn.position, pos(&constant)),
            const_tkn: Some(const_tkn),
            consts: Some(bumpalo::vec![in self.arena; constant]),
            ..Default::default()
        };
        while let Some(comma) = self.eat(COMMA) {
            let constant = self.constant()?;
            list.position = span(list.position, pos(&constant));
            list.separator_tkns
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(comma);
            list.consts
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(constant);
        }
        Ok(list)
    }

    /// `T_STRING '=' static_scalar`.
    fn constant(&mut self) -> PResult<Node<'a>> {
        let name = self.expect(TokenId::T_STRING)?;
        let equal = self.expect(EQUAL)?;
        let expr = self.static_scalar()?;
        Ok(StmtConstant {
            position: span(name.position, pos(&expr)),
            name: Some(ident(self.arena, name)),
            equal_tkn: Some(equal),
            expr: Some(expr),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn use_statement(&mut self) -> PResult<Node<'a>> {
        let use_tkn = self.bump();
        let kind = match self.cur {
            TokenId::T_FUNCTION | TokenId::T_CONST => Some(ident(self.arena, self.bump())),
            _ => None,
        };
        let mut uses = SepList::one(self.arena, self.use_declaration()?);
        while let Some(comma) = self.eat(COMMA) {
            let decl = self.use_declaration()?;
            uses.push(self.arena, comma, decl);
        }
        let semi = self.expect(SEMI)?;
        Ok(StmtUseList {
            position: span(use_tkn.position, semi.position),
            use_tkn: Some(use_tkn),
            r#type: kind,
            uses: uses.items,
            separator_tkns: uses.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn use_declaration(&mut self) -> PResult<Node<'a>> {
        let ns_sep = self.eat(TokenId::T_NS_SEPARATOR);
        let first = self.expect(TokenId::T_STRING)?;
        let name = self.namespace_name(first)?;
        let name_pos = span(
            first_pos(name.items.as_ref()),
            last_pos(name.items.as_ref()),
        );
        let use_name = Name {
            position: name_pos,
            parts: name.items,
            separator_tkns: name.seps,
            ..Default::default()
        }
        .node(self.arena);
        let (as_tkn, alias) = match self.eat(TokenId::T_AS) {
            Some(as_tkn) => (Some(as_tkn), Some(self.expect(TokenId::T_STRING)?)),
            None => (None, None),
        };
        let position = match (&ns_sep, &alias) {
            (Some(sep), Some(alias)) => span(sep.position, alias.position),
            (Some(sep), None) => span(sep.position, name_pos),
            (None, Some(alias)) => span(name_pos, alias.position),
            (None, None) => span(name_pos, name_pos),
        };
        Ok(StmtUse {
            position,
            ns_separator_tkn: ns_sep,
            r#use: Some(use_name),
            as_tkn,
            alias: alias.map(|tkn| ident(self.arena, tkn)),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `namespace_name` after its first `T_STRING`.
    pub fn namespace_name(&mut self, first: &'a Token<'a>) -> PResult<SepList<'a>> {
        let mut list = SepList::one(self.arena, name_part(self.arena, first));
        while self.cur == TokenId::T_NS_SEPARATOR {
            let sep = self.bump();
            let part = self.expect(TokenId::T_STRING)?;
            list.push(self.arena, sep, name_part(self.arena, part));
        }
        Ok(list)
    }

    pub fn inner_statement(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_HALT_COMPILER => {
                let halt = self.bump();
                let open = self.expect(LPAREN)?;
                let close = self.expect(RPAREN)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtHaltCompiler {
                    position: span(halt.position, semi.position),
                    halt_compiler_tkn: Some(halt),
                    open_parenthesis_tkn: Some(open),
                    close_parenthesis_tkn: Some(close),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_FUNCTION => {
                let function = self.bump();
                let amp = self.eat(AMP);
                if self.cur == TokenId::T_STRING {
                    self.function_declaration(function, amp)
                } else {
                    let closure = self.closure(None, function, amp)?;
                    self.expr_statement_from((closure, false))
                }
            }
            TokenId::T_CLASS
            | TokenId::T_ABSTRACT
            | TokenId::T_FINAL
            | TokenId::T_TRAIT
            | TokenId::T_INTERFACE => self.class_declaration(),
            _ => self.statement(),
        }
    }

    fn function_declaration(
        &mut self,
        function: &'a Token<'a>,
        amp: Option<&'a Token<'a>>,
    ) -> PResult<Node<'a>> {
        let name = self.bump();
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let (open_curly, stmts, close_curly) = self.block()?;
        Ok(StmtFunction {
            position: span(function.position, close_curly.position),
            function_tkn: Some(function),
            ampersand_tkn: amp,
            name: Some(ident(self.arena, name)),
            open_parenthesis_tkn: Some(open),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(close),
            open_curly_bracket_tkn: Some(open_curly),
            stmts: Some(stmts),
            close_curly_bracket_tkn: Some(close_curly),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// The `statement` nonterminal.
    pub fn statement(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            LBRACE => {
                let (open, stmts, close) = self.block()?;
                Ok(StmtStmtList {
                    position: span(open.position, close.position),
                    open_curly_bracket_tkn: Some(open),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_IF => self.if_statement(),
            TokenId::T_WHILE => self.while_statement(),
            TokenId::T_DO => {
                let do_tkn = self.bump();
                let stmt = self.statement()?;
                let while_tkn = self.expect(TokenId::T_WHILE)?;
                let (open, cond, close) = self.parenthesis_expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtDo {
                    position: span(do_tkn.position, semi.position),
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
            TokenId::T_FOR => self.for_statement(),
            TokenId::T_SWITCH => self.switch_statement(),
            TokenId::T_BREAK => {
                let tkn = self.bump();
                let (expr, semi) = self.optional_expr_semi()?;
                Ok(StmtBreak {
                    position: span(tkn.position, semi.position),
                    break_tkn: Some(tkn),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_CONTINUE => {
                let tkn = self.bump();
                let (expr, semi) = self.optional_expr_semi()?;
                Ok(StmtContinue {
                    position: span(tkn.position, semi.position),
                    continue_tkn: Some(tkn),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_RETURN => {
                let tkn = self.bump();
                let (expr, semi) = self.optional_expr_semi()?;
                Ok(StmtReturn {
                    position: span(tkn.position, semi.position),
                    return_tkn: Some(tkn),
                    expr,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_YIELD => {
                let yield_tkn = self.bump();
                if self.starts_expr() {
                    let expr = self.yield_expr(yield_tkn)?;
                    let semi = self.expect(SEMI)?;
                    Ok(StmtExpression {
                        position: span(pos(&expr), semi.position),
                        expr: Some(expr),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    }
                    .node(self.arena))
                } else {
                    let expr = bare_yield(self.arena, yield_tkn);
                    self.expr_statement_from((expr, false))
                }
            }
            TokenId::T_GLOBAL => {
                let tkn = self.bump();
                let mut vars = SepList::one(self.arena, self.global_var()?);
                while let Some(comma) = self.eat(COMMA) {
                    let var = self.global_var()?;
                    vars.push(self.arena, comma, var);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtGlobal {
                    position: span(tkn.position, semi.position),
                    global_tkn: Some(tkn),
                    vars: vars.items,
                    separator_tkns: vars.seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_STATIC => {
                let static_tkn = self.bump();
                if self.cur != TokenId::T_VARIABLE {
                    let operand = self.primary_from_static(static_tkn)?;
                    return self.expr_statement_from(operand);
                }
                let mut vars = SepList::one(self.arena, self.static_var()?);
                while let Some(comma) = self.eat(COMMA) {
                    let var = self.static_var()?;
                    vars.push(self.arena, comma, var);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtStatic {
                    position: span(static_tkn.position, semi.position),
                    static_tkn: Some(static_tkn),
                    vars: vars.items,
                    separator_tkns: vars.seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_ECHO => {
                let tkn = self.bump();
                let mut exprs = SepList::one(self.arena, self.expr()?);
                while let Some(comma) = self.eat(COMMA) {
                    let expr = self.expr()?;
                    exprs.push(self.arena, comma, expr);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtEcho {
                    position: span(tkn.position, semi.position),
                    echo_tkn: Some(tkn),
                    exprs: exprs.items,
                    separator_tkns: exprs.seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_INLINE_HTML => {
                let tkn = self.bump();
                Ok(StmtInlineHtml {
                    position: span(tkn.position, tkn.position),
                    value: tkn.value,
                    inline_html_tkn: Some(tkn),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_UNSET => {
                let tkn = self.bump();
                let open = self.expect(LPAREN)?;
                let mut vars = SepList::one(self.arena, self.variable()?);
                while let Some(comma) = self.eat(COMMA) {
                    let var = self.variable()?;
                    vars.push(self.arena, comma, var);
                }
                let close = self.expect(RPAREN)?;
                let semi = self.expect(SEMI)?;
                Ok(StmtUnset {
                    position: span(tkn.position, semi.position),
                    unset_tkn: Some(tkn),
                    open_parenthesis_tkn: Some(open),
                    vars: vars.items,
                    separator_tkns: vars.seps,
                    close_parenthesis_tkn: Some(close),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_FOREACH => self.foreach_statement(),
            TokenId::T_DECLARE => self.declare_statement(),
            SEMI => {
                let semi = self.bump();
                Ok(StmtNop {
                    position: span(semi.position, semi.position),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_TRY => self.try_statement(),
            TokenId::T_THROW => {
                let tkn = self.bump();
                let expr = self.expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtThrow {
                    position: span(tkn.position, semi.position),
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
                // Go positions the label at the goto keyword.
                let label = Identifier {
                    position: span(tkn.position, tkn.position),
                    value: label.value,
                    identifier_tkn: Some(label),
                    ..Default::default()
                }
                .node(self.arena);
                Ok(StmtGoto {
                    position: span(tkn.position, semi.position),
                    goto_tkn: Some(tkn),
                    label: Some(label),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_STRING => {
                let name = self.bump();
                if self.cur == COLON {
                    let colon = self.bump();
                    return Ok(StmtLabel {
                        position: span(name.position, colon.position),
                        name: Some(ident(self.arena, name)),
                        colon_tkn: Some(colon),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let operand = self.primary_from_name(None, None, name)?;
                self.expr_statement_from(operand)
            }
            TokenId::T_FUNCTION => {
                let function = self.bump();
                let amp = self.eat(AMP);
                let closure = self.closure(None, function, amp)?;
                self.expr_statement_from((closure, false))
            }
            _ => {
                let expr = self.expr()?;
                let semi = self.expect(SEMI)?;
                Ok(StmtExpression {
                    position: span(pos(&expr), semi.position),
                    expr: Some(expr),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    /// `expr ';'` whose expression starts with an already parsed operand.
    fn expr_statement_from(&mut self, operand: (Node<'a>, bool)) -> PResult<Node<'a>> {
        let lhs = self.finish_operand(operand)?;
        let expr = self.expr_loop(lhs, 0)?;
        let semi = self.expect(SEMI)?;
        Ok(StmtExpression {
            position: span(pos(&expr), semi.position),
            expr: Some(expr),
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn optional_expr_semi(&mut self) -> PResult<(Option<Node<'a>>, &'a Token<'a>)> {
        if self.cur == SEMI {
            return Ok((None, self.bump()));
        }
        let expr = self.expr()?;
        let semi = self.expect(SEMI)?;
        Ok((Some(expr), semi))
    }

    fn global_var(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_VARIABLE => Ok(var_node(self.arena, self.bump())),
            DOLLAR => {
                let dollar = self.bump();
                if self.cur == LBRACE {
                    let open = self.bump();
                    let expr = self.expr()?;
                    let close = self.expect(RBRACE)?;
                    return Ok(ExprVariable {
                        position: span(dollar.position, close.position),
                        dollar_tkn: Some(dollar),
                        open_curly_bracket_tkn: Some(open),
                        name: Some(expr),
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let var = self.variable()?;
                Ok(ExprVariable {
                    position: span(dollar.position, pos(&var)),
                    dollar_tkn: Some(dollar),
                    name: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.error(),
        }
    }

    fn static_var(&mut self) -> PResult<Node<'a>> {
        let var = self.expect(TokenId::T_VARIABLE)?;
        let var_pos = var.position;
        let var = var_node(self.arena, var);
        if let Some(equal) = self.eat(EQUAL) {
            let expr = self.static_scalar()?;
            return Ok(StmtStaticVar {
                position: span(var_pos, pos(&expr)),
                var: Some(var),
                equal_tkn: Some(equal),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(StmtStaticVar {
            position: span(var_pos, var_pos),
            var: Some(var),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn if_statement(&mut self) -> PResult<Node<'a>> {
        let if_tkn = self.bump();
        let (open, cond, close) = self.parenthesis_expr()?;
        if self.cur == COLON {
            return self.alt_if(if_tkn, open, cond, close);
        }
        let stmt = self.statement()?;
        let mut else_ifs: Option<Vec<'a, Node<'a>>> = None;
        while self.cur == TokenId::T_ELSEIF {
            let tkn = self.bump();
            let (open, cond, close) = self.parenthesis_expr()?;
            let stmt = self.statement()?;
            else_ifs
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(
                    StmtElseIf {
                        position: span(tkn.position, pos(&stmt)),
                        else_if_tkn: Some(tkn),
                        open_parenthesis_tkn: Some(open),
                        cond: Some(cond),
                        close_parenthesis_tkn: Some(close),
                        stmt: Some(stmt),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
        }
        let else_node = match self.eat(TokenId::T_ELSE) {
            Some(tkn) => {
                let stmt = self.statement()?;
                Some(
                    StmtElse {
                        position: span(tkn.position, pos(&stmt)),
                        else_tkn: Some(tkn),
                        stmt: Some(stmt),
                        ..Default::default()
                    }
                    .node(self.arena),
                )
            }
            None => None,
        };
        let position = if let Some(else_node) = &else_node {
            span(if_tkn.position, pos(else_node))
        } else if else_ifs.as_ref().is_some_and(|list| !list.is_empty()) {
            span(if_tkn.position, last_pos(else_ifs.as_ref()))
        } else {
            span(if_tkn.position, pos(&stmt))
        };
        Ok(StmtIf {
            position,
            if_tkn: Some(if_tkn),
            open_parenthesis_tkn: Some(open),
            cond: Some(cond),
            close_parenthesis_tkn: Some(close),
            stmt: Some(stmt),
            else_if: else_ifs,
            r#else: else_node,
            ..Default::default()
        }
        .node(self.arena))
    }

    fn alt_if(
        &mut self,
        if_tkn: &'a Token<'a>,
        open: &'a Token<'a>,
        cond: Node<'a>,
        close: &'a Token<'a>,
    ) -> PResult<Node<'a>> {
        let colon = self.bump();
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        // The list stays on the Go parser stack until the whole statement is
        // reduced, so errors up to the final ';' resume it.
        let tail = loop {
            if let Err(e) = self.list_into(&mut stmts, depth, is_alt_if_end) {
                self.depth -= 1;
                return Err(e);
            }
            match self.alt_if_tail() {
                Ok(tail) => break tail,
                Err(e) => {
                    if !self.recover(depth) {
                        self.depth -= 1;
                        return Err(e);
                    }
                }
            }
        };
        self.depth -= 1;
        let (else_ifs, else_node, endif, semi) = tail;
        let stmt = StmtStmtList {
            position: span(stmts.first().and_then(pos), stmts.last().and_then(pos)),
            stmts: Some(stmts),
            ..Default::default()
        }
        .node(self.arena);
        Ok(StmtIf {
            position: span(if_tkn.position, semi.position),
            if_tkn: Some(if_tkn),
            open_parenthesis_tkn: Some(open),
            cond: Some(cond),
            close_parenthesis_tkn: Some(close),
            colon_tkn: Some(colon),
            stmt: Some(stmt),
            else_if: else_ifs,
            r#else: else_node,
            end_if_tkn: Some(endif),
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    #[allow(clippy::type_complexity)]
    fn alt_if_tail(
        &mut self,
    ) -> PResult<(
        Option<Vec<'a, Node<'a>>>,
        Option<Node<'a>>,
        &'a Token<'a>,
        &'a Token<'a>,
    )> {
        let mut else_ifs: Option<Vec<'a, Node<'a>>> = None;
        while self.cur == TokenId::T_ELSEIF {
            let tkn = self.bump();
            let (open, cond, close) = self.parenthesis_expr()?;
            let colon = self.expect(COLON)?;
            let stmts = self.inner_list(is_alt_if_end)?;
            let list_pos = span(stmts.first().and_then(pos), stmts.last().and_then(pos));
            let position = span(tkn.position, stmts.last().and_then(pos));
            else_ifs
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(
                    StmtElseIf {
                        position,
                        else_if_tkn: Some(tkn),
                        open_parenthesis_tkn: Some(open),
                        cond: Some(cond),
                        close_parenthesis_tkn: Some(close),
                        colon_tkn: Some(colon),
                        stmt: Some(
                            StmtStmtList {
                                position: list_pos,
                                stmts: Some(stmts),
                                ..Default::default()
                            }
                            .node(self.arena),
                        ),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
        }
        let else_node = match self.eat(TokenId::T_ELSE) {
            Some(tkn) => {
                let colon = self.expect(COLON)?;
                let stmts = self.inner_list(|id| id == TokenId::T_ENDIF)?;
                let list_pos = span(stmts.first().and_then(pos), stmts.last().and_then(pos));
                let position = span(tkn.position, stmts.last().and_then(pos));
                Some(
                    StmtElse {
                        position,
                        else_tkn: Some(tkn),
                        colon_tkn: Some(colon),
                        stmt: Some(
                            StmtStmtList {
                                position: list_pos,
                                stmts: Some(stmts),
                                ..Default::default()
                            }
                            .node(self.arena),
                        ),
                        ..Default::default()
                    }
                    .node(self.arena),
                )
            }
            None => None,
        };
        let endif = self.expect(TokenId::T_ENDIF)?;
        let semi = self.expect(SEMI)?;
        Ok((else_ifs, else_node, endif, semi))
    }

    /// `':' inner_statement_list END ';'`; the list survives until the ';'.
    fn alt_block(
        &mut self,
        end: TokenId,
    ) -> PResult<(
        &'a Token<'a>,
        Vec<'a, Node<'a>>,
        &'a Token<'a>,
        &'a Token<'a>,
    )> {
        let colon = self.bump();
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        let result = loop {
            if let Err(e) = self.list_into(&mut stmts, depth, |id| id == end) {
                break Err(e);
            }
            let end_tkn = self.bump();
            match self.expect(SEMI) {
                Ok(semi) => break Ok((end_tkn, semi)),
                Err(e) => {
                    if !self.recover(depth) {
                        break Err(e);
                    }
                }
            }
        };
        self.depth -= 1;
        let (end_tkn, semi) = result?;
        Ok((colon, stmts, end_tkn, semi))
    }

    fn while_statement(&mut self) -> PResult<Node<'a>> {
        let while_tkn = self.bump();
        let (open, cond, close) = self.parenthesis_expr()?;
        let mut node = if self.cur == COLON {
            let (colon, stmts, end, semi) = self.alt_block(TokenId::T_ENDWHILE)?;
            StmtWhile {
                position: span(colon.position, semi.position),
                colon_tkn: Some(colon),
                stmt: Some(stmt_list(self.arena, stmts)),
                end_while_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtWhile {
                position: span(pos(&stmt), pos(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = span(while_tkn.position, node.position);
        node.while_tkn = Some(while_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.cond = Some(cond);
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn for_statement(&mut self) -> PResult<Node<'a>> {
        let for_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let init = self.for_expr(SEMI)?;
        let init_semi = self.expect(SEMI)?;
        let cond = self.for_expr(SEMI)?;
        let cond_semi = self.expect(SEMI)?;
        let step = self.for_expr(RPAREN)?;
        let close = self.expect(RPAREN)?;
        let mut node = if self.cur == COLON {
            let (colon, stmts, end, semi) = self.alt_block(TokenId::T_ENDFOR)?;
            StmtFor {
                position: span(colon.position, semi.position),
                colon_tkn: Some(colon),
                stmt: Some(stmt_list(self.arena, stmts)),
                end_for_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtFor {
                position: span(pos(&stmt), pos(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = span(for_tkn.position, node.position);
        node.for_tkn = Some(for_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.init = init.items;
        node.init_separator_tkns = init.seps;
        node.init_semi_colon_tkn = Some(init_semi);
        node.cond = cond.items;
        node.cond_separator_tkns = cond.seps;
        node.cond_semi_colon_tkn = Some(cond_semi);
        node.r#loop = step.items;
        node.loop_separator_tkns = step.seps;
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn for_expr(&mut self, end: TokenId) -> PResult<SepList<'a>> {
        if self.cur == end {
            return Ok(SepList::default());
        }
        let mut list = SepList::one(self.arena, self.expr()?);
        while let Some(comma) = self.eat(COMMA) {
            let expr = self.expr()?;
            list.push(self.arena, comma, expr);
        }
        Ok(list)
    }

    fn switch_statement(&mut self) -> PResult<Node<'a>> {
        let switch_tkn = self.bump();
        let (open, cond, close) = self.parenthesis_expr()?;
        let mut node = match self.cur {
            LBRACE => {
                let open_curly = self.bump();
                let separator = self.eat(SEMI);
                let cases = self.case_list()?;
                let close_curly = self.expect(RBRACE)?;
                StmtSwitch {
                    position: span(open_curly.position, close_curly.position),
                    open_curly_bracket_tkn: Some(open_curly),
                    case_separator_tkn: separator,
                    cases,
                    close_curly_bracket_tkn: Some(close_curly),
                    ..Default::default()
                }
            }
            COLON => {
                let colon = self.bump();
                let separator = self.eat(SEMI);
                let cases = self.case_list()?;
                let end = self.expect(TokenId::T_ENDSWITCH)?;
                let semi = self.expect(SEMI)?;
                StmtSwitch {
                    position: span(colon.position, semi.position),
                    colon_tkn: Some(colon),
                    case_separator_tkn: separator,
                    cases,
                    end_switch_tkn: Some(end),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
            }
            _ => return self.error(),
        };
        node.position = span(switch_tkn.position, node.position);
        node.switch_tkn = Some(switch_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.cond = Some(cond);
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn case_list(&mut self) -> PResult<Option<Vec<'a, Node<'a>>>> {
        let mut cases: Option<Vec<'a, Node<'a>>> = None;
        loop {
            match self.cur {
                TokenId::T_CASE => {
                    let tkn = self.bump();
                    let cond = self.expr()?;
                    let separator = self.case_separator()?;
                    let stmts = self.inner_list(is_case_end)?;
                    let position = span(tkn.position, stmts.last().and_then(pos));
                    cases.get_or_insert_with(|| Vec::new_in(self.arena)).push(
                        StmtCase {
                            position,
                            case_tkn: Some(tkn),
                            cond: Some(cond),
                            case_separator_tkn: Some(separator),
                            stmts: Some(stmts),
                            ..Default::default()
                        }
                        .node(self.arena),
                    );
                }
                TokenId::T_DEFAULT => {
                    let tkn = self.bump();
                    let separator = self.case_separator()?;
                    let stmts = self.inner_list(is_case_end)?;
                    let position = span(tkn.position, stmts.last().and_then(pos));
                    cases.get_or_insert_with(|| Vec::new_in(self.arena)).push(
                        StmtDefault {
                            position,
                            default_tkn: Some(tkn),
                            case_separator_tkn: Some(separator),
                            stmts: Some(stmts),
                            ..Default::default()
                        }
                        .node(self.arena),
                    );
                }
                _ => return Ok(cases),
            }
        }
    }

    fn case_separator(&mut self) -> PResult<&'a Token<'a>> {
        match self.cur {
            COLON | SEMI => Ok(self.bump()),
            _ => self.error(),
        }
    }

    fn foreach_statement(&mut self) -> PResult<Node<'a>> {
        let foreach_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let expr = self.expr()?;
        let as_tkn = self.expect(TokenId::T_AS)?;
        let first = self.foreach_variable()?;
        let second = match self.eat(TokenId::T_DOUBLE_ARROW) {
            Some(arrow) => Some((arrow, self.foreach_variable()?)),
            None => None,
        };
        let close = self.expect(RPAREN)?;
        let mut node = if self.cur == COLON {
            let (colon, stmts, end, semi) = self.alt_block(TokenId::T_ENDFOREACH)?;
            StmtForeach {
                position: span(colon.position, semi.position),
                colon_tkn: Some(colon),
                stmt: Some(stmt_list(self.arena, stmts)),
                end_foreach_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtForeach {
                position: span(pos(&stmt), pos(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = span(foreach_tkn.position, node.position);
        node.foreach_tkn = Some(foreach_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.expr = Some(expr);
        node.as_tkn = Some(as_tkn);
        node.close_parenthesis_tkn = Some(close);
        let var = match second {
            Some((arrow, var)) => {
                node.double_arrow_tkn = Some(arrow);
                node.key = Some(match first {
                    ForeachVar::Plain(key) => key,
                    ForeachVar::Ref(amp, key) => {
                        self.semantic_error("Key element cannot be a reference", amp.position);
                        key
                    }
                });
                var
            }
            None => first,
        };
        match var {
            ForeachVar::Plain(var) => node.var = Some(var),
            ForeachVar::Ref(amp, var) => {
                node.ampersand_tkn = Some(amp);
                node.var = Some(var);
            }
        }
        Ok(node.node(self.arena))
    }

    fn foreach_variable(&mut self) -> PResult<ForeachVar<'a>> {
        match self.cur {
            AMP => {
                let amp = self.bump();
                let var = self.variable()?;
                Ok(ForeachVar::Ref(amp, var))
            }
            TokenId::T_LIST => {
                let list = self.list_expr(true)?;
                Ok(ForeachVar::Plain(list))
            }
            _ => Ok(ForeachVar::Plain(self.variable()?)),
        }
    }

    fn declare_statement(&mut self) -> PResult<Node<'a>> {
        let declare_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let mut consts = SepList::one(self.arena, self.constant()?);
        while let Some(comma) = self.eat(COMMA) {
            let constant = self.constant()?;
            consts.push(self.arena, comma, constant);
        }
        let close = self.expect(RPAREN)?;
        let mut node = if self.cur == COLON {
            let (colon, stmts, end, semi) = self.alt_block(TokenId::T_ENDDECLARE)?;
            StmtDeclare {
                position: span(colon.position, semi.position),
                colon_tkn: Some(colon),
                stmt: Some(stmt_list(self.arena, stmts)),
                end_declare_tkn: Some(end),
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
        } else {
            let stmt = self.statement()?;
            StmtDeclare {
                position: span(pos(&stmt), pos(&stmt)),
                stmt: Some(stmt),
                ..Default::default()
            }
        };
        node.position = span(declare_tkn.position, node.position);
        node.declare_tkn = Some(declare_tkn);
        node.open_parenthesis_tkn = Some(open);
        node.consts = consts.items;
        node.separator_tkns = consts.seps;
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn try_statement(&mut self) -> PResult<Node<'a>> {
        let try_tkn = self.bump();
        let open = self.expect(LBRACE)?;
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        // The try body stays on the Go parser stack until the catches and the
        // finally block are reduced, so errors in those resume it.
        let result = loop {
            if let Err(e) = self.list_into(&mut stmts, depth, |id| id == RBRACE) {
                break Err(e);
            }
            let close = self.bump();
            match self.catches_and_finally() {
                Ok((catches, finally)) => break Ok((close, catches, finally)),
                Err(e) => {
                    if !self.recover(depth) {
                        break Err(e);
                    }
                }
            }
        };
        self.depth -= 1;
        let (close, catches, finally) = result?;
        let position = match &finally {
            Some(finally) => span(try_tkn.position, pos(finally)),
            None => span(try_tkn.position, catches.last().and_then(pos)),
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
        let catches = if self.cur == TokenId::T_CATCH {
            self.catch_statement()?
        } else {
            Vec::new_in(self.arena)
        };
        let finally = match self.eat(TokenId::T_FINALLY) {
            Some(tkn) => {
                let (open, stmts, close) = self.block()?;
                Some(
                    StmtFinally {
                        position: span(tkn.position, close.position),
                        finally_tkn: Some(tkn),
                        open_curly_bracket_tkn: Some(open),
                        stmts: Some(stmts),
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                )
            }
            None => None,
        };
        Ok((catches, finally))
    }

    /// `catch_statement`; the first catch body stays on the Go parser stack
    /// until the additional catches are reduced.
    fn catch_statement(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let (catch_tkn, open, class, var, close) = self.catch_header()?;
        let open_curly = self.expect(LBRACE)?;
        self.depth += 1;
        let depth = self.depth;
        let mut stmts = Vec::new_in(self.arena);
        let result = loop {
            if let Err(e) = self.list_into(&mut stmts, depth, |id| id == RBRACE) {
                break Err(e);
            }
            let close_curly = self.bump();
            match self.additional_catches() {
                Ok(more) => break Ok((close_curly, more)),
                Err(e) => {
                    if !self.recover(depth) {
                        break Err(e);
                    }
                }
            }
        };
        self.depth -= 1;
        let (close_curly, more) = result?;
        let mut catches = Vec::with_capacity_in(1 + more.len(), self.arena);
        catches.push(
            StmtCatch {
                position: span(catch_tkn.position, close_curly.position),
                catch_tkn: Some(catch_tkn),
                open_parenthesis_tkn: Some(open),
                types: Some(bumpalo::vec![in self.arena; class]),
                var: Some(var),
                close_parenthesis_tkn: Some(close),
                open_curly_bracket_tkn: Some(open_curly),
                stmts: Some(stmts),
                close_curly_bracket_tkn: Some(close_curly),
                ..Default::default()
            }
            .node(self.arena),
        );
        catches.extend(more);
        Ok(catches)
    }

    #[allow(clippy::type_complexity)]
    fn catch_header(
        &mut self,
    ) -> PResult<(
        &'a Token<'a>,
        &'a Token<'a>,
        Node<'a>,
        Node<'a>,
        &'a Token<'a>,
    )> {
        let catch_tkn = self.bump();
        let open = self.expect(LPAREN)?;
        let class = self.fully_qualified_class_name()?;
        let var = var_node(self.arena, self.expect(TokenId::T_VARIABLE)?);
        let close = self.expect(RPAREN)?;
        Ok((catch_tkn, open, class, var, close))
    }

    fn additional_catches(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let mut catches = Vec::new_in(self.arena);
        while self.cur == TokenId::T_CATCH {
            let (catch_tkn, open, class, var, close) = self.catch_header()?;
            let (open_curly, stmts, close_curly) = self.block()?;
            catches.push(
                StmtCatch {
                    position: span(catch_tkn.position, close_curly.position),
                    catch_tkn: Some(catch_tkn),
                    open_parenthesis_tkn: Some(open),
                    types: Some(bumpalo::vec![in self.arena; class]),
                    var: Some(var),
                    close_parenthesis_tkn: Some(close),
                    open_curly_bracket_tkn: Some(open_curly),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close_curly),
                    ..Default::default()
                }
                .node(self.arena),
            );
        }
        Ok(catches)
    }

    /// `parameter_list`.
    pub fn parameter_list(&mut self) -> PResult<SepList<'a>> {
        if self.cur == RPAREN {
            return Ok(SepList::default());
        }
        let mut list = SepList::one(self.arena, self.parameter()?);
        while let Some(comma) = self.eat(COMMA) {
            let param = self.parameter()?;
            list.push(self.arena, comma, param);
        }
        Ok(list)
    }

    fn parameter(&mut self) -> PResult<Node<'a>> {
        let ty = match self.cur {
            TokenId::T_ARRAY | TokenId::T_CALLABLE => Some(ident(self.arena, self.bump())),
            TokenId::T_STRING | TokenId::T_NAMESPACE | TokenId::T_NS_SEPARATOR => {
                Some(self.fully_qualified_class_name()?)
            }
            _ => None,
        };
        let amp = self.eat(AMP);
        let variadic = self.eat(TokenId::T_ELLIPSIS);
        let var = self.expect(TokenId::T_VARIABLE)?;
        let var_pos = var.position;
        let var = var_node(self.arena, var);
        let start = if let Some(ty) = &ty {
            pos(ty)
        } else if let Some(amp) = &amp {
            amp.position
        } else if let Some(variadic) = &variadic {
            variadic.position
        } else {
            var_pos
        };
        let (equal, default, end) = match self.eat(EQUAL) {
            Some(equal) => {
                let default = self.expr()?;
                let end = pos(&default);
                (Some(equal), Some(default), end)
            }
            None => (None, None, var_pos),
        };
        Ok(Parameter {
            position: span(start, end),
            r#type: ty,
            ampersand_tkn: amp,
            variadic_tkn: variadic,
            var: Some(var),
            equal_tkn: equal,
            default_value: default,
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `fully_qualified_class_name`.
    pub fn fully_qualified_class_name(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_STRING => {
                let first = self.bump();
                let name = self.namespace_name(first)?;
                Ok(Name {
                    position: span(
                        first_pos(name.items.as_ref()),
                        last_pos(name.items.as_ref()),
                    ),
                    parts: name.items,
                    separator_tkns: name.seps,
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_NAMESPACE => {
                let ns = self.bump();
                let sep = self.expect(TokenId::T_NS_SEPARATOR)?;
                let first = self.expect(TokenId::T_STRING)?;
                let name = self.namespace_name(first)?;
                Ok(name_relative(self.arena, ns, sep, name))
            }
            TokenId::T_NS_SEPARATOR => {
                let sep = self.bump();
                let first = self.expect(TokenId::T_STRING)?;
                let name = self.namespace_name(first)?;
                Ok(name_fully_qualified(self.arena, sep, name))
            }
            _ => self.error(),
        }
    }

    fn class_declaration(&mut self) -> PResult<Node<'a>> {
        if self.cur == TokenId::T_INTERFACE {
            return self.interface_declaration();
        }
        let (start_pos, modifiers, class_tkn, trait_tkn) = match self.cur {
            TokenId::T_CLASS => {
                let class = self.bump();
                (class.position, None, Some(class), None)
            }
            TokenId::T_TRAIT => {
                let tkn = self.bump();
                (tkn.position, None, None, Some(tkn))
            }
            _ => {
                let modifier = self.bump();
                let class = self.expect(TokenId::T_CLASS)?;
                (
                    modifier.position,
                    Some(bumpalo::vec![in self.arena; ident(self.arena, modifier)]),
                    Some(class),
                    None,
                )
            }
        };
        let name = self.expect(TokenId::T_STRING)?;
        let extends = match self.eat(TokenId::T_EXTENDS) {
            Some(tkn) => Some((tkn, self.fully_qualified_class_name()?)),
            None => None,
        };
        let implements = match self.eat(TokenId::T_IMPLEMENTS) {
            Some(tkn) => Some((tkn, self.interface_list()?)),
            None => None,
        };
        let open = self.expect(LBRACE)?;
        let stmts = self.class_statement_list()?;
        let close = self.expect(RBRACE)?;
        let position = span(start_pos, close.position);
        if let Some(trait_tkn) = trait_tkn {
            if let Some((tkn, class)) = &extends {
                self.semantic_error(
                    "A trait cannot extend a class. Traits can only be composed from other traits with the 'use' keyword",
                    span(tkn.position, pos(class)),
                );
            }
            if let Some((tkn, list)) = &implements {
                self.semantic_error(
                    "A trait cannot implement an interface",
                    span(tkn.position, last_pos(list.items.as_ref())),
                );
            }
            return Ok(StmtTrait {
                position,
                trait_tkn: Some(trait_tkn),
                name: Some(ident(self.arena, name)),
                open_curly_bracket_tkn: Some(open),
                stmts: Some(stmts),
                close_curly_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena));
        }
        let mut node = StmtClass {
            position,
            modifiers,
            class_tkn,
            name: Some(ident(self.arena, name)),
            open_curly_bracket_tkn: Some(open),
            stmts: Some(stmts),
            close_curly_bracket_tkn: Some(close),
            ..Default::default()
        };
        if let Some((tkn, class)) = extends {
            node.extends_tkn = Some(tkn);
            node.extends = Some(class);
        }
        if let Some((tkn, list)) = implements {
            node.implements_tkn = Some(tkn);
            node.implements = list.items;
            node.implements_separator_tkns = list.seps;
        }
        Ok(node.node(self.arena))
    }

    fn interface_declaration(&mut self) -> PResult<Node<'a>> {
        let interface = self.bump();
        let name = self.expect(TokenId::T_STRING)?;
        let extends = match self.eat(TokenId::T_EXTENDS) {
            Some(tkn) => Some((tkn, self.interface_list()?)),
            None => None,
        };
        let open = self.expect(LBRACE)?;
        let stmts = self.class_statement_list()?;
        let close = self.expect(RBRACE)?;
        let mut node = StmtInterface {
            position: span(interface.position, close.position),
            interface_tkn: Some(interface),
            name: Some(ident(self.arena, name)),
            open_curly_bracket_tkn: Some(open),
            stmts: Some(stmts),
            close_curly_bracket_tkn: Some(close),
            ..Default::default()
        };
        if let Some((tkn, list)) = extends {
            node.extends_tkn = Some(tkn);
            node.extends = list.items;
            node.extends_separator_tkns = list.seps;
        }
        Ok(node.node(self.arena))
    }

    fn interface_list(&mut self) -> PResult<SepList<'a>> {
        let mut list = SepList::one(self.arena, self.fully_qualified_class_name()?);
        while let Some(comma) = self.eat(COMMA) {
            let name = self.fully_qualified_class_name()?;
            list.push(self.arena, comma, name);
        }
        Ok(list)
    }

    fn class_statement_list(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let mut stmts = Vec::new_in(self.arena);
        while self.cur != RBRACE {
            stmts.push(self.class_statement()?);
        }
        Ok(stmts)
    }

    fn class_statement(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_CONST => {
                let const_tkn = self.bump();
                let constant = self.constant()?;
                let mut list = StmtClassConstList {
                    const_tkn: Some(const_tkn),
                    consts: Some(bumpalo::vec![in self.arena; constant]),
                    ..Default::default()
                };
                while let Some(comma) = self.eat(COMMA) {
                    let constant = self.constant()?;
                    list.separator_tkns
                        .get_or_insert_with(|| Vec::new_in(self.arena))
                        .push(comma);
                    list.consts
                        .get_or_insert_with(|| Vec::new_in(self.arena))
                        .push(constant);
                }
                let semi = self.expect(SEMI)?;
                list.position = span(
                    list.const_tkn.as_ref().and_then(|t| t.position),
                    semi.position,
                );
                list.semi_colon_tkn = Some(semi);
                Ok(list.node(self.arena))
            }
            TokenId::T_USE => self.trait_use(),
            TokenId::T_VAR => {
                let var = self.bump();
                self.property_list(bumpalo::vec![in self.arena; ident(self.arena, var)])
            }
            _ => {
                let mut modifiers = Vec::new_in(self.arena);
                while is_member_modifier(self.cur) {
                    modifiers.push(ident(self.arena, self.bump()));
                }
                if self.cur == TokenId::T_FUNCTION {
                    let modifiers = if modifiers.is_empty() {
                        None
                    } else {
                        Some(modifiers)
                    };
                    return self.method(modifiers);
                }
                if !modifiers.is_empty() && self.cur == TokenId::T_VARIABLE {
                    return self.property_list(modifiers);
                }
                self.error()
            }
        }
    }

    fn property_list(&mut self, modifiers: Vec<'a, Node<'a>>) -> PResult<Node<'a>> {
        let mut props = SepList::one(self.arena, self.property()?);
        while let Some(comma) = self.eat(COMMA) {
            let prop = self.property()?;
            props.push(self.arena, comma, prop);
        }
        let semi = self.expect(SEMI)?;
        Ok(StmtPropertyList {
            position: span(modifiers.first().and_then(pos), semi.position),
            modifiers: Some(modifiers),
            props: props.items,
            separator_tkns: props.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn property(&mut self) -> PResult<Node<'a>> {
        let var = self.expect(TokenId::T_VARIABLE)?;
        let var_pos = var.position;
        let var = var_node(self.arena, var);
        if let Some(equal) = self.eat(EQUAL) {
            let expr = self.static_scalar()?;
            return Ok(StmtProperty {
                position: span(var_pos, pos(&expr)),
                var: Some(var),
                equal_tkn: Some(equal),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(StmtProperty {
            position: span(var_pos, var_pos),
            var: Some(var),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn method(&mut self, modifiers: Option<Vec<'a, Node<'a>>>) -> PResult<Node<'a>> {
        let function = self.bump();
        let amp = self.eat(AMP);
        let name = self.expect(TokenId::T_STRING)?;
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let body = match self.cur {
            SEMI => {
                let semi = self.bump();
                StmtNop {
                    position: span(semi.position, semi.position),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena)
            }
            LBRACE => {
                let (open, stmts, close) = self.block()?;
                StmtStmtList {
                    position: span(open.position, close.position),
                    open_curly_bracket_tkn: Some(open),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena)
            }
            _ => return self.error(),
        };
        let position = match &modifiers {
            Some(list) => span(list.first().and_then(pos), pos(&body)),
            None => span(function.position, pos(&body)),
        };
        Ok(StmtClassMethod {
            position,
            modifiers,
            function_tkn: Some(function),
            ampersand_tkn: amp,
            name: Some(ident(self.arena, name)),
            open_parenthesis_tkn: Some(open),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(close),
            stmt: Some(body),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn trait_use(&mut self) -> PResult<Node<'a>> {
        let use_tkn = self.bump();
        let mut traits = SepList::one(self.arena, self.fully_qualified_class_name()?);
        while let Some(comma) = self.eat(COMMA) {
            let name = self.fully_qualified_class_name()?;
            traits.push(self.arena, comma, name);
        }
        let mut node = StmtTraitUse {
            use_tkn: Some(use_tkn),
            traits: traits.items,
            separator_tkns: traits.seps,
            ..Default::default()
        };
        let end = match self.cur {
            SEMI => {
                let semi = self.bump();
                let end = semi.position;
                node.semi_colon_tkn = Some(semi);
                end
            }
            LBRACE => {
                let open = self.bump();
                let mut adaptations: Option<Vec<'a, Node<'a>>> = None;
                while self.cur != RBRACE {
                    let adaptation = self.trait_adaptation()?;
                    adaptations
                        .get_or_insert_with(|| Vec::new_in(self.arena))
                        .push(adaptation);
                }
                let close = self.bump();
                let end = close.position;
                node.open_curly_bracket_tkn = Some(open);
                node.adaptations = adaptations;
                node.close_curly_bracket_tkn = Some(close);
                end
            }
            _ => return self.error(),
        };
        node.position = span(node.use_tkn.as_ref().and_then(|t| t.position), end);
        Ok(node.node(self.arena))
    }

    fn trait_adaptation(&mut self) -> PResult<Node<'a>> {
        // trait_method_reference: T_STRING, or a class name '::' T_STRING
        let (ref_pos, trait_name, double_colon, method) = match self.cur {
            TokenId::T_STRING => {
                let first = self.bump();
                if matches!(
                    self.cur,
                    TokenId::T_NS_SEPARATOR | TokenId::T_PAAMAYIM_NEKUDOTAYIM
                ) {
                    let name = self.namespace_name(first)?;
                    let class = Name {
                        position: span(
                            first_pos(name.items.as_ref()),
                            last_pos(name.items.as_ref()),
                        ),
                        parts: name.items,
                        separator_tkns: name.seps,
                        ..Default::default()
                    }
                    .node(self.arena);
                    self.method_reference_tail(class)?
                } else {
                    let position = span(first.position, first.position);
                    (position, None, None, ident(self.arena, first))
                }
            }
            TokenId::T_NAMESPACE | TokenId::T_NS_SEPARATOR => {
                let class = self.fully_qualified_class_name()?;
                self.method_reference_tail(class)?
            }
            _ => return self.error(),
        };
        if trait_name.is_some() && self.cur == TokenId::T_INSTEADOF {
            let insteadof = self.bump();
            let mut list = SepList::one(self.arena, self.fully_qualified_class_name()?);
            while let Some(comma) = self.eat(COMMA) {
                let name = self.fully_qualified_class_name()?;
                list.push(self.arena, comma, name);
            }
            let semi = self.expect(SEMI)?;
            return Ok(StmtTraitUsePrecedence {
                position: span(ref_pos, last_pos(list.items.as_ref())),
                r#trait: trait_name,
                double_colon_tkn: double_colon,
                method: Some(method),
                insteadof_tkn: Some(insteadof),
                insteadof: list.items,
                separator_tkns: list.seps,
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
            .node(self.arena));
        }
        let as_tkn = self.expect(TokenId::T_AS)?;
        let mut node = StmtTraitUseAlias {
            r#trait: trait_name,
            double_colon_tkn: double_colon,
            method: Some(method),
            as_tkn: Some(as_tkn),
            ..Default::default()
        };
        if is_member_modifier(self.cur) {
            let modifier = ident(self.arena, self.bump());
            if self.cur == TokenId::T_STRING {
                let alias = self.bump();
                node.position = span(ref_pos, alias.position);
                node.alias = Some(ident(self.arena, alias));
            } else {
                node.position = span(ref_pos, pos(&modifier));
            }
            node.modifier = Some(modifier);
        } else {
            let alias = self.expect(TokenId::T_STRING)?;
            node.position = span(ref_pos, alias.position);
            node.alias = Some(ident(self.arena, alias));
        }
        node.semi_colon_tkn = Some(self.expect(SEMI)?);
        Ok(node.node(self.arena))
    }

    #[allow(clippy::type_complexity)]
    fn method_reference_tail(
        &mut self,
        class: Node<'a>,
    ) -> PResult<(
        Option<crate::position::Position>,
        Option<Node<'a>>,
        Option<&'a Token<'a>>,
        Node<'a>,
    )> {
        let double_colon = self.expect(TokenId::T_PAAMAYIM_NEKUDOTAYIM)?;
        let method = self.expect(TokenId::T_STRING)?;
        let position = span(pos(&class), method.position);
        Ok((
            position,
            Some(class),
            Some(double_colon),
            ident(self.arena, method),
        ))
    }
}

pub(super) fn name_part<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    NamePart {
        position: span(token.position, token.position),
        value: token.value,
        string_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

pub(super) fn name_relative<'a>(
    arena: &'a Arena,
    ns: &'a Token<'a>,
    sep: &'a Token<'a>,
    name: SepList<'a>,
) -> Node<'a> {
    NameRelative {
        position: span(ns.position, last_pos(name.items.as_ref())),
        ns_tkn: Some(ns),
        ns_separator_tkn: Some(sep),
        parts: name.items,
        separator_tkns: name.seps,
        ..Default::default()
    }
    .node(arena)
}

pub(super) fn name_fully_qualified<'a>(
    arena: &'a Arena,
    sep: &'a Token<'a>,
    name: SepList<'a>,
) -> Node<'a> {
    NameFullyQualified {
        position: span(sep.position, last_pos(name.items.as_ref())),
        ns_separator_tkn: Some(sep),
        parts: name.items,
        separator_tkns: name.seps,
        ..Default::default()
    }
    .node(arena)
}

/// Variable node for a `T_VARIABLE` token.
pub(super) fn var_node<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    let position = span(token.position, token.position);
    ExprVariable {
        position,
        name: Some(ident(arena, token)),
        ..Default::default()
    }
    .node(arena)
}

pub(super) fn bare_yield<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    ExprYield {
        position: span(token.position, token.position),
        yield_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

/// Statement list of an alternative syntax block.
fn stmt_list<'a>(arena: &'a Arena, stmts: Vec<'a, Node<'a>>) -> Node<'a> {
    StmtStmtList {
        position: span(stmts.first().and_then(pos), stmts.last().and_then(pos)),
        stmts: Some(stmts),
        ..Default::default()
    }
    .node(arena)
}
