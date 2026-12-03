//! Position helpers, the intermediate nodes of Go `node.go` and node
//! constructors shared by both php7 parsers.

use crate::ast::*;
use crate::position::Position;
use crate::token::{Token, TokenId};

pub(super) type Pos = Option<Position>;

#[inline]
fn start(pos: Pos) -> (i32, i32) {
    match pos {
        Some(pos) => (pos.start_line, pos.start_pos),
        None => (-1, -1),
    }
}

#[inline]
fn end(pos: Pos) -> (i32, i32) {
    match pos {
        Some(pos) => (pos.end_line, pos.end_pos),
        None => (-1, -1),
    }
}

#[inline]
fn make(start: (i32, i32), end: (i32, i32)) -> Pos {
    Some(Position::new(start.0, end.0, start.1, end.1))
}

/// Position of an optional node; Go treats nil nodes and nil positions alike.
#[inline]
pub(super) fn np(node: &Option<Node<'_>>) -> Pos {
    node.as_ref().and_then(Node::position)
}

#[inline]
fn first(list: &Option<Vec<Node<'_>>>) -> Pos {
    list.as_ref()
        .and_then(|list| list.first())
        .and_then(Node::position)
}

#[inline]
fn last(list: &Option<Vec<Node<'_>>>) -> Pos {
    list.as_ref()
        .and_then(|list| list.last())
        .and_then(Node::position)
}

#[inline]
pub(super) fn tok(token: &Token<'_>) -> Pos {
    Some(token.position.unwrap_or_default())
}

#[inline]
pub(super) fn toks(a: &Token<'_>, b: &Token<'_>) -> Pos {
    make(start(a.position), end(b.position))
}

#[inline]
pub(super) fn tok_node(a: &Token<'_>, b: Pos) -> Pos {
    make(start(a.position), end(b))
}

#[inline]
pub(super) fn node_tok(a: Pos, b: &Token<'_>) -> Pos {
    make(start(a), end(b.position))
}

#[inline]
pub(super) fn nodes(a: Pos, b: Pos) -> Pos {
    make(start(a), end(b))
}

#[inline]
pub(super) fn list(list: &Option<Vec<Node<'_>>>) -> Pos {
    make(start(first(list)), end(last(list)))
}

#[inline]
pub(super) fn list_tok(list: &Option<Vec<Node<'_>>>, b: &Token<'_>) -> Pos {
    make(start(first(list)), end(b.position))
}

#[inline]
pub(super) fn tok_list(a: &Token<'_>, list: &Option<Vec<Node<'_>>>) -> Pos {
    make(start(a.position), end(last(list)))
}

#[inline]
pub(super) fn node_list(a: Pos, list: &Option<Vec<Node<'_>>>) -> Pos {
    make(start(a), end(last(list)))
}

#[inline]
pub(super) fn list_node(list: &Option<Vec<Node<'_>>>, b: Pos) -> Pos {
    make(start(first(list)), end(b))
}

/// Go `NewOptionalListTokensPosition`: starts at `token` when the list is nil.
#[inline]
pub(super) fn opt_list_toks(list: &Option<Vec<Node<'_>>>, token: &Token<'_>, b: &Token<'_>) -> Pos {
    match list {
        None => toks(token, b),
        Some(_) => make(start(first(list)), end(b.position)),
    }
}

/// Go `ParserSeparatedList`.
#[derive(Default)]
pub(super) struct SepList<'a> {
    pub items: Option<Vec<'a, Node<'a>>>,
    pub seps: Option<Vec<'a, &'a Token<'a>>>,
}

impl<'a> SepList<'a> {
    #[inline]
    pub fn one(arena: &'a Arena, item: Node<'a>) -> Self {
        SepList {
            items: Some(bumpalo::vec![in arena; item]),
            seps: None,
        }
    }

    #[inline]
    pub fn push(&mut self, arena: &'a Arena, sep: &'a Token<'a>, item: Node<'a>) {
        push_tok(arena, &mut self.seps, sep);
        push_node(arena, &mut self.items, item);
    }
}

/// Go `ArgumentList`.
#[derive(Default)]
pub(super) struct ArgList<'a> {
    pub pos: Pos,
    pub open: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub seps: Option<Vec<'a, &'a Token<'a>>>,
    pub close: Option<&'a Token<'a>>,
}

/// Go `ParserBrackets`.
pub(super) struct Brackets<'a> {
    pub pos: Pos,
    pub open: &'a Token<'a>,
    pub child: Option<Node<'a>>,
    pub close: &'a Token<'a>,
}

/// Go `TraitAdaptationList`.
pub(super) struct Adaptations<'a> {
    pub pos: Pos,
    pub open: &'a Token<'a>,
    pub list: Option<Vec<'a, Node<'a>>>,
    pub close: &'a Token<'a>,
}

/// Go `ReturnType`.
#[derive(Default)]
pub(super) struct ReturnType<'a> {
    pub colon: Option<&'a Token<'a>>,
    pub ty: Option<Node<'a>>,
}

/// Go `TraitMethodRef`.
pub(super) struct MethodRef<'a> {
    pub pos: Pos,
    pub r#trait: Option<Node<'a>>,
    pub double_colon: Option<&'a Token<'a>>,
    pub method: Option<Node<'a>>,
}

/// A `member_name` or `property_name`: a node or `{expr}`.
pub(super) enum Member<'a> {
    Node(Option<Node<'a>>),
    Brackets(Brackets<'a>),
}

impl Member<'_> {
    #[inline]
    pub fn pos(&self) -> Pos {
        match self {
            Member::Node(node) => np(node),
            Member::Brackets(brackets) => brackets.pos,
        }
    }
}

#[inline]
pub(super) fn push_tok<'a>(
    arena: &'a Arena,
    list: &mut Option<Vec<'a, &'a Token<'a>>>,
    token: &'a Token<'a>,
) {
    list.get_or_insert_with(|| Vec::new_in(arena)).push(token);
}

#[inline]
pub(super) fn push_node<'a>(
    arena: &'a Arena,
    list: &mut Option<Vec<'a, Node<'a>>>,
    node: Node<'a>,
) {
    list.get_or_insert_with(|| Vec::new_in(arena)).push(node);
}

#[inline]
pub(super) fn ident<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    Identifier {
        position: tok(token),
        value: token.value,
        identifier_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn var<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    let position = tok(token);
    ExprVariable {
        position,
        name: Some(ident(arena, token)),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn name_part<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    NamePart {
        position: tok(token),
        value: token.value,
        string_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn name<'a>(arena: &'a Arena, parts: SepList<'a>) -> Node<'a> {
    Name {
        position: list(&parts.items),
        parts: parts.items,
        separator_tkns: parts.seps,
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn encapsed_part<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    ScalarEncapsedStringPart {
        position: tok(token),
        value: token.value,
        encapsed_str_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn scalar_string<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    ScalarString {
        position: tok(token),
        value: token.value,
        string_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn lnumber<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    ScalarLnumber {
        position: tok(token),
        value: token.value,
        number_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn dnumber<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    ScalarDnumber {
        position: tok(token),
        value: token.value,
        number_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn magic_const<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    ScalarMagicConstant {
        position: tok(token),
        value: token.value,
        magic_const_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn inline_html<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    StmtInlineHtml {
        position: tok(token),
        value: token.value,
        inline_html_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

#[inline]
pub(super) fn nop<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    StmtNop {
        position: tok(token),
        semi_colon_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

/// Statement list of an alternative syntax body.
#[inline]
pub(super) fn stmt_list<'a>(arena: &'a Arena, stmts: Option<Vec<'a, Node<'a>>>) -> Node<'a> {
    StmtStmtList {
        position: list(&stmts),
        stmts,
        ..Default::default()
    }
    .node(arena)
}

/// Go `strconv.Atoi` succeeds.
pub(super) fn atoi_ok(value: &[u8]) -> bool {
    let digits = match value.first() {
        Some(b'+' | b'-') => &value[1..],
        _ => value,
    };
    if digits.is_empty() {
        return false;
    }
    let negative = value[0] == b'-';
    let mut n: i64 = 0;
    for &c in digits {
        if !c.is_ascii_digit() {
            return false;
        }
        let d = (c - b'0') as i64;
        n = match n.checked_mul(10).and_then(|n| {
            if negative {
                n.checked_sub(d)
            } else {
                n.checked_add(d)
            }
        }) {
            Some(n) => n,
            None => return false,
        };
    }
    true
}

/// `encaps_var_offset: T_NUM_STRING`.
pub(super) fn num_string<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    if atoi_ok(token.bytes()) {
        lnumber(arena, token)
    } else {
        scalar_string(arena, token)
    }
}

/// `encaps_var_offset: '-' T_NUM_STRING`.
pub(super) fn negative_num_string<'a>(
    arena: &'a Arena,
    minus: &'a Token<'a>,
    token: &'a Token<'a>,
) -> Node<'a> {
    let position = toks(minus, token);
    if atoi_ok(token.bytes()) {
        ExprUnaryMinus {
            position,
            minus_tkn: Some(minus),
            expr: Some(lnumber(arena, token)),
            ..Default::default()
        }
        .node(arena)
    } else {
        let mut value = Vec::with_capacity_in(token.bytes().len() + 1, arena);
        value.push(b'-');
        value.extend_from_slice(token.bytes());
        ScalarString {
            position,
            minus_tkn: Some(minus),
            string_tkn: Some(token),
            value: Some(value.into_bump_slice()),
            ..Default::default()
        }
        .node(arena)
    }
}

/// `array_pair_list`: a single empty pair means no items.
#[inline]
pub(super) fn array_pair_list(mut pairs: SepList<'_>) -> SepList<'_> {
    if let Some(items) = &pairs.items
        && items.len() == 1
        && let Node::ExprArrayItem(item) = &items[0]
        && item.key.is_none()
        && item.val.is_none()
    {
        pairs.items = None;
    }
    pairs
}

/// `parameter`, with or without a default value.
#[allow(clippy::too_many_arguments)]
pub(super) fn parameter<'a>(
    arena: &'a Arena,
    ty: Option<Node<'a>>,
    ampersand: Option<&'a Token<'a>>,
    variadic: Option<&'a Token<'a>>,
    variable: &'a Token<'a>,
    equal: Option<&'a Token<'a>>,
    default: Option<Node<'a>>,
) -> Node<'a> {
    let position = if equal.is_some() {
        let end = np(&default);
        if ty.is_some() {
            nodes(np(&ty), end)
        } else if let Some(t) = &ampersand {
            tok_node(t, end)
        } else if let Some(t) = &variadic {
            tok_node(t, end)
        } else {
            tok_node(variable, end)
        }
    } else if ty.is_some() {
        node_tok(np(&ty), variable)
    } else if let Some(t) = &ampersand {
        toks(t, variable)
    } else if let Some(t) = &variadic {
        toks(t, variable)
    } else {
        tok(variable)
    };
    Parameter {
        position,
        r#type: ty,
        ampersand_tkn: ampersand,
        variadic_tkn: variadic,
        var: Some(var(arena, variable)),
        equal_tkn: equal,
        default_value: default,
        ..Default::default()
    }
    .node(arena)
}

/// Binary expression for the operator token `op`.
pub(super) fn binary<'a>(
    arena: &'a Arena,
    left: Option<Node<'a>>,
    op: &'a Token<'a>,
    right: Option<Node<'a>>,
) -> Node<'a> {
    let position = nodes(np(&left), np(&right));
    macro_rules! bin {
        ($ty:ident) => {
            $ty {
                position,
                left,
                op_tkn: Some(op),
                right,
                ..Default::default()
            }
            .node(arena)
        };
    }
    match op.id {
        TokenId::T_BOOLEAN_OR => bin!(ExprBinaryBooleanOr),
        TokenId::T_BOOLEAN_AND => bin!(ExprBinaryBooleanAnd),
        TokenId::T_LOGICAL_OR => bin!(ExprBinaryLogicalOr),
        TokenId::T_LOGICAL_AND => bin!(ExprBinaryLogicalAnd),
        TokenId::T_LOGICAL_XOR => bin!(ExprBinaryLogicalXor),
        TokenId::T_POW => bin!(ExprBinaryPow),
        TokenId::T_SL => bin!(ExprBinaryShiftLeft),
        TokenId::T_SR => bin!(ExprBinaryShiftRight),
        TokenId::T_IS_IDENTICAL => bin!(ExprBinaryIdentical),
        TokenId::T_IS_NOT_IDENTICAL => bin!(ExprBinaryNotIdentical),
        TokenId::T_IS_EQUAL => bin!(ExprBinaryEqual),
        TokenId::T_IS_NOT_EQUAL => bin!(ExprBinaryNotEqual),
        TokenId::T_IS_SMALLER_OR_EQUAL => bin!(ExprBinarySmallerOrEqual),
        TokenId::T_IS_GREATER_OR_EQUAL => bin!(ExprBinaryGreaterOrEqual),
        TokenId::T_SPACESHIP => bin!(ExprBinarySpaceship),
        TokenId::T_COALESCE => bin!(ExprBinaryCoalesce),
        TokenId(id) => match id as u8 {
            b'|' => bin!(ExprBinaryBitwiseOr),
            b'&' => bin!(ExprBinaryBitwiseAnd),
            b'^' => bin!(ExprBinaryBitwiseXor),
            b'.' => bin!(ExprBinaryConcat),
            b'+' => bin!(ExprBinaryPlus),
            b'-' => bin!(ExprBinaryMinus),
            b'*' => bin!(ExprBinaryMul),
            b'/' => bin!(ExprBinaryDiv),
            b'%' => bin!(ExprBinaryMod),
            b'<' => bin!(ExprBinarySmaller),
            b'>' => bin!(ExprBinaryGreater),
            _ => unreachable!("binary operator {:?}", op.id),
        },
    }
}

/// Assignment for the operator token `op`, except `=&`.
pub(super) fn assign<'a>(
    arena: &'a Arena,
    var: Option<Node<'a>>,
    op: &'a Token<'a>,
    expr: Option<Node<'a>>,
) -> Node<'a> {
    let position = nodes(np(&var), np(&expr));
    macro_rules! asg {
        ($ty:ident) => {
            $ty {
                position,
                var,
                equal_tkn: Some(op),
                expr,
                ..Default::default()
            }
            .node(arena)
        };
    }
    match op.id {
        TokenId::T_PLUS_EQUAL => asg!(ExprAssignPlus),
        TokenId::T_MINUS_EQUAL => asg!(ExprAssignMinus),
        TokenId::T_MUL_EQUAL => asg!(ExprAssignMul),
        TokenId::T_POW_EQUAL => asg!(ExprAssignPow),
        TokenId::T_DIV_EQUAL => asg!(ExprAssignDiv),
        TokenId::T_CONCAT_EQUAL => asg!(ExprAssignConcat),
        TokenId::T_MOD_EQUAL => asg!(ExprAssignMod),
        TokenId::T_AND_EQUAL => asg!(ExprAssignBitwiseAnd),
        TokenId::T_OR_EQUAL => asg!(ExprAssignBitwiseOr),
        TokenId::T_XOR_EQUAL => asg!(ExprAssignBitwiseXor),
        TokenId::T_SL_EQUAL => asg!(ExprAssignShiftLeft),
        TokenId::T_SR_EQUAL => asg!(ExprAssignShiftRight),
        TokenId::T_COALESCE_EQUAL => asg!(ExprAssignCoalesce),
        _ => asg!(ExprAssign),
    }
}

/// Prefix expression for the operator token `op`: casts, unary operators and
/// the keywords taking one expression.
pub(super) fn prefix<'a>(arena: &'a Arena, op: &'a Token<'a>, expr: Option<Node<'a>>) -> Node<'a> {
    let position = tok_node(op, np(&expr));
    let id = op.id;
    let op = Some(op);
    macro_rules! pre {
        ($ty:ident, $field:ident) => {
            $ty {
                position,
                $field: op,
                expr,
                ..Default::default()
            }
            .node(arena)
        };
    }
    match id {
        TokenId::T_INT_CAST => pre!(ExprCastInt, cast_tkn),
        TokenId::T_DOUBLE_CAST => pre!(ExprCastDouble, cast_tkn),
        TokenId::T_STRING_CAST => pre!(ExprCastString, cast_tkn),
        TokenId::T_ARRAY_CAST => pre!(ExprCastArray, cast_tkn),
        TokenId::T_OBJECT_CAST => pre!(ExprCastObject, cast_tkn),
        TokenId::T_BOOL_CAST => pre!(ExprCastBool, cast_tkn),
        TokenId::T_UNSET_CAST => pre!(ExprCastUnset, cast_tkn),
        TokenId::T_CLONE => pre!(ExprClone, clone_tkn),
        TokenId::T_PRINT => pre!(ExprPrint, print_tkn),
        TokenId::T_YIELD_FROM => pre!(ExprYieldFrom, yield_from_tkn),
        TokenId::T_INCLUDE => pre!(ExprInclude, include_tkn),
        TokenId::T_INCLUDE_ONCE => pre!(ExprIncludeOnce, include_once_tkn),
        TokenId::T_REQUIRE => pre!(ExprRequire, require_tkn),
        TokenId::T_REQUIRE_ONCE => pre!(ExprRequireOnce, require_once_tkn),
        TokenId(id) => match id as u8 {
            b'+' => pre!(ExprUnaryPlus, plus_tkn),
            b'-' => pre!(ExprUnaryMinus, minus_tkn),
            b'!' => pre!(ExprBooleanNot, exclamation_tkn),
            b'~' => pre!(ExprBitwiseNot, tilda_tkn),
            b'@' => pre!(ExprErrorSuppress, at_tkn),
            _ => unreachable!("prefix operator"),
        },
    }
}

/// `T_INC variable`, `T_DEC variable`.
pub(super) fn pre_inc_dec<'a>(
    arena: &'a Arena,
    op: &'a Token<'a>,
    var: Option<Node<'a>>,
) -> Node<'a> {
    let position = tok_node(op, np(&var));
    if op.id == TokenId::T_INC {
        ExprPreInc {
            position,
            inc_tkn: Some(op),
            var,
            ..Default::default()
        }
        .node(arena)
    } else {
        ExprPreDec {
            position,
            dec_tkn: Some(op),
            var,
            ..Default::default()
        }
        .node(arena)
    }
}

/// `variable T_INC`, `variable T_DEC`.
pub(super) fn post_inc_dec<'a>(
    arena: &'a Arena,
    var: Option<Node<'a>>,
    op: &'a Token<'a>,
) -> Node<'a> {
    let position = node_tok(np(&var), op);
    if op.id == TokenId::T_INC {
        ExprPostInc {
            position,
            var,
            inc_tkn: Some(op),
            ..Default::default()
        }
        .node(arena)
    } else {
        ExprPostDec {
            position,
            var,
            dec_tkn: Some(op),
            ..Default::default()
        }
        .node(arena)
    }
}

/// `T_START_HEREDOC T_ENCAPSED_AND_WHITESPACE T_END_HEREDOC` and friends.
pub(super) fn heredoc<'a>(
    arena: &'a Arena,
    open: &'a Token<'a>,
    parts: Option<Vec<'a, Node<'a>>>,
    close: &'a Token<'a>,
) -> Node<'a> {
    ScalarHeredoc {
        position: toks(open, close),
        open_heredoc_tkn: Some(open),
        parts,
        close_heredoc_tkn: Some(close),
        ..Default::default()
    }
    .node(arena)
}

/// `expr_without_variable: '(' expr ')'` and its `dereferencable` twins.
#[inline]
pub(super) fn brackets<'a>(
    arena: &'a Arena,
    open: &'a Token<'a>,
    expr: Option<Node<'a>>,
    close: &'a Token<'a>,
) -> Node<'a> {
    ExprBrackets {
        position: toks(open, close),
        open_parenthesis_tkn: Some(open),
        expr,
        close_parenthesis_tkn: Some(close),
        ..Default::default()
    }
    .node(arena)
}

/// `ExprArrayDimFetch` of `var[dim]` or `var{dim}`.
#[inline]
pub(super) fn dim_fetch<'a>(
    arena: &'a Arena,
    var: Option<Node<'a>>,
    open: &'a Token<'a>,
    dim: Option<Node<'a>>,
    close: &'a Token<'a>,
) -> Node<'a> {
    ExprArrayDimFetch {
        position: node_tok(np(&var), close),
        var,
        open_bracket_tkn: Some(open),
        dim,
        close_bracket_tkn: Some(close),
        ..Default::default()
    }
    .node(arena)
}

/// `var->prop`.
pub(super) fn property_fetch<'a>(
    arena: &'a Arena,
    var: Option<Node<'a>>,
    arrow: &'a Token<'a>,
    prop: Member<'a>,
) -> Node<'a> {
    let position = nodes(np(&var), prop.pos());
    let mut fetch = ExprPropertyFetch {
        position,
        var,
        object_operator_tkn: Some(arrow),
        ..Default::default()
    };
    match prop {
        Member::Node(node) => fetch.prop = node,
        Member::Brackets(b) => {
            fetch.open_curly_bracket_tkn = Some(b.open);
            fetch.prop = b.child;
            fetch.close_curly_bracket_tkn = Some(b.close);
        }
    }
    fetch.node(arena)
}

/// `var->method(args)`.
pub(super) fn method_call<'a>(
    arena: &'a Arena,
    var: Option<Node<'a>>,
    arrow: &'a Token<'a>,
    method: Member<'a>,
    args: ArgList<'a>,
) -> Node<'a> {
    let mut call = ExprMethodCall {
        position: nodes(np(&var), args.pos),
        var,
        object_operator_tkn: Some(arrow),
        open_parenthesis_tkn: args.open,
        args: args.args,
        separator_tkns: args.seps,
        close_parenthesis_tkn: args.close,
        ..Default::default()
    };
    match method {
        Member::Node(node) => call.method = node,
        Member::Brackets(b) => {
            call.open_curly_bracket_tkn = Some(b.open);
            call.method = b.child;
            call.close_curly_bracket_tkn = Some(b.close);
        }
    }
    call.node(arena)
}

/// `class::method(args)`.
pub(super) fn static_call<'a>(
    arena: &'a Arena,
    class: Option<Node<'a>>,
    double_colon: &'a Token<'a>,
    method: Member<'a>,
    args: ArgList<'a>,
) -> Node<'a> {
    let mut call = ExprStaticCall {
        position: nodes(np(&class), args.pos),
        class,
        double_colon_tkn: Some(double_colon),
        open_parenthesis_tkn: args.open,
        args: args.args,
        separator_tkns: args.seps,
        close_parenthesis_tkn: args.close,
        ..Default::default()
    };
    match method {
        Member::Node(node) => call.call = node,
        Member::Brackets(b) => {
            call.open_curly_bracket_tkn = Some(b.open);
            call.call = b.child;
            call.close_curly_bracket_tkn = Some(b.close);
        }
    }
    call.node(arena)
}

/// `function(args)`.
#[inline]
pub(super) fn function_call<'a>(
    arena: &'a Arena,
    function: Option<Node<'a>>,
    args: ArgList<'a>,
) -> Node<'a> {
    ExprFunctionCall {
        position: nodes(np(&function), args.pos),
        function,
        open_parenthesis_tkn: args.open,
        args: args.args,
        separator_tkns: args.seps,
        close_parenthesis_tkn: args.close,
        ..Default::default()
    }
    .node(arena)
}

/// `class::$prop`.
#[inline]
pub(super) fn static_prop<'a>(
    arena: &'a Arena,
    class: Option<Node<'a>>,
    double_colon: &'a Token<'a>,
    prop: Option<Node<'a>>,
) -> Node<'a> {
    ExprStaticPropertyFetch {
        position: nodes(np(&class), np(&prop)),
        class,
        double_colon_tkn: Some(double_colon),
        prop,
        ..Default::default()
    }
    .node(arena)
}

/// `class::CONST`.
#[inline]
pub(super) fn class_const<'a>(
    arena: &'a Arena,
    class: Option<Node<'a>>,
    double_colon: &'a Token<'a>,
    name: &'a Token<'a>,
) -> Node<'a> {
    ExprClassConstFetch {
        position: node_tok(np(&class), name),
        class,
        double_colon_tkn: Some(double_colon),
        r#const: Some(ident(arena, name)),
        ..Default::default()
    }
    .node(arena)
}

/// `ExprList` of `list(...)` or `[...]`.
#[inline]
pub(super) fn expr_list<'a>(
    arena: &'a Arena,
    list_tkn: Option<&'a Token<'a>>,
    open: &'a Token<'a>,
    pairs: SepList<'a>,
    close: &'a Token<'a>,
) -> Node<'a> {
    ExprList {
        position: toks(list_tkn.as_ref().unwrap_or(&open), close),
        list_tkn,
        open_bracket_tkn: Some(open),
        items: pairs.items,
        separator_tkns: pairs.seps,
        close_bracket_tkn: Some(close),
        ..Default::default()
    }
    .node(arena)
}

/// `ExprArray` of `array(...)` or `[...]`.
#[inline]
pub(super) fn expr_array<'a>(
    arena: &'a Arena,
    array_tkn: Option<&'a Token<'a>>,
    open: &'a Token<'a>,
    pairs: SepList<'a>,
    close: &'a Token<'a>,
) -> Node<'a> {
    ExprArray {
        position: toks(array_tkn.as_ref().unwrap_or(&open), close),
        array_tkn,
        open_bracket_tkn: Some(open),
        items: pairs.items,
        separator_tkns: pairs.seps,
        close_bracket_tkn: Some(close),
        ..Default::default()
    }
    .node(arena)
}

/// `T_EXIT exit_expr`.
pub(super) fn exit<'a>(
    arena: &'a Arena,
    exit: &'a Token<'a>,
    parens: Option<(&'a Token<'a>, Option<Node<'a>>, &'a Token<'a>)>,
) -> Node<'a> {
    match parens {
        None => ExprExit {
            position: tok(exit),
            exit_tkn: Some(exit),
            ..Default::default()
        }
        .node(arena),
        Some((open, expr, close)) => ExprExit {
            position: toks(exit, close),
            exit_tkn: Some(exit),
            open_parenthesis_tkn: Some(open),
            expr,
            close_parenthesis_tkn: Some(close),
            ..Default::default()
        }
        .node(arena),
    }
}
