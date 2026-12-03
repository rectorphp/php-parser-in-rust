//! `static_scalar`: constant expressions of defaults, constants and properties.

use crate::ast::*;
use crate::token::TokenId;

use super::expr::{Assoc, binary, binary_op, common_scalar, plain_name, scalar_string};
use super::parser::*;
use super::stmt::{name_fully_qualified, name_relative};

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

impl<'a> Parser<'a> {
    #[inline]
    pub fn static_scalar(&mut self) -> PResult<Node<'a>> {
        self.static_bp(0)
    }

    fn static_bp(&mut self, min: u8) -> PResult<Node<'a>> {
        let mut lhs = self.static_unary()?;
        loop {
            if self.cur == LBRACKET {
                let open = self.bump();
                let dim = self.static_bp(0)?;
                let close = self.expect(RBRACKET)?;
                lhs = ExprArrayDimFetch {
                    position: span(pos(&lhs), close.position),
                    var: Some(lhs),
                    open_bracket_tkn: Some(open),
                    dim: Some(dim),
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena);
                continue;
            }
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
                        let if_false = self.static_bp(10)?;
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
                        let if_true = self.static_bp(0)?;
                        let colon = self.expect(COLON)?;
                        let if_false = self.static_bp(10)?;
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
                Assoc::InstanceOf => return Ok(lhs),
                Assoc::Left => {
                    let op = self.bump();
                    let right = self.static_bp(prec + 1)?;
                    lhs = binary(self.arena, lhs, op, right);
                }
                Assoc::Right => {
                    let op = self.bump();
                    let right = self.static_bp(prec)?;
                    lhs = binary(self.arena, lhs, op, right);
                }
                Assoc::Chain => {
                    let op = self.bump();
                    let right = self.static_bp(prec + 1)?;
                    lhs = binary(self.arena, lhs, op, right);
                    if binary_op(self.cur).is_some_and(|(p, _)| p == prec) {
                        return self.error();
                    }
                }
            }
        }
    }

    fn static_unary(&mut self) -> PResult<Node<'a>> {
        match self.cur {
            BANG => {
                let tkn = self.bump();
                let expr = self.static_bp(20)?;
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
                let expr = self.static_bp(22)?;
                Ok(prefix!(self.arena, ExprBitwiseNot, tilda_tkn, tkn, expr))
            }
            // Unlike in expressions, these take the precedence of '+'.
            PLUS => {
                let tkn = self.bump();
                let expr = self.static_bp(19)?;
                Ok(prefix!(self.arena, ExprUnaryPlus, plus_tkn, tkn, expr))
            }
            MINUS => {
                let tkn = self.bump();
                let expr = self.static_bp(19)?;
                Ok(prefix!(self.arena, ExprUnaryMinus, minus_tkn, tkn, expr))
            }
            LPAREN => {
                let open = self.bump();
                let expr = self.static_bp(0)?;
                let close = self.expect(RPAREN)?;
                Ok(ExprBrackets {
                    position: span(open.position, close.position),
                    open_parenthesis_tkn: Some(open),
                    expr: Some(expr),
                    close_parenthesis_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            TokenId::T_CONSTANT_ENCAPSED_STRING => Ok(scalar_string(self.arena, self.bump())),
            TokenId::T_LNUMBER
            | TokenId::T_DNUMBER
            | TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_DIR
            | TokenId::T_TRAIT_C
            | TokenId::T_METHOD_C
            | TokenId::T_FUNC_C
            | TokenId::T_NS_C
            | TokenId::T_CLASS_C => Ok(common_scalar(self.arena, self.bump())),
            TokenId::T_START_HEREDOC => self.heredoc(false),
            TokenId::T_STRING => {
                let first = self.bump();
                let name = self.namespace_name(first)?;
                let name = plain_name(self.arena, name);
                self.static_name(name)
            }
            TokenId::T_NAMESPACE => {
                let ns = self.bump();
                let sep = self.expect(TokenId::T_NS_SEPARATOR)?;
                let first = self.expect(TokenId::T_STRING)?;
                let name = self.namespace_name(first)?;
                let name = name_relative(self.arena, ns, sep, name);
                self.static_name(name)
            }
            TokenId::T_NS_SEPARATOR => {
                let sep = self.bump();
                let first = self.expect(TokenId::T_STRING)?;
                let name = self.namespace_name(first)?;
                let name = name_fully_qualified(self.arena, sep, name);
                self.static_name(name)
            }
            TokenId::T_STATIC => {
                let class = ident(self.arena, self.bump());
                if self.cur != TokenId::T_PAAMAYIM_NEKUDOTAYIM {
                    return self.error();
                }
                self.static_class_constant(class)
            }
            TokenId::T_ARRAY => {
                let array = self.bump();
                let open = self.expect(LPAREN)?;
                let items = self.static_array_pair_list(RPAREN)?;
                let close = self.expect(RPAREN)?;
                Ok(ExprArray {
                    position: span(array.position, close.position),
                    array_tkn: Some(array),
                    open_bracket_tkn: Some(open),
                    items: items.items,
                    separator_tkns: items.seps,
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            LBRACKET => {
                let open = self.bump();
                let items = self.static_array_pair_list(RBRACKET)?;
                let close = self.expect(RBRACKET)?;
                Ok(ExprArray {
                    position: span(open.position, close.position),
                    open_bracket_tkn: Some(open),
                    items: items.items,
                    separator_tkns: items.seps,
                    close_bracket_tkn: Some(close),
                    ..Default::default()
                }
                .node(self.arena))
            }
            _ => self.error(),
        }
    }

    /// A constant, or a class constant when `::` follows the name.
    fn static_name(&mut self, name: Node<'a>) -> PResult<Node<'a>> {
        if self.cur == TokenId::T_PAAMAYIM_NEKUDOTAYIM {
            return self.static_class_constant(name);
        }
        Ok(ExprConstFetch {
            position: pos(&name),
            r#const: Some(name),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn static_class_constant(&mut self, class: Node<'a>) -> PResult<Node<'a>> {
        let double_colon = self.bump();
        let name = match self.cur {
            TokenId::T_STRING | TokenId::T_CLASS => self.bump(),
            _ => return self.error(),
        };
        Ok(ExprClassConstFetch {
            position: span(pos(&class), name.position),
            class: Some(class),
            double_colon_tkn: Some(double_colon),
            r#const: Some(ident(self.arena, name)),
            ..Default::default()
        }
        .node(self.arena))
    }

    fn static_array_pair_list(&mut self, end: TokenId) -> PResult<SepList<'a>> {
        if self.cur == end {
            return Ok(SepList::default());
        }
        let mut list = SepList::one(self.arena, self.static_array_pair()?);
        while let Some(comma) = self.eat(COMMA) {
            if self.cur == end {
                list.push(self.arena, comma, ExprArrayItem::default().node(self.arena));
                break;
            }
            let pair = self.static_array_pair()?;
            list.push(self.arena, comma, pair);
        }
        Ok(list)
    }

    fn static_array_pair(&mut self) -> PResult<Node<'a>> {
        let first = self.static_bp(0)?;
        let Some(arrow) = self.eat(TokenId::T_DOUBLE_ARROW) else {
            return Ok(ExprArrayItem {
                position: span(pos(&first), pos(&first)),
                val: Some(first),
                ..Default::default()
            }
            .node(self.arena));
        };
        let val = self.static_bp(0)?;
        Ok(ExprArrayItem {
            position: span(pos(&first), pos(&val)),
            key: Some(first),
            double_arrow_tkn: Some(arrow),
            val: Some(val),
            ..Default::default()
        }
        .node(self.arena))
    }
}
