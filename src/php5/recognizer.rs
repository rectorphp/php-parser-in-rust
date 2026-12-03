//! Port of the goyacc driver of the Go php5 parser without semantic values.
//! It runs only for input with syntax errors: it yields the Go error messages
//! and where the Go parser detects errors, recovers and discards tokens, which
//! the recursive descent parser then follows.

use crate::ast::Arena;
use crate::errors::Error;
use crate::position::Position;
use crate::scanner::Lexer;
use crate::version::Version;

use super::tables::*;

const TOKSTART: i32 = 4;

/// What the Go parser does with erroneous input.
pub(super) struct Guide {
    /// Token index of each error and the number of statement-list states left
    /// on the stack after recovery.
    pub points: Vec<(u32, u32)>,
    /// Token indexes discarded during recovery.
    pub discards: Vec<u32>,
    /// Lexer and syntax errors with the token index they were reported at.
    pub errors: Vec<(u32, Error)>,
    /// The parser gave up: Go returns no root node.
    pub aborted: bool,
}

fn token_number(id: i32) -> i32 {
    let token = if id <= 0 {
        TOK1[0]
    } else if (id as usize) < TOK1.len() {
        TOK1[id as usize]
    } else if id >= PRIVATE && ((id - PRIVATE) as usize) < TOK2.len() {
        TOK2[(id - PRIVATE) as usize]
    } else {
        0
    };
    i32::from(if token == 0 { TOK2[1] } else { token })
}

fn tokname(c: i32) -> String {
    if c >= 1 && ((c - 1) as usize) < TOKNAMES.len() && !TOKNAMES[(c - 1) as usize].is_empty() {
        return TOKNAMES[(c - 1) as usize].to_string();
    }
    format!("tok-{c}")
}

#[inline]
fn act(n: i32) -> i32 {
    i32::from(ACT[n as usize])
}

fn exca_row(state: i32) -> usize {
    let mut i = 0;
    while !(EXCA[i] == -1 && i32::from(EXCA[i + 1]) == state) {
        i += 2;
    }
    i
}

fn error_message(state: i32, look_ahead: i32) -> String {
    let mut res = format!("syntax error: unexpected {}", tokname(look_ahead));
    let mut expected = Vec::with_capacity(4);
    let base = i32::from(PACT[state as usize]);
    let mut tok = TOKSTART;
    while ((tok - 1) as usize) < TOKNAMES.len() {
        let n = base + tok;
        if (0..LAST).contains(&n) && i32::from(CHK[act(n) as usize]) == tok {
            if expected.len() == 4 {
                return res;
            }
            expected.push(tok);
        }
        tok += 1;
    }
    if DEF[state as usize] == -2 {
        let mut i = exca_row(state) + 2;
        while EXCA[i] >= 0 {
            let tok = i32::from(EXCA[i]);
            if tok < TOKSTART || EXCA[i + 1] == 0 {
                i += 2;
                continue;
            }
            if expected.len() == 4 {
                return res;
            }
            expected.push(tok);
            i += 2;
        }
        if EXCA[i + 1] != 0 {
            return res;
        }
    }
    for (i, tok) in expected.into_iter().enumerate() {
        res.push_str(if i == 0 { ", expecting " } else { " or " });
        res.push_str(&tokname(tok));
    }
    res
}

fn error_shift(state: i32) -> Option<i32> {
    let n = i32::from(PACT[state as usize]) + ERR_CODE;
    if (0..LAST).contains(&n) {
        let next = act(n);
        if i32::from(CHK[next as usize]) == ERR_CODE {
            return Some(next);
        }
    }
    None
}

pub(super) fn recognize<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> Guide {
    let mut guide = Guide {
        points: Vec::new(),
        discards: Vec::new(),
        errors: Vec::new(),
        aborted: false,
    };
    let mut lexer = Lexer::new(arena, source, version);
    let mut lexed: u32 = 0;
    let mut last_pos: Option<Position> = None;
    let mut stack: Vec<i32> = Vec::with_capacity(64);
    let mut state: i32 = 0;
    let mut token: i32 = -1;
    let mut errflag = 0;

    'stack: loop {
        stack.push(state);
        'newstate: loop {
            let mut n = i32::from(PACT[state as usize]);
            'default: {
                if n <= FLAG {
                    break 'default;
                }
                if token < 0 {
                    let t = lexer.lex();
                    last_pos = t.position;
                    token = token_number(t.id.0);
                    for e in lexer.errors.drain(..) {
                        guide.errors.push((lexed, e));
                    }
                    lexed += 1;
                }
                n += token;
                if !(0..LAST).contains(&n) {
                    break 'default;
                }
                let next = act(n);
                if i32::from(CHK[next as usize]) == token {
                    token = -1;
                    state = next;
                    if errflag > 0 {
                        errflag -= 1;
                    }
                    continue 'stack;
                }
            }

            n = i32::from(DEF[state as usize]);
            if n == -2 {
                if token < 0 {
                    let t = lexer.lex();
                    last_pos = t.position;
                    token = token_number(t.id.0);
                    for e in lexer.errors.drain(..) {
                        guide.errors.push((lexed, e));
                    }
                    lexed += 1;
                }
                let mut xi = exca_row(state) + 2;
                loop {
                    let x = i32::from(EXCA[xi]);
                    if x < 0 || x == token {
                        break;
                    }
                    xi += 2;
                }
                n = i32::from(EXCA[xi + 1]);
                if n < 0 {
                    return guide;
                }
            }

            if n == 0 {
                let index = if token < 0 { lexed } else { lexed - 1 };
                match errflag {
                    3 => {
                        if token == EOF_CODE {
                            guide.aborted = true;
                            return guide;
                        }
                        guide.discards.push(index);
                        token = -1;
                        continue 'newstate;
                    }
                    _ => {
                        if errflag == 0 {
                            guide
                                .errors
                                .push((index, Error::new(error_message(state, token), last_pos)));
                        }
                        errflag = 3;
                        while let Some(&top) = stack.last() {
                            if let Some(next) = error_shift(top) {
                                let depth =
                                    stack.iter().filter(|&&s| error_shift(s).is_some()).count();
                                guide.points.push((index, depth as u32));
                                state = next;
                                continue 'stack;
                            }
                            stack.pop();
                        }
                        guide.aborted = true;
                        return guide;
                    }
                }
            }

            // reduce by production n
            stack.truncate(stack.len() - R2[n as usize] as usize);
            let lhs = i32::from(R1[n as usize]);
            let g = i32::from(PGO[lhs as usize]);
            let j = g + stack.last().copied().unwrap_or(0) + 1;
            state = if j >= LAST {
                act(g)
            } else {
                let s = act(j);
                if i32::from(CHK[s as usize]) != -lhs {
                    act(g)
                } else {
                    s
                }
            };
            continue 'stack;
        }
    }
}
