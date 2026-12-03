//! Port of the goyacc driver and the php7 grammar actions. It reproduces the
//! Go parser exactly, error recovery included, and runs when the hand-written
//! parser meets a syntax error.

use std::mem::take;

use super::build::*;
use super::tables::*;
use crate::ast::*;
use crate::errors::Error;
use crate::parser::ParseResult;
use crate::position::Position;
use crate::scanner::Lexer;
use crate::token::Token;
use crate::version::Version;

const FLAG: i32 = -32768;
const EOF_CODE: i32 = 1;
const ERR_CODE: i32 = 2;

/// Semantic value of a stack slot: the Go `yySymType` field in use.
#[derive(Default)]
enum V<'a> {
    #[default]
    E,
    T(Option<Token<'a>>),
    N(Option<Node<'a>>),
    L(Option<Vec<'a, Node<'a>>>),
    Sep(SepList<'a>),
    Args(ArgList<'a>),
    Br(Brackets<'a>),
    Adapt(Adaptations<'a>),
    Ret(ReturnType<'a>),
    Ref(MethodRef<'a>),
}

impl<'a> V<'a> {
    fn tok(&mut self) -> Token<'a> {
        match take(self) {
            V::T(Some(t)) => t,
            _ => unreachable!("token expected"),
        }
    }

    fn otok(&mut self) -> Option<Token<'a>> {
        match take(self) {
            V::T(t) => t,
            _ => unreachable!("token expected"),
        }
    }

    fn node(&mut self) -> Option<Node<'a>> {
        match take(self) {
            V::N(n) => n,
            _ => unreachable!("node expected"),
        }
    }

    fn list(&mut self) -> Option<Vec<'a, Node<'a>>> {
        match take(self) {
            V::L(l) => l,
            _ => unreachable!("list expected"),
        }
    }

    fn sep(&mut self) -> SepList<'a> {
        match take(self) {
            V::Sep(s) => s,
            _ => unreachable!("separated list expected"),
        }
    }

    fn args(&mut self) -> ArgList<'a> {
        match take(self) {
            V::Args(a) => a,
            _ => unreachable!("argument list expected"),
        }
    }

    fn ret(&mut self) -> ReturnType<'a> {
        match take(self) {
            V::Ret(r) => r,
            _ => unreachable!("return type expected"),
        }
    }

    fn mref(&mut self) -> MethodRef<'a> {
        match take(self) {
            V::Ref(r) => r,
            _ => unreachable!("method reference expected"),
        }
    }

    fn member(&mut self) -> Member<'a> {
        match take(self) {
            V::N(n) => Member::Node(n),
            V::Br(b) => Member::Brackets(b),
            _ => unreachable!("member expected"),
        }
    }
}

#[inline]
fn nd<'a>(arena: &'a Arena, node: impl IntoNode<'a>) -> V<'a> {
    V::N(Some(node.node(arena)))
}

fn tokname(c: i32) -> String {
    if c >= 1 && ((c - 1) as usize) < TOKNAMES.len() && !TOKNAMES[(c - 1) as usize].is_empty() {
        return TOKNAMES[(c - 1) as usize].to_string();
    }
    format!("tok-{c}")
}

/// Go `yyErrorMessage` with `yyErrorVerbose`.
pub(super) fn error_message(state: i32, look: i32) -> String {
    const TOKSTART: i32 = 4;
    let mut res = format!("syntax error: unexpected {}", tokname(look));
    let mut expected: std::vec::Vec<i32> = std::vec::Vec::with_capacity(4);
    let base = PACT[state as usize] as i32;
    let mut tok = TOKSTART;
    while ((tok - 1) as usize) < TOKNAMES.len() {
        let n = base + tok;
        if (0..LAST).contains(&n) && CHK[ACT[n as usize] as usize] as i32 == tok {
            if expected.len() == 4 {
                return res;
            }
            expected.push(tok);
        }
        tok += 1;
    }
    if DEF[state as usize] == -2 {
        let mut i = 0;
        while EXCA[i] != -1 || EXCA[i + 1] as i32 != state {
            i += 2;
        }
        i += 2;
        while EXCA[i] >= 0 {
            let tok = EXCA[i] as i32;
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
    for (i, tok) in expected.iter().enumerate() {
        res.push_str(if i == 0 { ", expecting " } else { " or " });
        res.push_str(&tokname(*tok));
    }
    res
}

/// Go `yylex1`: lexer token id to the internal yacc token number.
#[inline]
pub(super) fn internal_token(char: i32) -> i32 {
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

struct Lalr<'a> {
    arena: &'a Arena,
    lexer: Lexer<'a>,
    errors: std::vec::Vec<Error>,
    root: Option<Node<'a>>,
    /// Position of the Go `currentToken`, the last token lexed.
    current: Option<Position>,
}

/// Parse `source` with the table-driven parser.
pub(super) fn parse<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> ParseResult<'a> {
    let mut parser = Lalr {
        arena,
        lexer: Lexer::new(arena, source, version),
        errors: std::vec::Vec::new(),
        root: None,
        current: None,
    };
    parser.run();
    ParseResult {
        root: parser.root,
        errors: parser.errors,
    }
}

impl<'a> Lalr<'a> {
    fn lex(&mut self) -> (Token<'a>, i32) {
        let token = self.lexer.lex();
        if !self.lexer.errors.is_empty() {
            self.errors.append(&mut self.lexer.errors);
        }
        self.current = token.position;
        let id = internal_token(token.id.0);
        (token, id)
    }

    fn run(&mut self) {
        let mut states: std::vec::Vec<i32> = std::vec::Vec::with_capacity(64);
        let mut vals: std::vec::Vec<V<'a>> = std::vec::Vec::with_capacity(64);
        let mut state: i32 = 0;
        let mut val = V::E;
        let mut look: Option<Token<'a>> = None;
        let mut tok: i32 = -1;
        let mut errflag = 0;

        'stack: loop {
            states.push(state);
            vals.push(take(&mut val));

            'newstate: loop {
                let mut n = PACT[state as usize] as i32;
                if n > FLAG {
                    if tok < 0 {
                        let (t, id) = self.lex();
                        look = Some(t);
                        tok = id;
                    }
                    n += tok;
                    if (0..LAST).contains(&n) {
                        let s = ACT[n as usize] as i32;
                        if CHK[s as usize] as i32 == tok {
                            val = V::T(look.take());
                            tok = -1;
                            state = s;
                            if errflag > 0 {
                                errflag -= 1;
                            }
                            continue 'stack;
                        }
                    }
                }

                let mut rule = DEF[state as usize] as i32;
                if rule == -2 {
                    if tok < 0 {
                        let (t, id) = self.lex();
                        look = Some(t);
                        tok = id;
                    }
                    let mut xi = 0;
                    while !(EXCA[xi] == -1 && EXCA[xi + 1] as i32 == state) {
                        xi += 2;
                    }
                    xi += 2;
                    loop {
                        let t = EXCA[xi] as i32;
                        if t < 0 || t == tok {
                            break;
                        }
                        xi += 2;
                    }
                    rule = EXCA[xi + 1] as i32;
                    if rule < 0 {
                        return;
                    }
                }

                if rule == 0 {
                    if errflag == 3 {
                        if tok == EOF_CODE {
                            return;
                        }
                        look = None;
                        tok = -1;
                        continue 'newstate;
                    }
                    if errflag == 0 {
                        self.errors
                            .push(Error::new(error_message(state, tok), self.current));
                    }
                    errflag = 3;
                    while let Some(&top) = states.last() {
                        let n = PACT[top as usize] as i32 + ERR_CODE;
                        if (0..LAST).contains(&n) {
                            let s = ACT[n as usize] as i32;
                            if CHK[s as usize] as i32 == ERR_CODE {
                                state = s;
                                val = V::E;
                                continue 'stack;
                            }
                        }
                        states.pop();
                        vals.pop();
                    }
                    return;
                }

                let len = R2[rule as usize] as usize;
                let base = vals.len() - len;
                val = self.act(rule, &mut vals[base..], &look);
                vals.truncate(base);
                states.truncate(base);
                let lhs = R1[rule as usize] as i32;
                let g = PGO[lhs as usize] as i32;
                let j = g + states[base - 1] + 1;
                state = if j >= LAST {
                    ACT[g as usize] as i32
                } else {
                    let s = ACT[j as usize] as i32;
                    if CHK[s as usize] as i32 != -lhs {
                        ACT[g as usize] as i32
                    } else {
                        s
                    }
                };
                continue 'stack;
            }
        }
    }

    /// Semantic action of `rule` over its right-hand side values `a`.
    fn act(&mut self, rule: i32, a: &mut [V<'a>], look: &Option<Token<'a>>) -> V<'a> {
        let arena = self.arena;
        macro_rules! t {
            ($i:literal) => {
                a[$i - 1].tok()
            };
        }
        macro_rules! ot {
            ($i:literal) => {
                a[$i - 1].otok()
            };
        }
        macro_rules! n {
            ($i:literal) => {
                a[$i - 1].node()
            };
        }
        macro_rules! l {
            ($i:literal) => {
                a[$i - 1].list()
            };
        }
        macro_rules! s {
            ($i:literal) => {
                a[$i - 1].sep()
            };
        }
        macro_rules! typed {
            ($v:expr, $ty:ident) => {
                match $v {
                    Some(Node::$ty(n)) => n,
                    _ => unreachable!(concat!(stringify!($ty), " expected")),
                }
            };
        }

        match rule {
            1 => {
                let stmts = l!(1);
                let mut end = look.unwrap_or_default();
                end.value = None;
                self.root = Some(
                    Root {
                        position: list(&stmts),
                        stmts,
                        end_tkn: Some(end),
                        ..Default::default()
                    }
                    .node(arena),
                );
                V::E
            }
            79 | 123 => {
                let mut list = l!(1);
                if let Some(stmt) = n!(2) {
                    push_node(arena, &mut list, stmt);
                }
                V::L(list)
            }
            80 | 124 | 156 | 243 | 395 => V::L(Some(Vec::new_in(arena))),
            81 => V::Sep(SepList::one(arena, name_part(arena, t!(1)))),
            82 => {
                let mut parts = s!(1);
                let sep = t!(2);
                parts.push(arena, sep, name_part(arena, t!(3)));
                V::Sep(parts)
            }
            83 => V::N(Some(name(arena, s!(1)))),
            84 => {
                let (ns, sep, parts) = (t!(1), t!(2), s!(3));
                nd(
                    arena,
                    NameRelative {
                        position: tok_list(&ns, &parts.items),
                        ns_tkn: Some(ns),
                        ns_separator_tkn: Some(sep),
                        parts: parts.items,
                        separator_tkns: parts.seps,
                        ..Default::default()
                    },
                )
            }
            85 => {
                let (sep, parts) = (t!(1), s!(2));
                nd(
                    arena,
                    NameFullyQualified {
                        position: tok_list(&sep, &parts.items),
                        ns_separator_tkn: Some(sep),
                        parts: parts.items,
                        separator_tkns: parts.seps,
                        ..Default::default()
                    },
                )
            }
            86 | 125 | 160 | 178 | 180 | 182 | 219 | 393 | 398 | 424 => V::N(None),
            92 | 131 => {
                let (h, o, c, s) = (t!(1), t!(2), t!(3), t!(4));
                nd(
                    arena,
                    StmtHaltCompiler {
                        position: toks(&h, &s),
                        halt_compiler_tkn: Some(h),
                        open_parenthesis_tkn: Some(o),
                        close_parenthesis_tkn: Some(c),
                        semi_colon_tkn: Some(s),
                        ..Default::default()
                    },
                )
            }
            93 => {
                let (ns, parts, semi) = (t!(1), s!(2), t!(3));
                nd(
                    arena,
                    StmtNamespace {
                        position: toks(&ns, &semi),
                        ns_tkn: Some(ns),
                        name: Some(name(arena, parts)),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            94 => {
                let (ns, parts, open, stmts, close) = (t!(1), s!(2), t!(3), l!(4), t!(5));
                nd(
                    arena,
                    StmtNamespace {
                        position: toks(&ns, &close),
                        ns_tkn: Some(ns),
                        name: Some(name(arena, parts)),
                        open_curly_bracket_tkn: Some(open),
                        stmts,
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    },
                )
            }
            95 => {
                let (ns, open, stmts, close) = (t!(1), t!(2), l!(3), t!(4));
                nd(
                    arena,
                    StmtNamespace {
                        position: toks(&ns, &close),
                        ns_tkn: Some(ns),
                        open_curly_bracket_tkn: Some(open),
                        stmts,
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    },
                )
            }
            96 => {
                let (u, g, semi) = (t!(1), typed!(n!(2), StmtGroupUseList), t!(3));
                g.position = toks(&u, &semi);
                g.use_tkn = Some(u);
                g.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtGroupUseList(g)))
            }
            97 => {
                let (u, ty, g, semi) = (t!(1), n!(2), typed!(n!(3), StmtGroupUseList), t!(4));
                g.position = toks(&u, &semi);
                g.use_tkn = Some(u);
                g.r#type = ty;
                g.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtGroupUseList(g)))
            }
            98 => {
                let (u, uses, semi) = (t!(1), s!(2), t!(3));
                nd(
                    arena,
                    StmtUseList {
                        position: toks(&u, &semi),
                        use_tkn: Some(u),
                        uses: uses.items,
                        separator_tkns: uses.seps,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            99 => {
                let (u, ty, uses, semi) = (t!(1), n!(2), s!(3), t!(4));
                nd(
                    arena,
                    StmtUseList {
                        position: toks(&u, &semi),
                        use_tkn: Some(u),
                        r#type: ty,
                        uses: uses.items,
                        separator_tkns: uses.seps,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            100 => {
                let (c, consts, semi) = (t!(1), s!(2), t!(3));
                nd(
                    arena,
                    StmtConstList {
                        position: toks(&c, &semi),
                        const_tkn: Some(c),
                        consts: consts.items,
                        separator_tkns: consts.seps,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            101 | 102 | 174 | 175 | 223 | 224 | 273..=278 | 389 | 453 | 456 => {
                V::N(Some(ident(arena, t!(1))))
            }
            103 | 105 => {
                let (prefix, sep, open, mut uses, comma, close) =
                    (s!(1), t!(2), t!(3), s!(4), ot!(5), t!(6));
                if let Some(comma) = comma {
                    push_tok(arena, &mut uses.seps, comma);
                }
                nd(
                    arena,
                    StmtGroupUseList {
                        position: list_tok(&prefix.items, &close),
                        prefix: Some(name(arena, prefix)),
                        ns_separator_tkn: Some(sep),
                        open_curly_bracket_tkn: Some(open),
                        uses: uses.items,
                        separator_tkns: uses.seps,
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    },
                )
            }
            104 | 106 => {
                let (lead, prefix, sep, open, mut uses, comma, close) =
                    (t!(1), s!(2), t!(3), t!(4), s!(5), ot!(6), t!(7));
                if let Some(comma) = comma {
                    push_tok(arena, &mut uses.seps, comma);
                }
                nd(
                    arena,
                    StmtGroupUseList {
                        position: toks(&lead, &close),
                        leading_ns_separator_tkn: Some(lead),
                        prefix: Some(name(arena, prefix)),
                        ns_separator_tkn: Some(sep),
                        open_curly_bracket_tkn: Some(open),
                        uses: uses.items,
                        separator_tkns: uses.seps,
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    },
                )
            }
            107 | 166 | 168 | 377 => V::T(None),
            109 | 111 | 113 | 121 | 216 | 249 | 279 | 283 | 292 | 381 | 462 | 494 => {
                let mut items = s!(1);
                let sep = t!(2);
                items.push(arena, sep, n!(3).unwrap());
                V::Sep(items)
            }
            110 | 112 | 114 | 122 | 215 | 248 | 280 | 284 | 293 | 382 | 463 | 493 => {
                V::Sep(SepList::one(arena, n!(1).unwrap()))
            }
            116 => {
                let (ty, decl) = (n!(1), typed!(n!(2), StmtUse));
                decl.position = nodes(np(&ty), decl.position);
                decl.r#type = ty;
                V::N(Some(Node::StmtUse(decl)))
            }
            117 => {
                let parts = s!(1);
                let position = list(&parts.items);
                nd(
                    arena,
                    StmtUse {
                        position,
                        r#use: Some(name(arena, parts)),
                        ..Default::default()
                    },
                )
            }
            118 => {
                let (parts, as_tkn, alias) = (s!(1), t!(2), t!(3));
                nd(
                    arena,
                    StmtUse {
                        position: list_tok(&parts.items, &alias),
                        r#use: Some(name(arena, parts)),
                        as_tkn: Some(as_tkn),
                        alias: Some(ident(arena, alias)),
                        ..Default::default()
                    },
                )
            }
            120 => {
                let (sep, decl) = (t!(1), typed!(n!(2), StmtUse));
                decl.position = tok_node(&sep, decl.position);
                decl.ns_separator_tkn = Some(sep);
                V::N(Some(Node::StmtUse(decl)))
            }
            132 | 266 => {
                let (open, stmts, close) = (t!(1), l!(2), t!(3));
                nd(
                    arena,
                    StmtStmtList {
                        position: toks(&open, &close),
                        open_curly_bracket_tkn: Some(open),
                        stmts,
                        close_curly_bracket_tkn: Some(close),
                        ..Default::default()
                    },
                )
            }
            135 => {
                let (w, o, cond, c, stmt) = (t!(1), t!(2), n!(3), t!(4), typed!(n!(5), StmtWhile));
                stmt.position = tok_node(&w, stmt.position);
                stmt.while_tkn = Some(w);
                stmt.open_parenthesis_tkn = Some(o);
                stmt.cond = cond;
                stmt.close_parenthesis_tkn = Some(c);
                V::N(Some(Node::StmtWhile(stmt)))
            }
            136 => {
                let (d, stmt, w, o, cond, c, semi) =
                    (t!(1), n!(2), t!(3), t!(4), n!(5), t!(6), t!(7));
                nd(
                    arena,
                    StmtDo {
                        position: toks(&d, &semi),
                        do_tkn: Some(d),
                        stmt,
                        while_tkn: Some(w),
                        open_parenthesis_tkn: Some(o),
                        cond,
                        close_parenthesis_tkn: Some(c),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            137 => {
                let (f, o, init, s1, cond, s2, lp, c) =
                    (t!(1), t!(2), s!(3), t!(4), s!(5), t!(6), s!(7), t!(8));
                let stmt = typed!(n!(9), StmtFor);
                stmt.position = tok_node(&f, stmt.position);
                stmt.for_tkn = Some(f);
                stmt.open_parenthesis_tkn = Some(o);
                stmt.init = init.items;
                stmt.init_separator_tkns = init.seps;
                stmt.init_semi_colon_tkn = Some(s1);
                stmt.cond = cond.items;
                stmt.cond_separator_tkns = cond.seps;
                stmt.cond_semi_colon_tkn = Some(s2);
                stmt.r#loop = lp.items;
                stmt.loop_separator_tkns = lp.seps;
                stmt.close_parenthesis_tkn = Some(c);
                V::N(Some(Node::StmtFor(stmt)))
            }
            138 => {
                let (sw, o, cond, c, stmt) =
                    (t!(1), t!(2), n!(3), t!(4), typed!(n!(5), StmtSwitch));
                stmt.position = tok_node(&sw, stmt.position);
                stmt.switch_tkn = Some(sw);
                stmt.open_parenthesis_tkn = Some(o);
                stmt.cond = cond;
                stmt.close_parenthesis_tkn = Some(c);
                V::N(Some(Node::StmtSwitch(stmt)))
            }
            139 => {
                let (k, expr, semi) = (t!(1), n!(2), t!(3));
                nd(
                    arena,
                    StmtBreak {
                        position: toks(&k, &semi),
                        break_tkn: Some(k),
                        expr,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            140 => {
                let (k, expr, semi) = (t!(1), n!(2), t!(3));
                nd(
                    arena,
                    StmtContinue {
                        position: toks(&k, &semi),
                        continue_tkn: Some(k),
                        expr,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            141 => {
                let (k, expr, semi) = (t!(1), n!(2), t!(3));
                nd(
                    arena,
                    StmtReturn {
                        position: toks(&k, &semi),
                        return_tkn: Some(k),
                        expr,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            142 => {
                let (k, stmt, semi) = (t!(1), typed!(n!(2), StmtGlobal), t!(3));
                stmt.position = toks(&k, &semi);
                stmt.global_tkn = Some(k);
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtGlobal(stmt)))
            }
            143 => {
                let (k, stmt, semi) = (t!(1), typed!(n!(2), StmtStatic), t!(3));
                stmt.position = toks(&k, &semi);
                stmt.static_tkn = Some(k);
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtStatic(stmt)))
            }
            144 => {
                let (k, stmt, semi) = (t!(1), typed!(n!(2), StmtEcho), t!(3));
                stmt.position = toks(&k, &semi);
                stmt.echo_tkn = Some(k);
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtEcho(stmt)))
            }
            145 => V::N(Some(inline_html(arena, t!(1)))),
            146 => {
                let (expr, semi) = (n!(1), t!(2));
                nd(
                    arena,
                    StmtExpression {
                        position: node_tok(np(&expr), &semi),
                        expr,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            147 => {
                let (u, o, stmt, comma, c, semi) =
                    (t!(1), t!(2), typed!(n!(3), StmtUnset), ot!(4), t!(5), t!(6));
                stmt.position = toks(&u, &semi);
                stmt.unset_tkn = Some(u);
                stmt.open_parenthesis_tkn = Some(o);
                if let Some(comma) = comma {
                    push_tok(arena, &mut stmt.separator_tkns, comma);
                }
                stmt.close_parenthesis_tkn = Some(c);
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtUnset(stmt)))
            }
            148 => {
                let (f, o, expr, as_tkn, var, c) = (t!(1), t!(2), n!(3), t!(4), n!(5), t!(6));
                let stmt = typed!(n!(7), StmtForeach);
                stmt.position = tok_node(&f, stmt.position);
                stmt.foreach_tkn = Some(f);
                stmt.open_parenthesis_tkn = Some(o);
                stmt.expr = expr;
                stmt.as_tkn = Some(as_tkn);
                foreach_var(stmt, var);
                stmt.close_parenthesis_tkn = Some(c);
                V::N(Some(Node::StmtForeach(stmt)))
            }
            149 => {
                let (f, o, expr, as_tkn, key, arrow, var, c) =
                    (t!(1), t!(2), n!(3), t!(4), n!(5), t!(6), n!(7), t!(8));
                let stmt = typed!(n!(9), StmtForeach);
                stmt.position = tok_node(&f, stmt.position);
                stmt.foreach_tkn = Some(f);
                stmt.open_parenthesis_tkn = Some(o);
                stmt.expr = expr;
                stmt.as_tkn = Some(as_tkn);
                stmt.key = key;
                stmt.double_arrow_tkn = Some(arrow);
                foreach_var(stmt, var);
                stmt.close_parenthesis_tkn = Some(c);
                V::N(Some(Node::StmtForeach(stmt)))
            }
            150 => {
                let (d, o, consts, c, stmt) =
                    (t!(1), t!(2), s!(3), t!(4), typed!(n!(5), StmtDeclare));
                stmt.position = tok_node(&d, stmt.position);
                stmt.declare_tkn = Some(d);
                stmt.open_parenthesis_tkn = Some(o);
                stmt.consts = consts.items;
                stmt.separator_tkns = consts.seps;
                stmt.close_parenthesis_tkn = Some(c);
                V::N(Some(Node::StmtDeclare(stmt)))
            }
            151 | 250 | 265 => V::N(Some(nop(arena, t!(1)))),
            152 => {
                let (k, o, stmts, c, catches, finally) = (t!(1), t!(2), l!(3), t!(4), l!(5), n!(6));
                let position = if finally.is_some() {
                    tok_node(&k, np(&finally))
                } else {
                    tok_list(&k, &catches)
                };
                nd(
                    arena,
                    StmtTry {
                        position,
                        try_tkn: Some(k),
                        open_curly_bracket_tkn: Some(o),
                        stmts,
                        close_curly_bracket_tkn: Some(c),
                        catches,
                        finally,
                        ..Default::default()
                    },
                )
            }
            153 => {
                let (k, expr, semi) = (t!(1), n!(2), t!(3));
                nd(
                    arena,
                    StmtThrow {
                        position: toks(&k, &semi),
                        throw_tkn: Some(k),
                        expr,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            154 => {
                let (k, label, semi) = (t!(1), t!(2), t!(3));
                nd(
                    arena,
                    StmtGoto {
                        position: toks(&k, &semi),
                        goto_tkn: Some(k),
                        label: Some(ident(arena, label)),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            155 => {
                let (label, colon) = (t!(1), t!(2));
                nd(
                    arena,
                    StmtLabel {
                        position: toks(&label, &colon),
                        name: Some(ident(arena, label)),
                        colon_tkn: Some(colon),
                        ..Default::default()
                    },
                )
            }
            157 => {
                let mut catches = l!(1);
                let (k, o, catch, v, c, oc, stmts, cc) = (
                    t!(2),
                    t!(3),
                    typed!(n!(4), StmtCatch),
                    t!(5),
                    t!(6),
                    t!(7),
                    l!(8),
                    t!(9),
                );
                catch.position = toks(&k, &cc);
                catch.catch_tkn = Some(k);
                catch.open_parenthesis_tkn = Some(o);
                catch.var = Some(var(arena, v));
                catch.close_parenthesis_tkn = Some(c);
                catch.open_curly_bracket_tkn = Some(oc);
                catch.stmts = stmts;
                catch.close_curly_bracket_tkn = Some(cc);
                push_node(arena, &mut catches, Node::StmtCatch(catch));
                V::L(catches)
            }
            158 => nd(
                arena,
                StmtCatch {
                    types: Some(bumpalo::vec![in arena; n!(1).unwrap()]),
                    ..Default::default()
                },
            ),
            159 => {
                let (catch, sep, ty) = (typed!(n!(1), StmtCatch), t!(2), n!(3));
                push_tok(arena, &mut catch.separator_tkns, sep);
                push_node(arena, &mut catch.types, ty.unwrap());
                V::N(Some(Node::StmtCatch(catch)))
            }
            161 => {
                let (k, o, stmts, c) = (t!(1), t!(2), l!(3), t!(4));
                nd(
                    arena,
                    StmtFinally {
                        position: toks(&k, &c),
                        finally_tkn: Some(k),
                        open_curly_bracket_tkn: Some(o),
                        stmts,
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            162 => nd(
                arena,
                StmtUnset {
                    vars: Some(bumpalo::vec![in arena; n!(1).unwrap()]),
                    ..Default::default()
                },
            ),
            163 => {
                let (stmt, sep, v) = (typed!(n!(1), StmtUnset), t!(2), n!(3));
                push_node(arena, &mut stmt.vars, v.unwrap());
                push_tok(arena, &mut stmt.separator_tkns, sep);
                V::N(Some(Node::StmtUnset(stmt)))
            }
            165 => {
                let (f, amp, nm, o, params, c, ret, oc, stmts, cc) = (
                    t!(1),
                    ot!(2),
                    t!(3),
                    t!(5),
                    s!(6),
                    t!(7),
                    a[7].ret(),
                    t!(9),
                    l!(10),
                    t!(11),
                );
                nd(
                    arena,
                    StmtFunction {
                        position: toks(&f, &cc),
                        function_tkn: Some(f),
                        ampersand_tkn: amp,
                        name: Some(ident(arena, nm)),
                        open_parenthesis_tkn: Some(o),
                        params: params.items,
                        separator_tkns: params.seps,
                        close_parenthesis_tkn: Some(c),
                        colon_tkn: ret.colon,
                        return_type: ret.ty,
                        open_curly_bracket_tkn: Some(oc),
                        stmts,
                        close_curly_bracket_tkn: Some(cc),
                        ..Default::default()
                    },
                )
            }
            170 => {
                let (mods, k, nm, ext, imp, oc, stmts, cc) =
                    (l!(1), t!(2), t!(3), n!(4), n!(5), t!(7), l!(8), t!(9));
                let mut class = StmtClass {
                    position: opt_list_toks(&mods, &k, &cc),
                    modifiers: mods,
                    class_tkn: Some(k),
                    name: Some(ident(arena, nm)),
                    open_curly_bracket_tkn: Some(oc),
                    stmts,
                    close_curly_bracket_tkn: Some(cc),
                    ..Default::default()
                };
                class_head(&mut class, ext, imp);
                nd(arena, class)
            }
            171 => {
                let (k, nm, ext, imp, oc, stmts, cc) =
                    (t!(1), t!(2), n!(3), n!(4), t!(6), l!(7), t!(8));
                let mut class = StmtClass {
                    position: toks(&k, &cc),
                    class_tkn: Some(k),
                    name: Some(ident(arena, nm)),
                    open_curly_bracket_tkn: Some(oc),
                    stmts,
                    close_curly_bracket_tkn: Some(cc),
                    ..Default::default()
                };
                class_head(&mut class, ext, imp);
                nd(arena, class)
            }
            172 | 253 | 271 => V::L(Some(bumpalo::vec![in arena; n!(1).unwrap()])),
            173 | 242 | 254 | 272 => {
                let mut items = l!(1);
                push_node(arena, &mut items, n!(2).unwrap());
                V::L(items)
            }
            176 => {
                let (k, nm, oc, stmts, cc) = (t!(1), t!(2), t!(4), l!(5), t!(6));
                nd(
                    arena,
                    StmtTrait {
                        position: toks(&k, &cc),
                        trait_tkn: Some(k),
                        name: Some(ident(arena, nm)),
                        open_curly_bracket_tkn: Some(oc),
                        stmts,
                        close_curly_bracket_tkn: Some(cc),
                        ..Default::default()
                    },
                )
            }
            177 => {
                let (k, nm, ext, oc, stmts, cc) = (t!(1), t!(2), n!(3), t!(5), l!(6), t!(7));
                let mut iface = StmtInterface {
                    position: toks(&k, &cc),
                    interface_tkn: Some(k),
                    name: Some(ident(arena, nm)),
                    open_curly_bracket_tkn: Some(oc),
                    stmts,
                    close_curly_bracket_tkn: Some(cc),
                    ..Default::default()
                };
                if let Some(ext) = ext {
                    let ext = typed!(Some(ext), StmtInterface);
                    iface.extends_tkn = ext.extends_tkn;
                    iface.extends = ext.extends.take();
                    iface.extends_separator_tkns = ext.extends_separator_tkns.take();
                }
                nd(arena, iface)
            }
            179 => {
                let (k, ext) = (t!(1), n!(2));
                nd(
                    arena,
                    StmtClass {
                        position: tok_node(&k, np(&ext)),
                        extends_tkn: Some(k),
                        extends: ext,
                        ..Default::default()
                    },
                )
            }
            181 => {
                let (k, names) = (t!(1), s!(2));
                nd(
                    arena,
                    StmtInterface {
                        position: tok_list(&k, &names.items),
                        extends_tkn: Some(k),
                        extends: names.items,
                        extends_separator_tkns: names.seps,
                        ..Default::default()
                    },
                )
            }
            183 => {
                let (k, names) = (t!(1), s!(2));
                nd(
                    arena,
                    StmtClass {
                        position: tok_list(&k, &names.items),
                        implements_tkn: Some(k),
                        implements: names.items,
                        implements_separator_tkns: names.seps,
                        ..Default::default()
                    },
                )
            }
            185 => {
                let (amp, v) = (t!(1), n!(2));
                nd(
                    arena,
                    StmtForeach {
                        position: tok_node(&amp, np(&v)),
                        ampersand_tkn: Some(amp),
                        var: v,
                        ..Default::default()
                    },
                )
            }
            186 | 297 => {
                let (k, o, pairs, c) = (t!(1), t!(2), s!(3), t!(4));
                let list = expr_list(arena, Some(k), o, pairs, c);
                if rule == 186 {
                    return V::N(Some(list));
                }
                let (eq, expr) = (t!(5), n!(6));
                nd(
                    arena,
                    ExprAssign {
                        position: nodes(list.position(), np(&expr)),
                        var: Some(list),
                        equal_tkn: Some(eq),
                        expr,
                        ..Default::default()
                    },
                )
            }
            187 | 298 => {
                let (o, pairs, c) = (t!(1), s!(2), t!(3));
                let list = expr_list(arena, None, o, pairs, c);
                if rule == 187 {
                    return V::N(Some(list));
                }
                let (eq, expr) = (t!(4), n!(5));
                nd(
                    arena,
                    ExprAssign {
                        position: nodes(list.position(), np(&expr)),
                        var: Some(list),
                        equal_tkn: Some(eq),
                        expr,
                        ..Default::default()
                    },
                )
            }
            188 => {
                let stmt = n!(1);
                nd(
                    arena,
                    StmtFor {
                        position: np(&stmt),
                        stmt,
                        ..Default::default()
                    },
                )
            }
            189 => {
                let (colon, stmts, end, semi) = (t!(1), l!(2), t!(3), t!(4));
                nd(
                    arena,
                    StmtFor {
                        position: toks(&colon, &semi),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        end_for_tkn: Some(end),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            190 => {
                let stmt = n!(1);
                nd(
                    arena,
                    StmtForeach {
                        position: np(&stmt),
                        stmt,
                        ..Default::default()
                    },
                )
            }
            191 => {
                let (colon, stmts, end, semi) = (t!(1), l!(2), t!(3), t!(4));
                nd(
                    arena,
                    StmtForeach {
                        position: toks(&colon, &semi),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        end_foreach_tkn: Some(end),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            192 => {
                let stmt = n!(1);
                nd(
                    arena,
                    StmtDeclare {
                        position: np(&stmt),
                        stmt,
                        ..Default::default()
                    },
                )
            }
            193 => {
                let (colon, stmts, end, semi) = (t!(1), l!(2), t!(3), t!(4));
                nd(
                    arena,
                    StmtDeclare {
                        position: toks(&colon, &semi),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        end_declare_tkn: Some(end),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            194 => {
                let (o, cases, c) = (t!(1), l!(2), t!(3));
                nd(
                    arena,
                    StmtSwitch {
                        position: toks(&o, &c),
                        open_curly_bracket_tkn: Some(o),
                        cases,
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            195 => {
                let (o, sep, cases, c) = (t!(1), t!(2), l!(3), t!(4));
                nd(
                    arena,
                    StmtSwitch {
                        position: toks(&o, &c),
                        open_curly_bracket_tkn: Some(o),
                        case_separator_tkn: Some(sep),
                        cases,
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            196 => {
                let (colon, cases, end, semi) = (t!(1), l!(2), t!(3), t!(4));
                nd(
                    arena,
                    StmtSwitch {
                        position: toks(&colon, &semi),
                        colon_tkn: Some(colon),
                        cases,
                        end_switch_tkn: Some(end),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            197 => {
                let (colon, sep, cases, end, semi) = (t!(1), t!(2), l!(3), t!(4), t!(5));
                nd(
                    arena,
                    StmtSwitch {
                        position: toks(&colon, &semi),
                        colon_tkn: Some(colon),
                        case_separator_tkn: Some(sep),
                        cases,
                        end_switch_tkn: Some(end),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            198 | 269 => V::L(None),
            199 => {
                let (mut cases, k, cond, sep, stmts) = (l!(1), t!(2), n!(3), t!(4), l!(5));
                push_node(
                    arena,
                    &mut cases,
                    StmtCase {
                        position: tok_list(&k, &stmts),
                        case_tkn: Some(k),
                        cond,
                        case_separator_tkn: Some(sep),
                        stmts,
                        ..Default::default()
                    }
                    .node(arena),
                );
                V::L(cases)
            }
            200 => {
                let (mut cases, k, sep, stmts) = (l!(1), t!(2), t!(3), l!(4));
                push_node(
                    arena,
                    &mut cases,
                    StmtDefault {
                        position: tok_list(&k, &stmts),
                        default_tkn: Some(k),
                        case_separator_tkn: Some(sep),
                        stmts,
                        ..Default::default()
                    }
                    .node(arena),
                );
                V::L(cases)
            }
            203 => {
                let stmt = n!(1);
                nd(
                    arena,
                    StmtWhile {
                        position: np(&stmt),
                        stmt,
                        ..Default::default()
                    },
                )
            }
            204 => {
                let (colon, stmts, end, semi) = (t!(1), l!(2), t!(3), t!(4));
                nd(
                    arena,
                    StmtWhile {
                        position: toks(&colon, &semi),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        end_while_tkn: Some(end),
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            205 => {
                let (k, o, cond, c, stmt) = (t!(1), t!(2), n!(3), t!(4), n!(5));
                nd(
                    arena,
                    StmtIf {
                        position: tok_node(&k, np(&stmt)),
                        if_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        cond,
                        close_parenthesis_tkn: Some(c),
                        stmt,
                        ..Default::default()
                    },
                )
            }
            206 => {
                let (stmt, k, o, cond, c, body) =
                    (typed!(n!(1), StmtIf), t!(2), t!(3), n!(4), t!(5), n!(6));
                let end = np(&body);
                push_node(
                    arena,
                    &mut stmt.else_if,
                    StmtElseIf {
                        position: tok_node(&k, end),
                        else_if_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        cond,
                        close_parenthesis_tkn: Some(c),
                        stmt: body,
                        ..Default::default()
                    }
                    .node(arena),
                );
                stmt.position = nodes(stmt.position, end);
                V::N(Some(Node::StmtIf(stmt)))
            }
            208 => {
                let (stmt, k, body) = (typed!(n!(1), StmtIf), t!(2), n!(3));
                let end = np(&body);
                stmt.r#else = Some(
                    StmtElse {
                        position: tok_node(&k, end),
                        else_tkn: Some(k),
                        stmt: body,
                        ..Default::default()
                    }
                    .node(arena),
                );
                stmt.position = nodes(stmt.position, end);
                V::N(Some(Node::StmtIf(stmt)))
            }
            209 => {
                let (k, o, cond, c, colon, stmts) = (t!(1), t!(2), n!(3), t!(4), t!(5), l!(6));
                nd(
                    arena,
                    StmtIf {
                        position: tok_list(&k, &stmts),
                        if_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        cond,
                        close_parenthesis_tkn: Some(c),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        ..Default::default()
                    },
                )
            }
            210 => {
                let (stmt, k, o, cond, c, colon, stmts) = (
                    typed!(n!(1), StmtIf),
                    t!(2),
                    t!(3),
                    n!(4),
                    t!(5),
                    t!(6),
                    l!(7),
                );
                push_node(
                    arena,
                    &mut stmt.else_if,
                    StmtElseIf {
                        position: tok_list(&k, &stmts),
                        else_if_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        cond,
                        close_parenthesis_tkn: Some(c),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        ..Default::default()
                    }
                    .node(arena),
                );
                V::N(Some(Node::StmtIf(stmt)))
            }
            211 => {
                let (stmt, end, semi) = (typed!(n!(1), StmtIf), t!(2), t!(3));
                stmt.position = node_tok(stmt.position, &semi);
                stmt.end_if_tkn = Some(end);
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtIf(stmt)))
            }
            212 => {
                let (stmt, k, colon, stmts, end, semi) =
                    (typed!(n!(1), StmtIf), t!(2), t!(3), l!(4), t!(5), t!(6));
                stmt.r#else = Some(
                    StmtElse {
                        position: tok_list(&k, &stmts),
                        else_tkn: Some(k),
                        colon_tkn: Some(colon),
                        stmt: Some(stmt_list(arena, stmts)),
                        ..Default::default()
                    }
                    .node(arena),
                );
                stmt.position = node_tok(stmt.position, &semi);
                stmt.end_if_tkn = Some(end);
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtIf(stmt)))
            }
            214 | 290 => V::Sep(SepList::default()),
            217 => {
                let (ty, amp, dots, v) = (n!(1), ot!(2), ot!(3), t!(4));
                V::N(Some(parameter(arena, ty, amp, dots, v, None, None)))
            }
            218 => {
                let (ty, amp, dots, v, eq, def) = (n!(1), ot!(2), ot!(3), t!(4), t!(5), n!(6));
                V::N(Some(parameter(arena, ty, amp, dots, v, Some(eq), def)))
            }
            222 => {
                let (q, ty) = (t!(1), n!(2));
                nd(
                    arena,
                    Nullable {
                        position: tok_node(&q, np(&ty)),
                        question_tkn: Some(q),
                        expr: ty,
                        ..Default::default()
                    },
                )
            }
            226 => V::Ret(ReturnType::default()),
            227 => V::Ret(ReturnType {
                colon: Some(t!(1)),
                ty: n!(2),
            }),
            228 => {
                let (o, c) = (t!(1), t!(2));
                V::Args(ArgList {
                    pos: toks(&o, &c),
                    open: Some(o),
                    close: Some(c),
                    ..Default::default()
                })
            }
            229 => {
                let (o, mut args, comma, c) = (t!(1), a[1].args(), ot!(3), t!(4));
                args.pos = toks(&o, &c);
                args.open = Some(o);
                if let Some(comma) = comma {
                    push_tok(arena, &mut args.seps, comma);
                }
                args.close = Some(c);
                V::Args(args)
            }
            230 => V::Args(ArgList {
                args: Some(bumpalo::vec![in arena; n!(1).unwrap()]),
                ..Default::default()
            }),
            231 => {
                let (mut args, sep, arg) = (a[0].args(), t!(2), n!(3));
                push_tok(arena, &mut args.seps, sep);
                push_node(arena, &mut args.args, arg.unwrap());
                V::Args(args)
            }
            232 => {
                let expr = n!(1);
                nd(
                    arena,
                    Argument {
                        position: np(&expr),
                        expr,
                        ..Default::default()
                    },
                )
            }
            233 => {
                let (dots, expr) = (t!(1), n!(2));
                nd(
                    arena,
                    Argument {
                        position: tok_node(&dots, np(&expr)),
                        variadic_tkn: Some(dots),
                        expr,
                        ..Default::default()
                    },
                )
            }
            234 => {
                let (amp, expr) = (t!(1), n!(2));
                nd(
                    arena,
                    Argument {
                        position: tok_node(&amp, np(&expr)),
                        ampersand_tkn: Some(amp),
                        expr,
                        ..Default::default()
                    },
                )
            }
            235 => {
                let (stmt, sep, v) = (typed!(n!(1), StmtGlobal), t!(2), n!(3));
                push_node(arena, &mut stmt.vars, v.unwrap());
                push_tok(arena, &mut stmt.separator_tkns, sep);
                V::N(Some(Node::StmtGlobal(stmt)))
            }
            236 => nd(
                arena,
                StmtGlobal {
                    vars: Some(bumpalo::vec![in arena; n!(1).unwrap()]),
                    ..Default::default()
                },
            ),
            238 => {
                let (stmt, sep, v) = (typed!(n!(1), StmtStatic), t!(2), n!(3));
                push_node(arena, &mut stmt.vars, v.unwrap());
                push_tok(arena, &mut stmt.separator_tkns, sep);
                V::N(Some(Node::StmtStatic(stmt)))
            }
            239 => nd(
                arena,
                StmtStatic {
                    vars: Some(bumpalo::vec![in arena; n!(1).unwrap()]),
                    ..Default::default()
                },
            ),
            240 => {
                let v = t!(1);
                nd(
                    arena,
                    StmtStaticVar {
                        position: tok(&v),
                        var: Some(var(arena, v)),
                        ..Default::default()
                    },
                )
            }
            241 => {
                let (v, eq, expr) = (t!(1), t!(2), n!(3));
                nd(
                    arena,
                    StmtStaticVar {
                        position: tok_node(&v, np(&expr)),
                        var: Some(var(arena, v)),
                        equal_tkn: Some(eq),
                        expr,
                        ..Default::default()
                    },
                )
            }
            244 => {
                let (mods, ty, props, semi) = (l!(1), n!(2), s!(3), t!(4));
                nd(
                    arena,
                    StmtPropertyList {
                        position: list_tok(&mods, &semi),
                        modifiers: mods,
                        r#type: ty,
                        props: props.items,
                        separator_tkns: props.seps,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            245 => {
                let (mods, k, consts, semi) = (l!(1), t!(2), s!(3), t!(4));
                nd(
                    arena,
                    StmtClassConstList {
                        position: opt_list_toks(&mods, &k, &semi),
                        modifiers: mods,
                        const_tkn: Some(k),
                        consts: consts.items,
                        separator_tkns: consts.seps,
                        semi_colon_tkn: Some(semi),
                        ..Default::default()
                    },
                )
            }
            246 => {
                let (k, traits) = (t!(1), s!(2));
                let adaptations = take(&mut a[2]);
                let end = match &adaptations {
                    V::Adapt(list) => list.pos,
                    V::N(node) => np(node),
                    _ => unreachable!(),
                };
                let mut stmt = StmtTraitUse {
                    position: tok_node(&k, end),
                    use_tkn: Some(k),
                    traits: traits.items,
                    separator_tkns: traits.seps,
                    ..Default::default()
                };
                match adaptations {
                    V::Adapt(list) => {
                        stmt.open_curly_bracket_tkn = Some(list.open);
                        stmt.adaptations = list.list;
                        stmt.close_curly_bracket_tkn = Some(list.close);
                    }
                    V::N(node) => {
                        stmt.semi_colon_tkn = typed!(node, StmtNop).semi_colon_tkn;
                    }
                    _ => unreachable!(),
                }
                nd(arena, stmt)
            }
            247 => {
                let (mods, k, amp, nm, o, params, c, ret, body) = (
                    l!(1),
                    t!(2),
                    ot!(3),
                    t!(4),
                    t!(6),
                    s!(7),
                    t!(8),
                    a[8].ret(),
                    n!(10),
                );
                let position = if mods.is_some() {
                    list_node(&mods, np(&body))
                } else {
                    tok_node(&k, np(&body))
                };
                nd(
                    arena,
                    StmtClassMethod {
                        position,
                        modifiers: mods,
                        function_tkn: Some(k),
                        ampersand_tkn: amp,
                        name: Some(ident(arena, nm)),
                        open_parenthesis_tkn: Some(o),
                        params: params.items,
                        separator_tkns: params.seps,
                        close_parenthesis_tkn: Some(c),
                        colon_tkn: ret.colon,
                        return_type: ret.ty,
                        stmt: body,
                        ..Default::default()
                    },
                )
            }
            251 => {
                let (o, c) = (t!(1), t!(2));
                V::Adapt(Adaptations {
                    pos: toks(&o, &c),
                    open: o,
                    list: None,
                    close: c,
                })
            }
            252 => {
                let (o, items, c) = (t!(1), l!(2), t!(3));
                V::Adapt(Adaptations {
                    pos: toks(&o, &c),
                    open: o,
                    list: items,
                    close: c,
                })
            }
            255 => {
                let (stmt, semi) = (typed!(n!(1), StmtTraitUsePrecedence), t!(2));
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtTraitUsePrecedence(stmt)))
            }
            256 => {
                let (stmt, semi) = (typed!(n!(1), StmtTraitUseAlias), t!(2));
                stmt.semi_colon_tkn = Some(semi);
                V::N(Some(Node::StmtTraitUseAlias(stmt)))
            }
            257 => {
                let (r, k, names) = (a[0].mref(), t!(2), s!(3));
                nd(
                    arena,
                    StmtTraitUsePrecedence {
                        position: node_list(r.pos, &names.items),
                        r#trait: r.r#trait,
                        double_colon_tkn: r.double_colon,
                        method: r.method,
                        insteadof_tkn: Some(k),
                        insteadof: names.items,
                        separator_tkns: names.seps,
                        ..Default::default()
                    },
                )
            }
            258 | 259 => {
                let (r, k, alias) = (a[0].mref(), t!(2), t!(3));
                nd(
                    arena,
                    StmtTraitUseAlias {
                        position: node_tok(r.pos, &alias),
                        r#trait: r.r#trait,
                        double_colon_tkn: r.double_colon,
                        method: r.method,
                        as_tkn: Some(k),
                        alias: Some(ident(arena, alias)),
                        ..Default::default()
                    },
                )
            }
            260 => {
                let (r, k, modifier, alias) = (a[0].mref(), t!(2), n!(3), t!(4));
                nd(
                    arena,
                    StmtTraitUseAlias {
                        position: node_tok(r.pos, &alias),
                        r#trait: r.r#trait,
                        double_colon_tkn: r.double_colon,
                        method: r.method,
                        as_tkn: Some(k),
                        modifier,
                        alias: Some(ident(arena, alias)),
                        ..Default::default()
                    },
                )
            }
            261 => {
                let (r, k, modifier) = (a[0].mref(), t!(2), n!(3));
                nd(
                    arena,
                    StmtTraitUseAlias {
                        position: nodes(r.pos, np(&modifier)),
                        r#trait: r.r#trait,
                        double_colon_tkn: r.double_colon,
                        method: r.method,
                        as_tkn: Some(k),
                        modifier,
                        ..Default::default()
                    },
                )
            }
            262 => {
                let m = t!(1);
                V::Ref(MethodRef {
                    pos: tok(&m),
                    r#trait: None,
                    double_colon: None,
                    method: Some(ident(arena, m)),
                })
            }
            264 => {
                let (class, dc, m) = (n!(1), t!(2), t!(3));
                V::Ref(MethodRef {
                    pos: node_tok(np(&class), &m),
                    r#trait: class,
                    double_colon: Some(dc),
                    method: Some(ident(arena, m)),
                })
            }
            268 => V::L(Some(bumpalo::vec![in arena; ident(arena, t!(1))])),
            281 => {
                let v = t!(1);
                nd(
                    arena,
                    StmtProperty {
                        position: tok(&v),
                        var: Some(var(arena, v)),
                        ..Default::default()
                    },
                )
            }
            282 => {
                let (v, eq, expr) = (t!(1), t!(2), n!(3));
                nd(
                    arena,
                    StmtProperty {
                        position: tok_node(&v, np(&expr)),
                        var: Some(var(arena, v)),
                        equal_tkn: Some(eq),
                        expr,
                        ..Default::default()
                    },
                )
            }
            285 | 286 => {
                let (nm, eq, expr) = (t!(1), t!(2), n!(3));
                nd(
                    arena,
                    StmtConstant {
                        position: tok_node(&nm, np(&expr)),
                        name: Some(ident(arena, nm)),
                        equal_tkn: Some(eq),
                        expr,
                        ..Default::default()
                    },
                )
            }
            287 => {
                let (stmt, sep, expr) = (typed!(n!(1), StmtEcho), t!(2), n!(3));
                push_node(arena, &mut stmt.exprs, expr.unwrap());
                push_tok(arena, &mut stmt.separator_tkns, sep);
                V::N(Some(Node::StmtEcho(stmt)))
            }
            288 => nd(
                arena,
                StmtEcho {
                    exprs: Some(bumpalo::vec![in arena; n!(1).unwrap()]),
                    ..Default::default()
                },
            ),
            294 => {
                let k = t!(1);
                let args = match take(&mut a[1]) {
                    V::Args(args) => args,
                    _ => ArgList::default(),
                };
                let (ext, imp, oc, stmts, cc) = (n!(3), n!(4), t!(6), l!(7), t!(8));
                let mut class = StmtClass {
                    position: toks(&k, &cc),
                    class_tkn: Some(k),
                    open_parenthesis_tkn: args.open,
                    args: args.args,
                    separator_tkns: args.seps,
                    close_parenthesis_tkn: args.close,
                    open_curly_bracket_tkn: Some(oc),
                    stmts,
                    close_curly_bracket_tkn: Some(cc),
                    ..Default::default()
                };
                class_head(&mut class, ext, imp);
                nd(arena, class)
            }
            295 => {
                let (k, class) = (t!(1), n!(2));
                match take(&mut a[2]) {
                    V::Args(args) => nd(
                        arena,
                        ExprNew {
                            position: tok_node(&k, args.pos),
                            new_tkn: Some(k),
                            class,
                            open_parenthesis_tkn: args.open,
                            args: args.args,
                            separator_tkns: args.seps,
                            close_parenthesis_tkn: args.close,
                            ..Default::default()
                        },
                    ),
                    _ => nd(
                        arena,
                        ExprNew {
                            position: tok_node(&k, np(&class)),
                            new_tkn: Some(k),
                            class,
                            ..Default::default()
                        },
                    ),
                }
            }
            296 => {
                let (k, class) = (t!(1), n!(2));
                nd(
                    arena,
                    ExprNew {
                        position: tok_node(&k, np(&class)),
                        new_tkn: Some(k),
                        class,
                        ..Default::default()
                    },
                )
            }
            299 | 302..=314 => {
                let (v, op, expr) = (n!(1), t!(2), n!(3));
                V::N(Some(assign(arena, v, op, expr)))
            }
            300 => {
                let (v, eq, amp, expr) = (n!(1), t!(2), t!(3), n!(4));
                nd(
                    arena,
                    ExprAssignReference {
                        position: nodes(np(&v), np(&expr)),
                        var: v,
                        equal_tkn: Some(eq),
                        ampersand_tkn: Some(amp),
                        expr,
                        ..Default::default()
                    },
                )
            }
            301 | 336..=339 | 356..=362 | 364 | 367 | 371 | 488 | 489 | 491 | 492 => {
                let (op, expr) = (t!(1), n!(2));
                V::N(Some(prefix(arena, op, expr)))
            }
            315 | 317 => {
                let (v, op) = (n!(1), t!(2));
                V::N(Some(post_inc_dec(arena, v, op)))
            }
            316 | 318 => {
                let (op, v) = (t!(1), n!(2));
                V::N(Some(pre_inc_dec(arena, op, v)))
            }
            319..=335 | 340..=348 | 354 => {
                let (left, op, right) = (n!(1), t!(2), n!(3));
                V::N(Some(binary(arena, left, op, right)))
            }
            349 => {
                let (expr, k, class) = (n!(1), t!(2), n!(3));
                nd(
                    arena,
                    ExprInstanceOf {
                        position: nodes(np(&expr), np(&class)),
                        expr,
                        instance_of_tkn: Some(k),
                        class,
                        ..Default::default()
                    },
                )
            }
            350 | 394 | 428 | 431 => {
                let (o, expr, c) = (t!(1), n!(2), t!(3));
                V::N(Some(brackets(arena, o, expr, c)))
            }
            352 => {
                let (cond, q, t, colon, f) = (n!(1), t!(2), n!(3), t!(4), n!(5));
                nd(
                    arena,
                    ExprTernary {
                        position: nodes(np(&cond), np(&f)),
                        cond,
                        question_tkn: Some(q),
                        if_true: t,
                        colon_tkn: Some(colon),
                        if_false: f,
                        ..Default::default()
                    },
                )
            }
            353 => {
                let (cond, q, colon, f) = (n!(1), t!(2), t!(3), n!(4));
                nd(
                    arena,
                    ExprTernary {
                        position: nodes(np(&cond), np(&f)),
                        cond,
                        question_tkn: Some(q),
                        colon_tkn: Some(colon),
                        if_false: f,
                        ..Default::default()
                    },
                )
            }
            363 => {
                let (k, parens) = (t!(1), n!(2));
                let parens = parens.map(|node| {
                    let b = typed!(Some(node), ExprBrackets);
                    (
                        b.open_parenthesis_tkn.unwrap(),
                        b.expr.take(),
                        b.close_parenthesis_tkn.unwrap(),
                    )
                });
                V::N(Some(exit(arena, k, parens)))
            }
            366 => {
                let (o, parts, c) = (t!(1), l!(2), t!(3));
                nd(
                    arena,
                    ExprShellExec {
                        position: toks(&o, &c),
                        open_backtick_tkn: Some(o),
                        parts,
                        close_backtick_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            368 => {
                let k = t!(1);
                nd(
                    arena,
                    ExprYield {
                        position: tok(&k),
                        yield_tkn: Some(k),
                        ..Default::default()
                    },
                )
            }
            369 => {
                let (k, v) = (t!(1), n!(2));
                nd(
                    arena,
                    ExprYield {
                        position: tok_node(&k, np(&v)),
                        yield_tkn: Some(k),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            370 => {
                let (k, key, arrow, v) = (t!(1), n!(2), t!(3), n!(4));
                nd(
                    arena,
                    ExprYield {
                        position: tok_node(&k, np(&v)),
                        yield_tkn: Some(k),
                        key,
                        double_arrow_tkn: Some(arrow),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            373 => {
                let (k, mut f) = (t!(1), n!(2));
                match &mut f {
                    Some(Node::ExprClosure(c)) => {
                        c.position = tok_node(&k, c.position);
                        c.static_tkn = Some(k);
                    }
                    Some(Node::ExprArrowFunction(c)) => {
                        c.position = tok_node(&k, c.position);
                        c.static_tkn = Some(k);
                    }
                    _ => {}
                }
                V::N(f)
            }
            374 => {
                let (k, amp, o, params, c, closure, ret, oc, stmts, cc) = (
                    t!(1),
                    ot!(2),
                    t!(4),
                    s!(5),
                    t!(6),
                    typed!(n!(7), ExprClosure),
                    a[7].ret(),
                    t!(9),
                    l!(10),
                    t!(11),
                );
                closure.position = toks(&k, &cc);
                closure.function_tkn = Some(k);
                closure.ampersand_tkn = amp;
                closure.open_parenthesis_tkn = Some(o);
                closure.params = params.items;
                closure.separator_tkns = params.seps;
                closure.close_parenthesis_tkn = Some(c);
                closure.colon_tkn = ret.colon;
                closure.return_type = ret.ty;
                closure.open_curly_bracket_tkn = Some(oc);
                closure.stmts = stmts;
                closure.close_curly_bracket_tkn = Some(cc);
                V::N(Some(Node::ExprClosure(closure)))
            }
            375 => {
                let (k, amp, o, params, c, ret, arrow, expr) =
                    (t!(1), ot!(2), t!(3), s!(4), t!(5), a[5].ret(), t!(8), n!(9));
                nd(
                    arena,
                    ExprArrowFunction {
                        position: tok_node(&k, np(&expr)),
                        fn_tkn: Some(k),
                        ampersand_tkn: amp,
                        open_parenthesis_tkn: Some(o),
                        params: params.items,
                        separator_tkns: params.seps,
                        close_parenthesis_tkn: Some(c),
                        colon_tkn: ret.colon,
                        return_type: ret.ty,
                        double_arrow_tkn: Some(arrow),
                        expr,
                        ..Default::default()
                    },
                )
            }
            376 => V::E,
            379 => nd(arena, ExprClosure::default()),
            380 => {
                let (k, o, uses, c) = (t!(1), t!(2), s!(3), t!(4));
                nd(
                    arena,
                    ExprClosure {
                        use_tkn: Some(k),
                        use_open_parenthesis_tkn: Some(o),
                        uses: uses.items,
                        use_separator_tkns: uses.seps,
                        use_close_parenthesis_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            383 => {
                let v = t!(1);
                nd(
                    arena,
                    ExprClosureUse {
                        position: tok(&v),
                        var: Some(var(arena, v)),
                        ..Default::default()
                    },
                )
            }
            384 => {
                let (amp, v) = (t!(1), t!(2));
                nd(
                    arena,
                    ExprClosureUse {
                        position: toks(&amp, &v),
                        ampersand_tkn: Some(amp),
                        var: Some(var(arena, v)),
                        ..Default::default()
                    },
                )
            }
            385 | 388 => {
                let (f, args) = (n!(1), a[1].args());
                V::N(Some(function_call(arena, f, args)))
            }
            386 | 387 => {
                let (class, dc, m, args) = (n!(1), t!(2), a[2].member(), a[3].args());
                V::N(Some(static_call(arena, class, dc, m, args)))
            }
            396 => V::L(Some(bumpalo::vec![in arena; encapsed_part(arena, t!(1))])),
            400 => {
                let (k, o, pairs, c) = (t!(1), t!(2), s!(3), t!(4));
                V::N(Some(expr_array(arena, Some(k), o, pairs, c)))
            }
            401 => {
                let (o, pairs, c) = (t!(1), s!(2), t!(3));
                V::N(Some(expr_array(arena, None, o, pairs, c)))
            }
            402 | 482 => V::N(Some(scalar_string(arena, t!(1)))),
            403 => V::N(Some(lnumber(arena, t!(1)))),
            404 => V::N(Some(dnumber(arena, t!(1)))),
            405..=412 => V::N(Some(magic_const(arena, t!(1)))),
            413 => {
                let (o, part, c) = (t!(1), t!(2), t!(3));
                V::N(Some(heredoc(
                    arena,
                    o,
                    Some(bumpalo::vec![in arena; encapsed_part(arena, part)]),
                    c,
                )))
            }
            414 => {
                let (o, c) = (t!(1), t!(2));
                V::N(Some(heredoc(arena, o, None, c)))
            }
            415 => {
                let (o, parts, c) = (t!(1), l!(2), t!(3));
                nd(
                    arena,
                    ScalarEncapsed {
                        position: toks(&o, &c),
                        open_quote_tkn: Some(o),
                        parts,
                        close_quote_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            416 => {
                let (o, parts, c) = (t!(1), l!(2), t!(3));
                V::N(Some(heredoc(arena, o, parts, c)))
            }
            419 => {
                let c = n!(1);
                nd(
                    arena,
                    ExprConstFetch {
                        position: np(&c),
                        r#const: c,
                        ..Default::default()
                    },
                )
            }
            420 | 421 => {
                let (class, dc, nm) = (n!(1), t!(2), t!(3));
                V::N(Some(class_const(arena, class, dc, nm)))
            }
            434..=436 | 448 | 449 => {
                let (v, o, dim, c) = (n!(1), t!(2), n!(3), t!(4));
                V::N(Some(dim_fetch(arena, v, o, dim, c)))
            }
            437 => {
                let (v, arrow, m, args) = (n!(1), t!(2), a[2].member(), a[3].args());
                V::N(Some(method_call(arena, v, arrow, m, args)))
            }
            441 | 450 => {
                let (v, arrow, p) = (n!(1), t!(2), a[2].member());
                V::N(Some(property_fetch(arena, v, arrow, p)))
            }
            442 | 475 | 485 => V::N(Some(var(arena, t!(1)))),
            443 => {
                let (d, o, expr, c) = (t!(1), t!(2), n!(3), t!(4));
                nd(
                    arena,
                    ExprVariable {
                        position: toks(&d, &c),
                        dollar_tkn: Some(d),
                        open_curly_bracket_tkn: Some(o),
                        name: expr,
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            444 => {
                let (d, v) = (t!(1), n!(2));
                nd(
                    arena,
                    ExprVariable {
                        position: tok_node(&d, np(&v)),
                        dollar_tkn: Some(d),
                        name: v,
                        ..Default::default()
                    },
                )
            }
            445 | 446 | 451 | 452 => {
                let (class, dc, prop) = (n!(1), t!(2), n!(3));
                V::N(Some(static_prop(arena, class, dc, prop)))
            }
            454 | 457 => {
                let (o, expr, c) = (t!(1), n!(2), t!(3));
                V::Br(Brackets {
                    pos: toks(&o, &c),
                    open: o,
                    child: expr,
                    close: c,
                })
            }
            459 => V::Sep(array_pair_list(s!(1))),
            460 => nd(arena, ExprArrayItem::default()),
            464 => {
                let (key, arrow, v) = (n!(1), t!(2), n!(3));
                nd(
                    arena,
                    ExprArrayItem {
                        position: nodes(np(&key), np(&v)),
                        key,
                        double_arrow_tkn: Some(arrow),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            465 => {
                let v = n!(1);
                nd(
                    arena,
                    ExprArrayItem {
                        position: np(&v),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            466 => {
                let (key, arrow, amp, v) = (n!(1), t!(2), t!(3), n!(4));
                nd(
                    arena,
                    ExprArrayItem {
                        position: nodes(np(&key), np(&v)),
                        key,
                        double_arrow_tkn: Some(arrow),
                        ampersand_tkn: Some(amp),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            467 => {
                let (amp, v) = (t!(1), n!(2));
                nd(
                    arena,
                    ExprArrayItem {
                        position: tok_node(&amp, np(&v)),
                        ampersand_tkn: Some(amp),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            468 => {
                let (dots, v) = (t!(1), n!(2));
                nd(
                    arena,
                    ExprArrayItem {
                        position: tok_node(&dots, np(&v)),
                        ellipsis_tkn: Some(dots),
                        val: v,
                        ..Default::default()
                    },
                )
            }
            469 => {
                let (key, arrow, k, o, pairs, c) = (n!(1), t!(2), t!(3), t!(4), s!(5), t!(6));
                let position = node_tok(np(&key), &c);
                nd(
                    arena,
                    ExprArrayItem {
                        position,
                        key,
                        double_arrow_tkn: Some(arrow),
                        val: Some(expr_list(arena, Some(k), o, pairs, c)),
                        ..Default::default()
                    },
                )
            }
            470 => {
                let (k, o, pairs, c) = (t!(1), t!(2), s!(3), t!(4));
                let position = toks(&k, &c);
                nd(
                    arena,
                    ExprArrayItem {
                        position,
                        val: Some(expr_list(arena, Some(k), o, pairs, c)),
                        ..Default::default()
                    },
                )
            }
            471 => {
                let (mut parts, v) = (l!(1), n!(2));
                push_node(arena, &mut parts, v.unwrap());
                V::L(parts)
            }
            472 => {
                let (mut parts, s) = (l!(1), t!(2));
                push_node(arena, &mut parts, encapsed_part(arena, s));
                V::L(parts)
            }
            473 => V::L(Some(bumpalo::vec![in arena; n!(1).unwrap()])),
            474 => {
                let (s, v) = (t!(1), n!(2));
                V::L(Some(
                    bumpalo::vec![in arena; encapsed_part(arena, s), v.unwrap()],
                ))
            }
            476 => {
                let (v, o, dim, c) = (t!(1), t!(2), n!(3), t!(4));
                nd(
                    arena,
                    ExprArrayDimFetch {
                        position: toks(&v, &c),
                        var: Some(var(arena, v)),
                        open_bracket_tkn: Some(o),
                        dim,
                        close_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            477 => {
                let (v, arrow, p) = (t!(1), t!(2), t!(3));
                nd(
                    arena,
                    ExprPropertyFetch {
                        position: toks(&v, &p),
                        var: Some(var(arena, v)),
                        object_operator_tkn: Some(arrow),
                        prop: Some(ident(arena, p)),
                        ..Default::default()
                    },
                )
            }
            478 => {
                let (o, expr, c) = (t!(1), n!(2), t!(3));
                nd(
                    arena,
                    ScalarEncapsedStringVar {
                        position: toks(&o, &c),
                        dollar_open_curly_bracket_tkn: Some(o),
                        name: expr,
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            479 => {
                let (o, nm, c) = (t!(1), t!(2), t!(3));
                nd(
                    arena,
                    ScalarEncapsedStringVar {
                        position: toks(&o, &c),
                        dollar_open_curly_bracket_tkn: Some(o),
                        name: Some(ident(arena, nm)),
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            480 => {
                let (o, nm, os, dim, cs, c) = (t!(1), t!(2), t!(3), n!(4), t!(5), t!(6));
                nd(
                    arena,
                    ScalarEncapsedStringVar {
                        position: toks(&o, &os),
                        dollar_open_curly_bracket_tkn: Some(o),
                        name: Some(ident(arena, nm)),
                        open_square_bracket_tkn: Some(os),
                        dim,
                        close_square_bracket_tkn: Some(cs),
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            481 => {
                let (o, v, c) = (t!(1), n!(2), t!(3));
                nd(
                    arena,
                    ScalarEncapsedStringBrackets {
                        position: toks(&o, &c),
                        open_curly_bracket_tkn: Some(o),
                        var: v,
                        close_curly_bracket_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            483 => V::N(Some(num_string(arena, t!(1)))),
            484 => {
                let (m, num) = (t!(1), t!(2));
                V::N(Some(negative_num_string(arena, m, num)))
            }
            486 => {
                let (k, o, mut vars, comma, c) = (t!(1), t!(2), s!(3), ot!(4), t!(5));
                if let Some(comma) = comma {
                    push_tok(arena, &mut vars.seps, comma);
                }
                nd(
                    arena,
                    ExprIsset {
                        position: toks(&k, &c),
                        isset_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        vars: vars.items,
                        separator_tkns: vars.seps,
                        close_parenthesis_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            487 => {
                let (k, o, expr, c) = (t!(1), t!(2), n!(3), t!(4));
                nd(
                    arena,
                    ExprEmpty {
                        position: toks(&k, &c),
                        empty_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        expr,
                        close_parenthesis_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            490 => {
                let (k, o, expr, c) = (t!(1), t!(2), n!(3), t!(4));
                nd(
                    arena,
                    ExprEval {
                        position: toks(&k, &c),
                        eval_tkn: Some(k),
                        open_parenthesis_tkn: Some(o),
                        expr,
                        close_parenthesis_tkn: Some(c),
                        ..Default::default()
                    },
                )
            }
            _ => match a.first_mut() {
                Some(first) => take(first),
                None => V::E,
            },
        }
    }
}

/// Foreach value: `&$v` arrives as a partial `StmtForeach`.
fn foreach_var<'a>(stmt: &mut StmtForeach<'a>, var: Option<Node<'a>>) {
    match var {
        Some(Node::StmtForeach(v)) => {
            stmt.ampersand_tkn = v.ampersand_tkn;
            stmt.var = v.var.take();
        }
        var => stmt.var = var,
    }
}

/// Copy `extends_from` and `implements_list`, partial `StmtClass` nodes.
fn class_head<'a>(class: &mut StmtClass<'a>, ext: Option<Node<'a>>, imp: Option<Node<'a>>) {
    if let Some(Node::StmtClass(ext)) = ext {
        class.extends_tkn = ext.extends_tkn;
        class.extends = ext.extends.take();
    }
    if let Some(Node::StmtClass(imp)) = imp {
        class.implements_tkn = imp.implements_tkn;
        class.implements = imp.implements.take();
        class.implements_separator_tkns = imp.implements_separator_tkns.take();
    }
}
