//! The goyacc automaton of the Go php8 grammar without semantic actions. It only
//! runs on input with syntax errors, to report them exactly like Go: verbose
//! messages, positions, interleaving with lexer errors, and aborted parses.

use crate::ast::Arena;
use crate::errors::Error;
use crate::position::Position;
use crate::token::{Token, TokenId};
use crate::version::Version;

use super::lexer::Lexer;
use super::tables::{ACT, CHK, DEF, EXCA, LAST, PACT, PGO, PRIVATE, R1, R2, TOK1, TOK2, TOKNAMES};

const FLAG: i32 = -1000;
const EOF_CODE: i32 = 1;
const ERR_CODE: i32 = 2;

pub(super) struct Outcome {
    pub(super) errors: Vec<Error>,
    pub(super) aborted: bool,
}

/// Port of the Go `Parser.Lex` wrapper around the lexer.
struct Input<'a> {
    lexer: Lexer<'a>,
    peeked: Option<&'a Token<'a>>,
    current: Option<Position>,
    errors: Vec<Error>,
}

impl<'a> Input<'a> {
    fn lex_raw(&mut self) -> &'a Token<'a> {
        let tok = self.lexer.lex();
        self.errors.append(&mut self.lexer.errors);
        tok
    }

    fn peek_id(&mut self) -> TokenId {
        if self.peeked.is_none() {
            self.peeked = Some(self.lex_raw());
        }
        self.peeked.as_ref().map_or(TokenId(0), |tok| tok.id)
    }

    fn lex(&mut self) -> i32 {
        let tok = match self.peeked.take() {
            Some(tok) => tok,
            None => self.lex_raw(),
        };
        self.current = tok.position;
        if tok.id == TokenId(b'&' as i32) {
            let next = self.peek_id();
            if next != TokenId::T_VARIABLE && next != TokenId::T_ELLIPSIS {
                return TokenId::T_AMPERSAND_NOT_FOLLOWED_BY_VAR_OR_VARARG.0;
            }
        }
        if tok.id == TokenId::T_STRING
            && tok.bytes().eq_ignore_ascii_case(b"enum")
            && self.peek_id() == TokenId::T_STRING
        {
            return TokenId::T_ENUM.0;
        }
        tok.id.0
    }
}

/// goyacc `yylex1`: external token id to internal symbol number.
fn symbol(char: i32) -> i32 {
    let token = if char <= 0 {
        TOK1[0] as i32
    } else if (char as usize) < TOK1.len() {
        TOK1[char as usize] as i32
    } else if char >= PRIVATE && ((char - PRIVATE) as usize) < TOK2.len() {
        TOK2[(char - PRIVATE) as usize] as i32
    } else {
        0
    };
    if token == 0 { TOK2[1] as i32 } else { token }
}

fn tokname(c: i32) -> String {
    if c >= 1 && ((c - 1) as usize) < TOKNAMES.len() && !TOKNAMES[(c - 1) as usize].is_empty() {
        return TOKNAMES[(c - 1) as usize].to_string();
    }
    format!("tok-{c}")
}

#[inline]
fn act(i: i32) -> i32 {
    ACT[i as usize] as i32
}

/// Index of the exception table entries of `state`.
fn exca_start(state: i32) -> usize {
    let mut i = 0;
    while !(EXCA[i] == -1 && EXCA[i + 1] as i32 == state) {
        i += 2;
    }
    i + 2
}

/// goyacc `yyErrorMessage` with `yyErrorVerbose`.
fn error_message(state: i32, look_ahead: i32) -> String {
    const TOKSTART: i32 = 4;
    let mut res = format!("syntax error: unexpected {}", tokname(look_ahead));
    let mut expected = Vec::with_capacity(4);
    let base = PACT[state as usize] as i32;
    let mut tok = TOKSTART;
    while ((tok - 1) as usize) < TOKNAMES.len() {
        let n = base + tok;
        if (0..LAST).contains(&n) && CHK[act(n) as usize] as i32 == tok {
            if expected.len() == 4 {
                return res;
            }
            expected.push(tok);
        }
        tok += 1;
    }
    if DEF[state as usize] == -2 {
        let mut i = exca_start(state);
        while EXCA[i] >= 0 {
            let tok = EXCA[i] as i32;
            if tok >= TOKSTART && EXCA[i + 1] != 0 {
                if expected.len() == 4 {
                    return res;
                }
                expected.push(tok);
            }
            i += 2;
        }
        if EXCA[i + 1] != 0 {
            return res;
        }
    }
    for (i, tok) in expected.iter().enumerate() {
        res.push_str(if i == 0 { ", expecting " } else { " or " });
        res.push_str(&tokname(*tok));
    }
    res
}

/// Run the goyacc driver over `source`.
pub(super) fn recognize<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> Outcome {
    let mut input = Input {
        lexer: Lexer::new(arena, source, version),
        peeked: None,
        current: None,
        errors: Vec::new(),
    };
    let mut stack: Vec<i32> = Vec::with_capacity(64);
    let mut state = 0;
    let mut char = -1;
    let mut token = -1;
    let mut errflag = 0;

    let aborted = 'parse: loop {
        // yystack
        stack.push(state);
        // yynewstate
        loop {
            let mut n = PACT[state as usize] as i32;
            if n > FLAG {
                if char < 0 {
                    char = input.lex();
                    token = symbol(char);
                }
                n += token;
                if (0..LAST).contains(&n) {
                    let next = act(n);
                    if CHK[next as usize] as i32 == token {
                        char = -1;
                        token = -1;
                        state = next;
                        if errflag > 0 {
                            errflag -= 1;
                        }
                        continue 'parse;
                    }
                }
            }
            // yydefault
            let mut n = DEF[state as usize] as i32;
            if n == -2 {
                if char < 0 {
                    char = input.lex();
                    token = symbol(char);
                }
                let mut i = exca_start(state);
                loop {
                    let t = EXCA[i] as i32;
                    if t < 0 || t == token {
                        break;
                    }
                    i += 2;
                }
                n = EXCA[i + 1] as i32;
                if n < 0 {
                    break 'parse false;
                }
            }
            if n == 0 {
                if errflag == 3 {
                    if token == EOF_CODE {
                        break 'parse true;
                    }
                    char = -1;
                    token = -1;
                    continue;
                }
                if errflag == 0 {
                    let msg = error_message(state, token);
                    input.errors.push(Error::new(msg, input.current));
                }
                errflag = 3;
                while let Some(&top) = stack.last() {
                    let n = PACT[top as usize] as i32 + ERR_CODE;
                    if (0..LAST).contains(&n) {
                        let next = act(n);
                        if CHK[next as usize] as i32 == ERR_CODE {
                            state = next;
                            continue 'parse;
                        }
                    }
                    stack.pop();
                }
                break 'parse true;
            }
            // reduce by production n
            let len = R2[n as usize] as usize;
            stack.truncate(stack.len() - len);
            let lhs = R1[n as usize] as i32;
            let goto = PGO[lhs as usize] as i32;
            let top = *stack.last().unwrap_or(&0);
            let j = goto + top + 1;
            state = if j >= LAST {
                act(goto)
            } else {
                let s = act(j);
                if CHK[s as usize] as i32 != -lhs {
                    act(goto)
                } else {
                    s
                }
            };
            continue 'parse;
        }
    };

    Outcome {
        errors: input.errors,
        aborted,
    }
}
