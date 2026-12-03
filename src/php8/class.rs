//! Declarations: functions, classes, interfaces, traits, enums and their members,
//! plus attributes, parameters and types.

use crate::ast::*;
use crate::pos_builder as pos;
use crate::position::Position;
use crate::token::{Token, TokenId};

use super::names::is_name;
use super::stmt::{SepList, push_sep};
use super::*;

/// Go `ArgumentList` helper node.
#[derive(Default)]
pub(super) struct ArgList<'a> {
    pub(super) position: Option<Position>,
    pub(super) open: Option<Token<'a>>,
    pub(super) args: Option<Vec<'a, Node<'a>>>,
    pub(super) seps: Option<Vec<'a, Token<'a>>>,
    pub(super) close: Option<Token<'a>>,
}

impl<'a> ArgList<'a> {
    /// End of the list for position building: a node spanning it.
    pub(super) fn end_node(&self, arena: &'a Arena) -> Node<'a> {
        StmtNop {
            position: self.position,
            ..Default::default()
        }
        .node(arena)
    }
}

/// Go `ReturnType` helper node.
#[derive(Default)]
pub(super) struct ReturnType<'a> {
    pub(super) colon: Option<Token<'a>>,
    pub(super) ty: Option<Node<'a>>,
}

/// `TraitMethodRef` helper node.
struct TraitMethodRef<'a> {
    position: Option<Position>,
    r#trait: Option<Node<'a>>,
    double_colon: Option<Token<'a>>,
    method: Option<Node<'a>>,
}

/// A node standing for a helper's position in position building.
#[inline]
pub(super) fn span<'a>(arena: &'a Arena, position: Option<Position>) -> Node<'a> {
    StmtNop {
        position,
        ..Default::default()
    }
    .node(arena)
}

#[inline]
fn is_type_start(kind: TokenId) -> bool {
    matches!(
        kind,
        QUESTION | LPAREN | TokenId::T_ARRAY | TokenId::T_CALLABLE | TokenId::T_STATIC
    ) || is_name(kind)
}

impl<'a> Parser<'a> {
    // ---- attributes ----

    /// `attributes`: one or more `#[...]` groups.
    pub(super) fn attributes(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let mut groups = Vec::with_capacity_in(1, self.arena);
        while self.at(TokenId::T_ATTRIBUTE) {
            let open = self.bump();
            let mut list = SepList::one(self.arena, self.attribute_decl()?);
            while let Some(comma) = self.eat(COMMA) {
                list.push_sep(self.arena, comma);
                if self.at(RBRACKET) {
                    break;
                }
                list.push(self.arena, self.attribute_decl()?);
            }
            let close = self.expect(RBRACKET)?;
            groups.push(
                AttributeGroup {
                    position: pos::tokens(&open, &close),
                    open_attribute_tkn: Some(open),
                    attrs: list.items,
                    separator_tkns: list.seps,
                    close_attribute_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena),
            );
        }
        Ok(groups)
    }

    fn attribute_decl(&mut self) -> PResult<Node<'a>> {
        let name = self.class_name()?;
        if self.at(LPAREN) {
            let args = self.argument_list()?;
            return Ok(Attribute {
                position: pos::nodes(Some(&name), Some(&args.end_node(self.arena))),
                name: Some(name),
                open_parenthesis_tkn: args.open,
                args: args.args,
                separator_tkns: args.seps,
                close_parenthesis_tkn: args.close,
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(Attribute {
            position: pos::node(Some(&name)),
            name: Some(name),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `class_name`: `static` or a name.
    pub(super) fn class_name(&mut self) -> PResult<Node<'a>> {
        if self.at(TokenId::T_STATIC) {
            return Ok(Self::ident(self.arena, self.bump()));
        }
        self.name()
    }

    pub(super) fn name_list(&mut self) -> PResult<SepList<'a>> {
        let mut list = SepList::one(self.arena, self.name()?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            list.push(self.arena, self.name()?);
        }
        Ok(list)
    }

    // ---- functions ----

    /// `returns_ref`.
    #[inline]
    pub(super) fn returns_ref(&mut self) -> Option<Token<'a>> {
        match self.kind {
            AMP | TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG => Some(self.bump()),
            _ => None,
        }
    }

    pub(super) fn function_declaration(
        &mut self,
        attrs: Option<Vec<'a, Node<'a>>>,
    ) -> PResult<Node<'a>> {
        let function = self.bump();
        let amp = self.returns_ref();
        let name = self.expect(TokenId::T_STRING)?;
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let ret = self.return_type()?;
        let open_curly = self.expect(LBRACE)?;
        let mut stmts = Vec::new_in(self.arena);
        self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
        let close_curly = self.expect(RBRACE)?;
        Ok(StmtFunction {
            position: pos::tokens(&function, &close_curly),
            attr_groups: attrs,
            function_tkn: Some(function),
            ampersand_tkn: amp,
            name: Some(Self::ident(self.arena, name)),
            open_parenthesis_tkn: Some(open),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(close),
            colon_tkn: ret.colon,
            return_type: ret.ty,
            open_curly_bracket_tkn: Some(open_curly),
            stmts: Some(stmts),
            close_curly_bracket_tkn: Some(close_curly),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `return_type`.
    pub(super) fn return_type(&mut self) -> PResult<ReturnType<'a>> {
        match self.eat(COLON) {
            Some(colon) => Ok(ReturnType {
                colon: Some(colon),
                ty: Some(self.type_expr()?),
            }),
            None => Ok(ReturnType::default()),
        }
    }

    /// `parameter_list`, after `(`.
    pub(super) fn parameter_list(&mut self) -> PResult<SepList<'a>> {
        let mut list = SepList::default();
        if self.at(RPAREN) {
            return Ok(list);
        }
        list.push(self.arena, self.parameter()?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            if self.is_parameter_start() {
                list.push(self.arena, self.parameter()?);
            }
        }
        Ok(list)
    }

    fn is_parameter_start(&self) -> bool {
        matches!(
            self.kind,
            TokenId::T_ATTRIBUTE | AMP | TokenId::T_ELLIPSIS | TokenId::T_VARIABLE
        ) || is_member_modifier(self.kind)
            || is_type_start(self.kind)
    }

    /// `attributed_parameter`.
    fn parameter(&mut self) -> PResult<Node<'a>> {
        let attrs = if self.at(TokenId::T_ATTRIBUTE) {
            Some(self.attributes()?)
        } else {
            None
        };
        let mut mods: Option<Vec<'a, Node<'a>>> = None;
        while is_member_modifier(self.kind) {
            if self.kind == TokenId::T_STATIC
                && matches!(
                    self.peek(0),
                    TokenId::T_VARIABLE
                        | TokenId::T_ELLIPSIS
                        | TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG
                        | AMP
                        | PIPE
                )
            {
                break;
            }
            mods.get_or_insert_with(|| Vec::new_in(self.arena))
                .push(Self::ident(self.arena, self.bump()));
        }
        let ty = if is_type_start(self.kind) {
            Some(self.type_expr()?)
        } else {
            None
        };
        let amp = self.eat(AMP);
        let variadic = self.eat(TokenId::T_ELLIPSIS);
        let var = self.expect(TokenId::T_VARIABLE)?;
        let var_pos = pos::token(&var);
        let (equal, default) = match self.eat(EQ) {
            Some(equal) => (Some(equal), Some(self.expr()?)),
            None => (None, None),
        };
        let mut param = Parameter {
            attr_groups: attrs,
            ..Default::default()
        };
        param.position = match (&mods, &default) {
            (Some(mods), Some(default)) => pos::node_list_node(Some(mods), Some(default)),
            (Some(mods), None) => pos::node_list_token(Some(mods), &var),
            (None, Some(default)) => {
                if let Some(ty) = &ty {
                    pos::nodes(Some(ty), Some(default))
                } else if let Some(amp) = &amp {
                    pos::token_node(amp, Some(default))
                } else if let Some(variadic) = &variadic {
                    pos::token_node(variadic, Some(default))
                } else {
                    pos::token_node(&var, Some(default))
                }
            }
            (None, None) => {
                if let Some(ty) = &ty {
                    pos::node_token(Some(ty), &var)
                } else if let Some(amp) = &amp {
                    pos::tokens(amp, &var)
                } else if let Some(variadic) = &variadic {
                    pos::tokens(variadic, &var)
                } else {
                    var_pos
                }
            }
        };
        if mods.is_some() && self.at(LBRACE) {
            let open = self.bump();
            let hooks = self.property_hook_list()?;
            let close = self.expect(RBRACE)?;
            param.position = pos::node_list_token(mods.as_deref(), &close);
            param.open_curly_bracket_tkn = Some(open);
            param.hooks = Some(hooks);
            param.close_curly_bracket_tkn = Some(close);
        }
        param.modifiers = mods;
        param.r#type = ty;
        param.ampersand_tkn = amp;
        param.variadic_tkn = variadic;
        param.var = Some(Self::variable_node(self.arena, var));
        param.equal_tkn = equal;
        param.default_value = default;
        Ok(param.node(self.arena))
    }

    // ---- types ----

    /// `type`: array, callable, static or a name.
    fn simple_type(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_ARRAY | TokenId::T_CALLABLE | TokenId::T_STATIC => {
                Ok(Self::ident(self.arena, self.bump()))
            }
            _ => self.name(),
        }
    }

    /// `type_expr`.
    pub(super) fn type_expr(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            QUESTION => {
                let question = self.bump();
                let ty = self.simple_type()?;
                Ok(Nullable {
                    position: pos::token_node(&question, Some(&ty)),
                    question_tkn: Some(question),
                    expr: Some(ty),
                    ..Default::default()
                }
                .node(self.arena))
            }
            LPAREN => {
                let first = self.dnf_intersection()?;
                if !self.at(PIPE) {
                    return self.error();
                }
                self.union_type(first)
            }
            _ => {
                let first = self.simple_type()?;
                match self.kind {
                    TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG => {
                        Ok(self.intersection_type(first)?.node(self.arena))
                    }
                    PIPE => self.union_type(first),
                    _ => Ok(first),
                }
            }
        }
    }

    fn intersection_type(&mut self, first: Node<'a>) -> PResult<Intersection<'a>> {
        let amp = self.bump();
        let second = self.simple_type()?;
        let mut node = Intersection {
            position: pos::nodes(Some(&first), Some(&second)),
            types: Some(bumpalo::vec![in self.arena; first, second]),
            separator_tkns: Some(bumpalo::vec![in self.arena; amp]),
            ..Default::default()
        };
        while self.at(TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG) {
            let amp = self.bump();
            let ty = self.simple_type()?;
            node.types
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(ty);
            push_sep(self.arena, &mut node.separator_tkns, amp);
        }
        Ok(node)
    }

    /// `dnf_parenthesized_intersection`.
    fn dnf_intersection(&mut self) -> PResult<Node<'a>> {
        let open = self.bump();
        let first = self.simple_type()?;
        if !self.at(TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG) {
            return self.error();
        }
        let mut node = self.intersection_type(first)?;
        let close = self.expect(RPAREN)?;
        node.position = pos::tokens(&open, &close);
        node.open_parenthesis_tkn = Some(open);
        node.close_parenthesis_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    fn union_member(&mut self) -> PResult<Node<'a>> {
        if self.at(LPAREN) {
            self.dnf_intersection()
        } else {
            self.simple_type()
        }
    }

    fn union_type(&mut self, first: Node<'a>) -> PResult<Node<'a>> {
        let pipe = self.bump();
        let second = self.union_member()?;
        let mut node = Union {
            position: pos::nodes(Some(&first), Some(&second)),
            types: Some(bumpalo::vec![in self.arena; first, second]),
            separator_tkns: Some(bumpalo::vec![in self.arena; pipe]),
            ..Default::default()
        };
        while self.at(PIPE) {
            let pipe = self.bump();
            let ty = self.union_member()?;
            node.types
                .get_or_insert_with(|| Vec::new_in(self.arena))
                .push(ty);
            push_sep(self.arena, &mut node.separator_tkns, pipe);
        }
        Ok(node.node(self.arena))
    }

    // ---- class-likes ----

    fn class_modifiers(&mut self) -> Option<Vec<'a, Node<'a>>> {
        let mut mods: Option<Vec<'a, Node<'a>>> = None;
        while matches!(
            self.kind,
            TokenId::T_ABSTRACT | TokenId::T_FINAL | TokenId::T_READONLY
        ) {
            mods.get_or_insert_with(|| Vec::new_in(self.arena))
                .push(Self::ident(self.arena, self.bump()));
        }
        mods
    }

    /// `extends_from` and `implements_list` into `class`.
    fn class_extends_implements(&mut self, class: &mut StmtClass<'a>) -> PResult<()> {
        if let Some(extends) = self.eat(TokenId::T_EXTENDS) {
            class.extends_tkn = Some(extends);
            class.extends = Some(self.name()?);
        }
        if let Some(implements) = self.eat(TokenId::T_IMPLEMENTS) {
            let list = self.name_list()?;
            class.implements_tkn = Some(implements);
            class.implements = list.items;
            class.implements_separator_tkns = list.seps;
        }
        Ok(())
    }

    /// `'{' class_statement_list '}'`.
    fn class_body(&mut self) -> PResult<(Token<'a>, Vec<'a, Node<'a>>, Token<'a>)> {
        let open = self.expect(LBRACE)?;
        let mut stmts = Vec::new_in(self.arena);
        while !self.at(RBRACE) {
            stmts.push(self.class_statement()?);
        }
        let close = self.bump();
        Ok((open, stmts, close))
    }

    pub(super) fn class_declaration(
        &mut self,
        attrs: Option<Vec<'a, Node<'a>>>,
    ) -> PResult<Node<'a>> {
        let mods = self.class_modifiers();
        let class_tkn = self.expect(TokenId::T_CLASS)?;
        let name = self.expect(TokenId::T_STRING)?;
        let mut class = StmtClass {
            attr_groups: attrs,
            name: Some(Self::ident(self.arena, name)),
            ..Default::default()
        };
        self.class_extends_implements(&mut class)?;
        let (open, stmts, close) = self.class_body()?;
        class.position = pos::optional_list_tokens(mods.as_deref(), &class_tkn, &close);
        class.modifiers = mods;
        class.class_tkn = Some(class_tkn);
        class.open_curly_bracket_tkn = Some(open);
        class.stmts = Some(stmts);
        class.close_curly_bracket_tkn = Some(close);
        Ok(class.node(self.arena))
    }

    /// `anonymous_class`, after `new` and its attributes.
    pub(super) fn anonymous_class(&mut self) -> PResult<StmtClass<'a>> {
        let mods = self.class_modifiers();
        let class_tkn = self.expect(TokenId::T_CLASS)?;
        let mut class = StmtClass::default();
        if self.at(LPAREN) {
            let args = self.argument_list()?;
            class.open_parenthesis_tkn = args.open;
            class.args = args.args;
            class.separator_tkns = args.seps;
            class.close_parenthesis_tkn = args.close;
        }
        self.class_extends_implements(&mut class)?;
        let (open, stmts, close) = self.class_body()?;
        class.position = match &mods {
            Some(_) => pos::optional_list_tokens(mods.as_deref(), &class_tkn, &close),
            None => pos::tokens(&class_tkn, &close),
        };
        class.modifiers = mods;
        class.class_tkn = Some(class_tkn);
        class.open_curly_bracket_tkn = Some(open);
        class.stmts = Some(stmts);
        class.close_curly_bracket_tkn = Some(close);
        Ok(class)
    }

    pub(super) fn trait_declaration(
        &mut self,
        attrs: Option<Vec<'a, Node<'a>>>,
    ) -> PResult<Node<'a>> {
        let trait_tkn = self.bump();
        let name = self.expect(TokenId::T_STRING)?;
        let (open, stmts, close) = self.class_body()?;
        Ok(StmtTrait {
            position: pos::tokens(&trait_tkn, &close),
            attr_groups: attrs,
            trait_tkn: Some(trait_tkn),
            name: Some(Self::ident(self.arena, name)),
            open_curly_bracket_tkn: Some(open),
            stmts: Some(stmts),
            close_curly_bracket_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    pub(super) fn interface_declaration(
        &mut self,
        attrs: Option<Vec<'a, Node<'a>>>,
    ) -> PResult<Node<'a>> {
        let interface_tkn = self.bump();
        let name = self.expect(TokenId::T_STRING)?;
        let mut node = StmtInterface {
            attr_groups: attrs,
            name: Some(Self::ident(self.arena, name)),
            ..Default::default()
        };
        if let Some(extends) = self.eat(TokenId::T_EXTENDS) {
            let list = self.name_list()?;
            node.extends_tkn = Some(extends);
            node.extends = list.items;
            node.extends_separator_tkns = list.seps;
        }
        let (open, stmts, close) = self.class_body()?;
        node.position = pos::tokens(&interface_tkn, &close);
        node.interface_tkn = Some(interface_tkn);
        node.open_curly_bracket_tkn = Some(open);
        node.stmts = Some(stmts);
        node.close_curly_bracket_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    pub(super) fn enum_declaration(
        &mut self,
        attrs: Option<Vec<'a, Node<'a>>>,
    ) -> PResult<Node<'a>> {
        let enum_tkn = self.bump();
        let name = self.expect(TokenId::T_STRING)?;
        let mut node = StmtEnum {
            attr_groups: attrs,
            name: Some(Self::ident(self.arena, name)),
            ..Default::default()
        };
        if let Some(colon) = self.eat(COLON) {
            node.colon_tkn = Some(colon);
            node.r#type = Some(self.type_expr()?);
        }
        if let Some(implements) = self.eat(TokenId::T_IMPLEMENTS) {
            let list = self.name_list()?;
            node.implements_tkn = Some(implements);
            node.implements = list.items;
            node.implements_separator_tkns = list.seps;
        }
        let (open, stmts, close) = self.class_body()?;
        node.position = pos::tokens(&enum_tkn, &close);
        node.enum_tkn = Some(enum_tkn);
        node.open_curly_bracket_tkn = Some(open);
        node.stmts = Some(stmts);
        node.close_curly_bracket_tkn = Some(close);
        Ok(node.node(self.arena))
    }

    // ---- class members ----

    fn member_modifiers(&mut self) -> Option<Vec<'a, Node<'a>>> {
        let mut mods: Option<Vec<'a, Node<'a>>> = None;
        while is_member_modifier(self.kind) {
            mods.get_or_insert_with(|| Vec::new_in(self.arena))
                .push(Self::ident(self.arena, self.bump()));
        }
        mods
    }

    /// `identifier`: T_STRING or a semi-reserved keyword.
    pub(super) fn identifier(&mut self) -> PResult<Token<'a>> {
        if is_identifier(self.kind) {
            Ok(self.bump())
        } else {
            self.error()
        }
    }

    /// `class_statement`.
    fn class_statement(&mut self) -> PResult<Node<'a>> {
        let attrs = if self.at(TokenId::T_ATTRIBUTE) {
            Some(self.attributes()?)
        } else {
            None
        };
        let mut node = match self.kind {
            TokenId::T_CASE => self.enum_case()?,
            TokenId::T_USE => return self.trait_use(),
            TokenId::T_VAR => {
                let var = Self::ident(self.arena, self.bump());
                self.property(bumpalo::vec![in self.arena; var])?
            }
            _ => {
                let mods = self.member_modifiers();
                match self.kind {
                    TokenId::T_CONST => self.class_const(mods)?,
                    TokenId::T_FUNCTION => self.method(mods)?,
                    _ => match mods {
                        Some(mods) => self.property(mods)?,
                        None => return self.error(),
                    },
                }
            }
        };
        if attrs.is_some() {
            match &mut node {
                Node::StmtPropertyList(n) => n.attr_groups = attrs,
                Node::StmtClassConstList(n) => n.attr_groups = attrs,
                Node::StmtClassMethod(n) => n.attr_groups = attrs,
                Node::StmtEnumCase(n) => n.attr_groups = attrs,
                _ => {}
            }
        }
        Ok(node)
    }

    fn enum_case(&mut self) -> PResult<Node<'a>> {
        let case_tkn = self.bump();
        let name = self.identifier()?;
        let mut node = StmtEnumCase {
            name: Some(Self::ident(self.arena, name)),
            ..Default::default()
        };
        if let Some(equal) = self.eat(EQ) {
            node.equal_tkn = Some(equal);
            node.expr = Some(self.expr()?);
        }
        let semi = self.expect(SEMI)?;
        node.position = pos::tokens(&case_tkn, &semi);
        node.case_tkn = Some(case_tkn);
        node.semi_colon_tkn = Some(semi);
        Ok(node.node(self.arena))
    }

    /// `property` declarator: `T_VARIABLE ['=' expr]`.
    fn property_decl(&mut self) -> PResult<Node<'a>> {
        let var = self.expect(TokenId::T_VARIABLE)?;
        let var_pos = pos::token(&var);
        let var_node = Self::variable_node(self.arena, var);
        if let Some(equal) = self.eat(EQ) {
            let expr = self.expr()?;
            let end = expr.position().unwrap_or(Position::new(-1, -1, -1, -1));
            let start = var_pos.unwrap_or_default();
            return Ok(StmtProperty {
                position: Some(Position::new(
                    start.start_line,
                    end.end_line,
                    start.start_pos,
                    end.end_pos,
                )),
                var: Some(var_node),
                equal_tkn: Some(equal),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(StmtProperty {
            position: var_pos,
            var: Some(var_node),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn property(&mut self, mods: Vec<'a, Node<'a>>) -> PResult<Node<'a>> {
        let ty = if is_type_start(self.kind) {
            Some(self.type_expr()?)
        } else {
            None
        };
        let first = self.property_decl()?;
        if self.at(LBRACE) {
            let open = self.bump();
            let hooks = self.property_hook_list()?;
            let close = self.expect(RBRACE)?;
            return Ok(StmtPropertyList {
                position: pos::node_list_token(Some(&mods), &close),
                modifiers: Some(mods),
                r#type: ty,
                props: Some(bumpalo::vec![in self.arena; first]),
                open_curly_bracket_tkn: Some(open),
                hooks: Some(hooks),
                close_curly_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena));
        }
        let mut list = SepList::one(self.arena, first);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            list.push(self.arena, self.property_decl()?);
        }
        let semi = self.expect(SEMI)?;
        Ok(StmtPropertyList {
            position: pos::node_list_token(Some(&mods), &semi),
            modifiers: Some(mods),
            r#type: ty,
            props: list.items,
            separator_tkns: list.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn class_const(&mut self, mods: Option<Vec<'a, Node<'a>>>) -> PResult<Node<'a>> {
        let const_tkn = self.bump();
        let ty = if is_identifier(self.kind) && self.peek(0) == EQ {
            None
        } else {
            Some(self.type_expr()?)
        };
        let mut list = SepList::one(self.arena, self.class_const_decl()?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            list.push(self.arena, self.class_const_decl()?);
        }
        let semi = self.expect(SEMI)?;
        Ok(StmtClassConstList {
            position: pos::optional_list_tokens(mods.as_deref(), &const_tkn, &semi),
            modifiers: mods,
            const_tkn: Some(const_tkn),
            r#type: ty,
            consts: list.items,
            separator_tkns: list.seps,
            semi_colon_tkn: Some(semi),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn class_const_decl(&mut self) -> PResult<Node<'a>> {
        let name = self.identifier()?;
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

    fn method(&mut self, mods: Option<Vec<'a, Node<'a>>>) -> PResult<Node<'a>> {
        let function = self.bump();
        let amp = self.returns_ref();
        let name = self.identifier()?;
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let ret = self.return_type()?;
        let body: Node<'a> = match self.kind {
            SEMI => {
                let semi = self.bump();
                StmtNop {
                    position: pos::token(&semi),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
                .node(self.arena)
            }
            LBRACE => {
                let open = self.bump();
                let mut stmts = Vec::new_in(self.arena);
                self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
                let close = self.expect(RBRACE)?;
                StmtStmtList {
                    position: pos::tokens(&open, &close),
                    open_curly_bracket_tkn: Some(open),
                    stmts: Some(stmts),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena)
            }
            _ => return self.error(),
        };
        let position = match &mods {
            Some(mods) => pos::node_list_node(Some(mods), Some(&body)),
            None => pos::token_node(&function, Some(&body)),
        };
        Ok(StmtClassMethod {
            position,
            modifiers: mods,
            function_tkn: Some(function),
            ampersand_tkn: amp,
            name: Some(Self::ident(self.arena, name)),
            open_parenthesis_tkn: Some(open),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(close),
            colon_tkn: ret.colon,
            return_type: ret.ty,
            stmt: Some(body),
            ..Default::default()
        }
        .node(self.arena))
    }

    // ---- property hooks ----

    /// `property_hook_list`, after `{`.
    pub(super) fn property_hook_list(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let mut hooks = Vec::new_in(self.arena);
        while !self.at(RBRACE) {
            let attrs = if self.at(TokenId::T_ATTRIBUTE) {
                Some(self.attributes()?)
            } else {
                None
            };
            let mut hook = self.property_hook()?;
            if attrs.is_some() {
                hook.attr_groups = attrs;
            }
            hooks.push(hook.node(self.arena));
        }
        Ok(hooks)
    }

    fn property_hook(&mut self) -> PResult<PropertyHook<'a>> {
        let mods = self.member_modifiers();
        let amp = self.returns_ref();
        let name = self.expect(TokenId::T_STRING)?;
        let mut params = None;
        if self.at(LPAREN) {
            let open = self.bump();
            let list = self.parameter_list()?;
            let close = self.expect(RPAREN)?;
            params = Some((open, list, close));
        }
        let mut hook = match self.kind {
            SEMI => {
                let semi = self.bump();
                PropertyHook {
                    position: pos::token(&semi),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
            }
            LBRACE => {
                let open = self.bump();
                let mut stmts = Vec::new_in(self.arena);
                self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
                let close = self.expect(RBRACE)?;
                PropertyHook {
                    position: pos::tokens(&open, &close),
                    stmt: Some(
                        StmtStmtList {
                            position: pos::tokens(&open, &close),
                            open_curly_bracket_tkn: Some(open),
                            stmts: Some(stmts),
                            close_curly_bracket_tkn: Some(close),
                            ..Default::default()
                        }
                        .node(self.arena),
                    ),
                    ..Default::default()
                }
            }
            TokenId::T_DOUBLE_ARROW => {
                let arrow = self.bump();
                let expr = self.expr()?;
                let semi = self.expect(SEMI)?;
                PropertyHook {
                    position: pos::tokens(&arrow, &semi),
                    double_arrow_tkn: Some(arrow),
                    expr: Some(expr),
                    semi_colon_tkn: Some(semi),
                    ..Default::default()
                }
            }
            _ => return self.error(),
        };
        let body = span(self.arena, hook.position);
        hook.position = if let Some(mods) = &mods {
            pos::node_list_node(Some(mods), Some(&body))
        } else if let Some(amp) = &amp {
            pos::token_node(amp, Some(&body))
        } else {
            pos::token_node(&name, Some(&body))
        };
        hook.modifiers = mods;
        hook.ampersand_tkn = amp;
        hook.name = Some(Self::ident(self.arena, name));
        if let Some((open, list, close)) = params {
            hook.open_parenthesis_tkn = Some(open);
            hook.params = list.items;
            hook.separator_tkns = list.seps;
            hook.close_parenthesis_tkn = Some(close);
        }
        Ok(hook)
    }

    // ---- traits ----

    fn trait_use(&mut self) -> PResult<Node<'a>> {
        let use_tkn = self.bump();
        let traits = self.name_list()?;
        let mut node = StmtTraitUse {
            traits: traits.items,
            separator_tkns: traits.seps,
            ..Default::default()
        };
        let end = match self.kind {
            SEMI => {
                let semi = self.bump();
                let position = pos::token(&semi);
                node.semi_colon_tkn = Some(semi);
                position
            }
            LBRACE => {
                let open = self.bump();
                let mut adaptations: Option<Vec<'a, Node<'a>>> = None;
                while !self.at(RBRACE) {
                    let adaptation = self.trait_adaptation()?;
                    adaptations
                        .get_or_insert_with(|| Vec::new_in(self.arena))
                        .push(adaptation);
                }
                let close = self.bump();
                let position = pos::tokens(&open, &close);
                node.open_curly_bracket_tkn = Some(open);
                node.adaptations = adaptations;
                node.close_curly_bracket_tkn = Some(close);
                position
            }
            _ => return self.error(),
        };
        node.position = pos::token_node(&use_tkn, Some(&span(self.arena, end)));
        node.use_tkn = Some(use_tkn);
        Ok(node.node(self.arena))
    }

    fn trait_method_reference(&mut self) -> PResult<(TraitMethodRef<'a>, bool)> {
        if is_name(self.kind)
            && (self.kind != TokenId::T_STRING || self.peek(0) == TokenId::T_PAAMAYIM_NEKUDOTAYIM)
        {
            let name = self.name()?;
            let double_colon = self.expect(TokenId::T_PAAMAYIM_NEKUDOTAYIM)?;
            let method = self.identifier()?;
            return Ok((
                TraitMethodRef {
                    position: pos::node_token(Some(&name), &method),
                    r#trait: Some(name),
                    double_colon: Some(double_colon),
                    method: Some(Self::ident(self.arena, method)),
                },
                true,
            ));
        }
        let method = self.identifier()?;
        Ok((
            TraitMethodRef {
                position: pos::token(&method),
                r#trait: None,
                double_colon: None,
                method: Some(Self::ident(self.arena, method)),
            },
            false,
        ))
    }

    fn trait_adaptation(&mut self) -> PResult<Node<'a>> {
        let (reference, absolute) = self.trait_method_reference()?;
        let ref_span = span(self.arena, reference.position);
        let mut node: Node<'a> = match self.kind {
            TokenId::T_INSTEADOF if absolute => {
                let insteadof = self.bump();
                let names = self.name_list()?;
                StmtTraitUsePrecedence {
                    position: pos::node_node_list(Some(&ref_span), names.items.as_deref()),
                    r#trait: reference.r#trait,
                    double_colon_tkn: reference.double_colon,
                    method: reference.method,
                    insteadof_tkn: Some(insteadof),
                    insteadof: names.items,
                    separator_tkns: names.seps,
                    ..Default::default()
                }
                .node(self.arena)
            }
            TokenId::T_AS => {
                let as_tkn = self.bump();
                let mut alias_node = StmtTraitUseAlias {
                    r#trait: reference.r#trait,
                    double_colon_tkn: reference.double_colon,
                    method: reference.method,
                    ..Default::default()
                };
                if is_member_modifier(self.kind) {
                    let modifier = Self::ident(self.arena, self.bump());
                    if is_identifier(self.kind) {
                        let alias = self.bump();
                        alias_node.position = pos::node_token(Some(&ref_span), &alias);
                        alias_node.alias = Some(Self::ident(self.arena, alias));
                    } else {
                        alias_node.position = pos::nodes(Some(&ref_span), Some(&modifier));
                    }
                    alias_node.modifier = Some(modifier);
                } else if self.kind == TokenId::T_STRING || is_reserved_non_modifier(self.kind) {
                    let alias = self.bump();
                    alias_node.position = pos::node_token(Some(&ref_span), &alias);
                    alias_node.alias = Some(Self::ident(self.arena, alias));
                } else {
                    return self.error();
                }
                alias_node.as_tkn = Some(as_tkn);
                alias_node.node(self.arena)
            }
            _ => return self.error(),
        };
        let semi = self.expect(SEMI)?;
        match &mut node {
            Node::StmtTraitUsePrecedence(n) => n.semi_colon_tkn = Some(semi),
            Node::StmtTraitUseAlias(n) => n.semi_colon_tkn = Some(semi),
            _ => {}
        }
        Ok(node)
    }
}
