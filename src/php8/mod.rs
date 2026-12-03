//! Hand-written PHP 8 parser reproducing the Go goyacc grammar `internal/php8/php8.y`:
//! recursive descent for statements, precedence climbing for expressions.

pub(crate) mod lexer;

mod class;
mod expr;
mod names;
mod recognizer;
mod stmt;
mod tables;

use std::collections::VecDeque;

use crate::ast::{Arena, Identifier, IntoNode, Node, Root, Vec};
use crate::parser::ParseResult;
use crate::pos_builder as pos;
use crate::token::{Token, TokenId};
use crate::version::Version;

use lexer::Lexer;

/// Parse `source` with the php8 grammar.
pub fn parse<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> ParseResult<'a> {
    let mut parser = Parser::new(arena, source, version);
    let root = parser.start();
    if !parser.syntax_error {
        let errors = std::mem::take(&mut parser.lexer.errors);
        return ParseResult { root, errors };
    }
    // Syntax errors: the goyacc automaton gives the exact messages, the order of
    // lexer and parser errors, and whether Go recovered at all.
    let outcome = recognizer::recognize(arena, source, version);
    let root = if outcome.aborted { None } else { root };
    ParseResult {
        root,
        errors: outcome.errors,
    }
}

/// Signals a syntax error unwinding to the statement list that recovers from it.
#[derive(Debug)]
pub(super) struct Unwind;

pub(super) type PResult<T> = Result<T, Unwind>;

pub(super) const EOF: TokenId = TokenId(0);

macro_rules! chars {
    ($($name:ident = $c:literal),* $(,)?) => {
        $(pub(super) const $name: TokenId = TokenId($c as i32);)*
    };
}

chars! {
    SEMI = b';', COLON = b':', COMMA = b',', DOT = b'.', LPAREN = b'(', RPAREN = b')',
    LBRACKET = b'[', RBRACKET = b']', LBRACE = b'{', RBRACE = b'}', QUESTION = b'?',
    AMP = b'&', PIPE = b'|', CARET = b'^', PLUS = b'+', MINUS = b'-', STAR = b'*',
    SLASH = b'/', PERCENT = b'%', LT = b'<', GT = b'>', EQ = b'=', BANG = b'!',
    TILDE = b'~', AT = b'@', DOLLAR = b'$', DQUOTE = b'"', BACKTICK = b'`',
}

/// Terminators of a statement list, a bit set.
pub(super) type Terms = u16;
pub(super) const TERM_EOF: Terms = 1;
pub(super) const TERM_RBRACE: Terms = 1 << 1;
pub(super) const TERM_ALT_IF: Terms = 1 << 2;
pub(super) const TERM_ENDIF: Terms = 1 << 3;
pub(super) const TERM_CASE: Terms = 1 << 4;
pub(super) const TERM_ENDWHILE: Terms = 1 << 5;
pub(super) const TERM_ENDFOR: Terms = 1 << 6;
pub(super) const TERM_ENDFOREACH: Terms = 1 << 7;
pub(super) const TERM_ENDDECLARE: Terms = 1 << 8;

pub(super) struct Parser<'a> {
    pub(super) arena: &'a Arena,
    pub(super) lexer: Lexer<'a>,
    /// Current token.
    pub(super) tok: &'a Token<'a>,
    /// Grammar symbol of the current token, after the Go `Lex` rewrites of `&` and `enum`.
    pub(super) kind: TokenId,
    /// Raw tokens lexed after the current one.
    ahead: VecDeque<&'a Token<'a>>,
    /// Number of tokens consumed so far.
    pub(super) index: u32,
    pub(super) syntax_error: bool,
    /// Go gave up: an error left no state to recover in.
    pub(super) aborted: bool,
}

impl<'a> Parser<'a> {
    fn new(arena: &'a Arena, source: &'a [u8], version: Version) -> Self {
        let mut lexer = Lexer::new(arena, source, version);
        let tok = lexer.lex();
        let mut parser = Parser {
            arena,
            lexer,
            tok,
            kind: EOF,
            ahead: VecDeque::with_capacity(4),
            index: 0,
            syntax_error: false,
            aborted: false,
        };
        parser.kind = parser.kind_of_current();
        parser
    }

    fn start(&mut self) -> Option<Node<'a>> {
        let mut stmts = Vec::new_in(self.arena);
        if self.stmt_list(&mut stmts, TERM_EOF, true, false).is_err() {
            return None;
        }
        let end = self.arena.alloc(Token {
            value: None,
            ..*self.tok
        });
        Some(
            Root {
                position: pos::node_list(Some(&stmts)),
                stmts: Some(stmts),
                end_tkn: Some(end),
                ..Default::default()
            }
            .node(self.arena),
        )
    }

    // ---- tokens ----

    #[inline]
    fn raw_ahead(&mut self, n: usize) -> &'a Token<'a> {
        while self.ahead.len() <= n {
            let tok = self.lexer.lex();
            self.ahead.push_back(tok);
        }
        self.ahead[n]
    }

    /// The Go `Lex` rewrite of a token, given the raw token after it.
    #[inline]
    fn rewrite(tok: &Token<'a>, next: impl FnOnce() -> TokenId) -> TokenId {
        let id = tok.id;
        if id == AMP {
            let next = next();
            if next != TokenId::T_VARIABLE && next != TokenId::T_ELLIPSIS {
                return TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG;
            }
        } else if id == TokenId::T_STRING
            && tok.bytes().eq_ignore_ascii_case(b"enum")
            && next() == TokenId::T_STRING
        {
            return TokenId::T_ENUM;
        }
        id
    }

    #[inline]
    fn kind_of_current(&mut self) -> TokenId {
        let id = self.tok.id;
        if id != AMP && id != TokenId::T_STRING {
            return id;
        }
        let next = self.raw_ahead(0).id;
        Self::rewrite(self.tok, || next)
    }

    /// Grammar symbol of the `n`th token after the current one.
    pub(super) fn peek(&mut self, n: usize) -> TokenId {
        let id = self.raw_ahead(n).id;
        if id != AMP && id != TokenId::T_STRING {
            return id;
        }
        let next = self.raw_ahead(n + 1).id;
        Self::rewrite(self.ahead[n], || next)
    }

    /// Consume the current token.
    #[inline]
    pub(super) fn bump(&mut self) -> &'a Token<'a> {
        let next = match self.ahead.pop_front() {
            Some(tok) => tok,
            None => self.lexer.lex(),
        };
        let tok = std::mem::replace(&mut self.tok, next);
        self.kind = self.kind_of_current();
        self.index += 1;
        tok
    }

    #[inline]
    pub(super) fn at(&self, kind: TokenId) -> bool {
        self.kind == kind
    }

    #[inline]
    pub(super) fn eat(&mut self, kind: TokenId) -> Option<&'a Token<'a>> {
        if self.kind == kind {
            Some(self.bump())
        } else {
            None
        }
    }

    #[inline]
    pub(super) fn expect(&mut self, kind: TokenId) -> PResult<&'a Token<'a>> {
        if self.kind == kind {
            Ok(self.bump())
        } else {
            self.error()
        }
    }

    #[cold]
    pub(super) fn error<T>(&mut self) -> PResult<T> {
        self.syntax_error = true;
        Err(Unwind)
    }

    // ---- statement lists ----

    fn is_term(&self, terms: Terms) -> bool {
        let bit = match self.kind {
            EOF => TERM_EOF,
            RBRACE => TERM_RBRACE | TERM_CASE,
            TokenId::T_ELSEIF | TokenId::T_ELSE => TERM_ALT_IF,
            TokenId::T_ENDIF => TERM_ALT_IF | TERM_ENDIF,
            TokenId::T_CASE | TokenId::T_DEFAULT | TokenId::T_ENDSWITCH => TERM_CASE,
            TokenId::T_ENDWHILE => TERM_ENDWHILE,
            TokenId::T_ENDFOR => TERM_ENDFOR,
            TokenId::T_ENDFOREACH => TERM_ENDFOREACH,
            TokenId::T_ENDDECLARE => TERM_ENDDECLARE,
            _ => return false,
        };
        terms & bit != 0
    }

    /// Statements until one of `terms`. A syntax error inside is recovered from the
    /// way goyacc does: the statement is dropped and tokens are discarded until one
    /// that continues the list.
    pub(super) fn stmt_list(
        &mut self,
        stmts: &mut Vec<'a, Node<'a>>,
        terms: Terms,
        top: bool,
        mut recovering: bool,
    ) -> PResult<()> {
        loop {
            if recovering {
                while !self.is_term(terms) && !is_stmt_start(self.kind, top) {
                    if self.kind == EOF {
                        self.aborted = true;
                        return Err(Unwind);
                    }
                    self.bump();
                }
                recovering = false;
            }
            if self.is_term(terms) {
                return Ok(());
            }
            let start = self.index;
            match self.statement_in_list(top) {
                Ok(stmt) => stmts.push(stmt),
                Err(Unwind) => {
                    if self.aborted {
                        return Err(Unwind);
                    }
                    if self.index == start {
                        if self.kind == EOF {
                            self.aborted = true;
                            return Err(Unwind);
                        }
                        self.bump();
                    }
                    recovering = true;
                }
            }
        }
    }

    // ---- helpers ----

    #[inline]
    pub(super) fn ident(arena: &'a Arena, tok: &'a Token<'a>) -> Node<'a> {
        Identifier {
            position: pos::token(tok),
            value: tok.value,
            identifier_tkn: Some(tok),
            ..Default::default()
        }
        .node(arena)
    }
}

/// Tokens goyacc can shift at the start of a top or inner statement.
fn is_stmt_start(kind: TokenId, top: bool) -> bool {
    match kind {
        TokenId::T_CONST | TokenId::T_USE | TokenId::T_NAMESPACE => top,
        TokenId::T_INLINE_HTML
        | TokenId::T_ECHO
        | TokenId::T_DO
        | TokenId::T_WHILE
        | TokenId::T_FOR
        | TokenId::T_FOREACH
        | TokenId::T_DECLARE
        | TokenId::T_SWITCH
        | TokenId::T_BREAK
        | TokenId::T_CONTINUE
        | TokenId::T_GOTO
        | TokenId::T_RETURN
        | TokenId::T_TRY
        | TokenId::T_GLOBAL
        | TokenId::T_UNSET
        | TokenId::T_HALT_COMPILER
        | TokenId::T_CLASS
        | TokenId::T_TRAIT
        | TokenId::T_INTERFACE
        | TokenId::T_ABSTRACT
        | TokenId::T_FINAL
        | TokenId::T_READONLY
        | TokenId::T_ENUM
        | TokenId::T_VOID_CAST
        | TokenId::T_IF
        | LBRACE
        | SEMI => true,
        _ => is_expr_start(kind),
    }
}

/// FIRST(expr) of the grammar.
pub(super) fn is_expr_start(kind: TokenId) -> bool {
    matches!(
        kind,
        TokenId::T_INCLUDE
            | TokenId::T_INCLUDE_ONCE
            | TokenId::T_EXIT
            | TokenId::T_LNUMBER
            | TokenId::T_DNUMBER
            | TokenId::T_STRING
            | TokenId::T_VARIABLE
            | TokenId::T_CONSTANT_ENCAPSED_STRING
            | TokenId::T_FUNCTION
            | TokenId::T_FN
            | TokenId::T_THROW
            | TokenId::T_ISSET
            | TokenId::T_EMPTY
            | TokenId::T_LIST
            | TokenId::T_ARRAY
            | TokenId::T_CLASS_C
            | TokenId::T_TRAIT_C
            | TokenId::T_METHOD_C
            | TokenId::T_FUNC_C
            | TokenId::T_LINE
            | TokenId::T_FILE
            | TokenId::T_START_HEREDOC
            | TokenId::T_NS_C
            | TokenId::T_DIR
            | TokenId::T_EVAL
            | TokenId::T_REQUIRE
            | TokenId::T_REQUIRE_ONCE
            | TokenId::T_NEW
            | TokenId::T_CLONE
            | TokenId::T_PRINT
            | TokenId::T_YIELD
            | TokenId::T_STATIC
            | TokenId::T_INC
            | TokenId::T_DEC
            | TokenId::T_YIELD_FROM
            | TokenId::T_INT_CAST
            | TokenId::T_DOUBLE_CAST
            | TokenId::T_STRING_CAST
            | TokenId::T_ARRAY_CAST
            | TokenId::T_OBJECT_CAST
            | TokenId::T_BOOL_CAST
            | TokenId::T_UNSET_CAST
            | TokenId::T_MATCH
            | TokenId::T_ATTRIBUTE
            | TokenId::T_NAME_RELATIVE
            | TokenId::T_NAME_QUALIFIED
            | TokenId::T_NAME_FULLY_QUALIFIED
            | DQUOTE
            | BACKTICK
            | LPAREN
            | LBRACKET
            | MINUS
            | PLUS
            | BANG
            | TILDE
            | AT
            | DOLLAR
    )
}

/// `semi_reserved`: keywords usable as identifiers, e.g. method names.
pub(super) fn is_semi_reserved(kind: TokenId) -> bool {
    is_reserved_non_modifier(kind)
        || matches!(
            kind,
            TokenId::T_STATIC
                | TokenId::T_ABSTRACT
                | TokenId::T_FINAL
                | TokenId::T_PRIVATE
                | TokenId::T_PROTECTED
                | TokenId::T_PUBLIC
                | TokenId::T_READONLY
        )
}

/// `identifier`: T_STRING or a semi-reserved keyword.
#[inline]
pub(super) fn is_identifier(kind: TokenId) -> bool {
    kind == TokenId::T_STRING || is_semi_reserved(kind)
}

pub(super) fn is_reserved_non_modifier(kind: TokenId) -> bool {
    matches!(
        kind,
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
            | TokenId::T_MATCH
            | TokenId::T_ENUM
    )
}

/// `member_modifier` tokens.
#[inline]
pub(super) fn is_member_modifier(kind: TokenId) -> bool {
    matches!(
        kind,
        TokenId::T_PUBLIC
            | TokenId::T_PROTECTED
            | TokenId::T_PRIVATE
            | TokenId::T_STATIC
            | TokenId::T_ABSTRACT
            | TokenId::T_FINAL
            | TokenId::T_READONLY
            | TokenId::T_PUBLIC_SET
            | TokenId::T_PROTECTED_SET
            | TokenId::T_PRIVATE_SET
    )
}
