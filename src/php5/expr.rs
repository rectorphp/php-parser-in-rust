//! Expressions: precedence climbing over the yacc operator table, and the
//! PHP 5 `variable` grammar with its dereference chains.

use crate::ast::*;
use crate::token::{Token, TokenId};

use super::parser::*;
use super::stmt::{bare_yield, name_fully_qualified, name_relative, var_node};

/// A parsed operand and whether it is a `variable` in the grammar's sense,
/// which may be assigned to or incremented.
pub(super) type Operand<'a> = (Node<'a>, bool);

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Assoc {
    Left,
    Right,
    /// Non-associative: a second operator of the same level is an error.
    Chain,
    Ternary,
    InstanceOf,
}

/// Precedence of a binary operator token, from the `%left`/`%right` table.
pub(super) fn binary_op(id: TokenId) -> Option<(u8, Assoc)> {
    use Assoc::*;
    Some(match id {
        TokenId::T_LOGICAL_OR => (3, Left),
        TokenId::T_LOGICAL_XOR => (4, Left),
        TokenId::T_LOGICAL_AND => (5, Left),
        QUESTION => (9, Ternary),
        TokenId::T_BOOLEAN_OR => (10, Left),
        TokenId::T_BOOLEAN_AND => (11, Left),
        PIPE => (12, Left),
        CARET => (13, Left),
        AMP => (14, Left),
        TokenId::T_IS_EQUAL
        | TokenId::T_IS_NOT_EQUAL
        | TokenId::T_IS_IDENTICAL
        | TokenId::T_IS_NOT_IDENTICAL => (15, Chain),
        LT | GT | TokenId::T_IS_SMALLER_OR_EQUAL | TokenId::T_IS_GREATER_OR_EQUAL => (16, Chain),
        TokenId::T_SL | TokenId::T_SR => (17, Left),
        PLUS | MINUS | DOT => (18, Left),
        STAR | SLASH | PERCENT => (19, Left),
        TokenId::T_INSTANCEOF => (21, InstanceOf),
        TokenId::T_POW => (23, Right),
        _ => return None,
    })
}

macro_rules! bin {
    ($arena:expr, $ty:ident, $l:expr, $op:expr, $r:expr) => {
        $ty {
            position: span(pos(&$l), pos(&$r)),
            left: Some($l),
            op_tkn: Some($op),
            right: Some($r),
            ..Default::default()
        }
        .node($arena)
    };
}

/// Binary operation node for operator `op`.
pub(super) fn binary<'a>(
    arena: &'a Arena,
    left: Node<'a>,
    op: &'a Token<'a>,
    right: Node<'a>,
) -> Node<'a> {
    match op.id {
        TokenId::T_LOGICAL_OR => bin!(arena, ExprBinaryLogicalOr, left, op, right),
        TokenId::T_LOGICAL_XOR => bin!(arena, ExprBinaryLogicalXor, left, op, right),
        TokenId::T_LOGICAL_AND => bin!(arena, ExprBinaryLogicalAnd, left, op, right),
        TokenId::T_BOOLEAN_OR => bin!(arena, ExprBinaryBooleanOr, left, op, right),
        TokenId::T_BOOLEAN_AND => bin!(arena, ExprBinaryBooleanAnd, left, op, right),
        PIPE => bin!(arena, ExprBinaryBitwiseOr, left, op, right),
        CARET => bin!(arena, ExprBinaryBitwiseXor, left, op, right),
        AMP => bin!(arena, ExprBinaryBitwiseAnd, left, op, right),
        TokenId::T_IS_EQUAL => bin!(arena, ExprBinaryEqual, left, op, right),
        TokenId::T_IS_NOT_EQUAL => bin!(arena, ExprBinaryNotEqual, left, op, right),
        TokenId::T_IS_IDENTICAL => bin!(arena, ExprBinaryIdentical, left, op, right),
        TokenId::T_IS_NOT_IDENTICAL => bin!(arena, ExprBinaryNotIdentical, left, op, right),
        LT => bin!(arena, ExprBinarySmaller, left, op, right),
        GT => bin!(arena, ExprBinaryGreater, left, op, right),
        TokenId::T_IS_SMALLER_OR_EQUAL => bin!(arena, ExprBinarySmallerOrEqual, left, op, right),
        TokenId::T_IS_GREATER_OR_EQUAL => bin!(arena, ExprBinaryGreaterOrEqual, left, op, right),
        TokenId::T_SL => bin!(arena, ExprBinaryShiftLeft, left, op, right),
        TokenId::T_SR => bin!(arena, ExprBinaryShiftRight, left, op, right),
        PLUS => bin!(arena, ExprBinaryPlus, left, op, right),
        MINUS => bin!(arena, ExprBinaryMinus, left, op, right),
        DOT => bin!(arena, ExprBinaryConcat, left, op, right),
        STAR => bin!(arena, ExprBinaryMul, left, op, right),
        SLASH => bin!(arena, ExprBinaryDiv, left, op, right),
        PERCENT => bin!(arena, ExprBinaryMod, left, op, right),
        TokenId::T_POW => bin!(arena, ExprBinaryPow, left, op, right),
        _ => unreachable!("not a binary operator"),
    }
}

macro_rules! assign {
    ($arena:expr, $ty:ident, $var:expr, $op:expr, $expr:expr) => {
        $ty {
            position: span(pos(&$var), pos(&$expr)),
            var: Some($var),
            equal_tkn: Some($op),
            expr: Some($expr),
            ..Default::default()
        }
        .node($arena)
    };
}

macro_rules! prefix {
    ($arena:expr, $ty:ident, $field:ident, $tkn:expr, $expr:expr) => {
        $ty {
            position: span($tkn.position, pos(&$expr)),
            $field: Some($tkn),
            expr: Some($expr),
            ..Default::default()
        }
        .node($arena)
    };
}

/// Whether `id` can start an expression.
pub(super) fn starts_expr(id: TokenId) -> bool {
    matches!(
        id,
        TokenId::T_VARIABLE
            | DOLLAR
            | TokenId::T_STRING
            | TokenId::T_NS_SEPARATOR
            | TokenId::T_NAMESPACE
            | TokenId::T_STATIC
            | LPAREN
            | TokenId::T_ARRAY
            | LBRACKET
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
            | QUOTE
            | BACKTICK
            | TokenId::T_STRING_VARNAME
            | TokenId::T_ISSET
            | TokenId::T_EMPTY
            | TokenId::T_EVAL
            | TokenId::T_INCLUDE
            | TokenId::T_INCLUDE_ONCE
            | TokenId::T_REQUIRE
            | TokenId::T_REQUIRE_ONCE
            | TokenId::T_EXIT
            | TokenId::T_FUNCTION
            | TokenId::T_YIELD
            | BANG
            | TILDE
            | PLUS
            | MINUS
            | AT
            | TokenId::T_INT_CAST
            | TokenId::T_DOUBLE_CAST
            | TokenId::T_STRING_CAST
            | TokenId::T_ARRAY_CAST
            | TokenId::T_OBJECT_CAST
            | TokenId::T_BOOL_CAST
            | TokenId::T_UNSET_CAST
            | TokenId::T_CLONE
            | TokenId::T_PRINT
            | TokenId::T_INC
            | TokenId::T_DEC
            | TokenId::T_NEW
            | TokenId::T_LIST
    )
}

impl<'a> Parser<'a> {
    pub fn starts_expr(&self) -> bool {
        starts_expr(self.cur)
    }

    #[inline]
    pub fn expr(&mut self) -> PResult<Node<'a>> {
        self.expr_bp(0)
    }

    pub fn expr_bp(&mut self, min: u8) -> PResult<Node<'a>> {
        let lhs = self.unary()?;
        self.expr_loop(lhs, min)
    }

    /// Continue an expression after its left operand `lhs`.
    pub fn expr_loop(&mut self, mut lhs: Node<'a>, min: u8) -> PResult<Node<'a>> {
        loop {
            let Some((prec, assoc)) = binary_op(self.cur) else {
                return Ok(lhs);
            };
            if prec < min {
                return Ok(lhs);
            }
            match assoc {
                Assoc::Ternary => {
                    let question = self.bump();
                    if self.cur == COLON {
                        let colon = self.bump();
                        let if_false = self.expr_bp(10)?;
                        lhs = ExprTernary {
                            position: span(pos(&lhs), pos(&if_false)),
                            cond: Some(lhs),
                            question_tkn: Some(question),
                            colon_tkn: Some(colon),
                            if_false: Some(if_false),
                            ..Default::default()
                        }
                        .node(self.arena);
                    } else {
                        let if_true = self.expr()?;
                        let colon = self.expect(COLON)?;
                        let if_false = self.expr_bp(10)?;
                        lhs = ExprTernary {
                            position: span(pos(&lhs), pos(&if_false)),
                            cond: Some(lhs),
                            question_tkn: Some(question),
                            if_true: Some(if_true),
                            colon_tkn: Some(colon),
                            if_false: Some(if_false),
                            ..Default::default()
                        }
                        .node(self.arena);
                    }
                }
                Assoc::InstanceOf => {
                    let tkn = self.bump();
                    let class = self.class_name_reference()?;
                    lhs = ExprInstanceOf {
                        position: span(pos(&lhs), pos(&class)),
                        expr: Some(lhs),
                        instance_of_tkn: Some(tkn),
                        class: Some(class),
                        ..Default::default()
                    }
                    .node(self.arena);
                }
                Assoc::Left => {
                    let op = self.bump();
                    let right = self.expr_bp(prec + 1)?;
                    lhs = binary(self.arena, lhs, op, right);
                }
                Assoc::Right => {
                    let op = self.bump();
                    let right = self.expr_bp(prec)?;
                    lhs = binary(self.arena, lhs, op, right);
                }
                Assoc::Chain => {
                    let op = self.bump();
                    let right = self.expr_bp(prec + 1)?;
                    lhs = binary(self.arena, lhs, op, right);
                    if binary_op(self.cur).is_some_and(|(p, _)| p == prec) {
                        return self.error();
                    }
                }
            }
        }
    }

    fn unary(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            BANG => {
                let tkn = self.bump();
                let expr = self.expr_bp(20)?;
                Ok(prefix!(
                    self.arena,
                    ExprBooleanNot,
                    exclamation_tkn,
                    tkn,
                    expr
                ))
            }
            TILDE => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprBitwiseNot, tilda_tkn, tkn, expr))
            }
            PLUS => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprUnaryPlus, plus_tkn, tkn, expr))
            }
            MINUS => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprUnaryMinus, minus_tkn, tkn, expr))
            }
            AT => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprErrorSuppress, at_tkn, tkn, expr))
            }
            TokenId::T_INT_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastInt, cast_tkn, tkn, expr))
            }
            TokenId::T_DOUBLE_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastDouble, cast_tkn, tkn, expr))
            }
            TokenId::T_STRING_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastString, cast_tkn, tkn, expr))
            }
            TokenId::T_ARRAY_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastArray, cast_tkn, tkn, expr))
            }
            TokenId::T_OBJECT_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastObject, cast_tkn, tkn, expr))
            }
            TokenId::T_BOOL_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastBool, cast_tkn, tkn, expr))
            }
            TokenId::T_UNSET_CAST => {
                let tkn = self.bump();
                let expr = self.expr_bp(22)?;
                Ok(prefix!(self.arena, ExprCastUnset, cast_tkn, tkn, expr))
            }
            TokenId::T_CLONE => {
                let tkn = self.bump();
                let expr = self.expr_bp(26)?;
                Ok(prefix!(self.arena, ExprClone, clone_tkn, tkn, expr))
            }
            TokenId::T_PRINT => {
                let tkn = self.bump();
                let expr = self.expr_bp(6)?;
                Ok(prefix!(self.arena, ExprPrint, print_tkn, tkn, expr))
            }
            TokenId::T_INCLUDE => {
                let tkn = self.bump();
                let expr = self.expr_bp(2)?;
                Ok(prefix!(self.arena, ExprInclude, include_tkn, tkn, expr))
            }
            TokenId::T_INCLUDE_ONCE => {
                let tkn = self.bump();
                let expr = self.expr_bp(2)?;
                Ok(prefix!(
                    self.arena,
                    ExprIncludeOnce,
                    include_once_tkn,
                    tkn,
                    expr
                ))
            }
            TokenId::T_REQUIRE => {
                let tkn = self.bump();
                let expr = self.expr_bp(2)?;
                Ok(prefix!(self.arena, ExprRequire, require_tkn, tkn, expr))
            }
            TokenId::T_REQUIRE_ONCE => {
                let tkn = self.bump();
                let expr = self.expr_bp(2)?;
                Ok(prefix!(
                    self.arena,
                    ExprRequireOnce,
                    require_once_tkn,
                    tkn,
                    expr
                ))
            }
            TokenId::T_INC => {
                let tkn = self.bump();
                let var = self.variable()?;
                Ok(ExprPreInc {
                    position: span(tkn.position, pos(&var)),
                    inc_tkn: Some(tkn),
                    var: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_DEC => {
                let tkn = self.bump();
                let var = self.variable()?;
                Ok(ExprPreDec {
                    position: span(tkn.position, pos(&var)),
                    dec_tkn: Some(tkn),
                    var: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_NEW => self.new_expr(),
            TokenId::T_LIST => {
                let list = self.list_expr(false)?;
                let equal = self.expect(EQUAL)?;
                let expr = self.expr_bp(9)?;
                Ok(ExprAssign {
                    position: span(pos(&list), pos(&expr)),
                    var: Some(list),
                    equal_tkn: Some(equal),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let operand = self.primary()?;
                self.finish_operand(operand)
            }
        }
    }

    /// Apply the assignment and increment rules that take a `variable`.
    pub fn finish_operand(&mut self, (var, is_var): Operand<'a>) -> PResult<Node<'a>> {
        if !is_var {
            return Ok(var);
        }
        Ok(match self.cur {
            EQUAL => {
                let equal = self.bump();
                if self.cur == AMP {
                    let amp = self.bump();
                    let expr = if self.cur == TokenId::T_NEW {
                        self.new_expr()?
                    } else {
                        self.variable()?
                    };
                    ExprAssignReference {
                        position: span(pos(&var), pos(&expr)),
                        var: Some(var),
                        equal_tkn: Some(equal),
                        ampersand_tkn: Some(amp),
                        expr: Some(expr),
                        ..Default::default()
                    }
                    .node(self.arena)
                } else {
                    let expr = self.expr_bp(9)?;
                    assign!(self.arena, ExprAssign, var, equal, expr)
                }
            }
            TokenId::T_PLUS_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignPlus, var, op, expr)
            }
            TokenId::T_MINUS_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignMinus, var, op, expr)
            }
            TokenId::T_MUL_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignMul, var, op, expr)
            }
            TokenId::T_POW_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignPow, var, op, expr)
            }
            TokenId::T_DIV_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignDiv, var, op, expr)
            }
            TokenId::T_CONCAT_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignConcat, var, op, expr)
            }
            TokenId::T_MOD_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignMod, var, op, expr)
            }
            TokenId::T_AND_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignBitwiseAnd, var, op, expr)
            }
            TokenId::T_OR_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignBitwiseOr, var, op, expr)
            }
            TokenId::T_XOR_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignBitwiseXor, var, op, expr)
            }
            TokenId::T_SL_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignShiftLeft, var, op, expr)
            }
            TokenId::T_SR_EQUAL => {
                let op = self.bump();
                let expr = self.expr_bp(9)?;
                assign!(self.arena, ExprAssignShiftRight, var, op, expr)
            }
            TokenId::T_INC => {
                let tkn = self.bump();
                ExprPostInc {
                    position: span(pos(&var), tkn.position),
                    var: Some(var),
                    inc_tkn: Some(tkn),
                    ..Default::default()
                }
                .node(self.arena)
            }
            TokenId::T_DEC => {
                let tkn = self.bump();
                ExprPostDec {
                    position: span(pos(&var), tkn.position),
                    var: Some(var),
                    dec_tkn: Some(tkn),
                    ..Default::default()
                }
                .node(self.arena)
            }
            _ => var,
        })
    }

    /// The `variable` nonterminal.
    pub fn variable(&mut self) -> PResult<Node<'a>> {
        let (node, is_var) = self.primary()?;
        if !is_var {
            return self.error();
        }
        Ok(node)
    }

    fn primary(&mut self) -> PResult<Operand<'a>> {
        match self.cur {
            TokenId::T_VARIABLE | DOLLAR => self.variable_primary(),
            TokenId::T_STRING => {
                let first = self.bump();
                self.primary_from_name(None, None, first)
            }
            TokenId::T_NS_SEPARATOR => {
                let sep = self.bump();
                let first = self.expect(TokenId::T_STRING)?;
                self.primary_from_name(None, Some(sep), first)
            }
            TokenId::T_NAMESPACE => {
                let ns = self.bump();
                self.primary_from_namespace(ns)
            }
            TokenId::T_STATIC => {
                let tkn = self.bump();
                self.primary_from_static(tkn)
            }
            LPAREN => self.paren_primary(),
            TokenId::T_ARRAY => {
                let array = self.bump();
                let open = self.expect(LPAREN)?;
                let items = self.array_pair_list(RPAREN)?;
                let close = self.expect(RPAREN)?;
                let node = ExprArray {
                    position: span(array.position, close.position),
                    array_tkn: Some(array),
                    open_bracket_tkn: Some(open),
                    items: items.items,
                    separator_tkns: items.seps,
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena);
                Ok((self.scalar_offsets(node)?, false))
            }
            LBRACKET => {
                let open = self.bump();
                let items = self.array_pair_list(RBRACKET)?;
                let close = self.expect(RBRACKET)?;
                let node = ExprArray {
                    position: span(open.position, close.position),
                    open_bracket_tkn: Some(open),
                    items: items.items,
                    separator_tkns: items.seps,
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena);
                Ok((self.scalar_offsets(node)?, false))
            }
            TokenId::T_CONSTANT_ENCAPSED_STRING => {
                let node = scalar_string(self.arena, self.bump());
                Ok((self.scalar_offsets(node)?, false))
            }
            TokenId::T_LNUMBER
            | TokenId::T_DNUMBER
            | TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_DIR
            | TokenId::T_TRAIT_C
            | TokenId::T_METHOD_C
            | TokenId::T_FUNC_C
            | TokenId::T_NS_C
            | TokenId::T_CLASS_C => Ok((common_scalar(self.arena, self.bump()), false)),
            TokenId::T_START_HEREDOC => Ok((self.heredoc(true)?, false)),
            QUOTE => {
                let open = self.bump();
                let parts = self.encaps_list()?;
                let close = self.expect(QUOTE)?;
                Ok((
                    ScalarEncapsed {
                        position: span(open.position, close.position),
                        open_quote_tkn: Some(open),
                        parts: Some(parts),
                        close_quote_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            BACKTICK => {
                let open = self.bump();
                let parts = match self.cur {
                    BACKTICK => Vec::new_in(self.arena),
                    TokenId::T_ENCAPSED_AND_WHITESPACE => {
                        let part = encaps_part(self.arena, self.bump());
                        if self.cur == BACKTICK {
                            bumpalo::vec![in self.arena; part]
                        } else {
                            self.encaps_list_after(part)?
                        }
                    }
                    _ => self.encaps_list()?,
                };
                let close = self.expect(BACKTICK)?;
                Ok((
                    ExprShellExec {
                        position: span(open.position, close.position),
                        open_backtick_tkn: Some(open),
                        parts: Some(parts),
                        close_backtick_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            TokenId::T_STRING_VARNAME => Ok((var_node(self.arena, self.bump()), false)),
            TokenId::T_ISSET => {
                let tkn = self.bump();
                let open = self.expect(LPAREN)?;
                let mut vars = SepList::one(self.arena, self.expr()?);
                while let Some(comma) = self.eat(COMMA) {
                    let var = self.expr()?;
                    vars.push(self.arena, comma, var);
                }
                let close = self.expect(RPAREN)?;
                Ok((
                    ExprIsset {
                        position: span(tkn.position, close.position),
                        isset_tkn: Some(tkn),
                        open_parenthesis_tkn: Some(open),
                        vars: vars.items,
                        separator_tkns: vars.seps,
                        close_parenthesis_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            TokenId::T_EMPTY => {
                let tkn = self.bump();
                let open = self.expect(LPAREN)?;
                let expr = self.expr()?;
                let close = self.expect(RPAREN)?;
                Ok((
                    ExprEmpty {
                        position: span(tkn.position, close.position),
                        empty_tkn: Some(tkn),
                        open_parenthesis_tkn: Some(open),
                        expr: Some(expr),
                        close_parenthesis_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            TokenId::T_EVAL => {
                let tkn = self.bump();
                let open = self.expect(LPAREN)?;
                let expr = self.expr()?;
                let close = self.expect(RPAREN)?;
                Ok((
                    ExprEval {
                        position: span(tkn.position, close.position),
                        eval_tkn: Some(tkn),
                        open_parenthesis_tkn: Some(open),
                        expr: Some(expr),
                        close_parenthesis_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            TokenId::T_EXIT => {
                let tkn = self.bump();
                if self.cur != LPAREN {
                    return Ok((
                        ExprExit {
                            position: span(tkn.position, tkn.position),
                            exit_tkn: Some(tkn),
                            ..Default::default()
                        }
                        .node(self.arena),
                        false,
                    ));
                }
                let open = self.bump();
                let expr = if self.cur == RPAREN {
                    None
                } else {
                    Some(self.paren_inner()?)
                };
                let close = self.expect(RPAREN)?;
                Ok((
                    ExprExit {
                        position: span(tkn.position, close.position),
                        exit_tkn: Some(tkn),
                        open_parenthesis_tkn: Some(open),
                        expr,
                        close_parenthesis_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            TokenId::T_FUNCTION => {
                let function = self.bump();
                let amp = self.eat(AMP);
                Ok((self.closure(None, function, amp)?, false))
            }
            TokenId::T_YIELD => Ok((bare_yield(self.arena, self.bump()), false)),
            _ => self.error(),
        }
    }

    /// `parenthesis_expr`: `'(' expr ')'` or `'(' yield_expr ')'`.
    pub fn parenthesis_expr(&mut self) -> PResult<(&'a Token<'a>, Node<'a>, &'a Token<'a>)> {
        let open = self.expect(LPAREN)?;
        let expr = self.paren_inner()?;
        let close = self.expect(RPAREN)?;
        Ok((open, expr, close))
    }

    /// Expression or `yield_expr` inside parentheses.
    fn paren_inner(&mut self) -> PResult<Node<'a>> {
        if self.cur == TokenId::T_YIELD {
            let tkn = self.bump();
            if self.starts_expr() {
                return self.yield_expr(tkn);
            }
            return self.expr_loop(bare_yield(self.arena, tkn), 0);
        }
        self.expr()
    }

    /// `yield_expr` after its `T_YIELD`.
    pub fn yield_expr(&mut self, tkn: &'a Token<'a>) -> PResult<Node<'a>> {
        let first = self.expr()?;
        if self.cur == TokenId::T_DOUBLE_ARROW {
            let arrow = self.bump();
            let val = self.expr()?;
            return Ok(ExprYield {
                position: span(tkn.position, pos(&val)),
                yield_tkn: Some(tkn),
                key: Some(first),
                double_arrow_tkn: Some(arrow),
                val: Some(val),
                ..Default::default()
            }
            .node(self.arena));
        }
        Ok(ExprYield {
            position: span(tkn.position, pos(&first)),
            yield_tkn: Some(tkn),
            val: Some(first),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `'('` in an expression: `parenthesis_expr` or `'(' new_expr ')' instance_call`.
    fn paren_primary(&mut self) -> PResult<Operand<'a>> {
        let open = self.bump();
        let expr = if self.cur == TokenId::T_NEW {
            let new = self.new_expr()?;
            if self.cur == RPAREN {
                let close = self.bump();
                let brackets = ExprBrackets {
                    position: span(open.position, close.position),
                    open_parenthesis_tkn: Some(open),
                    expr: Some(new),
                    close_parenthesis_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena);
                let items = self.instance_call()?;
                return Ok((apply_chain(brackets, items), false));
            }
            self.expr_loop(new, 0)?
        } else {
            self.paren_inner()?
        };
        let close = self.expect(RPAREN)?;
        Ok((
            ExprBrackets {
                position: span(open.position, close.position),
                open_parenthesis_tkn: Some(open),
                expr: Some(expr),
                close_parenthesis_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena),
            false,
        ))
    }

    /// `instance_call` after `'(' new_expr ')'`.
    fn instance_call(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let mut items = Vec::new_in(self.arena);
        while self.cur == LBRACKET {
            let open = self.bump();
            let dim = self.dim_offset()?;
            let close = self.expect(RBRACKET)?;
            items.push(dim_fetch(self.arena, None, open, dim, close));
        }
        while self.cur == TokenId::T_OBJECT_OPERATOR {
            let props = self.variable_property(false)?;
            items.extend(props);
        }
        Ok(items)
    }

    pub fn new_expr(&mut self) -> PResult<Node<'a>> {
        let new = self.bump();
        let class = self.class_name_reference()?;
        if self.cur == LPAREN {
            let args = self.arg_list()?;
            return Ok(ExprNew {
                position: span(new.position, args.position),
                new_tkn: Some(new),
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
            position: span(new.position, pos(&class)),
            new_tkn: Some(new),
            class: Some(class),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `class_name_reference` of `new` and `instanceof`.
    fn class_name_reference(&mut self) -> PResult<Node<'a>> {
        let base = match self.cur {
            TokenId::T_STATIC => {
                let class = ident(self.arena, self.bump());
                if self.cur != TokenId::T_PAAMAYIM_NEKUDOTAYIM {
                    return Ok(class);
                }
                self.static_member(class)?
            }
            TokenId::T_STRING | TokenId::T_NS_SEPARATOR | TokenId::T_NAMESPACE => {
                let class = self.class_name()?;
                if self.cur != TokenId::T_PAAMAYIM_NEKUDOTAYIM {
                    return Ok(class);
                }
                self.static_member(class)?
            }
            TokenId::T_VARIABLE | DOLLAR => {
                let (var, plain) = self.variable_without_objects()?;
                if plain && self.cur == TokenId::T_PAAMAYIM_NEKUDOTAYIM {
                    self.static_member(var)?
                } else {
                    var
                }
            }
            _ => return self.error(),
        };
        // dynamic_class_name_reference: each fetch overwrites the position
        // of the node it wraps, as in Go.
        let mut node = base;
        while self.cur == TokenId::T_OBJECT_OPERATOR {
            let op = self.bump();
            let mut props = self.object_property()?;
            set_object_operator(&mut props[0], op);
            for mut item in props {
                let end = pos(&item);
                *node.position_mut() = span(pos(&node), end);
                set_var(&mut item, node);
                node = item;
            }
        }
        Ok(node)
    }

    /// `class_name T_PAAMAYIM_NEKUDOTAYIM variable_without_objects`.
    fn static_member(&mut self, class: Node<'a>) -> PResult<Node<'a>> {
        let double_colon = self.bump();
        if !matches!(self.cur, TokenId::T_VARIABLE | DOLLAR) {
            return self.error();
        }
        let (prop, _) = self.variable_without_objects()?;
        Ok(ExprStaticPropertyFetch {
            position: span(pos(&class), pos(&prop)),
            class: Some(class),
            double_colon_tkn: Some(double_colon),
            prop: Some(prop),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `class_name` other than `static`.
    fn class_name(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_STRING => {
                let first = self.bump();
                let name = self.namespace_name(first)?;
                Ok(plain_name(self.arena, name))
            }
            TokenId::T_NAMESPACE => {
                let ns = self.bump();
                let sep = self.expect(TokenId::T_NS_SEPARATOR)?;
                let first = self.expect(TokenId::T_STRING)?;
                let name = self.namespace_name(first)?;
                Ok(name_relative(self.arena, ns, sep, name))
            }
            _ => {
                let sep = self.expect(TokenId::T_NS_SEPARATOR)?;
                let first = self.expect(TokenId::T_STRING)?;
                let name = self.namespace_name(first)?;
                Ok(name_fully_qualified(self.arena, sep, name))
            }
        }
    }

    pub fn primary_from_namespace(&mut self, ns: &'a Token<'a>) -> PResult<Operand<'a>> {
        let sep = self.expect(TokenId::T_NS_SEPARATOR)?;
        let first = self.expect(TokenId::T_STRING)?;
        self.primary_from_name(Some((ns, sep)), None, first)
    }

    pub fn primary_from_static(&mut self, tkn: &'a Token<'a>) -> PResult<Operand<'a>> {
        match self.cur {
            TokenId::T_FUNCTION => {
                let function = self.bump();
                let amp = self.eat(AMP);
                Ok((self.closure(Some(tkn), function, amp)?, false))
            }
            TokenId::T_PAAMAYIM_NEKUDOTAYIM => self.static_tail(ident(self.arena, tkn), true),
            _ => self.error(),
        }
    }

    /// Operand starting with a name: a function call, a static access or a constant.
    pub fn primary_from_name(
        &mut self,
        relative: Option<(&'a Token<'a>, &'a Token<'a>)>,
        fully_qualified: Option<&'a Token<'a>>,
        first: &'a Token<'a>,
    ) -> PResult<Operand<'a>> {
        let parts = self.namespace_name(first)?;
        let name = match (relative, fully_qualified) {
            (Some((ns, sep)), _) => name_relative(self.arena, ns, sep, parts),
            (None, Some(sep)) => name_fully_qualified(self.arena, sep, parts),
            (None, None) => plain_name(self.arena, parts),
        };
        match self.cur {
            LPAREN => {
                let args = self.arg_list()?;
                let call = ExprFunctionCall {
                    position: span(pos(&name), args.position),
                    function: Some(name),
                    open_parenthesis_tkn: args.open,
                    args: args.args,
                    separator_tkns: args.seps,
                    close_parenthesis_tkn: args.close,
                    ..Default::default()
                }
                .node(self.arena);
                self.after_call(call)
            }
            TokenId::T_PAAMAYIM_NEKUDOTAYIM => self.static_tail(name, true),
            _ => {
                let node = ExprConstFetch {
                    position: pos(&name),
                    r#const: Some(name),
                    ..Default::default()
                }
                .node(self.arena);
                Ok((self.scalar_offsets(node)?, false))
            }
        }
    }

    /// After `class_name` or `variable_class_name` and a `::`.
    fn static_tail(&mut self, class: Node<'a>, is_class_name: bool) -> PResult<Operand<'a>> {
        let double_colon = self.bump();
        match self.cur {
            TokenId::T_STRING => {
                let name = self.bump();
                if self.cur == LPAREN {
                    let args = self.arg_list()?;
                    let call = ExprStaticCall {
                        position: span(pos(&class), args.position),
                        class: Some(class),
                        double_colon_tkn: Some(double_colon),
                        call: Some(ident(self.arena, name)),
                        open_parenthesis_tkn: args.open,
                        args: args.args,
                        separator_tkns: args.seps,
                        close_parenthesis_tkn: args.close,
                        ..Default::default()
                    }
                    .node(self.arena);
                    return self.after_call(call);
                }
                let node = ExprClassConstFetch {
                    position: span(pos(&class), name.position),
                    class: Some(class),
                    double_colon_tkn: Some(double_colon),
                    r#const: Some(ident(self.arena, name)),
                    ..Default::default()
                }
                .node(self.arena);
                Ok((self.scalar_offsets(node)?, false))
            }
            LBRACE => {
                let open_curly = self.bump();
                let expr = self.expr()?;
                let close_curly = self.expect(RBRACE)?;
                if self.cur != LPAREN {
                    return self.error();
                }
                let args = self.arg_list()?;
                let call = ExprStaticCall {
                    position: span(pos(&class), args.position),
                    class: Some(class),
                    double_colon_tkn: Some(double_colon),
                    open_curly_bracket_tkn: Some(open_curly),
                    call: Some(expr),
                    close_curly_bracket_tkn: Some(close_curly),
                    open_parenthesis_tkn: args.open,
                    args: args.args,
                    separator_tkns: args.seps,
                    close_parenthesis_tkn: args.close,
                    ..Default::default()
                }
                .node(self.arena);
                self.after_call(call)
            }
            TokenId::T_VARIABLE | DOLLAR => {
                let (var, _) = self.variable_without_objects()?;
                if self.cur == LPAREN {
                    let args = self.arg_list()?;
                    let call = ExprStaticCall {
                        position: span(pos(&class), args.position),
                        class: Some(class),
                        double_colon_tkn: Some(double_colon),
                        call: Some(var),
                        open_parenthesis_tkn: args.open,
                        args: args.args,
                        separator_tkns: args.seps,
                        close_parenthesis_tkn: args.close,
                        ..Default::default()
                    }
                    .node(self.arena);
                    return self.after_call(call);
                }
                let node = ExprStaticPropertyFetch {
                    position: span(pos(&class), pos(&var)),
                    class: Some(class),
                    double_colon_tkn: Some(double_colon),
                    prop: Some(var),
                    ..Default::default()
                }
                .node(self.arena);
                Ok((self.variable_tail(node)?, true))
            }
            TokenId::T_CLASS if is_class_name => {
                let name = self.bump();
                Ok((
                    ExprClassConstFetch {
                        position: span(pos(&class), name.position),
                        class: Some(class),
                        double_colon_tkn: Some(double_colon),
                        r#const: Some(ident(self.arena, name)),
                        ..Default::default()
                    }
                    .node(self.arena),
                    false,
                ))
            }
            _ => self.error(),
        }
    }

    /// `array_function_dereference` and property chains after a `function_call`.
    fn after_call(&mut self, mut node: Node<'a>) -> PResult<Operand<'a>> {
        while self.cur == LBRACKET {
            let open = self.bump();
            let dim = self.dim_offset()?;
            let close = self.expect(RBRACKET)?;
            node = ExprArrayDimFetch {
                position: span(pos(&node), close.position),
                var: Some(node),
                open_bracket_tkn: Some(open),
                dim,
                close_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena);
        }
        Ok((self.variable_tail(node)?, true))
    }

    /// Operand starting with `T_VARIABLE` or `'$'`.
    fn variable_primary(&mut self) -> PResult<Operand<'a>> {
        let (var, plain) = self.variable_without_objects()?;
        match self.cur {
            LPAREN => {
                let args = self.arg_list()?;
                let call = ExprFunctionCall {
                    position: span(pos(&var), args.position),
                    function: Some(var),
                    open_parenthesis_tkn: args.open,
                    args: args.args,
                    separator_tkns: args.seps,
                    close_parenthesis_tkn: args.close,
                    ..Default::default()
                }
                .node(self.arena);
                self.after_call(call)
            }
            TokenId::T_PAAMAYIM_NEKUDOTAYIM if plain => self.static_tail(var, false),
            _ => Ok((self.variable_tail(var)?, true)),
        }
    }

    /// `variable_without_objects`, and whether it is a plain `reference_variable`.
    fn variable_without_objects(&mut self) -> PResult<(Node<'a>, bool)> {
        if self.cur == TokenId::T_VARIABLE {
            let var = var_node(self.arena, self.bump());
            return Ok((self.reference_variable(var)?, true));
        }
        let mut dollars = Vec::new_in(self.arena);
        let base = loop {
            let dollar = self.expect(DOLLAR)?;
            if self.cur == LBRACE {
                let open = self.bump();
                let expr = self.expr()?;
                let close = self.expect(RBRACE)?;
                break ExprVariable {
                    position: span(dollar.position, close.position),
                    dollar_tkn: Some(dollar),
                    open_curly_bracket_tkn: Some(open),
                    name: Some(expr),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena);
            }
            dollars.push(dollar);
            match self.cur {
                DOLLAR => {}
                TokenId::T_VARIABLE => break var_node(self.arena, self.bump()),
                _ => return self.error(),
            }
        };
        let mut node = self.reference_variable(base)?;
        let plain = dollars.is_empty();
        for dollar in dollars.into_iter().rev() {
            node = ExprVariable {
                position: span(dollar.position, pos(&node)),
                dollar_tkn: Some(dollar),
                name: Some(node),
                ..Default::default()
            }
            .node(self.arena);
        }
        Ok((node, plain))
    }

    /// Offsets of a `reference_variable`.
    fn reference_variable(&mut self, mut node: Node<'a>) -> PResult<Node<'a>> {
        loop {
            match self.cur {
                LBRACKET => {
                    let open = self.bump();
                    let dim = self.dim_offset()?;
                    let close = self.expect(RBRACKET)?;
                    node = ExprArrayDimFetch {
                        position: span(pos(&node), close.position),
                        var: Some(node),
                        open_bracket_tkn: Some(open),
                        dim,
                        close_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena);
                }
                LBRACE => {
                    let open = self.bump();
                    let dim = self.expr()?;
                    let close = self.expect(RBRACE)?;
                    node = ExprArrayDimFetch {
                        position: span(pos(&node), close.position),
                        var: Some(node),
                        open_bracket_tkn: Some(open),
                        dim: Some(dim),
                        close_bracket_tkn: Some(close),
                        ..Default::default()
                    }
                    .node(self.arena);
                }
                _ => return Ok(node),
            }
        }
    }

    pub fn dim_offset(&mut self) -> PResult<Option<Node<'a>>> {
        if self.cur == RBRACKET {
            return Ok(None);
        }
        Ok(Some(self.expr()?))
    }

    /// `combined_scalar_offset` dereferences of a constant, string or array.
    fn scalar_offsets(&mut self, mut node: Node<'a>) -> PResult<Node<'a>> {
        while self.cur == LBRACKET {
            let open = self.bump();
            let dim = self.dim_offset()?;
            let close = self.expect(RBRACKET)?;
            node = ExprArrayDimFetch {
                position: span(pos(&node), close.position),
                var: Some(node),
                open_bracket_tkn: Some(open),
                dim,
                close_bracket_tkn: Some(close),
                ..Default::default()
            }
            .node(self.arena);
        }
        Ok(node)
    }

    /// Property and method chains of a `variable`.
    fn variable_tail(&mut self, mut node: Node<'a>) -> PResult<Node<'a>> {
        let mut first = true;
        while self.cur == TokenId::T_OBJECT_OPERATOR {
            let items = self.variable_property(first)?;
            node = apply_chain(node, items);
            first = false;
        }
        Ok(node)
    }

    /// `T_OBJECT_OPERATOR object_property method_or_not`. Go closes a call on
    /// an offset with its opening parenthesis except in the first property of
    /// a `variable`.
    fn variable_property(&mut self, first: bool) -> PResult<Vec<'a, Node<'a>>> {
        let op = self.bump();
        let mut props = self.object_property()?;
        set_object_operator(&mut props[0], op);
        if self.cur != LPAREN {
            return Ok(props);
        }
        let args = self.arg_list()?;
        let mut call = ExprMethodCall {
            position: args.position,
            open_parenthesis_tkn: args.open,
            args: args.args,
            separator_tkns: args.seps,
            close_parenthesis_tkn: args.close,
            ..Default::default()
        };
        let mut dims = Vec::new_in(self.arena);
        while self.cur == LBRACKET {
            let open = self.bump();
            let dim = self.dim_offset()?;
            let close = self.expect(RBRACKET)?;
            dims.push(dim_fetch(self.arena, None, open, dim, close));
        }
        match props.pop() {
            Some(Node::ExprPropertyFetch(fetch)) => {
                call.open_curly_bracket_tkn = fetch.open_curly_bracket_tkn;
                call.method = fetch.prop.take();
                call.close_curly_bracket_tkn = fetch.close_curly_bracket_tkn;
                call.object_operator_tkn = fetch.object_operator_tkn;
                props.push(call.node(self.arena));
            }
            Some(last) => {
                props.push(last);
                let close = if first {
                    call.close_parenthesis_tkn
                } else {
                    call.open_parenthesis_tkn
                };
                props.push(
                    ExprFunctionCall {
                        position: call.position,
                        open_parenthesis_tkn: call.open_parenthesis_tkn,
                        args: call.args,
                        separator_tkns: call.separator_tkns,
                        close_parenthesis_tkn: close,
                        ..Default::default()
                    }
                    .node(self.arena),
                );
            }
            None => unreachable!(),
        }
        props.extend(dims);
        Ok(props)
    }

    /// `object_property`: a property fetch, possibly followed by offsets.
    fn object_property(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        let fetch = match self.cur {
            TokenId::T_STRING => {
                let name = ident(self.arena, self.bump());
                ExprPropertyFetch {
                    position: pos(&name),
                    prop: Some(name),
                    ..Default::default()
                }
                .node(self.arena)
            }
            LBRACE => {
                let open = self.bump();
                let expr = self.expr()?;
                let close = self.expect(RBRACE)?;
                ExprPropertyFetch {
                    position: span(open.position, close.position),
                    open_curly_bracket_tkn: Some(open),
                    prop: Some(expr),
                    close_curly_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena)
            }
            TokenId::T_VARIABLE | DOLLAR => {
                let (var, _) = self.variable_without_objects()?;
                return Ok(bumpalo::vec![in self.arena; ExprPropertyFetch {
                    position: span(pos(&var), pos(&var)),
                    prop: Some(var),
                    ..Default::default()
                }.node(self.arena)]);
            }
            _ => return self.error(),
        };
        let mut list = bumpalo::vec![in self.arena; fetch];
        loop {
            match self.cur {
                LBRACKET => {
                    let open = self.bump();
                    let dim = self.dim_offset()?;
                    let close = self.expect(RBRACKET)?;
                    list.push(dim_fetch(self.arena, None, open, dim, close));
                }
                LBRACE => {
                    let open = self.bump();
                    let dim = self.expr()?;
                    let close = self.expect(RBRACE)?;
                    list.push(dim_fetch(self.arena, None, open, Some(dim), close));
                }
                _ => return Ok(list),
            }
        }
    }

    /// `function_call_parameter_list`.
    pub fn arg_list(&mut self) -> PResult<ArgList<'a>> {
        let open = self.expect(LPAREN)?;
        if self.cur == RPAREN {
            let close = self.bump();
            return Ok(ArgList {
                position: span(open.position, close.position),
                open: Some(open),
                close: Some(close),
                ..Default::default()
            });
        }
        let first = if self.cur == TokenId::T_YIELD {
            let tkn = self.bump();
            if self.starts_expr() {
                let expr = self.yield_expr(tkn)?;
                let close = self.expect(RPAREN)?;
                return Ok(ArgList {
                    position: span(open.position, close.position),
                    open: Some(open),
                    args: Some(bumpalo::vec![in self.arena; Argument {
                        position: span(pos(&expr), pos(&expr)),
                        expr: Some(expr),
                        ..Default::default()
                    }.node(self.arena)]),
                    seps: None,
                    close: Some(close),
                });
            }
            let expr = self.expr_loop(bare_yield(self.arena, tkn), 0)?;
            Argument {
                position: span(pos(&expr), pos(&expr)),
                expr: Some(expr),
                ..Default::default()
            }
            .node(self.arena)
        } else {
            self.argument()?
        };
        let mut args = SepList::one(self.arena, first);
        while let Some(comma) = self.eat(COMMA) {
            let arg = self.argument()?;
            args.push(self.arena, comma, arg);
        }
        let close = self.expect(RPAREN)?;
        Ok(ArgList {
            position: span(open.position, close.position),
            open: Some(open),
            args: args.items,
            seps: args.seps,
            close: Some(close),
        })
    }

    fn argument(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            AMP => {
                let amp = self.bump();
                let var = self.variable()?;
                Ok(Argument {
                    position: span(amp.position, pos(&var)),
                    ampersand_tkn: Some(amp),
                    expr: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_ELLIPSIS => {
                let ellipsis = self.bump();
                let expr = self.expr()?;
                Ok(Argument {
                    position: span(ellipsis.position, pos(&expr)),
                    variadic_tkn: Some(ellipsis),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => {
                let expr = self.expr()?;
                Ok(Argument {
                    position: span(pos(&expr), pos(&expr)),
                    expr: Some(expr),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    /// `T_LIST '(' assignment_list ')'`; `drop_empty` applies Go's check that
    /// turns `list()` into a list without items.
    pub fn list_expr(&mut self, drop_empty: bool) -> PResult<Node<'a>> {
        let list = self.bump();
        let open = self.expect(LPAREN)?;
        let mut items = SepList::one(self.arena, self.assignment_list_element()?);
        while let Some(comma) = self.eat(COMMA) {
            let item = self.assignment_list_element()?;
            items.push(self.arena, comma, item);
        }
        let close = self.expect(RPAREN)?;
        if drop_empty
            && let Some([Node::ExprArrayItem(item)]) = items.items.as_deref()
            && item.key.is_none()
            && item.val.is_none()
        {
            items.items = None;
        }
        Ok(ExprList {
            position: span(list.position, close.position),
            list_tkn: Some(list),
            open_bracket_tkn: Some(open),
            items: items.items,
            separator_tkns: items.seps,
            close_bracket_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn assignment_list_element(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_LIST => {
                let list = self.list_expr(true)?;
                Ok(ExprArrayItem {
                    position: pos(&list),
                    val: Some(list),
                    ..Default::default()
                }
                .node(self.arena))
            }
            COMMA | RPAREN => Ok(ExprArrayItem::default().node(self.arena)),
            _ => {
                let var = self.variable()?;
                Ok(ExprArrayItem {
                    position: span(pos(&var), pos(&var)),
                    val: Some(var),
                    ..Default::default()
                }
                .node(self.arena))
            }
        }
    }

    /// `array_pair_list` up to `end`.
    fn array_pair_list(&mut self, end: TokenId) -> PResult<SepList<'a>> {
        if self.cur == end {
            return Ok(SepList::default());
        }
        let mut list = SepList::one(self.arena, self.array_pair()?);
        while let Some(comma) = self.eat(COMMA) {
            if self.cur == end {
                list.push(self.arena, comma, ExprArrayItem::default().node(self.arena));
                break;
            }
            let pair = self.array_pair()?;
            list.push(self.arena, comma, pair);
        }
        Ok(list)
    }

    fn array_pair(&mut self) -> PResult<Node<'a>> {
        if self.cur == AMP {
            let amp = self.bump();
            let var = self.variable()?;
            return Ok(ExprArrayItem {
                position: span(amp.position, pos(&var)),
                ampersand_tkn: Some(amp),
                val: Some(var),
                ..Default::default()
            }
            .node(self.arena));
        }
        let first = self.expr()?;
        let Some(arrow) = self.eat(TokenId::T_DOUBLE_ARROW) else {
            return Ok(ExprArrayItem {
                position: span(pos(&first), pos(&first)),
                val: Some(first),
                ..Default::default()
            }
            .node(self.arena));
        };
        if self.cur == AMP {
            let amp = self.bump();
            let var = self.variable()?;
            return Ok(ExprArrayItem {
                position: span(pos(&first), pos(&var)),
                key: Some(first),
                double_arrow_tkn: Some(arrow),
                ampersand_tkn: Some(amp),
                val: Some(var),
                ..Default::default()
            }
            .node(self.arena));
        }
        let val = self.expr()?;
        Ok(ExprArrayItem {
            position: span(pos(&first), pos(&val)),
            key: Some(first),
            double_arrow_tkn: Some(arrow),
            val: Some(val),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// Closure after `T_FUNCTION` and its optional `&`.
    pub fn closure(
        &mut self,
        static_tkn: Option<&'a Token<'a>>,
        function: &'a Token<'a>,
        amp: Option<&'a Token<'a>>,
    ) -> PResult<Node<'a>> {
        let open = self.expect(LPAREN)?;
        let params = self.parameter_list()?;
        let close = self.expect(RPAREN)?;
        let mut node = ExprClosure::default();
        if let Some(use_tkn) = self.eat(TokenId::T_USE) {
            let use_open = self.expect(LPAREN)?;
            let mut uses = SepList::one(self.arena, self.closure_use()?);
            while let Some(comma) = self.eat(COMMA) {
                let item = self.closure_use()?;
                uses.push(self.arena, comma, item);
            }
            let use_close = self.expect(RPAREN)?;
            node.use_tkn = Some(use_tkn);
            node.use_open_parenthesis_tkn = Some(use_open);
            node.uses = uses.items;
            node.use_separator_tkns = uses.seps;
            node.use_close_parenthesis_tkn = Some(use_close);
        }
        let (open_curly, stmts, close_curly) = self.block()?;
        let start = match &static_tkn {
            Some(tkn) => tkn.position,
            None => function.position,
        };
        node.position = span(start, close_curly.position);
        node.static_tkn = static_tkn;
        node.function_tkn = Some(function);
        node.ampersand_tkn = amp;
        node.open_parenthesis_tkn = Some(open);
        node.params = params.items;
        node.separator_tkns = params.seps;
        node.close_parenthesis_tkn = Some(close);
        node.open_curly_bracket_tkn = Some(open_curly);
        node.stmts = Some(stmts);
        node.close_curly_bracket_tkn = Some(close_curly);
        Ok(node.node(self.arena))
    }

    fn closure_use(&mut self) -> PResult<Node<'a>> {
        let amp = self.eat(AMP);
        let var = self.expect(TokenId::T_VARIABLE)?;
        let start = match &amp {
            Some(amp) => amp.position,
            None => var.position,
        };
        let position = span(start, var.position);
        Ok(ExprClosureUse {
            position,
            ampersand_tkn: amp,
            var: Some(var_node(self.arena, var)),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// Heredoc after `T_START_HEREDOC`; `vars` allows interpolation.
    pub fn heredoc(&mut self, vars: bool) -> PResult<Node<'a>> {
        let open = self.bump();
        let parts = match self.cur {
            TokenId::T_END_HEREDOC => None,
            TokenId::T_ENCAPSED_AND_WHITESPACE => {
                let part = encaps_part(self.arena, self.bump());
                if self.cur == TokenId::T_END_HEREDOC || !vars {
                    Some(bumpalo::vec![in self.arena; part])
                } else {
                    Some(self.encaps_list_after(part)?)
                }
            }
            _ if vars => Some(self.encaps_list()?),
            _ => return self.error(),
        };
        let close = self.expect(TokenId::T_END_HEREDOC)?;
        Ok(ScalarHeredoc {
            position: span(open.position, close.position),
            open_heredoc_tkn: Some(open),
            parts,
            close_heredoc_tkn: Some(close),
            ..Default::default()
        }
        .node(self.arena))
    }

    /// `encaps_list`.
    fn encaps_list(&mut self) -> PResult<Vec<'a, Node<'a>>> {
        if self.cur == TokenId::T_ENCAPSED_AND_WHITESPACE {
            let part = encaps_part(self.arena, self.bump());
            return self.encaps_list_after(part);
        }
        let first = self.encaps_var()?;
        self.encaps_list_rest(bumpalo::vec![in self.arena; first])
    }

    /// `encaps_list` after a leading string part, which needs a variable next.
    fn encaps_list_after(&mut self, part: Node<'a>) -> PResult<Vec<'a, Node<'a>>> {
        let var = self.encaps_var()?;
        self.encaps_list_rest(bumpalo::vec![in self.arena; part, var])
    }

    fn encaps_list_rest(&mut self, mut parts: Vec<'a, Node<'a>>) -> PResult<Vec<'a, Node<'a>>> {
        loop {
            match self.cur {
                TokenId::T_ENCAPSED_AND_WHITESPACE => {
                    parts.push(encaps_part(self.arena, self.bump()))
                }
                TokenId::T_VARIABLE
                | TokenId::T_DOLLAR_OPEN_CURLY_BRACES
                | TokenId::T_CURLY_OPEN => parts.push(self.encaps_var()?),
                _ => return Ok(parts),
            }
        }
    }

    fn encaps_var(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            TokenId::T_VARIABLE => {
                let var = self.bump();
                match self.cur {
                    LBRACKET => {
                        let open = self.bump();
                        let dim = match self.cur {
                            TokenId::T_STRING => scalar_string(self.arena, self.bump()),
                            TokenId::T_NUM_STRING => {
                                let tkn = self.bump();
                                if atoi_ok(tkn.bytes()) {
                                    ScalarLnumber {
                                        position: span(tkn.position, tkn.position),
                                        value: tkn.value,
                                        number_tkn: Some(tkn),
                                        ..Default::default()
                                    }
                                    .node(self.arena)
                                } else {
                                    scalar_string(self.arena, tkn)
                                }
                            }
                            TokenId::T_VARIABLE => var_node(self.arena, self.bump()),
                            _ => return self.error(),
                        };
                        let close = self.expect(RBRACKET)?;
                        let position = span(var.position, close.position);
                        Ok(ExprArrayDimFetch {
                            position,
                            var: Some(var_node(self.arena, var)),
                            open_bracket_tkn: Some(open),
                            dim: Some(dim),
                            close_bracket_tkn: Some(close),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    TokenId::T_OBJECT_OPERATOR => {
                        let op = self.bump();
                        let name = self.expect(TokenId::T_STRING)?;
                        let position = span(var.position, name.position);
                        Ok(ExprPropertyFetch {
                            position,
                            var: Some(var_node(self.arena, var)),
                            object_operator_tkn: Some(op),
                            prop: Some(ident(self.arena, name)),
                            ..Default::default()
                        }
                        .node(self.arena))
                    }
                    _ => Ok(var_node(self.arena, var)),
                }
            }
            TokenId::T_DOLLAR_OPEN_CURLY_BRACES => {
                let open = self.bump();
                if self.cur == TokenId::T_STRING_VARNAME {
                    let name = self.bump();
                    match self.cur {
                        RBRACE => {
                            let close = self.bump();
                            return Ok(ScalarEncapsedStringVar {
                                position: span(open.position, close.position),
                                dollar_open_curly_bracket_tkn: Some(open),
                                name: Some(ident(self.arena, name)),
                                close_curly_bracket_tkn: Some(close),
                                ..Default::default()
                            }
                            .node(self.arena));
                        }
                        LBRACKET => {
                            let open_square = self.bump();
                            let dim = self.expr()?;
                            let close_square = self.expect(RBRACKET)?;
                            let close = self.expect(RBRACE)?;
                            // Go ends the position at the '['.
                            return Ok(ScalarEncapsedStringVar {
                                position: span(open.position, open_square.position),
                                dollar_open_curly_bracket_tkn: Some(open),
                                name: Some(ident(self.arena, name)),
                                open_square_bracket_tkn: Some(open_square),
                                dim: Some(dim),
                                close_square_bracket_tkn: Some(close_square),
                                close_curly_bracket_tkn: Some(close),
                                ..Default::default()
                            }
                            .node(self.arena));
                        }
                        _ => {
                            let expr = self.expr_loop(var_node(self.arena, name), 0)?;
                            let close = self.expect(RBRACE)?;
                            return Ok(ScalarEncapsedStringVar {
                                position: span(open.position, close.position),
                                dollar_open_curly_bracket_tkn: Some(open),
                                name: Some(expr),
                                close_curly_bracket_tkn: Some(close),
                                ..Default::default()
                            }
                            .node(self.arena));
                        }
                    }
                }
                let expr = self.expr()?;
                let close = self.expect(RBRACE)?;
                Ok(ScalarEncapsedStringVar {
                    position: span(open.position, close.position),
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
                    position: span(open.position, close.position),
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
}

/// Wrap `node` in the dereference chain `items`, as the Go grammar actions do.
pub(super) fn apply_chain<'a>(mut node: Node<'a>, items: Vec<'a, Node<'a>>) -> Node<'a> {
    for mut item in items {
        let position = span(pos(&node), pos(&item));
        set_var(&mut item, node);
        *item.position_mut() = position;
        node = item;
    }
    node
}

fn set_var<'a>(item: &mut Node<'a>, var: Node<'a>) {
    match item {
        Node::ExprFunctionCall(n) => n.function = Some(var),
        Node::ExprArrayDimFetch(n) => n.var = Some(var),
        Node::ExprPropertyFetch(n) => n.var = Some(var),
        Node::ExprMethodCall(n) => n.var = Some(var),
        _ => unreachable!("not a dereference"),
    }
}

fn set_object_operator<'a>(item: &mut Node<'a>, op: &'a Token<'a>) {
    if let Node::ExprPropertyFetch(n) = item {
        n.object_operator_tkn = Some(op);
    }
}

fn dim_fetch<'a>(
    arena: &'a Arena,
    var: Option<Node<'a>>,
    open: &'a Token<'a>,
    dim: Option<Node<'a>>,
    close: &'a Token<'a>,
) -> Node<'a> {
    ExprArrayDimFetch {
        position: span(open.position, close.position),
        var,
        open_bracket_tkn: Some(open),
        dim,
        close_bracket_tkn: Some(close),
        ..Default::default()
    }
    .node(arena)
}

pub(super) fn plain_name<'a>(arena: &'a Arena, parts: SepList<'a>) -> Node<'a> {
    Name {
        position: span(
            first_pos(parts.items.as_ref()),
            last_pos(parts.items.as_ref()),
        ),
        parts: parts.items,
        separator_tkns: parts.seps,
        ..Default::default()
    }
    .node(arena)
}

pub(super) fn scalar_string<'a>(arena: &'a Arena, tkn: &'a Token<'a>) -> Node<'a> {
    ScalarString {
        position: span(tkn.position, tkn.position),
        value: tkn.value,
        string_tkn: Some(tkn),
        ..Default::default()
    }
    .node(arena)
}

fn encaps_part<'a>(arena: &'a Arena, tkn: &'a Token<'a>) -> Node<'a> {
    ScalarEncapsedStringPart {
        position: span(tkn.position, tkn.position),
        value: tkn.value,
        encapsed_str_tkn: Some(tkn),
        ..Default::default()
    }
    .node(arena)
}

/// Number, string or magic constant node.
pub(super) fn common_scalar<'a>(arena: &'a Arena, tkn: &'a Token<'a>) -> Node<'a> {
    let position = span(tkn.position, tkn.position);
    match tkn.id {
        TokenId::T_LNUMBER => ScalarLnumber {
            position,
            value: tkn.value,
            number_tkn: Some(tkn),
            ..Default::default()
        }
        .node(arena),
        TokenId::T_DNUMBER => ScalarDnumber {
            position,
            value: tkn.value,
            number_tkn: Some(tkn),
            ..Default::default()
        }
        .node(arena),
        TokenId::T_CONSTANT_ENCAPSED_STRING => scalar_string(arena, tkn),
        _ => ScalarMagicConstant {
            position,
            value: tkn.value,
            magic_const_tkn: Some(tkn),
            ..Default::default()
        }
        .node(arena),
    }
}
