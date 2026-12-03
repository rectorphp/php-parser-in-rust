//! Token handling, positions, statement-list error recovery and the helper
//! values the grammar actions pass around.

use crate::ast::{Arena, Identifier, IntoNode, Node, Vec};
use crate::errors::Error;
use crate::position::Position;
use crate::scanner::Lexer;
use crate::token::{Token, TokenId};
use crate::version::Version;

use super::recognizer::Guide;

/// Token id shown in place of a token at which the Go parser reports an error,
/// so that no rule matches it.
pub(super) const SENTINEL: TokenId = TokenId(-1);

pub(super) const EOF: TokenId = TokenId(0);
pub(super) const SEMI: TokenId = TokenId::char(b';');
pub(super) const COLON: TokenId = TokenId::char(b':');
pub(super) const COMMA: TokenId = TokenId::char(b',');
pub(super) const LPAREN: TokenId = TokenId::char(b'(');
pub(super) const RPAREN: TokenId = TokenId::char(b')');
pub(super) const LBRACKET: TokenId = TokenId::char(b'[');
pub(super) const RBRACKET: TokenId = TokenId::char(b']');
pub(super) const LBRACE: TokenId = TokenId::char(b'{');
pub(super) const RBRACE: TokenId = TokenId::char(b'}');
pub(super) const DOLLAR: TokenId = TokenId::char(b'$');
pub(super) const AMP: TokenId = TokenId::char(b'&');
pub(super) const EQUAL: TokenId = TokenId::char(b'=');
pub(super) const QUESTION: TokenId = TokenId::char(b'?');
pub(super) const PLUS: TokenId = TokenId::char(b'+');
pub(super) const MINUS: TokenId = TokenId::char(b'-');
pub(super) const DOT: TokenId = TokenId::char(b'.');
pub(super) const STAR: TokenId = TokenId::char(b'*');
pub(super) const SLASH: TokenId = TokenId::char(b'/');
pub(super) const PERCENT: TokenId = TokenId::char(b'%');
pub(super) const PIPE: TokenId = TokenId::char(b'|');
pub(super) const CARET: TokenId = TokenId::char(b'^');
pub(super) const LT: TokenId = TokenId::char(b'<');
pub(super) const GT: TokenId = TokenId::char(b'>');
pub(super) const BANG: TokenId = TokenId::char(b'!');
pub(super) const TILDE: TokenId = TokenId::char(b'~');
pub(super) const AT: TokenId = TokenId::char(b'@');
pub(super) const QUOTE: TokenId = TokenId::char(b'"');
pub(super) const BACKTICK: TokenId = TokenId::char(b'`');

/// A syntax error unwinding to the statement list that recovers from it.
#[derive(Debug)]
pub(super) struct SyntaxError;

pub(super) type PResult<T> = Result<T, SyntaxError>;

/// Go `ParserSeparatedList`: nil lists stay `None`.
#[derive(Default)]
pub(super) struct SepList<'a> {
    pub items: Option<Vec<'a, Node<'a>>>,
    pub seps: Option<Vec<'a, &'a Token<'a>>>,
}

impl<'a> SepList<'a> {
    pub fn one(arena: &'a Arena, node: Node<'a>) -> Self {
        SepList {
            items: Some(bumpalo::vec![in arena; node]),
            seps: None,
        }
    }

    pub fn push(&mut self, arena: &'a Arena, sep: &'a Token<'a>, node: Node<'a>) {
        self.seps
            .get_or_insert_with(|| Vec::new_in(arena))
            .push(sep);
        self.items
            .get_or_insert_with(|| Vec::new_in(arena))
            .push(node);
    }
}

/// Go `ArgumentList`.
#[derive(Default)]
pub(super) struct ArgList<'a> {
    pub position: Option<Position>,
    pub open: Option<&'a Token<'a>>,
    pub args: Option<Vec<'a, Node<'a>>>,
    pub seps: Option<Vec<'a, &'a Token<'a>>>,
    pub close: Option<&'a Token<'a>>,
}

/// Span from the start of `start` to the end of `end`, `-1` where absent.
#[inline]
pub(super) fn span(start: Option<Position>, end: Option<Position>) -> Option<Position> {
    let (start_line, start_pos) = start.map_or((-1, -1), |p| (p.start_line, p.start_pos));
    let (end_line, end_pos) = end.map_or((-1, -1), |p| (p.end_line, p.end_pos));
    Some(Position::new(start_line, end_line, start_pos, end_pos))
}

#[inline]
pub(super) fn pos(node: &Node<'_>) -> Option<Position> {
    node.position()
}

#[inline]
pub(super) fn first_pos(list: Option<&Vec<'_, Node<'_>>>) -> Option<Position> {
    list.and_then(|list| list.first()).and_then(Node::position)
}

#[inline]
pub(super) fn last_pos(list: Option<&Vec<'_, Node<'_>>>) -> Option<Position> {
    list.and_then(|list| list.last()).and_then(Node::position)
}

/// Identifier node holding `token`.
pub(super) fn ident<'a>(arena: &'a Arena, token: &'a Token<'a>) -> Node<'a> {
    Identifier {
        position: span(token.position, token.position),
        value: token.value,
        identifier_tkn: Some(token),
        ..Default::default()
    }
    .node(arena)
}

/// Go `strconv.Atoi` success on 64-bit platforms.
pub(super) fn atoi_ok(bytes: &[u8]) -> bool {
    let digits = match bytes.first() {
        Some(b'+' | b'-') => &bytes[1..],
        _ => bytes,
    };
    if digits.is_empty() || !digits.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let negative = bytes[0] == b'-';
    let mut value: u64 = 0;
    for &digit in digits {
        value = match value
            .checked_mul(10)
            .and_then(|v| v.checked_add(u64::from(digit - b'0')))
        {
            Some(v) => v,
            None => return false,
        };
    }
    if negative {
        value <= 1 << 63
    } else {
        value < 1 << 63
    }
}

pub(super) struct Parser<'a> {
    pub arena: &'a Arena,
    lexer: Lexer<'a>,
    /// Current lookahead token.
    pub tok: &'a Token<'a>,
    /// Id of the current token as the grammar sees it: [`SENTINEL`] at a
    /// token where the Go parser detects an error.
    pub cur: TokenId,
    /// Index of the current token in the token stream.
    idx: u32,
    guide: Option<Guide>,
    next_point: usize,
    next_discard: usize,
    /// Number of statement-list states the Go parser would have on its stack.
    pub depth: u32,
    /// Statement-list depth the error being propagated recovers at.
    target: u32,
    last_recovery: Option<u32>,
    /// Errors raised by grammar actions, with the number of lexer errors and
    /// the token index at that point.
    pub semantic: std::vec::Vec<(usize, u32, Error)>,
}

impl<'a> Parser<'a> {
    pub fn new(arena: &'a Arena, source: &'a [u8], version: Version, guide: Option<Guide>) -> Self {
        let mut lexer = Lexer::new(arena, source, version);
        let tok = lexer.lex();
        let mut parser = Parser {
            arena,
            lexer,
            cur: tok.id,
            tok,
            idx: 0,
            guide,
            next_point: 0,
            next_discard: 0,
            depth: 0,
            target: 0,
            last_recovery: None,
            semantic: std::vec::Vec::new(),
        };
        parser.mark_point();
        parser
    }

    pub fn into_lexer_errors(self) -> std::vec::Vec<Error> {
        self.lexer.errors
    }

    #[inline]
    fn mark_point(&mut self) {
        if let Some(guide) = &self.guide {
            while let Some(&(idx, _)) = guide.points.get(self.next_point) {
                if idx < self.idx {
                    self.next_point += 1;
                } else {
                    if idx == self.idx {
                        self.cur = SENTINEL;
                    }
                    break;
                }
            }
        }
    }

    /// Consume the current token.
    #[inline]
    pub fn bump(&mut self) -> &'a Token<'a> {
        let next = self.lexer.lex();
        let token = std::mem::replace(&mut self.tok, next);
        self.idx += 1;
        self.cur = self.tok.id;
        if self.guide.is_some() {
            self.mark_point();
        }
        token
    }

    /// Consume the current token if it is `id`.
    #[inline]
    pub fn eat(&mut self, id: TokenId) -> Option<&'a Token<'a>> {
        if self.cur == id {
            Some(self.bump())
        } else {
            None
        }
    }

    #[inline]
    pub fn expect(&mut self, id: TokenId) -> PResult<&'a Token<'a>> {
        if self.cur == id {
            Ok(self.bump())
        } else {
            self.error()
        }
    }

    /// Raise a syntax error at the current token.
    #[cold]
    pub fn error<T>(&mut self) -> PResult<T> {
        self.target = match &self.guide {
            Some(guide) if self.cur == SENTINEL => guide.points[self.next_point].1,
            _ => self.depth,
        };
        Err(SyntaxError)
    }

    /// Record an error raised by a grammar action.
    pub fn semantic_error(&mut self, msg: &str, pos: Option<Position>) {
        self.semantic
            .push((self.lexer.errors.len(), self.idx, Error::new(msg, pos)));
    }

    /// Recover from a syntax error in the statement list at `depth` like the
    /// Go parser: false when the error belongs to an enclosing list.
    #[cold]
    pub fn recover(&mut self, depth: u32) -> bool {
        if self.guide.is_none() || self.target < depth {
            return false;
        }
        if self.cur == SENTINEL {
            self.next_point += 1;
            self.cur = self.tok.id;
        } else if self.last_recovery == Some(self.idx) {
            // The Go parser saw no error here; skip a token to make progress.
            if self.cur == EOF {
                return false;
            }
            self.bump();
        }
        self.last_recovery = Some(self.idx);
        loop {
            let guide = self.guide.as_ref().unwrap();
            match guide.discards.get(self.next_discard) {
                Some(&idx) if idx < self.idx => self.next_discard += 1,
                Some(&idx) if idx == self.idx => {
                    self.next_discard += 1;
                    self.bump();
                }
                _ => break,
            }
        }
        true
    }
}
