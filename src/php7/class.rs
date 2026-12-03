//! Functions, closures, classes, interfaces and traits.

use super::build::*;
use super::parser::*;
use crate::ast::*;
use crate::token::{Token, TokenId};

impl<'a> Parser<'a> {
    /// `'(' parameter_list ')'`.
    fn parameter_list(&mut self) -> R<(Token<'a>, SepList<'a>, Token<'a>)> {
        let o = self.expect(LPAREN)?;
        let mut params = SepList::default();
        if self.id() != RPAREN {
            params = SepList::one(self.arena, self.parameter()?);
            while self.id() == COMMA {
                let sep = self.bump();
                let param = self.parameter()?;
                params.push(self.arena, sep, param);
            }
        }
        let c = self.expect(RPAREN)?;
        Ok((o, params, c))
    }

    fn parameter(&mut self) -> R<Node<'a>> {
        let ty = self.optional_type()?;
        let amp = self.eat(AMP);
        let dots = self.eat(TokenId::T_ELLIPSIS);
        let v = self.expect(TokenId::T_VARIABLE)?;
        if self.id() == EQ {
            let eq = self.bump();
            let default = self.expr()?;
            return Ok(parameter(
                self.arena,
                ty,
                amp,
                dots,
                v,
                Some(eq),
                Some(default),
            ));
        }
        Ok(parameter(self.arena, ty, amp, dots, v, None, None))
    }

    /// `optional_type`.
    fn optional_type(&mut self) -> R<Option<Node<'a>>> {
        match self.id() {
            QUESTION
            | TokenId::T_ARRAY
            | TokenId::T_CALLABLE
            | TokenId::T_STRING
            | TokenId::T_NAMESPACE
            | TokenId::T_NS_SEPARATOR => Ok(Some(self.type_expr()?)),
            _ => Ok(None),
        }
    }

    /// `type_expr`.
    fn type_expr(&mut self) -> R<Node<'a>> {
        if self.id() == QUESTION {
            let q = self.bump();
            let ty = self.type_name()?;
            return Ok(Nullable {
                position: tok_node(&q, ty.position()),
                question_tkn: Some(q),
                expr: Some(ty),
                ..Default::default()
            }
            .node(self.arena));
        }
        self.type_name()
    }

    /// `type`.
    fn type_name(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_ARRAY | TokenId::T_CALLABLE => Ok(ident(self.arena, self.bump())),
            _ => self.name(),
        }
    }

    /// `return_type`.
    fn return_type(&mut self) -> R<ReturnType<'a>> {
        if self.id() != COLON {
            return Ok(ReturnType::default());
        }
        let colon = self.bump();
        Ok(ReturnType {
            colon: Some(colon),
            ty: Some(self.type_expr()?),
        })
    }

    /// `'{' inner_statement_list '}'`.
    #[allow(clippy::type_complexity)]
    fn body(&mut self) -> R<(Token<'a>, Option<Vec<'a, Node<'a>>>, Token<'a>)> {
        let o = self.expect(LBRACE)?;
        let stmts = self.inner_statement_list()?;
        let c = self.expect(RBRACE)?;
        Ok((o, stmts, c))
    }

    /// `function_declaration_statement`.
    pub fn function_declaration(&mut self) -> R<Node<'a>> {
        let f = self.bump();
        let amp = self.eat(AMP);
        let nm = self.expect(TokenId::T_STRING)?;
        let (o, params, c) = self.parameter_list()?;
        let ret = self.return_type()?;
        let (oc, stmts, cc) = self.body()?;
        Ok(StmtFunction {
            position: toks(&f, &cc),
            function_tkn: Some(f),
            ampersand_tkn: amp,
            name: Some(ident(self.arena, nm)),
            open_parenthesis_tkn: Some(o),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(c),
            colon_tkn: ret.colon,
            return_type: ret.ty,
            open_curly_bracket_tkn: Some(oc),
            stmts,
            close_curly_bracket_tkn: Some(cc),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `inline_function`: a closure or an arrow function.
    pub fn inline_function(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let amp = self.eat(AMP);
        let (o, params, c) = self.parameter_list()?;
        if k.id == TokenId::T_FN {
            let ret = self.return_type()?;
            let arrow = self.expect(TokenId::T_DOUBLE_ARROW)?;
            let expr = self.expr_bp(8)?;
            return Ok(ExprArrowFunction {
                position: tok_node(&k, expr.position()),
                fn_tkn: Some(k),
                ampersand_tkn: amp,
                open_parenthesis_tkn: Some(o),
                params: params.items,
                separator_tkns: params.seps,
                close_parenthesis_tkn: Some(c),
                colon_tkn: ret.colon,
                return_type: ret.ty,
                double_arrow_tkn: Some(arrow),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        if k.id != TokenId::T_FUNCTION {
            return Err(Fail);
        }
        let mut closure = ExprClosure::default();
        if self.id() == TokenId::T_USE {
            closure.use_tkn = Some(self.bump());
            closure.use_open_parenthesis_tkn = Some(self.expect(LPAREN)?);
            let mut uses = SepList::one(self.arena, self.lexical_var()?);
            while self.id() == COMMA {
                let sep = self.bump();
                let u = self.lexical_var()?;
                uses.push(self.arena, sep, u);
            }
            closure.uses = uses.items;
            closure.use_separator_tkns = uses.seps;
            closure.use_close_parenthesis_tkn = Some(self.expect(RPAREN)?);
        }
        let ret = self.return_type()?;
        let (oc, stmts, cc) = self.body()?;
        closure.position = toks(&k, &cc);
        closure.function_tkn = Some(k);
        closure.ampersand_tkn = amp;
        closure.open_parenthesis_tkn = Some(o);
        closure.params = params.items;
        closure.separator_tkns = params.seps;
        closure.close_parenthesis_tkn = Some(c);
        closure.colon_tkn = ret.colon;
        closure.return_type = ret.ty;
        closure.open_curly_bracket_tkn = Some(oc);
        closure.stmts = stmts;
        closure.close_curly_bracket_tkn = Some(cc);
        Ok(closure.node(self.arena))
    }

    fn lexical_var(&mut self) -> R<Node<'a>> {
        if self.id() == AMP {
            let amp = self.bump();
            let v = self.expect(TokenId::T_VARIABLE)?;
            return Ok(ExprClosureUse {
                position: toks(&amp, &v),
                ampersand_tkn: Some(amp),
                var: Some(var(self.arena, v)),
                ..Default::default()
            }
            .node(self.arena));
        }
        let v = self.expect(TokenId::T_VARIABLE)?;
        Ok(ExprClosureUse {
            position: tok(&v),
            var: Some(var(self.arena, v)),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `extends_from` and `implements_list` into `class`.
    fn class_head(&mut self, class: &mut StmtClass<'a>) -> R<()> {
        if self.id() == TokenId::T_EXTENDS {
            class.extends_tkn = Some(self.bump());
            class.extends = Some(self.name()?);
        }
        if self.id() == TokenId::T_IMPLEMENTS {
            class.implements_tkn = Some(self.bump());
            let names = self.name_list()?;
            class.implements = names.items;
            class.implements_separator_tkns = names.seps;
        }
        Ok(())
    }

    /// `class_declaration_statement`.
    pub fn class_declaration(&mut self) -> R<Node<'a>> {
        let mut mods = None;
        while matches!(self.id(), TokenId::T_ABSTRACT | TokenId::T_FINAL) {
            push_node(self.arena, &mut mods, ident(self.arena, self.bump()));
        }
        let k = self.expect(TokenId::T_CLASS)?;
        let nm = self.expect(TokenId::T_STRING)?;
        let mut class = StmtClass {
            name: Some(ident(self.arena, nm)),
            ..Default::default()
        };
        self.class_head(&mut class)?;
        let (oc, stmts, cc) = self.class_body()?;
        class.position = opt_list_toks(&mods, &k, &cc);
        class.modifiers = mods;
        class.class_tkn = Some(k);
        class.open_curly_bracket_tkn = Some(oc);
        class.stmts = stmts;
        class.close_curly_bracket_tkn = Some(cc);
        Ok(class.node(self.arena))
    }

    /// `anonymous_class`.
    pub fn anonymous_class(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let mut class = StmtClass::default();
        if self.id() == LPAREN {
            let args = self.argument_list()?;
            class.open_parenthesis_tkn = args.open;
            class.args = args.args;
            class.separator_tkns = args.seps;
            class.close_parenthesis_tkn = args.close;
        }
        self.class_head(&mut class)?;
        let (oc, stmts, cc) = self.class_body()?;
        class.position = toks(&k, &cc);
        class.class_tkn = Some(k);
        class.open_curly_bracket_tkn = Some(oc);
        class.stmts = stmts;
        class.close_curly_bracket_tkn = Some(cc);
        Ok(class.node(self.arena))
    }

    /// `trait_declaration_statement`.
    pub fn trait_declaration(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let nm = self.expect(TokenId::T_STRING)?;
        let (oc, stmts, cc) = self.class_body()?;
        Ok(StmtTrait {
            position: toks(&k, &cc),
            trait_tkn: Some(k),
            name: Some(ident(self.arena, nm)),
            open_curly_bracket_tkn: Some(oc),
            stmts,
            close_curly_bracket_tkn: Some(cc),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `interface_declaration_statement`.
    pub fn interface_declaration(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let nm = self.expect(TokenId::T_STRING)?;
        let mut iface = StmtInterface {
            name: Some(ident(self.arena, nm)),
            ..Default::default()
        };
        if self.id() == TokenId::T_EXTENDS {
            iface.extends_tkn = Some(self.bump());
            let names = self.name_list()?;
            iface.extends = names.items;
            iface.extends_separator_tkns = names.seps;
        }
        let (oc, stmts, cc) = self.class_body()?;
        iface.position = toks(&k, &cc);
        iface.interface_tkn = Some(k);
        iface.open_curly_bracket_tkn = Some(oc);
        iface.stmts = stmts;
        iface.close_curly_bracket_tkn = Some(cc);
        Ok(iface.node(self.arena))
    }

    /// `'{' class_statement_list '}'`.
    #[allow(clippy::type_complexity)]
    fn class_body(&mut self) -> R<(Token<'a>, Option<Vec<'a, Node<'a>>>, Token<'a>)> {
        let o = self.expect(LBRACE)?;
        let mut stmts = Vec::new_in(self.arena);
        while self.id() != RBRACE {
            stmts.push(self.class_statement()?);
        }
        let c = self.bump();
        Ok((o, Some(stmts), c))
    }

    fn class_statement(&mut self) -> R<Node<'a>> {
        let mut mods = None;
        match self.id() {
            TokenId::T_USE => return self.trait_use(),
            TokenId::T_VAR => {
                mods = Some(bumpalo::vec![in self.arena; ident(self.arena, self.bump())])
            }
            _ => {
                while is_member_modifier(self.id()) {
                    push_node(self.arena, &mut mods, ident(self.arena, self.bump()));
                }
            }
        }
        match self.id() {
            TokenId::T_CONST if !is_t_var(&mods) => {
                let k = self.bump();
                let mut consts = SepList::one(self.arena, self.const_decl(true)?);
                while self.id() == COMMA {
                    let sep = self.bump();
                    let decl = self.const_decl(true)?;
                    consts.push(self.arena, sep, decl);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtClassConstList {
                    position: opt_list_toks(&mods, &k, &semi),
                    modifiers: mods,
                    const_tkn: Some(k),
                    consts: consts.items,
                    separator_tkns: consts.seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_FUNCTION if !is_t_var(&mods) => self.method(mods),
            _ => {
                if mods.is_none() {
                    return Err(Fail);
                }
                let ty = self.optional_type()?;
                let mut props = SepList::one(self.arena, self.property()?);
                while self.id() == COMMA {
                    let sep = self.bump();
                    let prop = self.property()?;
                    props.push(self.arena, sep, prop);
                }
                let semi = self.expect(SEMI)?;
                Ok(StmtPropertyList {
                    position: list_tok(&mods, &semi),
                    modifiers: mods,
                    r#type: ty,
                    props: props.items,
                    separator_tkns: props.seps,
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    fn property(&mut self) -> R<Node<'a>> {
        let v = self.expect(TokenId::T_VARIABLE)?;
        if self.id() == EQ {
            let eq = self.bump();
            let expr = self.expr()?;
            return Ok(StmtProperty {
                position: tok_node(&v, expr.position()),
                var: Some(var(self.arena, v)),
                equal_tkn: Some(eq),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(StmtProperty {
            position: tok(&v),
            var: Some(var(self.arena, v)),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn method(&mut self, mods: Option<Vec<'a, Node<'a>>>) -> R<Node<'a>> {
        let k = self.bump();
        let amp = self.eat(AMP);
        let nm = self.identifier()?;
        let (o, params, c) = self.parameter_list()?;
        let ret = self.return_type()?;
        let body: Node<'a> = match self.id() {
            SEMI => nop(self.arena, self.bump()),
            LBRACE => {
                let (oc, stmts, cc) = self.body()?;
                StmtStmtList {
                    position: toks(&oc, &cc),
                    open_curly_bracket_tkn: Some(oc),
                    stmts,
                    close_curly_bracket_tkn: Some(cc),
                    ..Default::default()
                }
                .node(self.arena)
            }
            _ => return Err(Fail),
        };
        let position = if mods.is_some() {
            list_node(&mods, body.position())
        } else {
            tok_node(&k, body.position())
        };
        Ok(StmtClassMethod {
            position,
            modifiers: mods,
            function_tkn: Some(k),
            ampersand_tkn: amp,
            name: Some(ident(self.arena, nm)),
            open_parenthesis_tkn: Some(o),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(c),
            colon_tkn: ret.colon,
            return_type: ret.ty,
            stmt: Some(body),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `T_USE name_list trait_adaptations`.
    fn trait_use(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        let traits = self.name_list()?;
        let mut stmt = StmtTraitUse {
            traits: traits.items,
            separator_tkns: traits.seps,
            ..Default::default()
        };
        match self.id() {
            SEMI => {
                let semi = self.bump();
                stmt.position = toks(&k, &semi);
                stmt.semi_colon_tkn = Some(semi);
            }
            LBRACE => {
                let o = self.bump();
                let mut list = None;
                while self.id() != RBRACE {
                    push_node(self.arena, &mut list, self.trait_adaptation()?);
                }
                let c = self.bump();
                stmt.position = toks(&k, &c);
                stmt.open_curly_bracket_tkn = Some(o);
                stmt.adaptations = list;
                stmt.close_curly_bracket_tkn = Some(c);
            }
            _ => return Err(Fail),
        }
        stmt.use_tkn = Some(k);
        Ok(stmt.node(self.arena))
    }

    /// `trait_adaptation`.
    fn trait_adaptation(&mut self) -> R<Node<'a>> {
        let absolute = match self.id() {
            TokenId::T_NS_SEPARATOR => true,
            TokenId::T_STRING => matches!(
                self.peek(1),
                TokenId::T_PAAMAYIM_NEKUDOTAYIM | TokenId::T_NS_SEPARATOR
            ),
            TokenId::T_NAMESPACE => self.peek(1) == TokenId::T_NS_SEPARATOR,
            _ => false,
        };
        let r = if absolute {
            let class = self.name()?;
            let dc = self.expect(TokenId::T_PAAMAYIM_NEKUDOTAYIM)?;
            let m = self.identifier()?;
            MethodRef {
                pos: node_tok(class.position(), &m),
                r#trait: Some(class),
                double_colon: Some(dc),
                method: Some(ident(self.arena, m)),
            }
        } else {
            let m = self.identifier()?;
            MethodRef {
                pos: tok(&m),
                r#trait: None,
                double_colon: None,
                method: Some(ident(self.arena, m)),
            }
        };
        if absolute && self.id() == TokenId::T_INSTEADOF {
            let k = self.bump();
            let names = self.name_list()?;
            let semi = self.expect(SEMI)?;
            return Ok(StmtTraitUsePrecedence {
                position: node_list(r.pos, &names.items),
                r#trait: r.r#trait,
                double_colon_tkn: r.double_colon,
                method: r.method,
                insteadof_tkn: Some(k),
                insteadof: names.items,
                separator_tkns: names.seps,
                semi_colon_tkn: Some(semi),
                ..Default::default()
            }
            .node(self.arena));
        }
        let k = self.expect(TokenId::T_AS)?;
        let mut alias = StmtTraitUseAlias {
            r#trait: r.r#trait,
            double_colon_tkn: r.double_colon,
            method: r.method,
            as_tkn: Some(k),
            ..Default::default()
        };
        let id = self.id();
        if id == TokenId::T_STRING || is_reserved_non_modifier(id) {
            let a = self.bump();
            alias.position = node_tok(r.pos, &a);
            alias.alias = Some(ident(self.arena, a));
        } else if is_member_modifier(id) {
            let modifier = ident(self.arena, self.bump());
            if self.id() == TokenId::T_STRING || is_semi_reserved(self.id()) {
                let a = self.bump();
                alias.position = node_tok(r.pos, &a);
                alias.alias = Some(ident(self.arena, a));
            } else {
                alias.position = nodes(r.pos, modifier.position());
            }
            alias.modifier = Some(modifier);
        } else {
            return Err(Fail);
        }
        alias.semi_colon_tkn = Some(self.expect(SEMI)?);
        Ok(alias.node(self.arena))
    }
}

/// Whether the modifiers are the single `var` keyword.
#[inline]
fn is_t_var(mods: &Option<Vec<Node<'_>>>) -> bool {
    matches!(mods, Some(m) if m.len() == 1 && matches!(&m[0], Node::Identifier(i) if i.identifier_tkn.as_ref().is_some_and(|t| t.id == TokenId::T_VAR)))
}
