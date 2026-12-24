//! Expressions: precedence climbing over the `%left/%right/%nonassoc` levels of the
//! grammar, and the dereferencing chains of `variable`.

use crate::ast::*;
use crate::pos_builder as pos;
use crate::position::Position;
use crate::token::{Token, TokenId};

use super::class::ArgList;
use super::names::is_name;
use super::stmt::SepList;
use super::*;

// Precedence levels of the grammar, lowest first.
const PREC_INCLUDE: u8 = 1;
pub(super) const PREC_THROW: u8 = 3;
const PREC_LOGICAL_OR: u8 = 4;
const PREC_LOGICAL_XOR: u8 = 5;
const PREC_LOGICAL_AND: u8 = 6;
const PREC_PRINT: u8 = 7;
const PREC_YIELD: u8 = 8;
const PREC_DOUBLE_ARROW: u8 = 9;
const PREC_YIELD_FROM: u8 = 10;
const PREC_ASSIGN: u8 = 11;
const PREC_TERNARY: u8 = 12;
const PREC_COALESCE: u8 = 13;
const PREC_BOOLEAN_OR: u8 = 14;
const PREC_BOOLEAN_AND: u8 = 15;
const PREC_BITWISE_OR: u8 = 16;
const PREC_BITWISE_XOR: u8 = 17;
const PREC_BITWISE_AND: u8 = 18;
const PREC_EQUALITY: u8 = 19;
const PREC_COMPARISON: u8 = 20;
const PREC_PIPE: u8 = 21;
const PREC_CONCAT: u8 = 22;
const PREC_SHIFT: u8 = 23;
const PREC_ADDITIVE: u8 = 24;
const PREC_MULTIPLICATIVE: u8 = 25;
const PREC_NOT: u8 = 26;
const PREC_INSTANCEOF: u8 = 27;
const PREC_UNARY: u8 = 28;
const PREC_POW: u8 = 29;
const PREC_CLONE: u8 = 31;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Assoc {
    Left,
    Right,
    Nonassoc,
}

/// Precedence and associativity of an infix operator.
#[inline]
fn infix(kind: TokenId) -> Option<(u8, Assoc)> {
    use Assoc::*;
    Some(match kind {
        TokenId::T_LOGICAL_OR => (PREC_LOGICAL_OR, Left),
        TokenId::T_LOGICAL_XOR => (PREC_LOGICAL_XOR, Left),
        TokenId::T_LOGICAL_AND => (PREC_LOGICAL_AND, Left),
        QUESTION => (PREC_TERNARY, Left),
        TokenId::T_COALESCE => (PREC_COALESCE, Right),
        TokenId::T_BOOLEAN_OR => (PREC_BOOLEAN_OR, Left),
        TokenId::T_BOOLEAN_AND => (PREC_BOOLEAN_AND, Left),
        PIPE => (PREC_BITWISE_OR, Left),
        CARET => (PREC_BITWISE_XOR, Left),
        AMP | TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG => (PREC_BITWISE_AND, Left),
        TokenId::T_IS_EQUAL
        | TokenId::T_IS_NOT_EQUAL
        | TokenId::T_IS_IDENTICAL
        | TokenId::T_IS_NOT_IDENTICAL
        | TokenId::T_SPACESHIP => (PREC_EQUALITY, Nonassoc),
        LT | GT | TokenId::T_IS_SMALLER_OR_EQUAL | TokenId::T_IS_GREATER_OR_EQUAL => {
            (PREC_COMPARISON, Nonassoc)
        }
        TokenId::T_PIPE => (PREC_PIPE, Left),
        DOT => (PREC_CONCAT, Left),
        TokenId::T_SL | TokenId::T_SR => (PREC_SHIFT, Left),
        PLUS | MINUS => (PREC_ADDITIVE, Left),
        STAR | SLASH | PERCENT => (PREC_MULTIPLICATIVE, Left),
        TokenId::T_INSTANCEOF => (PREC_INSTANCEOF, Nonassoc),
        TokenId::T_POW => (PREC_POW, Right),
        _ => return None,
    })
}

/// What a parsed operand can be continued with, after the grammar's
/// `variable`/`dereferencable`/`callable_expr` distinctions.
#[derive(Clone, Copy, PartialEq, Eq)]
enum K {
    /// A bare name: function call, class name or constant.
    Name,
    /// `static` as a class name.
    Static,
    /// `callable_variable`.
    Var,
    /// Property or static property fetch: a variable that is not callable.
    Prop,
    /// Dereferencable and callable, not a variable: `(expr)`, array or string
    /// literal, `new` with arguments.
    Deref,
    /// Class constant: dereferencable only.
    ClassConst,
    /// Constant: only `[` follows.
    Const,
    Other,
}

impl K {
    #[inline]
    fn is_variable(self) -> bool {
        matches!(self, K::Var | K::Prop)
    }
}

/// `property_name` / `member_name`: a node or `{ expr }`.
enum Member<'a> {
    Node(Node<'a>),
    Brackets {
        position: Option<Position>,
        open: &'a Token<'a>,
        child: Node<'a>,
        close: &'a Token<'a>,
    },
}

impl<'a> Member<'a> {
    fn position(&self) -> Option<Position> {
        match self {
            Member::Node(node) => node.position(),
            Member::Brackets { position, .. } => *position,
        }
    }
}

/// Position from the start of `start` to the end of `end`, -1 for a missing side.
#[inline]
pub(super) fn join(start: Option<Position>, end: Option<Position>) -> Option<Position> {
    let (start_line, start_pos) = start.map_or((-1, -1), |p| (p.start_line, p.start_pos));
    let (end_line, end_pos) = end.map_or((-1, -1), |p| (p.end_line, p.end_pos));
    Some(Position::new(start_line, end_line, start_pos, end_pos))
}

macro_rules! binary {
    ($arena:expr, $ty:ident, $left:expr, $op:expr, $right:expr) => {
        $ty {
            position: join($left.position(), $right.position()),
            left: Some($left),
            op_tkn: Some($op),
            right: Some($right),
            ..Default::default()
        }
        .node($arena)
    };
}

macro_rules! assign {
    ($arena:expr, $ty:ident, $var:expr, $op:expr, $expr:expr) => {
        $ty {
            position: join($var.position(), $expr.position()),
            var: Some($var),
            equal_tkn: Some($op),
            expr: Some($expr),
            ..Default::default()
        }
        .node($arena)
    };
}

macro_rules! prefix {
    ($arena:expr, $ty:ident, $field:ident, $tok:expr, $expr:expr) => {
        $ty {
            position: join($tok.position, $expr.position()),
            $field: Some($tok),
            expr: Some($expr),
            ..Default::default()
        }
        .node($arena)
    };
}

/// Go `isSimpleExit`: `exit`, `exit()` or `exit(expr)`, the ExprExit forms.
fn is_simple_exit(list: &ArgList<'_>) -> bool {
    let arguments = list.args.as_deref().unwrap_or_default();
    if arguments.is_empty() {
        return true;
    }
    if arguments.len() != 1 || list.seps.as_ref().is_some_and(|seps| !seps.is_empty()) {
        return false;
    }
    matches!(&arguments[0], Node::Argument(argument) if argument.name.is_none()
        && argument.variadic_tkn.is_none()
        && argument.placeholder_tkn.is_none()
        && argument.ampersand_tkn.is_none()
        && argument.expr.is_some())
}

/// Go `strconv.Atoi` succeeds.
fn atoi(bytes: &[u8]) -> bool {
    let digits = match bytes.first() {
        Some(b'+' | b'-') => &bytes[1..],
        _ => bytes,
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let negative = bytes.first() == Some(&b'-');
    let mut value: u64 = 0;
    for &c in digits {
        value = match value
            .checked_mul(10)
            .and_then(|v| v.checked_add((c - b'0') as u64))
        {
            Some(v) => v,
            None => return false,
        };
    }
    if negative {
        value <= i64::MAX as u64 + 1
    } else {
        value <= i64::MAX as u64
    }
}

impl<'a> Parser<'a> {
    #[inline]
    pub(super) fn expr(&mut self) -> PResult<Node<'a>> {
        self.expr_bp(0)
    }

    /// An expression whose operators bind tighter than a rule of precedence `ctx`.
    pub(super) fn expr_bp(&mut self, ctx: u8) -> PResult<Node<'a>> {
        let left = self.unary()?;
        self.infix(left, ctx)
    }

    /// The operator loop: goyacc shifts an operator of higher precedence than the
    /// rule `ctx` being reduced, reduces on lower, and uses associativity on a tie.
    pub(super) fn infix(&mut self, mut left: Node<'a>, ctx: u8) -> PResult<Node<'a>> {
        loop {
            let Some((prec, assoc)) = infix(self.kind) else {
                return Ok(left);
            };
            if prec < ctx {
                return Ok(left);
            }
            if prec == ctx {
                match assoc {
                    Assoc::Left => return Ok(left),
                    Assoc::Nonassoc => return self.error(),
                    Assoc::Right => {}
                }
            }
            let kind = self.kind;
            if kind == QUESTION {
                left = self.ternary(left)?;
                continue;
            }
            let op = self.bump();
            if kind == TokenId::T_INSTANCEOF {
                let class = self.class_name_reference()?;
                left = ExprInstanceOf {
                    position: join(left.position(), class.position()),
                    expr: Some(left),
                    instance_of_tkn: Some(op),
                    class: Some(class),
                    ..Default::default()
                }
                .node(self.arena);
                continue;
            }
            let right = self.expr_bp(prec)?;
            left = match kind {
                TokenId::T_LOGICAL_OR => binary!(self.arena, ExprBinaryLogicalOr, left, op, right),
                TokenId::T_LOGICAL_XOR => {
                    binary!(self.arena, ExprBinaryLogicalXor, left, op, right)
                }
                TokenId::T_LOGICAL_AND => {
                    binary!(self.arena, ExprBinaryLogicalAnd, left, op, right)
                }
                TokenId::T_COALESCE => binary!(self.arena, ExprBinaryCoalesce, left, op, right),
                TokenId::T_BOOLEAN_OR => binary!(self.arena, ExprBinaryBooleanOr, left, op, right),
                TokenId::T_BOOLEAN_AND => {
                    binary!(self.arena, ExprBinaryBooleanAnd, left, op, right)
                }
                PIPE => binary!(self.arena, ExprBinaryBitwiseOr, left, op, right),
                CARET => binary!(self.arena, ExprBinaryBitwiseXor, left, op, right),
                AMP | TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG => {
                    binary!(self.arena, ExprBinaryBitwiseAnd, left, op, right)
                }
                TokenId::T_IS_EQUAL => binary!(self.arena, ExprBinaryEqual, left, op, right),
                TokenId::T_IS_NOT_EQUAL => binary!(self.arena, ExprBinaryNotEqual, left, op, right),
                TokenId::T_IS_IDENTICAL => {
                    binary!(self.arena, ExprBinaryIdentical, left, op, right)
                }
                TokenId::T_IS_NOT_IDENTICAL => {
                    binary!(self.arena, ExprBinaryNotIdentical, left, op, right)
                }
                TokenId::T_SPACESHIP => binary!(self.arena, ExprBinarySpaceship, left, op, right),
                LT => binary!(self.arena, ExprBinarySmaller, left, op, right),
                GT => binary!(self.arena, ExprBinaryGreater, left, op, right),
                TokenId::T_IS_SMALLER_OR_EQUAL => {
                    binary!(self.arena, ExprBinarySmallerOrEqual, left, op, right)
                }
                TokenId::T_IS_GREATER_OR_EQUAL => {
                    binary!(self.arena, ExprBinaryGreaterOrEqual, left, op, right)
                }
                TokenId::T_PIPE => binary!(self.arena, ExprBinaryPipe, left, op, right),
                DOT => binary!(self.arena, ExprBinaryConcat, left, op, right),
                TokenId::T_SL => binary!(self.arena, ExprBinaryShiftLeft, left, op, right),
                TokenId::T_SR => binary!(self.arena, ExprBinaryShiftRight, left, op, right),
                PLUS => binary!(self.arena, ExprBinaryPlus, left, op, right),
                MINUS => binary!(self.arena, ExprBinaryMinus, left, op, right),
                STAR => binary!(self.arena, ExprBinaryMul, left, op, right),
                SLASH => binary!(self.arena, ExprBinaryDiv, left, op, right),
                PERCENT => binary!(self.arena, ExprBinaryMod, left, op, right),
                TokenId::T_POW => binary!(self.arena, ExprBinaryPow, left, op, right),
                _ => unreachable!(),
            };
        }
    }

    fn ternary(&mut self, cond: Node<'a>) -> PResult<Node<'a>> {
        let question = self.bump();
        if let Some(colon) = self.eat(COLON) {
            let if_false = self.expr_bp(PREC_TERNARY)?;
            return Ok(ExprTernary {
                position: join(cond.position(), if_false.position()),
                cond: Some(cond),
                question_tkn: Some(question),
                colon_tkn: Some(colon),
                if_false: Some(if_false),
                ..Default::default()
            }
            .node(self.arena));
        }
        let if_true = self.expr()?;
        let colon = self.expect(COLON)?;
        let if_false = self.expr_bp(PREC_TERNARY)?;
        Ok(ExprTernary {
            position: join(cond.position(), if_false.position()),
            cond: Some(cond),
            question_tkn: Some(question),
            if_true: Some(if_true),
            colon_tkn: Some(colon),
            if_false: Some(if_false),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// Prefix operators and operands.
    fn unary(&mut self) -> PResult<Node<'a>> {
        let kind = self.kind;
        match kind {
            PLUS => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprUnaryPlus, plus_tkn, tok, expr))
            }
            MINUS => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprUnaryMinus, minus_tkn, tok, expr))
            }
            BANG => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_NOT)?;
                Ok(prefix!(
                    self.arena,
                    ExprBooleanNot,
                    exclamation_tkn,
                    tok,
                    expr
                ))
            }
            TILDE => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprBitwiseNot, tilda_tkn, tok, expr))
            }
            AT => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprErrorSuppress, at_tkn, tok, expr))
            }
            TokenId::T_INT_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastInt, cast_tkn, tok, expr))
            }
            TokenId::T_DOUBLE_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastDouble, cast_tkn, tok, expr))
            }
            TokenId::T_STRING_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastString, cast_tkn, tok, expr))
            }
            TokenId::T_ARRAY_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastArray, cast_tkn, tok, expr))
            }
            TokenId::T_OBJECT_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastObject, cast_tkn, tok, expr))
            }
            TokenId::T_BOOL_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastBool, cast_tkn, tok, expr))
            }
            TokenId::T_UNSET_CAST => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_UNARY)?;
                Ok(prefix!(self.arena, ExprCastUnset, cast_tkn, tok, expr))
            }
            TokenId::T_CLONE => self.clone_expr(),
            TokenId::T_PRINT => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_PRINT)?;
                Ok(prefix!(self.arena, ExprPrint, print_tkn, tok, expr))
            }
            TokenId::T_THROW => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_THROW)?;
                Ok(prefix!(self.arena, ExprThrow, throw_tkn, tok, expr))
            }
            TokenId::T_YIELD_FROM => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_YIELD_FROM)?;
                Ok(prefix!(
                    self.arena,
                    ExprYieldFrom,
                    yield_from_tkn,
                    tok,
                    expr
                ))
            }
            TokenId::T_INCLUDE => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_INCLUDE)?;
                Ok(prefix!(self.arena, ExprInclude, include_tkn, tok, expr))
            }
            TokenId::T_INCLUDE_ONCE => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_INCLUDE)?;
                Ok(prefix!(
                    self.arena,
                    ExprIncludeOnce,
                    include_once_tkn,
                    tok,
                    expr
                ))
            }
            TokenId::T_REQUIRE => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_INCLUDE)?;
                Ok(prefix!(self.arena, ExprRequire, require_tkn, tok, expr))
            }
            TokenId::T_REQUIRE_ONCE => {
                let tok = self.bump();
                let expr = self.expr_bp(PREC_INCLUDE)?;
                Ok(prefix!(
                    self.arena,
                    ExprRequireOnce,
                    require_once_tkn,
                    tok,
                    expr
                ))
            }
            TokenId::T_YIELD => self.yield_expr(),
            TokenId::T_INC => {
                let tok = self.bump();
                let var = self.variable()?;
                Ok(ExprPreInc {
                    position: join(tok.position, var.position()),
                    inc_tkn: Some(tok),
                    var: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_DEC => {
                let tok = self.bump();
                let var = self.variable()?;
                Ok(ExprPreDec {
                    position: join(tok.position, var.position()),
                    dec_tkn: Some(tok),
                    var: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_EXIT => self.exit_expr(),
            TokenId::T_ISSET => self.isset_expr(),
            TokenId::T_EMPTY => {
                let tok = self.bump();
                let open = self.expect(LPAREN)?;
                let expr = self.expr()?;
                let close = self.expect(RPAREN)?;
                Ok(ExprEmpty {
                    position: pos::tokens(tok, close),
                    empty_tkn: Some(tok),
                    open_parenthesis_tkn: Some(open),
                    expr: Some(expr),
                    close_parenthesis_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_EVAL => {
                let tok = self.bump();
                let open = self.expect(LPAREN)?;
                let expr = self.expr()?;
                let close = self.expect(RPAREN)?;
                Ok(ExprEval {
                    position: pos::tokens(tok, close),
                    eval_tkn: Some(tok),
                    open_parenthesis_tkn: Some(open),
                    expr: Some(expr),
                    close_parenthesis_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_MATCH => self.match_expr(),
            TokenId::T_FUNCTION | TokenId::T_FN => self.inline_function_with(None),
            TokenId::T_STATIC if matches!(self.peek(0), TokenId::T_FUNCTION | TokenId::T_FN) => {
                self.inline_function_with(None)
            }
            TokenId::T_ATTRIBUTE => {
                let attrs = self.attributes()?;
                self.inline_function_with(Some(attrs))
            }
            TokenId::T_LIST => {
                let list = self.list_construct()?;
                self.list_assignment(list)
            }
            TokenId::T_LNUMBER => {
                let tok = self.bump();
                Ok(ScalarLnumber {
                    position: pos::token(tok),
                    value: tok.value,
                    number_tkn: Some(tok),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_DNUMBER => {
                let tok = self.bump();
                Ok(ScalarDnumber {
                    position: pos::token(tok),
                    value: tok.value,
                    number_tkn: Some(tok),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_START_HEREDOC => self.heredoc(),
            BACKTICK => {
                let open = self.bump();
                let parts = self.encaps_list(BACKTICK)?;
                let close = self.bump();
                Ok(ExprShellExec {
                    position: pos::tokens(open, close),
                    open_backtick_tkn: Some(open),
                    parts: Some(parts),
                    close_backtick_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let (node, k) = self.chain(true)?;
                if k.is_variable() {
                    return self.after_variable(node);
                }
                Ok(node)
            }
        }
    }

    /// Assignments and postfix `++`/`--`, which the grammar attaches to `variable`.
    fn after_variable(&mut self, var: Node<'a>) -> PResult<Node<'a>> {
        let kind = self.kind;
        match kind {
            EQ => {
                let equal = self.bump();
                if matches!(
                    self.kind,
                    AMP | TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG
                ) {
                    let amp = self.bump();
                    let expr = self.expr_bp(PREC_BITWISE_AND)?;
                    return Ok(ExprAssignReference {
                        position: join(var.position(), expr.position()),
                        var: Some(var),
                        equal_tkn: Some(equal),
                        ampersand_tkn: Some(amp),
                        expr: Some(expr),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let expr = self.expr_bp(PREC_ASSIGN)?;
                Ok(assign!(self.arena, ExprAssign, var, equal, expr))
            }
            TokenId::T_PLUS_EQUAL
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
            | TokenId::T_COALESCE_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(PREC_ASSIGN)?;
                Ok(match kind {
                    TokenId::T_PLUS_EQUAL => assign!(self.arena, ExprAssignPlus, var, op, expr),
                    TokenId::T_MINUS_EQUAL => assign!(self.arena, ExprAssignMinus, var, op, expr),
                    TokenId::T_MUL_EQUAL => assign!(self.arena, ExprAssignMul, var, op, expr),
                    TokenId::T_POW_EQUAL => assign!(self.arena, ExprAssignPow, var, op, expr),
                    TokenId::T_DIV_EQUAL => assign!(self.arena, ExprAssignDiv, var, op, expr),
                    TokenId::T_CONCAT_EQUAL => assign!(self.arena, ExprAssignConcat, var, op, expr),
                    TokenId::T_MOD_EQUAL => assign!(self.arena, ExprAssignMod, var, op, expr),
                    TokenId::T_AND_EQUAL => {
                        assign!(self.arena, ExprAssignBitwiseAnd, var, op, expr)
                    }
                    TokenId::T_OR_EQUAL => assign!(self.arena, ExprAssignBitwiseOr, var, op, expr),
                    TokenId::T_XOR_EQUAL => {
                        assign!(self.arena, ExprAssignBitwiseXor, var, op, expr)
                    }
                    TokenId::T_SL_EQUAL => assign!(self.arena, ExprAssignShiftLeft, var, op, expr),
                    TokenId::T_SR_EQUAL => assign!(self.arena, ExprAssignShiftRight, var, op, expr),
                    _ => assign!(self.arena, ExprAssignCoalesce, var, op, expr),
                })
            }
            TokenId::T_INC => {
                let tok = self.bump();
                Ok(ExprPostInc {
                    position: join(var.position(), tok.position),
                    var: Some(var),
                    inc_tkn: Some(tok),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_DEC => {
                let tok = self.bump();
                Ok(ExprPostDec {
                    position: join(var.position(), tok.position),
                    var: Some(var),
                    dec_tkn: Some(tok),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => Ok(var),
        }
    }

    /// `clone expr`, or since PHP 8.5 a call of the function `clone()` ("clone with").
    /// A single argument without a trailing comma stays the clone expression.
    fn clone_expr(&mut self) -> PResult<Node<'a>> {
        let tok = self.bump();
        if !self.at(LPAREN) {
            let expr = self.expr_bp(PREC_CLONE)?;
            return Ok(prefix!(self.arena, ExprClone, clone_tkn, tok, expr));
        }
        let open = self.bump();
        let mut list = SepList::default();
        let kind = self.kind;
        let next = self.peek(0);
        // `argument_no_expr`, or `...` alone
        let lone_argument = match kind {
            TokenId::T_ELLIPSIS => next == RPAREN || is_expr_start(next),
            kind => is_identifier(kind) && next == COLON && self.peek(1) != QUESTION,
        };
        match kind {
            RPAREN => {}
            _ if lone_argument => list.push(self.arena, self.argument()?),
            _ => {
                let expr = self.expr()?;
                if !self.at(COMMA) {
                    // `clone (expr)`: continue as `expr_bp(PREC_CLONE)` would after `(expr)`
                    let close = self.expect(RPAREN)?;
                    let (node, k) =
                        self.postfix(Self::brackets(self.arena, open, expr, close), K::Deref)?;
                    let node = if k.is_variable() {
                        self.after_variable(node)?
                    } else {
                        node
                    };
                    let expr = self.infix(node, PREC_CLONE)?;
                    return Ok(prefix!(self.arena, ExprClone, clone_tkn, tok, expr));
                }
                list.push(
                    self.arena,
                    Argument {
                        position: expr.position(),
                        expr: Some(expr),
                        ..Default::default()
                    }
                    .node(self.arena),
                );
                list.push_sep(self.arena, self.bump());
                if !self.at(RPAREN) {
                    list.push(self.arena, self.argument()?);
                }
            }
        }
        if !self.at(RPAREN) {
            while let Some(comma) = self.eat(COMMA) {
                list.push_sep(self.arena, comma);
                if self.at(RPAREN) {
                    break;
                }
                list.push(self.arena, self.argument()?);
            }
        }
        let close = self.expect(RPAREN)?;
        Ok(ExprFunctionCall {
            position: pos::tokens(tok, close),
            function: Some(Self::name_from_string(self.arena, tok)),
            open_parenthesis_tkn: Some(open),
            args: list.items,
            separator_tkns: list.seps,
            close_parenthesis_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn yield_expr(&mut self) -> PResult<Node<'a>> {
        let tok = self.bump();
        if !is_expr_start(self.kind) {
            return Ok(ExprYield {
                position: pos::token(tok),
                yield_tkn: Some(tok),
                ..Default::default()
            }
            .node(self.arena));
        }
        let value = self.expr_bp(PREC_YIELD)?;
        if let Some(arrow) = self.eat(TokenId::T_DOUBLE_ARROW) {
            let val = self.expr_bp(PREC_DOUBLE_ARROW)?;
            return Ok(ExprYield {
                position: join(tok.position, val.position()),
                yield_tkn: Some(tok),
                key: Some(value),
                double_arrow_tkn: Some(arrow),
                val: Some(val),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(ExprYield {
            position: join(tok.position, value.position()),
            yield_tkn: Some(tok),
            val: Some(value),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// Go `T_EXIT ctor_arguments`.
    fn exit_expr(&mut self) -> PResult<Node<'a>> {
        let tok = self.bump();
        if !self.at(LPAREN) {
            return Ok(ExprExit {
                position: pos::token(tok),
                exit_tkn: Some(tok),
                ..Default::default()
            }
            .node(self.arena));
        }
        let mut args = self.argument_list()?;
        let position = join(tok.position, args.position);
        if !is_simple_exit(&args) {
            // exit() and die() take named, spread and placeholder arguments as a function since PHP 8.4
            return Ok(ExprFunctionCall {
                position,
                function: Some(Self::name_from_string(self.arena, tok)),
                open_parenthesis_tkn: args.open,
                args: args.args,
                separator_tkns: args.seps,
                close_parenthesis_tkn: args.close,
                ..Default::default()
            }
            .node(self.arena));
        }
        let expr = match args.args.as_mut().and_then(|list| list.pop()) {
            Some(Node::Argument(argument)) => argument.expr.take(),
            _ => None,
        };
        Ok(ExprExit {
            position,
            exit_tkn: Some(tok),
            open_parenthesis_tkn: args.open,
            expr,
            close_parenthesis_tkn: args.close,
            ..Default::default()
        }
        .node(self.arena))
    }

    fn isset_expr(&mut self) -> PResult<Node<'a>> {
        let tok = self.bump();
        let open = self.expect(LPAREN)?;
        let mut list = SepList::one(self.arena, self.expr()?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            if self.at(RPAREN) {
                break;
            }
            list.push(self.arena, self.expr()?);
        }
        let close = self.expect(RPAREN)?;
        Ok(ExprIsset {
            position: pos::tokens(tok, close),
            isset_tkn: Some(tok),
            open_parenthesis_tkn: Some(open),
            vars: list.items,
            separator_tkns: list.seps,
            close_parenthesis_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn match_expr(&mut self) -> PResult<Node<'a>> {
        let tok = self.bump();
        let open = self.expect(LPAREN)?;
        let expr = self.expr()?;
        let close = self.expect(RPAREN)?;
        let open_curly = self.expect(LBRACE)?;
        let mut arms = SepList::default();
        while !self.at(RBRACE) {
            arms.push(self.arena, self.match_arm()?);
            match self.eat(COMMA) {
                Some(comma) => arms.push_sep(self.arena, comma),
                None => break,
            }
        }
        let close_curly = self.expect(RBRACE)?;
        Ok(ExprMatch {
            position: pos::tokens(tok, close_curly),
            match_tkn: Some(tok),
            open_parenthesis_tkn: Some(open),
            expr: Some(expr),
            close_parenthesis_tkn: Some(close),
            open_curly_bracket_tkn: Some(open_curly),
            arms: arms.items,
            separator_tkns: arms.seps,
            close_curly_bracket_tkn: Some(close_curly),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn match_arm(&mut self) -> PResult<Node<'a>> {
        if self.at(TokenId::T_DEFAULT) {
            let default = self.bump();
            let arrow = self.expect(TokenId::T_DOUBLE_ARROW)?;
            let expr = self.expr()?;
            return Ok(MatchArm {
                position: join(default.position, expr.position()),
                default_tkn: Some(default),
                double_arrow_tkn: Some(arrow),
                return_expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena));
        }
        let mut conds = SepList::one(self.arena, self.expr()?);
        while let Some(comma) = self.eat(COMMA) {
            conds.push_sep(self.arena, comma);
            if self.at(TokenId::T_DOUBLE_ARROW) {
                break;
            }
            conds.push(self.arena, self.expr()?);
        }
        let arrow = self.expect(TokenId::T_DOUBLE_ARROW)?;
        let expr = self.expr()?;
        Ok(MatchArm {
            position: pos::node_list_node(conds.items.as_deref(), Some(&expr)),
            exprs: conds.items,
            separator_tkns: conds.seps,
            double_arrow_tkn: Some(arrow),
            return_expr: Some(expr),
            ..Default::default()
        }
        .node(self.arena))
    }

    // ---- closures ----

    /// `inline_function`, with optional attributes and `static` before it.
    pub(super) fn inline_function_with(
        &mut self,
        attrs: Option<Vec<'a, Node<'a>>>,
    ) -> PResult<Node<'a>> {
        let static_tkn = self.eat(TokenId::T_STATIC);
        let mut node = match self.kind {
            TokenId::T_FUNCTION => self.closure()?,
            TokenId::T_FN => self.arrow_function()?,
            _ => return self.error(),
        };
        let start = match (&attrs, &static_tkn) {
            (Some(attrs), _) => attrs.first().and_then(|a| a.position()),
            (None, Some(tok)) => tok.position,
            (None, None) => return Ok(node),
        };
        match &mut node {
            Node::ExprClosure(n) => {
                n.position = join(start, n.position);
                n.attr_groups = attrs;
                n.static_tkn = static_tkn;
            }
            Node::ExprArrowFunction(n) => {
                n.position = join(start, n.position);
                n.attr_groups = attrs;
                n.static_tkn = static_tkn;
            }
            _ => {}
        }
        Ok(node)
    }

    fn closure(&mut self) -> PResult<Node<'a>> {
        let function = self.bump();
        let amp = self.returns_ref();
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let mut node = ExprClosure::default();
        if let Some(use_tkn) = self.eat(TokenId::T_USE) {
            let use_open = self.expect(LPAREN)?;
            let mut uses = SepList::one(self.arena, self.lexical_var()?);
            while let Some(comma) = self.eat(COMMA) {
                uses.push_sep(self.arena, comma);
                if self.at(RPAREN) {
                    break;
                }
                uses.push(self.arena, self.lexical_var()?);
            }
            let use_close = self.expect(RPAREN)?;
            node.use_tkn = Some(use_tkn);
            node.use_open_parenthesis_tkn = Some(use_open);
            node.uses = uses.items;
            node.use_separator_tkns = uses.seps;
            node.use_close_parenthesis_tkn = Some(use_close);
        }
        let ret = self.return_type()?;
        let open_curly = self.expect(LBRACE)?;
        let mut stmts = Vec::new_in(self.arena);
        self.stmt_list(&mut stmts, TERM_RBRACE, false, false)?;
        let close_curly = self.expect(RBRACE)?;
        node.position = pos::tokens(function, close_curly);
        node.function_tkn = Some(function);
        node.ampersand_tkn = amp;
        node.open_parenthesis_tkn = Some(open);
        node.params = params.items;
        node.separator_tkns = params.seps;
        node.close_parenthesis_tkn = Some(close);
        node.colon_tkn = ret.colon;
        node.return_type = ret.ty;
        node.open_curly_bracket_tkn = Some(open_curly);
        node.stmts = Some(stmts);
        node.close_curly_bracket_tkn = Some(close_curly);
        Ok(node.node(self.arena))
    }

    fn lexical_var(&mut self) -> PResult<Node<'a>> {
        if let Some(amp) = self.eat(AMP) {
            let var = self.expect(TokenId::T_VARIABLE)?;
            return Ok(ExprClosureUse {
                position: pos::tokens(amp, var),
                ampersand_tkn: Some(amp),
                var: Some(Self::variable_node(self.arena, var)),
                ..Default::default()
            }
            .node(self.arena));
        }
        let var = self.expect(TokenId::T_VARIABLE)?;
        Ok(ExprClosureUse {
            position: pos::token(var),
            var: Some(Self::variable_node(self.arena, var)),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn arrow_function(&mut self) -> PResult<Node<'a>> {
        let fn_tkn = self.bump();
        let amp = self.returns_ref();
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let ret = self.return_type()?;
        let arrow = self.expect(TokenId::T_DOUBLE_ARROW)?;
        let expr = self.expr_bp(PREC_DOUBLE_ARROW)?;
        Ok(ExprArrowFunction {
            position: join(fn_tkn.position, expr.position()),
            fn_tkn: Some(fn_tkn),
            ampersand_tkn: amp,
            open_parenthesis_tkn: Some(open),
            params: params.items,
            separator_tkns: params.seps,
            close_parenthesis_tkn: Some(close),
            colon_tkn: ret.colon,
            return_type: ret.ty,
            double_arrow_tkn: Some(arrow),
            expr: Some(expr),
            ..Default::default()
        }
        .node(self.arena))
    }

    // ---- variables and dereferencing ----

    /// `variable`.
    pub(super) fn variable(&mut self) -> PResult<Node<'a>> {
        let (node, k) = self.chain(false)?;
        if k.is_variable() {
            Ok(node)
        } else {
            self.error()
        }
    }

    /// `simple_variable`.
    pub(super) fn simple_variable(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_VARIABLE => Ok(Self::variable_node(self.arena, self.bump())),
            DOLLAR => {
                let dollar = self.bump();
                if self.at(LBRACE) {
                    let open = self.bump();
                    let expr = self.expr()?;
                    let close = self.expect(RBRACE)?;
                    return Ok(ExprVariable {
                        position: pos::tokens(dollar, close),
                        dollar_tkn: Some(dollar),
                        open_curly_bracket_tkn: Some(open),
                        name: Some(expr),
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let inner = self.simple_variable()?;
                Ok(ExprVariable {
                    position: join(dollar.position, inner.position()),
                    dollar_tkn: Some(dollar),
                    name: Some(inner),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.error(),
        }
    }

    /// An operand that can be dereferenced, with its dereferencing chain.
    fn chain(&mut self, list_assignment: bool) -> PResult<(Node<'a>, K)> {
        let (node, k) = match self.kind {
            TokenId::T_VARIABLE | DOLLAR => (self.simple_variable()?, K::Var),
            TokenId::T_STRING
            | TokenId::T_NAME_QUALIFIED
            | TokenId::T_NAME_FULLY_QUALIFIED
            | TokenId::T_NAME_RELATIVE => (self.name()?, K::Name),
            TokenId::T_STATIC => (Self::ident(self.arena, self.bump()), K::Static),
            LPAREN => {
                let open = self.bump();
                let expr = self.expr()?;
                let close = self.expect(RPAREN)?;
                (Self::brackets(self.arena, open, expr, close), K::Deref)
            }
            TokenId::T_ARRAY => {
                let array = self.bump();
                let open = self.expect(LPAREN)?;
                let list = self.array_pair_list(RPAREN)?;
                let close = self.expect(RPAREN)?;
                let node = ExprArray {
                    position: pos::tokens(array, close),
                    array_tkn: Some(array),
                    open_bracket_tkn: Some(open),
                    items: list.items,
                    separator_tkns: list.seps,
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                };
                (node.node(self.arena), K::Deref)
            }
            LBRACKET => {
                let open = self.bump();
                let list = self.array_pair_list(RBRACKET)?;
                let close = self.expect(RBRACKET)?;
                if list_assignment && self.at(EQ) {
                    let node: Node<'a> = ExprList {
                        position: pos::tokens(open, close),
                        open_bracket_tkn: Some(open),
                        items: list.items,
                        separator_tkns: list.seps,
                        close_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena);
                    return Ok((self.list_assignment(node)?, K::Other));
                }
                let node = ExprArray {
                    position: pos::tokens(open, close),
                    open_bracket_tkn: Some(open),
                    items: list.items,
                    separator_tkns: list.seps,
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                };
                (node.node(self.arena), K::Deref)
            }
            TokenId::T_CONSTANT_ENCAPSED_STRING => {
                let tok = self.bump();
                let node = ScalarString {
                    position: pos::token(tok),
                    value: tok.value,
                    string_tkn: Some(tok),
                    ..Default::default()
                };
                (node.node(self.arena), K::Deref)
            }
            DQUOTE => {
                let open = self.bump();
                let parts = self.encaps_list(DQUOTE)?;
                let close = self.bump();
                let node = ScalarEncapsed {
                    position: pos::tokens(open, close),
                    open_quote_tkn: Some(open),
                    parts: Some(parts),
                    close_quote_tkn: Some(close),
                    ..Default::default()
                };
                (node.node(self.arena), K::Deref)
            }
            TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_DIR
            | TokenId::T_TRAIT_C
            | TokenId::T_METHOD_C
            | TokenId::T_FUNC_C
            | TokenId::T_NS_C
            | TokenId::T_CLASS_C => {
                let tok = self.bump();
                let node = ScalarMagicConstant {
                    position: pos::token(tok),
                    value: tok.value,
                    magic_const_tkn: Some(tok),
                    ..Default::default()
                };
                (node.node(self.arena), K::Const)
            }
            TokenId::T_NEW => self.new_expr()?,
            _ => return self.error(),
        };
        self.postfix(node, k)
    }

    fn brackets(
        arena: &'a Arena,
        open: &'a Token<'a>,
        expr: Node<'a>,
        close: &'a Token<'a>,
    ) -> Node<'a> {
        ExprBrackets {
            position: pos::tokens(open, close),
            open_parenthesis_tkn: Some(open),
            expr: Some(expr),
            close_parenthesis_tkn: Some(close),
            ..Default::default()
        }
        .node(arena)
    }

    #[inline]
    fn const_fetch(arena: &'a Arena, name: Node<'a>) -> Node<'a> {
        ExprConstFetch {
            position: name.position(),
            r#const: Some(name),
            ..Default::default()
        }
        .node(arena)
    }

    fn postfix(&mut self, mut node: Node<'a>, mut k: K) -> PResult<(Node<'a>, K)> {
        loop {
            match self.kind {
                LBRACKET
                    if matches!(
                        k,
                        K::Name | K::Var | K::Prop | K::Deref | K::ClassConst | K::Const
                    ) =>
                {
                    if k == K::Name {
                        node = Self::const_fetch(self.arena, node);
                    }
                    let open = self.bump();
                    let dim = self.optional_expr()?;
                    let close = self.expect(RBRACKET)?;
                    node = ExprArrayDimFetch {
                        position: join(node.position(), close.position),
                        var: Some(node),
                        open_bracket_tkn: Some(open),
                        dim,
                        close_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena);
                    k = K::Var;
                }
                TokenId::T_OBJECT_OPERATOR | TokenId::T_NULLSAFE_OBJECT_OPERATOR
                    if matches!(k, K::Var | K::Prop | K::Deref | K::ClassConst) =>
                {
                    let nullsafe = self.kind == TokenId::T_NULLSAFE_OBJECT_OPERATOR;
                    let op = self.bump();
                    let member = self.property_name()?;
                    if self.at(LPAREN) {
                        let args = self.argument_list()?;
                        node = Self::method_call(self.arena, node, op, member, args, nullsafe);
                        k = K::Var;
                    } else {
                        node = Self::property_fetch(self.arena, node, op, member, nullsafe);
                        k = K::Prop;
                    }
                }
                TokenId::T_PAAMAYIM_NEKUDOTAYIM
                    if matches!(
                        k,
                        K::Name | K::Static | K::Var | K::Prop | K::Deref | K::ClassConst
                    ) =>
                {
                    let op = self.bump();
                    (node, k) = self.static_member(node, op)?;
                }
                LPAREN if matches!(k, K::Name | K::Var | K::Deref) => {
                    let args = self.argument_list()?;
                    node = ExprFunctionCall {
                        position: join(node.position(), args.position),
                        function: Some(node),
                        open_parenthesis_tkn: args.open,
                        args: args.args,
                        separator_tkns: args.seps,
                        close_parenthesis_tkn: args.close,
                        ..Default::default()
                    }
                    .node(self.arena);
                    k = K::Var;
                }
                _ => break,
            }
        }
        match k {
            K::Name => Ok((Self::const_fetch(self.arena, node), K::Const)),
            K::Static => self.error(),
            _ => Ok((node, k)),
        }
    }

    /// After `::`: static property, static call or class constant.
    fn static_member(&mut self, class: Node<'a>, op: &'a Token<'a>) -> PResult<(Node<'a>, K)> {
        let member = match self.kind {
            TokenId::T_VARIABLE | DOLLAR => {
                let var = self.simple_variable()?;
                if !self.at(LPAREN) {
                    return Ok((
                        ExprStaticPropertyFetch {
                            position: join(class.position(), var.position()),
                            class: Some(class),
                            double_colon_tkn: Some(op),
                            prop: Some(var),
                            ..Default::default()
                        }
                        .node(self.arena),
                        K::Prop,
                    ));
                }
                Member::Node(var)
            }
            LBRACE => {
                let open = self.bump();
                let expr = self.expr()?;
                let close = self.expect(RBRACE)?;
                if !self.at(LPAREN) {
                    return Ok((
                        ExprClassConstFetch {
                            position: join(class.position(), close.position),
                            class: Some(class),
                            double_colon_tkn: Some(op),
                            open_curly_bracket_tkn: Some(open),
                            r#const: Some(expr),
                            close_curly_bracket_tkn: Some(close),
                            ..Default::default()
                        }
                        .node(self.arena),
                        K::ClassConst,
                    ));
                }
                Member::Brackets {
                    position: pos::tokens(open, close),
                    open,
                    child: expr,
                    close,
                }
            }
            kind if is_identifier(kind) => {
                let name = self.bump();
                if !self.at(LPAREN) {
                    return Ok((
                        ExprClassConstFetch {
                            position: join(class.position(), name.position),
                            class: Some(class),
                            double_colon_tkn: Some(op),
                            r#const: Some(Self::ident(self.arena, name)),
                            ..Default::default()
                        }
                        .node(self.arena),
                        K::ClassConst,
                    ));
                }
                Member::Node(Self::ident(self.arena, name))
            }
            _ => return self.error(),
        };
        let args = self.argument_list()?;
        let mut call = ExprStaticCall {
            position: join(class.position(), args.position),
            class: Some(class),
            double_colon_tkn: Some(op),
            open_parenthesis_tkn: args.open,
            args: args.args,
            separator_tkns: args.seps,
            close_parenthesis_tkn: args.close,
            ..Default::default()
        };
        match member {
            Member::Node(node) => call.call = Some(node),
            Member::Brackets {
                open, child, close, ..
            } => {
                call.open_curly_bracket_tkn = Some(open);
                call.call = Some(child);
                call.close_curly_bracket_tkn = Some(close);
            }
        }
        Ok((call.node(self.arena), K::Var))
    }

    /// `property_name` after `->` or `?->`.
    fn property_name(&mut self) -> PResult<Member<'a>> {
        match self.kind {
            TokenId::T_STRING => Ok(Member::Node(Self::ident(self.arena, self.bump()))),
            LBRACE => {
                let open = self.bump();
                let child = self.expr()?;
                let close = self.expect(RBRACE)?;
                Ok(Member::Brackets {
                    position: pos::tokens(open, close),
                    open,
                    child,
                    close,
                })
            }
            TokenId::T_VARIABLE | DOLLAR => Ok(Member::Node(self.simple_variable()?)),
            _ => self.error(),
        }
    }

    fn property_fetch(
        arena: &'a Arena,
        var: Node<'a>,
        op: &'a Token<'a>,
        member: Member<'a>,
        nullsafe: bool,
    ) -> Node<'a> {
        let position = join(var.position(), member.position());
        let (open, prop, close) = match member {
            Member::Node(node) => (None, node, None),
            Member::Brackets {
                open, child, close, ..
            } => (Some(open), child, Some(close)),
        };
        if nullsafe {
            ExprNullsafePropertyFetch {
                position,
                var: Some(var),
                object_operator_tkn: Some(op),
                open_curly_bracket_tkn: open,
                prop: Some(prop),
                close_curly_bracket_tkn: close,
                ..Default::default()
            }
            .node(arena)
        } else {
            ExprPropertyFetch {
                position,
                var: Some(var),
                object_operator_tkn: Some(op),
                open_curly_bracket_tkn: open,
                prop: Some(prop),
                close_curly_bracket_tkn: close,
                ..Default::default()
            }
            .node(arena)
        }
    }

    fn method_call(
        arena: &'a Arena,
        var: Node<'a>,
        op: &'a Token<'a>,
        member: Member<'a>,
        args: ArgList<'a>,
        nullsafe: bool,
    ) -> Node<'a> {
        let position = join(var.position(), args.position);
        let (open, method, close) = match member {
            Member::Node(node) => (None, node, None),
            Member::Brackets {
                open, child, close, ..
            } => (Some(open), child, Some(close)),
        };
        if nullsafe {
            ExprNullsafeMethodCall {
                position,
                var: Some(var),
                object_operator_tkn: Some(op),
                open_curly_bracket_tkn: open,
                method: Some(method),
                close_curly_bracket_tkn: close,
                open_parenthesis_tkn: args.open,
                args: args.args,
                separator_tkns: args.seps,
                close_parenthesis_tkn: args.close,
                ..Default::default()
            }
            .node(arena)
        } else {
            ExprMethodCall {
                position,
                var: Some(var),
                object_operator_tkn: Some(op),
                open_curly_bracket_tkn: open,
                method: Some(method),
                close_curly_bracket_tkn: close,
                open_parenthesis_tkn: args.open,
                args: args.args,
                separator_tkns: args.seps,
                close_parenthesis_tkn: args.close,
                ..Default::default()
            }
            .node(arena)
        }
    }

    // ---- new ----

    fn new_expr(&mut self) -> PResult<(Node<'a>, K)> {
        let new_tkn = self.bump();
        match self.kind {
            TokenId::T_CLASS | TokenId::T_ABSTRACT | TokenId::T_FINAL | TokenId::T_READONLY => {
                let class = self.anonymous_class()?;
                Ok((Self::new_anonymous(self.arena, new_tkn, class), K::Other))
            }
            TokenId::T_ATTRIBUTE => {
                let attrs = self.attributes()?;
                let mut class = self.anonymous_class()?;
                class.attr_groups = Some(attrs);
                Ok((Self::new_anonymous(self.arena, new_tkn, class), K::Other))
            }
            _ => {
                let class = self.class_name_reference()?;
                if self.at(LPAREN) {
                    let args = self.argument_list()?;
                    return Ok((
                        ExprNew {
                            position: join(new_tkn.position, args.position),
                            new_tkn: Some(new_tkn),
                            class: Some(class),
                            open_parenthesis_tkn: args.open,
                            args: args.args,
                            separator_tkns: args.seps,
                            close_parenthesis_tkn: args.close,
                            ..Default::default()
                        }
                        .node(self.arena),
                        K::Deref,
                    ));
                }
                Ok((
                    ExprNew {
                        position: join(new_tkn.position, class.position()),
                        new_tkn: Some(new_tkn),
                        class: Some(class),
                        ..Default::default()
                    }
                    .node(self.arena),
                    K::Other,
                ))
            }
        }
    }

    fn new_anonymous(arena: &'a Arena, new_tkn: &'a Token<'a>, class: StmtClass<'a>) -> Node<'a> {
        ExprNew {
            position: join(new_tkn.position, class.position),
            new_tkn: Some(new_tkn),
            class: Some(class.node(arena)),
            ..Default::default()
        }
        .node(arena)
    }

    /// `class_name_reference`: class name, `new_variable` or `(expr)`.
    pub(super) fn class_name_reference(&mut self) -> PResult<Node<'a>> {
        let (mut node, mut is_variable) = match self.kind {
            TokenId::T_STATIC => (Self::ident(self.arena, self.bump()), false),
            kind if is_name(kind) => (self.name()?, false),
            TokenId::T_VARIABLE | DOLLAR => (self.simple_variable()?, true),
            LPAREN => {
                let open = self.bump();
                let expr = self.expr()?;
                let close = self.expect(RPAREN)?;
                return Ok(Self::brackets(self.arena, open, expr, close));
            }
            _ => return self.error(),
        };
        loop {
            match self.kind {
                LBRACKET if is_variable => {
                    let open = self.bump();
                    let dim = self.optional_expr()?;
                    let close = self.expect(RBRACKET)?;
                    node = ExprArrayDimFetch {
                        position: join(node.position(), close.position),
                        var: Some(node),
                        open_bracket_tkn: Some(open),
                        dim,
                        close_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena);
                }
                TokenId::T_OBJECT_OPERATOR if is_variable => {
                    let op = self.bump();
                    let member = self.property_name()?;
                    node = Self::property_fetch(self.arena, node, op, member, false);
                }
                TokenId::T_PAAMAYIM_NEKUDOTAYIM => {
                    let op = self.bump();
                    let var = self.simple_variable()?;
                    node = ExprStaticPropertyFetch {
                        position: join(node.position(), var.position()),
                        class: Some(node),
                        double_colon_tkn: Some(op),
                        prop: Some(var),
                        ..Default::default()
                    }
                    .node(self.arena);
                    is_variable = true;
                }
                _ => return Ok(node),
            }
        }
    }

    // ---- arguments ----

    /// `argument_list`.
    pub(super) fn argument_list(&mut self) -> PResult<ArgList<'a>> {
        let open = self.expect(LPAREN)?;
        if self.at(RPAREN) {
            let close = self.bump();
            return Ok(ArgList {
                position: pos::tokens(open, close),
                open: Some(open),
                close: Some(close),
                ..Default::default()
            });
        }
        let mut list = SepList::one(self.arena, self.argument()?);
        while let Some(comma) = self.eat(COMMA) {
            list.push_sep(self.arena, comma);
            if self.at(RPAREN) {
                break;
            }
            list.push(self.arena, self.argument()?);
        }
        let close = self.expect(RPAREN)?;
        Ok(ArgList {
            position: pos::tokens(open, close),
            open: Some(open),
            args: list.items,
            seps: list.seps,
            close: Some(close),
        })
    }

    fn argument(&mut self) -> PResult<Node<'a>> {
        let kind = self.kind;
        match kind {
            TokenId::T_ELLIPSIS => {
                let ellipsis = self.bump();
                if is_expr_start(self.kind) {
                    let expr = self.expr()?;
                    return Ok(Argument {
                        position: join(ellipsis.position, expr.position()),
                        variadic_tkn: Some(ellipsis),
                        expr: Some(expr),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                Ok(Argument {
                    position: pos::token(ellipsis),
                    variadic_tkn: Some(ellipsis),
                    ..Default::default()
                }
                .node(self.arena))
            }
            QUESTION => {
                let question = self.bump();
                Ok(Argument {
                    position: pos::token(question),
                    placeholder_tkn: Some(question),
                    ..Default::default()
                }
                .node(self.arena))
            }
            AMP => {
                let amp = self.bump();
                let var = self.variable()?;
                Ok(Argument {
                    position: join(amp.position, var.position()),
                    ampersand_tkn: Some(amp),
                    expr: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            kind if is_identifier(kind) && self.peek(0) == COLON => {
                let name = self.bump();
                let colon = self.bump();
                if let Some(question) = self.eat(QUESTION) {
                    return Ok(Argument {
                        position: pos::tokens(name, question),
                        name: Some(Self::ident(self.arena, name)),
                        colon_tkn: Some(colon),
                        placeholder_tkn: Some(question),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let expr = self.expr()?;
                Ok(Argument {
                    position: join(name.position, expr.position()),
                    name: Some(Self::ident(self.arena, name)),
                    colon_tkn: Some(colon),
                    expr: Some(expr),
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

    // ---- arrays and lists ----

    /// `array_pair_list` up to `close`.
    fn array_pair_list(&mut self, close: TokenId) -> PResult<SepList<'a>> {
        let mut items = Vec::new_in(self.arena);
        let mut list = SepList::default();
        loop {
            if self.kind == COMMA || self.kind == close {
                items.push(ExprArrayItem::default().node(self.arena));
            } else {
                items.push(self.array_pair()?);
            }
            match self.eat(COMMA) {
                Some(comma) => list.push_sep(self.arena, comma),
                None => break,
            }
        }
        let empty = items.len() == 1
            && matches!(&items[0], Node::ExprArrayItem(item) if item.key.is_none() && item.val.is_none());
        if !empty {
            list.items = Some(items);
        }
        Ok(list)
    }

    fn array_pair(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            AMP => {
                let amp = self.bump();
                let var = self.variable()?;
                return Ok(ExprArrayItem {
                    position: join(amp.position, var.position()),
                    ampersand_tkn: Some(amp),
                    val: Some(var),
                    ..Default::default()
                }
                .node(self.arena));
            }
            TokenId::T_ELLIPSIS => {
                let ellipsis = self.bump();
                let expr = self.expr()?;
                return Ok(ExprArrayItem {
                    position: join(ellipsis.position, expr.position()),
                    ellipsis_tkn: Some(ellipsis),
                    val: Some(expr),
                    ..Default::default()
                }
                .node(self.arena));
            }
            _ => {}
        }
        let key = if self.at(TokenId::T_LIST) {
            let list = self.list_construct()?;
            if !self.at(EQ) {
                return Ok(ExprArrayItem {
                    position: list.position(),
                    val: Some(list),
                    ..Default::default()
                }
                .node(self.arena));
            }
            let assignment = self.list_assignment(list)?;
            self.infix(assignment, 0)?
        } else {
            self.expr()?
        };
        let Some(arrow) = self.eat(TokenId::T_DOUBLE_ARROW) else {
            return Ok(ExprArrayItem {
                position: key.position(),
                val: Some(key),
                ..Default::default()
            }
            .node(self.arena));
        };
        match self.kind {
            AMP => {
                let amp = self.bump();
                let var = self.variable()?;
                Ok(ExprArrayItem {
                    position: join(key.position(), var.position()),
                    key: Some(key),
                    double_arrow_tkn: Some(arrow),
                    ampersand_tkn: Some(amp),
                    val: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_LIST => {
                let list = self.list_construct()?;
                if self.at(EQ) {
                    let assignment = self.list_assignment(list)?;
                    let val = self.infix(assignment, 0)?;
                    return Ok(ExprArrayItem {
                        position: join(key.position(), val.position()),
                        key: Some(key),
                        double_arrow_tkn: Some(arrow),
                        val: Some(val),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                Ok(ExprArrayItem {
                    position: join(key.position(), list.position()),
                    key: Some(key),
                    double_arrow_tkn: Some(arrow),
                    val: Some(list),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let val = self.expr()?;
                Ok(ExprArrayItem {
                    position: join(key.position(), val.position()),
                    key: Some(key),
                    double_arrow_tkn: Some(arrow),
                    val: Some(val),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    /// `T_LIST '(' array_pair_list ')'`.
    pub(super) fn list_construct(&mut self) -> PResult<Node<'a>> {
        let list = self.bump();
        let open = self.expect(LPAREN)?;
        let pairs = self.array_pair_list(RPAREN)?;
        let close = self.expect(RPAREN)?;
        Ok(ExprList {
            position: pos::tokens(list, close),
            list_tkn: Some(list),
            open_bracket_tkn: Some(open),
            items: pairs.items,
            separator_tkns: pairs.seps,
            close_bracket_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `list(...) = expr` or `[...] = expr`.
    fn list_assignment(&mut self, list: Node<'a>) -> PResult<Node<'a>> {
        let equal = self.expect(EQ)?;
        let expr = self.expr_bp(PREC_ASSIGN)?;
        Ok(assign!(self.arena, ExprAssign, list, equal, expr))
    }

    /// `'[' array_pair_list ']'` of a foreach target: a list, or an array that a
    /// dereference turns into a variable.
    pub(super) fn short_list_or_variable(&mut self) -> PResult<(Node<'a>, bool)> {
        let open = self.bump();
        let list = self.array_pair_list(RBRACKET)?;
        let close = self.expect(RBRACKET)?;
        if matches!(
            self.kind,
            LBRACKET
                | TokenId::T_OBJECT_OPERATOR
                | TokenId::T_NULLSAFE_OBJECT_OPERATOR
                | TokenId::T_PAAMAYIM_NEKUDOTAYIM
                | LPAREN
        ) {
            let array: Node<'a> = ExprArray {
                position: pos::tokens(open, close),
                open_bracket_tkn: Some(open),
                items: list.items,
                separator_tkns: list.seps,
                close_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena);
            let (node, k) = self.postfix(array, K::Deref)?;
            if !k.is_variable() {
                return self.error();
            }
            return Ok((node, true));
        }
        Ok((
            ExprList {
                position: pos::tokens(open, close),
                open_bracket_tkn: Some(open),
                items: list.items,
                separator_tkns: list.seps,
                close_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena),
            false,
        ))
    }

    // ---- strings ----

    fn heredoc(&mut self) -> PResult<Node<'a>> {
        let open = self.bump();
        let parts = if self.at(TokenId::T_END_HEREDOC) {
            None
        } else {
            Some(self.encaps_list(TokenId::T_END_HEREDOC)?)
        };
        let close = self.expect(TokenId::T_END_HEREDOC)?;
        Ok(ScalarHeredoc {
            position: pos::tokens(open, close),
            open_heredoc_tkn: Some(open),
            parts,
            close_heredoc_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// String parts up to `end`, which is left as the current token.
    fn encaps_list(&mut self, end: TokenId) -> PResult<Vec<'a, Node<'a>>> {
        let mut parts = Vec::new_in(self.arena);
        while self.kind != end {
            if self.at(TokenId::T_ENCAPSED_AND_WHITESPACE) {
                parts.push(Self::encapsed_part(self.arena, self.bump()));
            } else {
                parts.push(self.encaps_var()?);
            }
        }
        Ok(parts)
    }

    fn encapsed_part(arena: &'a Arena, tok: &'a Token<'a>) -> Node<'a> {
        ScalarEncapsedStringPart {
            position: pos::token(tok),
            value: tok.value,
            encapsed_str_tkn: Some(tok),
            ..Default::default()
        }
        .node(arena)
    }

    fn encaps_var(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_VARIABLE => {
                let var = self.bump();
                match self.kind {
                    LBRACKET => {
                        let open = self.bump();
                        let dim = self.encaps_var_offset()?;
                        let close = self.expect(RBRACKET)?;
                        Ok(ExprArrayDimFetch {
                            position: pos::tokens(var, close),
                            var: Some(Self::variable_node(self.arena, var)),
                            open_bracket_tkn: Some(open),
                            dim: Some(dim),
                            close_bracket_tkn: Some(close),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    TokenId::T_OBJECT_OPERATOR => {
                        let op = self.bump();
                        let prop = self.expect(TokenId::T_STRING)?;
                        Ok(ExprPropertyFetch {
                            position: pos::tokens(var, prop),
                            var: Some(Self::variable_node(self.arena, var)),
                            object_operator_tkn: Some(op),
                            prop: Some(Self::ident(self.arena, prop)),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    TokenId::T_NULLSAFE_OBJECT_OPERATOR => {
                        let op = self.bump();
                        let prop = self.expect(TokenId::T_STRING)?;
                        Ok(ExprNullsafePropertyFetch {
                            position: pos::tokens(var, prop),
                            var: Some(Self::variable_node(self.arena, var)),
                            object_operator_tkn: Some(op),
                            prop: Some(Self::ident(self.arena, prop)),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    _ => Ok(Self::variable_node(self.arena, var)),
                }
            }
            TokenId::T_DOLLAR_OPEN_CURLY_BRACES => {
                let open = self.bump();
                if self.at(TokenId::T_STRING_VARNAME) {
                    let name = self.bump();
                    if self.at(LBRACKET) {
                        let open_square = self.bump();
                        let dim = self.expr()?;
                        let close_square = self.expect(RBRACKET)?;
                        let close = self.expect(RBRACE)?;
                        return Ok(ScalarEncapsedStringVar {
                            position: pos::tokens(open, open_square),
                            dollar_open_curly_bracket_tkn: Some(open),
                            name: Some(Self::ident(self.arena, name)),
                            open_square_bracket_tkn: Some(open_square),
                            dim: Some(dim),
                            close_square_bracket_tkn: Some(close_square),
                            close_curly_bracket_tkn: Some(close),
                            ..Default::default()
                        }
                        .node(self.arena));
                    }
                    let close = self.expect(RBRACE)?;
                    return Ok(ScalarEncapsedStringVar {
                        position: pos::tokens(open, close),
                        dollar_open_curly_bracket_tkn: Some(open),
                        name: Some(Self::ident(self.arena, name)),
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let expr = self.expr()?;
                let close = self.expect(RBRACE)?;
                Ok(ScalarEncapsedStringVar {
                    position: pos::tokens(open, close),
                    dollar_open_curly_bracket_tkn: Some(open),
                    name: Some(expr),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_CURLY_OPEN => {
                let open = self.bump();
                let var = self.variable()?;
                let close = self.expect(RBRACE)?;
                Ok(ScalarEncapsedStringBrackets {
                    position: pos::tokens(open, close),
                    open_curly_bracket_tkn: Some(open),
                    var: Some(var),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.error(),
        }
    }

    fn encaps_var_offset(&mut self) -> PResult<Node<'a>> {
        match self.kind {
            TokenId::T_STRING => {
                let tok = self.bump();
                Ok(Self::scalar_string(self.arena, tok))
            }
            TokenId::T_NUM_STRING => {
                let tok = self.bump();
                if atoi(tok.bytes()) {
                    Ok(ScalarLnumber {
                        position: pos::token(tok),
                        value: tok.value,
                        number_tkn: Some(tok),
                        ..Default::default()
                    }
                    .node(self.arena))
                } else {
                    Ok(Self::scalar_string(self.arena, tok))
                }
            }
            MINUS => {
                let minus = self.bump();
                let num = self.expect(TokenId::T_NUM_STRING)?;
                if atoi(num.bytes()) {
                    let number: Node<'a> = ScalarLnumber {
                        position: pos::token(num),
                        value: num.value,
                        number_tkn: Some(num),
                        ..Default::default()
                    }
                    .node(self.arena);
                    return Ok(ExprUnaryMinus {
                        position: join(minus.position, number.position()),
                        minus_tkn: Some(minus),
                        expr: Some(number),
                        ..Default::default()
                    }
                    .node(self.arena));
                }
                let mut value = Vec::with_capacity_in(num.bytes().len() + 1, self.arena);
                value.push(b'-');
                value.extend_from_slice(num.bytes());
                Ok(ScalarString {
                    position: pos::tokens(minus, num),
                    minus_tkn: Some(minus),
                    string_tkn: Some(num),
                    value: Some(value.into_bump_slice()),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_VARIABLE => Ok(Self::variable_node(self.arena, self.bump())),
            _ => self.error(),
        }
    }

    fn scalar_string(arena: &'a Arena, tok: &'a Token<'a>) -> Node<'a> {
        ScalarString {
            position: pos::token(tok),
            value: tok.value,
            string_tkn: Some(tok),
            ..Default::default()
        }
        .node(arena)
    }
}
