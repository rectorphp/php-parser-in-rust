//! Expressions: precedence climbing with the `%left`/`%right`/`%nonassoc`
//! levels of `php7.y`, and the variable/dereference chains.

use super::build::*;
use super::parser::*;
use crate::ast::*;
use crate::token::{Token, TokenId};

/// What a parsed chain may still be extended with.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// `variable`: assignable, dereferencable.
    V,
    /// `dereferencable` but not a variable: `(expr)`, array and string literals.
    D,
    /// `constant` from a bare name: takes `[`.
    C,
    /// `constant` from `class::NAME`: takes `[`.
    K,
    /// `class_name`: only `::` may follow.
    N,
    /// Anything else.
    E,
}

const ASSIGN: u8 = 10;
const ARROW: u8 = 8;

/// Precedence level of a binary operator, 0 when `id` is none.
#[inline]
fn binary_level(id: TokenId) -> u8 {
    match id {
        TokenId::T_LOGICAL_OR => 3,
        TokenId::T_LOGICAL_XOR => 4,
        TokenId::T_LOGICAL_AND => 5,
        QUESTION => 11,
        TokenId::T_COALESCE => 12,
        TokenId::T_BOOLEAN_OR => 13,
        TokenId::T_BOOLEAN_AND => 14,
        PIPE => 15,
        CARET => 16,
        AMP => 17,
        TokenId::T_IS_EQUAL
        | TokenId::T_IS_NOT_EQUAL
        | TokenId::T_IS_IDENTICAL
        | TokenId::T_IS_NOT_IDENTICAL
        | TokenId::T_SPACESHIP => 18,
        LT | GT | TokenId::T_IS_SMALLER_OR_EQUAL | TokenId::T_IS_GREATER_OR_EQUAL => 19,
        TokenId::T_SL | TokenId::T_SR => 20,
        PLUS | MINUS | DOT => 21,
        STAR | SLASH | PERCENT => 22,
        TokenId::T_INSTANCEOF => 24,
        TokenId::T_POW => 26,
        _ => 0,
    }
}

#[inline]
fn is_right(level: u8) -> bool {
    matches!(level, 6 | 7 | 8 | 9 | 12 | 23 | 25 | 26 | 27)
}

#[inline]
fn is_nonassoc(level: u8) -> bool {
    matches!(level, 18 | 19 | 24 | 28)
}

#[inline]
fn is_assign_op(id: TokenId) -> bool {
    matches!(
        id,
        EQ | TokenId::T_PLUS_EQUAL
            | TokenId::T_MINUS_EQUAL
            | TokenId::T_MUL_EQUAL
            | TokenId::T_POW_EQUAL
            | TokenId::T_DIV_EQUAL
            | TokenId::T_CONCAT_EQUAL
            | TokenId::T_MOD_EQUAL
            | TokenId::T_AND_EQUAL
            | TokenId::T_OR_EQUAL
            | TokenId::T_XOR_EQUAL
            | TokenId::T_SL_EQUAL
            | TokenId::T_SR_EQUAL
            | TokenId::T_COALESCE_EQUAL
    )
}

/// FIRST(expr).
#[inline]
pub(super) fn starts_expr(id: TokenId) -> bool {
    matches!(
        id,
        TokenId::T_VARIABLE
            | DOLLAR
            | TokenId::T_STRING
            | TokenId::T_NAMESPACE
            | TokenId::T_NS_SEPARATOR
            | TokenId::T_STATIC
            | LPAREN
            | LBRACKET
            | TokenId::T_ARRAY
            | TokenId::T_LIST
            | TokenId::T_CONSTANT_ENCAPSED_STRING
            | TokenId::T_LNUMBER
            | TokenId::T_DNUMBER
            | TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_DIR
            | TokenId::T_TRAIT_C
            | TokenId::T_METHOD_C
            | TokenId::T_FUNC_C
            | TokenId::T_NS_C
            | TokenId::T_CLASS_C
            | TokenId::T_START_HEREDOC
            | DQUOTE
            | BACKTICK
            | TokenId::T_NEW
            | TokenId::T_CLONE
            | TokenId::T_INC
            | TokenId::T_DEC
            | PLUS
            | MINUS
            | BANG
            | TILDE
            | AT
            | TokenId::T_INT_CAST
            | TokenId::T_DOUBLE_CAST
            | TokenId::T_STRING_CAST
            | TokenId::T_ARRAY_CAST
            | TokenId::T_OBJECT_CAST
            | TokenId::T_BOOL_CAST
            | TokenId::T_UNSET_CAST
            | TokenId::T_EXIT
            | TokenId::T_PRINT
            | TokenId::T_YIELD
            | TokenId::T_YIELD_FROM
            | TokenId::T_FUNCTION
            | TokenId::T_FN
            | TokenId::T_ISSET
            | TokenId::T_EMPTY
            | TokenId::T_INCLUDE
            | TokenId::T_INCLUDE_ONCE
            | TokenId::T_EVAL
            | TokenId::T_REQUIRE
            | TokenId::T_REQUIRE_ONCE
    )
}

impl<'a> Parser<'a> {
    /// `expr`.
    #[inline]
    pub fn expr(&mut self) -> R<Node<'a>> {
        self.expr_bp(0)
    }

    /// `optional_expr`.
    #[inline]
    pub fn optional_expr(&mut self) -> R<Option<Node<'a>>> {
        if starts_expr(self.id()) {
            Ok(Some(self.expr()?))
        } else {
            Ok(None)
        }
    }

    #[inline]
    pub fn starts_expr(&self) -> bool {
        starts_expr(self.id())
    }

    /// The `expr` operand of a rule with precedence `level`.
    pub fn expr_bp(&mut self, level: u8) -> R<Node<'a>> {
        let left = self.unary()?;
        self.binary_loop(left, level)
    }

    /// Extend `left` with binary operators that bind tighter than `level`.
    fn binary_loop(&mut self, mut left: Node<'a>, level: u8) -> R<Node<'a>> {
        loop {
            let p = binary_level(self.id());
            if p == 0 || p < level {
                return Ok(left);
            }
            if p == level {
                if is_nonassoc(p) {
                    return Err(Fail);
                }
                if !is_right(p) {
                    return Ok(left);
                }
            }
            let op = self.bump();
            left = match op.id {
                QUESTION => {
                    if self.id() == COLON {
                        let colon = self.bump();
                        let f = self.expr_bp(11)?;
                        ExprTernary {
                            position: nodes(left.position(), f.position()),
                            cond: Some(left),
                            question_tkn: Some(op),
                            colon_tkn: Some(colon),
                            if_false: Some(f),
                            ..Default::default()
                        }
                        .node(self.arena)
                    } else {
                        let t = self.expr()?;
                        let colon = self.expect(COLON)?;
                        let f = self.expr_bp(11)?;
                        ExprTernary {
                            position: nodes(left.position(), f.position()),
                            cond: Some(left),
                            question_tkn: Some(op),
                            if_true: Some(t),
                            colon_tkn: Some(colon),
                            if_false: Some(f),
                            ..Default::default()
                        }
                        .node(self.arena)
                    }
                }
                TokenId::T_INSTANCEOF => {
                    let class = self.class_name_reference()?;
                    ExprInstanceOf {
                        position: nodes(left.position(), class.position()),
                        expr: Some(left),
                        instance_of_tkn: Some(op),
                        class: Some(class),
                        ..Default::default()
                    }
                    .node(self.arena)
                }
                _ => {
                    let right = self.expr_bp(p)?;
                    binary(self.arena, Some(left), op, Some(right))
                }
            };
        }
    }

    /// Prefix operators, primaries, and assignments to variables.
    fn unary(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_INC | TokenId::T_DEC => {
                let op = self.bump();
                let v = self.variable()?;
                Ok(pre_inc_dec(self.arena, op, Some(v)))
            }
            PLUS
            | MINUS
            | TILDE
            | AT
            | TokenId::T_INT_CAST
            | TokenId::T_DOUBLE_CAST
            | TokenId::T_STRING_CAST
            | TokenId::T_ARRAY_CAST
            | TokenId::T_OBJECT_CAST
            | TokenId::T_BOOL_CAST
            | TokenId::T_UNSET_CAST => self.prefix(25),
            BANG => self.prefix(23),
            TokenId::T_CLONE => self.prefix(28),
            TokenId::T_PRINT => self.prefix(6),
            TokenId::T_YIELD_FROM => self.prefix(9),
            TokenId::T_INCLUDE
            | TokenId::T_INCLUDE_ONCE
            | TokenId::T_REQUIRE
            | TokenId::T_REQUIRE_ONCE => self.prefix(1),
            TokenId::T_YIELD => {
                let k = self.bump();
                if !self.starts_expr() {
                    return Ok(ExprYield {
                        position: tok(&k),
                        yield_tkn: Some(k),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let v = self.expr_bp(7)?;
                if self.id() == TokenId::T_DOUBLE_ARROW {
                    let arrow = self.bump();
                    let val = self.expr_bp(ARROW)?;
                    return Ok(ExprYield {
                        position: tok_node(&k, val.position()),
                        yield_tkn: Some(k),
                        key: Some(v),
                        double_arrow_tkn: Some(arrow),
                        val: Some(val),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                Ok(ExprYield {
                    position: tok_node(&k, v.position()),
                    yield_tkn: Some(k),
                    val: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_LIST => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let pairs = self.array_pair_list()?;
                let c = self.expect(RPAREN)?;
                if self.id() != EQ {
                    return Err(Fail);
                }
                self.list_assign(expr_list(self.arena, Some(k), o, pairs, c))
            }
            _ => {
                let (node, kind) = self.chain()?;
                if kind == Kind::V {
                    self.variable_suffix(node)
                } else {
                    Ok(node)
                }
            }
        }
    }

    /// `op expr` with the rule precedence `level`.
    #[inline]
    fn prefix(&mut self, level: u8) -> R<Node<'a>> {
        let op = self.bump();
        let expr = self.expr_bp(level)?;
        Ok(prefix(self.arena, op, Some(expr)))
    }

    /// `list '=' expr` for a parsed `ExprList`.
    fn list_assign(&mut self, list: Node<'a>) -> R<Node<'a>> {
        let eq = self.bump();
        let expr = self.expr_bp(ASSIGN)?;
        Ok(ExprAssign {
            position: nodes(list.position(), expr.position()),
            var: Some(list),
            equal_tkn: Some(eq),
            expr: Some(expr),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// Assignment or `++`/`--` after a variable.
    #[inline]
    fn variable_suffix(&mut self, v: Node<'a>) -> R<Node<'a>> {
        let id = self.id();
        if is_assign_op(id) {
            let op = self.bump();
            if id == EQ && self.id() == AMP {
                let amp = self.bump();
                let expr = self.expr_bp(17)?;
                return Ok(ExprAssignReference {
                    position: nodes(v.position(), expr.position()),
                    var: Some(v),
                    equal_tkn: Some(op),
                    ampersand_tkn: Some(amp),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena));
            }
            let expr = self.expr_bp(ASSIGN)?;
            return Ok(assign(self.arena, Some(v), op, Some(expr)));
        }
        if id == TokenId::T_INC || id == TokenId::T_DEC {
            let op = self.bump();
            return Ok(post_inc_dec(self.arena, Some(v), op));
        }
        Ok(v)
    }

    /// `variable`.
    pub fn variable(&mut self) -> R<Node<'a>> {
        let (node, kind) = self.chain()?;
        if kind == Kind::V { Ok(node) } else { Err(Fail) }
    }

    /// `simple_variable`.
    pub fn simple_variable(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_VARIABLE => Ok(var(self.arena, self.bump())),
            DOLLAR => {
                let d = self.bump();
                if self.id() == LBRACE {
                    let o = self.bump();
                    let expr = self.expr()?;
                    let c = self.expect(RBRACE)?;
                    return Ok(ExprVariable {
                        position: toks(&d, &c),
                        dollar_tkn: Some(d),
                        open_curly_bracket_tkn: Some(o),
                        name: Some(expr),
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let v = self.simple_variable()?;
                Ok(ExprVariable {
                    position: tok_node(&d, v.position()),
                    dollar_tkn: Some(d),
                    name: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => Err(Fail),
        }
    }

    /// A primary expression with its dereference chain.
    fn chain(&mut self) -> R<(Node<'a>, Kind)> {
        let (node, kind) = match self.id() {
            TokenId::T_VARIABLE => (var(self.arena, self.bump()), Kind::V),
            DOLLAR => (self.simple_variable()?, Kind::V),
            TokenId::T_STRING | TokenId::T_NAMESPACE | TokenId::T_NS_SEPARATOR => {
                let name = self.name()?;
                match self.id() {
                    LPAREN => {
                        let args = self.argument_list()?;
                        (function_call(self.arena, Some(name), args), Kind::V)
                    }
                    TokenId::T_PAAMAYIM_NEKUDOTAYIM => (name, Kind::N),
                    _ => (
                        ExprConstFetch {
                            position: name.position(),
                            r#const: Some(name),
                            ..Default::default()
                        }
                        .node(self.arena),
                        Kind::C,
                    ),
                }
            }
            TokenId::T_STATIC => {
                if self.peek(1) == TokenId::T_PAAMAYIM_NEKUDOTAYIM {
                    (ident(self.arena, self.bump()), Kind::N)
                } else {
                    let k = self.bump();
                    let mut f = self.inline_function()?;
                    match &mut f {
                        Node::ExprClosure(c) => {
                            c.position = tok_node(&k, c.position);
                            c.static_tkn = Some(k);
                        }
                        Node::ExprArrowFunction(c) => {
                            c.position = tok_node(&k, c.position);
                            c.static_tkn = Some(k);
                        }
                        _ => {}
                    }
                    return Ok((f, Kind::E));
                }
            }
            LPAREN => {
                let o = self.bump();
                let expr = self.expr()?;
                let c = self.expect(RPAREN)?;
                (brackets(self.arena, o, Some(expr), c), Kind::D)
            }
            LBRACKET => {
                let o = self.bump();
                let pairs = self.array_pair_list()?;
                let c = self.expect(RBRACKET)?;
                if self.id() == EQ {
                    let list = expr_list(self.arena, None, o, pairs, c);
                    return Ok((self.list_assign(list)?, Kind::E));
                }
                (expr_array(self.arena, None, o, pairs, c), Kind::D)
            }
            TokenId::T_ARRAY => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let pairs = self.array_pair_list()?;
                let c = self.expect(RPAREN)?;
                (expr_array(self.arena, Some(k), o, pairs, c), Kind::D)
            }
            TokenId::T_CONSTANT_ENCAPSED_STRING => {
                (scalar_string(self.arena, self.bump()), Kind::D)
            }
            _ => return Ok((self.primary()?, Kind::E)),
        };
        self.postfix(node, kind)
    }

    /// Extend a chain with `[]`, `{}`, `->`, `::` and calls.
    pub fn postfix(&mut self, mut node: Node<'a>, mut kind: Kind) -> R<(Node<'a>, Kind)> {
        loop {
            match self.id() {
                LBRACKET if kind != Kind::N && kind != Kind::E => {
                    let o = self.bump();
                    let dim = if self.id() == RBRACKET {
                        None
                    } else {
                        Some(self.expr()?)
                    };
                    let c = self.expect(RBRACKET)?;
                    node = dim_fetch(self.arena, Some(node), o, dim, c);
                    kind = Kind::V;
                }
                LBRACE if kind == Kind::V || kind == Kind::D => {
                    let o = self.bump();
                    let dim = self.expr()?;
                    let c = self.expect(RBRACE)?;
                    node = dim_fetch(self.arena, Some(node), o, Some(dim), c);
                    kind = Kind::V;
                }
                TokenId::T_OBJECT_OPERATOR if kind == Kind::V || kind == Kind::D => {
                    let arrow = self.bump();
                    let prop = self.property_name()?;
                    node = if self.id() == LPAREN {
                        let args = self.argument_list()?;
                        method_call(self.arena, Some(node), arrow, prop, args)
                    } else {
                        property_fetch(self.arena, Some(node), arrow, prop)
                    };
                    kind = Kind::V;
                }
                TokenId::T_PAAMAYIM_NEKUDOTAYIM
                    if kind == Kind::V || kind == Kind::D || kind == Kind::N =>
                {
                    let dc = self.bump();
                    match self.id() {
                        TokenId::T_VARIABLE | DOLLAR => {
                            let sv = self.simple_variable()?;
                            node = if self.id() == LPAREN {
                                let args = self.argument_list()?;
                                static_call(
                                    self.arena,
                                    Some(node),
                                    dc,
                                    Member::Node(Some(sv)),
                                    args,
                                )
                            } else {
                                static_prop(self.arena, Some(node), dc, Some(sv))
                            };
                            kind = Kind::V;
                        }
                        LBRACE => {
                            let b = self.braced_expr()?;
                            if self.id() != LPAREN {
                                return Err(Fail);
                            }
                            let args = self.argument_list()?;
                            node =
                                static_call(self.arena, Some(node), dc, Member::Brackets(b), args);
                            kind = Kind::V;
                        }
                        _ => {
                            let name = self.identifier()?;
                            if self.id() == LPAREN {
                                let args = self.argument_list()?;
                                node = static_call(
                                    self.arena,
                                    Some(node),
                                    dc,
                                    Member::Node(Some(ident(self.arena, name))),
                                    args,
                                );
                                kind = Kind::V;
                            } else {
                                node = class_const(self.arena, Some(node), dc, name);
                                kind = Kind::K;
                            }
                        }
                    }
                }
                LPAREN if kind == Kind::V || kind == Kind::D => {
                    let args = self.argument_list()?;
                    node = function_call(self.arena, Some(node), args);
                    kind = Kind::V;
                }
                _ => {
                    if kind == Kind::N {
                        return Err(Fail);
                    }
                    return Ok((node, kind));
                }
            }
        }
    }

    /// `'{' expr '}'` of `member_name` and `property_name`.
    fn braced_expr(&mut self) -> R<Brackets<'a>> {
        let o = self.bump();
        let expr = self.expr()?;
        let c = self.expect(RBRACE)?;
        Ok(Brackets {
            pos: toks(&o, &c),
            open: o,
            child: Some(expr),
            close: c,
        })
    }

    /// `property_name`.
    fn property_name(&mut self) -> R<Member<'a>> {
        match self.id() {
            TokenId::T_STRING => Ok(Member::Node(Some(ident(self.arena, self.bump())))),
            LBRACE => Ok(Member::Brackets(self.braced_expr()?)),
            _ => Ok(Member::Node(Some(self.simple_variable()?))),
        }
    }

    /// `class_name_reference`.
    fn class_name_reference(&mut self) -> R<Node<'a>> {
        let mut node = match self.id() {
            TokenId::T_STATIC => ident(self.arena, self.bump()),
            TokenId::T_STRING | TokenId::T_NAMESPACE | TokenId::T_NS_SEPARATOR => self.name()?,
            _ => self.simple_variable()?,
        };
        let mut class_name = !matches!(node, Node::ExprVariable(_));
        loop {
            match self.id() {
                LBRACKET if !class_name => {
                    let o = self.bump();
                    let dim = if self.id() == RBRACKET {
                        None
                    } else {
                        Some(self.expr()?)
                    };
                    let c = self.expect(RBRACKET)?;
                    node = dim_fetch(self.arena, Some(node), o, dim, c);
                }
                LBRACE if !class_name => {
                    let o = self.bump();
                    let dim = self.expr()?;
                    let c = self.expect(RBRACE)?;
                    node = dim_fetch(self.arena, Some(node), o, Some(dim), c);
                }
                TokenId::T_OBJECT_OPERATOR if !class_name => {
                    let arrow = self.bump();
                    let prop = self.property_name()?;
                    node = property_fetch(self.arena, Some(node), arrow, prop);
                }
                TokenId::T_PAAMAYIM_NEKUDOTAYIM => {
                    let dc = self.bump();
                    let sv = self.simple_variable()?;
                    node = static_prop(self.arena, Some(node), dc, Some(sv));
                    class_name = false;
                }
                _ => return Ok(node),
            }
        }
    }

    /// `argument_list`.
    pub fn argument_list(&mut self) -> R<ArgList<'a>> {
        let o = self.expect(LPAREN)?;
        let mut args = ArgList::default();
        if self.id() != RPAREN {
            args.args = Some(bumpalo::vec![in self.arena; self.argument()?]);
            while self.id() == COMMA {
                push_tok(self.arena, &mut args.seps, self.bump());
                if self.id() == RPAREN {
                    break;
                }
                let arg = self.argument()?;
                push_node(self.arena, &mut args.args, arg);
            }
        }
        let c = self.expect(RPAREN)?;
        args.pos = toks(&o, &c);
        args.open = Some(o);
        args.close = Some(c);
        Ok(args)
    }

    fn argument(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_ELLIPSIS => {
                let dots = self.bump();
                let expr = self.expr()?;
                Ok(Argument {
                    position: tok_node(&dots, expr.position()),
                    variadic_tkn: Some(dots),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena))
            }
            AMP => {
                let amp = self.bump();
                let v = self.variable()?;
                Ok(Argument {
                    position: tok_node(&amp, v.position()),
                    ampersand_tkn: Some(amp),
                    expr: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let expr = self.expr()?;
                Ok(Argument {
                    position: expr.position(),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    /// `array_pair_list`.
    pub fn array_pair_list(&mut self) -> R<SepList<'a>> {
        let mut pairs = SepList::one(self.arena, self.possible_array_pair()?);
        while self.id() == COMMA {
            let sep = self.bump();
            let pair = self.possible_array_pair()?;
            pairs.push(self.arena, sep, pair);
        }
        Ok(array_pair_list(pairs))
    }

    fn possible_array_pair(&mut self) -> R<Node<'a>> {
        match self.id() {
            COMMA | RBRACKET | RPAREN => Ok(ExprArrayItem::default().node(self.arena)),
            AMP => {
                let amp = self.bump();
                let v = self.variable()?;
                Ok(ExprArrayItem {
                    position: tok_node(&amp, v.position()),
                    ampersand_tkn: Some(amp),
                    val: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_ELLIPSIS => {
                let dots = self.bump();
                let v = self.expr()?;
                Ok(ExprArrayItem {
                    position: tok_node(&dots, v.position()),
                    ellipsis_tkn: Some(dots),
                    val: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_LIST => {
                let (list, end) = self.pair_list()?;
                let Some(end) = end else {
                    return self.pair_value(list);
                };
                Ok(ExprArrayItem {
                    position: toks(list_tkn(&list), &end),
                    val: Some(list),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let key = self.expr()?;
                self.pair_value(key)
            }
        }
    }

    /// `list(...)` inside an array pair: the list, and its closing token when
    /// it stands alone; an assignment otherwise.
    fn pair_list(&mut self) -> R<(Node<'a>, Option<Token<'a>>)> {
        let k = self.bump();
        let o = self.expect(LPAREN)?;
        let pairs = self.array_pair_list()?;
        let c = self.expect(RPAREN)?;
        if self.id() == EQ {
            let list = expr_list(self.arena, Some(k), o, pairs, c);
            let assign = self.list_assign(list)?;
            return Ok((self.binary_loop(assign, 0)?, None));
        }
        let end = c;
        Ok((expr_list(self.arena, Some(k), o, pairs, c), Some(end)))
    }

    /// The rest of an array pair after its first expression.
    fn pair_value(&mut self, first: Node<'a>) -> R<Node<'a>> {
        if self.id() != TokenId::T_DOUBLE_ARROW {
            return Ok(ExprArrayItem {
                position: first.position(),
                val: Some(first),
                ..Default::default()
            }
            .node(self.arena));
        }
        let arrow = self.bump();
        match self.id() {
            AMP => {
                let amp = self.bump();
                let v = self.variable()?;
                Ok(ExprArrayItem {
                    position: nodes(first.position(), v.position()),
                    key: Some(first),
                    double_arrow_tkn: Some(arrow),
                    ampersand_tkn: Some(amp),
                    val: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_LIST => {
                let (list, end) = self.pair_list()?;
                let position = match &end {
                    Some(end) => node_tok(first.position(), end),
                    None => nodes(first.position(), list.position()),
                };
                Ok(ExprArrayItem {
                    position,
                    key: Some(first),
                    double_arrow_tkn: Some(arrow),
                    val: Some(list),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let v = self.expr()?;
                Ok(ExprArrayItem {
                    position: nodes(first.position(), v.position()),
                    key: Some(first),
                    double_arrow_tkn: Some(arrow),
                    val: Some(v),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    /// Expressions that never start a dereference chain.
    fn primary(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_LNUMBER => Ok(lnumber(self.arena, self.bump())),
            TokenId::T_DNUMBER => Ok(dnumber(self.arena, self.bump())),
            TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_DIR
            | TokenId::T_TRAIT_C
            | TokenId::T_METHOD_C
            | TokenId::T_FUNC_C
            | TokenId::T_NS_C
            | TokenId::T_CLASS_C => Ok(magic_const(self.arena, self.bump())),
            TokenId::T_START_HEREDOC => {
                let o = self.bump();
                let parts = match self.id() {
                    TokenId::T_END_HEREDOC => None,
                    TokenId::T_ENCAPSED_AND_WHITESPACE
                        if self.peek(1) == TokenId::T_END_HEREDOC =>
                    {
                        Some(bumpalo::vec![in self.arena; encapsed_part(self.arena, self.bump())])
                    }
                    _ => Some(self.encaps_list()?),
                };
                let c = self.expect(TokenId::T_END_HEREDOC)?;
                Ok(heredoc(self.arena, o, parts, c))
            }
            DQUOTE => {
                let o = self.bump();
                let parts = self.encaps_list()?;
                let c = self.expect(DQUOTE)?;
                Ok(ScalarEncapsed {
                    position: toks(&o, &c),
                    open_quote_tkn: Some(o),
                    parts: Some(parts),
                    close_quote_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            BACKTICK => {
                let o = self.bump();
                let parts = match self.id() {
                    BACKTICK => Some(Vec::new_in(self.arena)),
                    TokenId::T_ENCAPSED_AND_WHITESPACE if self.peek(1) == BACKTICK => {
                        Some(bumpalo::vec![in self.arena; encapsed_part(self.arena, self.bump())])
                    }
                    _ => Some(self.encaps_list()?),
                };
                let c = self.expect(BACKTICK)?;
                Ok(ExprShellExec {
                    position: toks(&o, &c),
                    open_backtick_tkn: Some(o),
                    parts,
                    close_backtick_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_NEW => self.new_expr(),
            TokenId::T_EXIT => {
                let k = self.bump();
                if self.id() != LPAREN {
                    return Ok(exit(self.arena, k, None));
                }
                let o = self.bump();
                let expr = self.optional_expr()?;
                let c = self.expect(RPAREN)?;
                Ok(exit(self.arena, k, Some((o, expr, c))))
            }
            TokenId::T_FUNCTION | TokenId::T_FN => self.inline_function(),
            TokenId::T_ISSET => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let mut vars = SepList::one(self.arena, self.expr()?);
                while self.id() == COMMA {
                    let sep = self.bump();
                    if self.id() == RPAREN {
                        push_tok(self.arena, &mut vars.seps, sep);
                        break;
                    }
                    let expr = self.expr()?;
                    vars.push(self.arena, sep, expr);
                }
                let c = self.expect(RPAREN)?;
                Ok(ExprIsset {
                    position: toks(&k, &c),
                    isset_tkn: Some(k),
                    open_parenthesis_tkn: Some(o),
                    vars: vars.items,
                    separator_tkns: vars.seps,
                    close_parenthesis_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_EMPTY => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let expr = self.expr()?;
                let c = self.expect(RPAREN)?;
                Ok(ExprEmpty {
                    position: toks(&k, &c),
                    empty_tkn: Some(k),
                    open_parenthesis_tkn: Some(o),
                    expr: Some(expr),
                    close_parenthesis_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_EVAL => {
                let k = self.bump();
                let o = self.expect(LPAREN)?;
                let expr = self.expr()?;
                let c = self.expect(RPAREN)?;
                Ok(ExprEval {
                    position: toks(&k, &c),
                    eval_tkn: Some(k),
                    open_parenthesis_tkn: Some(o),
                    expr: Some(expr),
                    close_parenthesis_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => Err(Fail),
        }
    }

    /// `new_expr`.
    fn new_expr(&mut self) -> R<Node<'a>> {
        let k = self.bump();
        if self.id() == TokenId::T_CLASS {
            let class = self.anonymous_class()?;
            return Ok(ExprNew {
                position: tok_node(&k, class.position()),
                new_tkn: Some(k),
                class: Some(class),
                ..Default::default()
            }
            .node(self.arena));
        }
        let class = self.class_name_reference()?;
        if self.id() == LPAREN {
            let args = self.argument_list()?;
            return Ok(ExprNew {
                position: tok_node(&k, args.pos),
                new_tkn: Some(k),
                class: Some(class),
                open_parenthesis_tkn: args.open,
                args: args.args,
                separator_tkns: args.seps,
                close_parenthesis_tkn: args.close,
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(ExprNew {
            position: tok_node(&k, class.position()),
            new_tkn: Some(k),
            class: Some(class),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `encaps_list`: at least one variable, maybe after one string.
    fn encaps_list(&mut self) -> R<Vec<'a, Node<'a>>> {
        let mut parts = Vec::new_in(self.arena);
        if self.id() == TokenId::T_ENCAPSED_AND_WHITESPACE {
            parts.push(encapsed_part(self.arena, self.bump()));
        }
        parts.push(self.encaps_var()?);
        loop {
            match self.id() {
                TokenId::T_ENCAPSED_AND_WHITESPACE => {
                    parts.push(encapsed_part(self.arena, self.bump()))
                }
                TokenId::T_VARIABLE
                | TokenId::T_DOLLAR_OPEN_CURLY_BRACES
                | TokenId::T_CURLY_OPEN => parts.push(self.encaps_var()?),
                _ => return Ok(parts),
            }
        }
    }

    /// `encaps_var`.
    fn encaps_var(&mut self) -> R<Node<'a>> {
        match self.id() {
            TokenId::T_VARIABLE => {
                let v = self.bump();
                match self.id() {
                    LBRACKET => {
                        let o = self.bump();
                        let dim = match self.id() {
                            TokenId::T_STRING => scalar_string(self.arena, self.bump()),
                            TokenId::T_NUM_STRING => num_string(self.arena, self.bump()),
                            TokenId::T_VARIABLE => var(self.arena, self.bump()),
                            MINUS => {
                                let m = self.bump();
                                let num = self.expect(TokenId::T_NUM_STRING)?;
                                negative_num_string(self.arena, m, num)
                            }
                            _ => return Err(Fail),
                        };
                        let c = self.expect(RBRACKET)?;
                        Ok(ExprArrayDimFetch {
                            position: toks(&v, &c),
                            var: Some(var(self.arena, v)),
                            open_bracket_tkn: Some(o),
                            dim: Some(dim),
                            close_bracket_tkn: Some(c),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    TokenId::T_OBJECT_OPERATOR => {
                        let arrow = self.bump();
                        let p = self.expect(TokenId::T_STRING)?;
                        Ok(ExprPropertyFetch {
                            position: toks(&v, &p),
                            var: Some(var(self.arena, v)),
                            object_operator_tkn: Some(arrow),
                            prop: Some(ident(self.arena, p)),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    _ => Ok(var(self.arena, v)),
                }
            }
            TokenId::T_DOLLAR_OPEN_CURLY_BRACES => {
                let o = self.bump();
                if self.id() == TokenId::T_STRING_VARNAME {
                    let nm = self.bump();
                    if self.id() == LBRACKET {
                        let os = self.bump();
                        let dim = self.expr()?;
                        let cs = self.expect(RBRACKET)?;
                        let c = self.expect(RBRACE)?;
                        return Ok(ScalarEncapsedStringVar {
                            position: toks(&o, &os),
                            dollar_open_curly_bracket_tkn: Some(o),
                            name: Some(ident(self.arena, nm)),
                            open_square_bracket_tkn: Some(os),
                            dim: Some(dim),
                            close_square_bracket_tkn: Some(cs),
                            close_curly_bracket_tkn: Some(c),
                            ..Default::default()
                        }
                        .node(self.arena));
                    }
                    let c = self.expect(RBRACE)?;
                    return Ok(ScalarEncapsedStringVar {
                        position: toks(&o, &c),
                        dollar_open_curly_bracket_tkn: Some(o),
                        name: Some(ident(self.arena, nm)),
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let expr = self.expr()?;
                let c = self.expect(RBRACE)?;
                Ok(ScalarEncapsedStringVar {
                    position: toks(&o, &c),
                    dollar_open_curly_bracket_tkn: Some(o),
                    name: Some(expr),
                    close_curly_bracket_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_CURLY_OPEN => {
                let o = self.bump();
                let v = self.variable()?;
                let c = self.expect(RBRACE)?;
                Ok(ScalarEncapsedStringBrackets {
                    position: toks(&o, &c),
                    open_curly_bracket_tkn: Some(o),
                    var: Some(v),
                    close_curly_bracket_tkn: Some(c),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => Err(Fail),
        }
    }
}

/// The `list` keyword token of an `ExprList`.
fn list_tkn<'b, 'a>(list: &'b Node<'a>) -> &'b Token<'a> {
    match list {
        Node::ExprList(l) => l.list_tkn.as_ref().unwrap(),
        _ => unreachable!("list expected"),
    }
}
