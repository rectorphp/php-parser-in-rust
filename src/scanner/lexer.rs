//! Hand-written port of the Go ragel lexers. `PHP8` selects the `internal/php8`
//! flavour, otherwise it behaves like the legacy `internal/scanner` lexer.
//!
//! Every scanner state picks the longest match, earlier rules winning ties, and
//! keeps the Go quirks (line breaks the Go lexer never records, the cursor moved
//! by the flexible heredoc check, panics on some malformed input).

use crate::ast::Arena;
use crate::errors::Error;
use crate::position::Position;
use crate::token::{Token, TokenId};
use crate::version::Version;

use super::new_lines::NewLines;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    Main,
    Html,
    Php,
    Property,
    Nowdoc,
    Heredoc,
    Backquote,
    Template,
    HeredocEnd,
    StringVar,
    StringVarIndex,
    StringVarName,
    HaltOpen,
    HaltClose,
    HaltSemicolon,
    HaltEnd,
    /// Inside an unclosed single quoted string, resumed from a stale Go `cs`.
    QuoteResume {
        escaped: bool,
    },
    /// No rule matched: every further call returns the EOF token.
    Error,
}

enum Step {
    Emit(TokenId),
    Continue,
    Fail,
}

macro_rules! class_table {
    (|$c:ident| $test:expr) => {{
        let mut table = [false; 256];
        let mut i = 0;
        while i < 256 {
            let $c = i as u8;
            table[i] = $test;
            i += 1;
        }
        table
    }};
}

const VARNAME_FIRST: [bool; 256] =
    class_table!(|c| c.is_ascii_alphabetic() || c == b'_' || c >= 0x80);
const VARNAME: [bool; 256] = class_table!(|c| c.is_ascii_alphanumeric() || c == b'_' || c >= 0x80);
const WHITESPACE_LINE: [bool; 256] =
    class_table!(|c| matches!(c, b' ' | b'\t' | 0x0b | 0x0c | b'\r' | b'\n'));

/// Digit test of a number literal base.
type DigitClass = fn(&u8) -> bool;

#[inline]
fn is_varname_first(c: u8) -> bool {
    VARNAME_FIRST[c as usize]
}

#[inline]
fn is_varname(c: u8) -> bool {
    VARNAME[c as usize]
}

#[inline]
fn is_whitespace(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | 0x0b | 0x0c)
}

#[inline]
fn is_newline(c: u8) -> bool {
    c == b'\n' || c == b'\r'
}

/// Go `strconv.ParseInt(s, base, 0)` succeeds on the digits, underscores removed.
fn fits_int(digits: &[u8], base: u32) -> bool {
    let mut value: u64 = 0;
    for &c in digits {
        if c == b'_' {
            continue;
        }
        let Some(digit) = (c as char).to_digit(base) else {
            return false;
        };
        match value
            .checked_mul(base as u64)
            .and_then(|v| v.checked_add(digit as u64))
        {
            Some(v) => value = v,
            None => return false,
        }
    }
    value <= i64::MAX as u64
}

fn keyword<const PHP8: bool>(word: &[u8]) -> Option<TokenId> {
    let len = word.len();
    if !(2..=15).contains(&len) {
        return None;
    }
    let mut buf = [0u8; 15];
    for (dst, src) in buf.iter_mut().zip(word) {
        *dst = src.to_ascii_lowercase();
    }
    let id = match &buf[..len] {
        b"abstract" => TokenId::T_ABSTRACT,
        b"array" => TokenId::T_ARRAY,
        b"as" => TokenId::T_AS,
        b"break" => TokenId::T_BREAK,
        b"callable" => TokenId::T_CALLABLE,
        b"case" => TokenId::T_CASE,
        b"catch" => TokenId::T_CATCH,
        b"class" => TokenId::T_CLASS,
        b"clone" => TokenId::T_CLONE,
        b"const" => TokenId::T_CONST,
        b"continue" => TokenId::T_CONTINUE,
        b"declare" => TokenId::T_DECLARE,
        b"default" => TokenId::T_DEFAULT,
        b"do" => TokenId::T_DO,
        b"echo" => TokenId::T_ECHO,
        b"else" => TokenId::T_ELSE,
        b"elseif" => TokenId::T_ELSEIF,
        b"empty" => TokenId::T_EMPTY,
        b"enddeclare" => TokenId::T_ENDDECLARE,
        b"endfor" => TokenId::T_ENDFOR,
        b"endforeach" => TokenId::T_ENDFOREACH,
        b"endif" => TokenId::T_ENDIF,
        b"endswitch" => TokenId::T_ENDSWITCH,
        b"endwhile" => TokenId::T_ENDWHILE,
        b"eval" => TokenId::T_EVAL,
        b"exit" | b"die" => TokenId::T_EXIT,
        b"extends" => TokenId::T_EXTENDS,
        b"final" => TokenId::T_FINAL,
        b"finally" => TokenId::T_FINALLY,
        b"for" => TokenId::T_FOR,
        b"foreach" => TokenId::T_FOREACH,
        b"function" | b"cfunction" => TokenId::T_FUNCTION,
        b"fn" => TokenId::T_FN,
        b"global" => TokenId::T_GLOBAL,
        b"goto" => TokenId::T_GOTO,
        b"if" => TokenId::T_IF,
        b"isset" => TokenId::T_ISSET,
        b"implements" => TokenId::T_IMPLEMENTS,
        b"instanceof" => TokenId::T_INSTANCEOF,
        b"insteadof" => TokenId::T_INSTEADOF,
        b"interface" => TokenId::T_INTERFACE,
        b"list" => TokenId::T_LIST,
        b"namespace" => TokenId::T_NAMESPACE,
        b"private" => TokenId::T_PRIVATE,
        b"public" => TokenId::T_PUBLIC,
        b"print" => TokenId::T_PRINT,
        b"protected" => TokenId::T_PROTECTED,
        b"readonly" if PHP8 => TokenId::T_READONLY,
        b"return" => TokenId::T_RETURN,
        b"static" => TokenId::T_STATIC,
        b"switch" => TokenId::T_SWITCH,
        b"match" if PHP8 => TokenId::T_MATCH,
        b"throw" => TokenId::T_THROW,
        b"trait" => TokenId::T_TRAIT,
        b"try" => TokenId::T_TRY,
        b"unset" => TokenId::T_UNSET,
        b"use" => TokenId::T_USE,
        b"var" => TokenId::T_VAR,
        b"while" => TokenId::T_WHILE,
        b"yield" => TokenId::T_YIELD,
        b"include" => TokenId::T_INCLUDE,
        b"include_once" => TokenId::T_INCLUDE_ONCE,
        b"require" => TokenId::T_REQUIRE,
        b"require_once" => TokenId::T_REQUIRE_ONCE,
        b"__class__" => TokenId::T_CLASS_C,
        b"__dir__" => TokenId::T_DIR,
        b"__file__" => TokenId::T_FILE,
        b"__function__" => TokenId::T_FUNC_C,
        b"__line__" => TokenId::T_LINE,
        b"__namespace__" => TokenId::T_NS_C,
        b"__method__" => TokenId::T_METHOD_C,
        b"__trait__" => TokenId::T_TRAIT_C,
        b"__halt_compiler" => TokenId::T_HALT_COMPILER,
        b"new" => TokenId::T_NEW,
        b"and" => TokenId::T_LOGICAL_AND,
        b"or" => TokenId::T_LOGICAL_OR,
        b"xor" => TokenId::T_LOGICAL_XOR,
        _ => return None,
    };
    Some(id)
}

fn cast<const PHP8: bool>(word: &[u8]) -> Option<TokenId> {
    let len = word.len();
    if !(3..=7).contains(&len) {
        return None;
    }
    let mut buf = [0u8; 7];
    for (dst, src) in buf.iter_mut().zip(word) {
        *dst = src.to_ascii_lowercase();
    }
    let id = match &buf[..len] {
        b"array" => TokenId::T_ARRAY_CAST,
        b"bool" | b"boolean" => TokenId::T_BOOL_CAST,
        b"double" | b"float" | b"real" => TokenId::T_DOUBLE_CAST,
        b"int" | b"integer" => TokenId::T_INT_CAST,
        b"object" => TokenId::T_OBJECT_CAST,
        b"string" | b"binary" => TokenId::T_STRING_CAST,
        b"unset" => TokenId::T_UNSET_CAST,
        b"void" if PHP8 => TokenId::T_VOID_CAST,
        _ => return None,
    };
    Some(id)
}

/// PHP lexer shared by the php8 (`PHP8 = true`) and legacy php5/php7 parsers.
pub(crate) struct GenericLexer<'a, const PHP8: bool> {
    arena: &'a Arena,
    data: &'a [u8],
    /// Free-floating tokens collected for the next token.
    skipped: Vec<Token<'a>>,
    /// Flexible heredoc closing labels, PHP 7.3 and later.
    flexible_heredoc: bool,
    p: usize,
    ts: usize,
    te: usize,
    state: State,
    /// The Go `lex.cs`: ragel only stores the state on some transitions, and an
    /// unmatched `}` resumes from this possibly stale value.
    cs: State,
    stack: Vec<State>,
    top: usize,
    heredoc_label: &'a [u8],
    new_lines: NewLines,
    /// Lexer errors in the order the Go lexer reports them.
    pub(crate) errors: Vec<Error>,
}

impl<'a, const PHP8: bool> GenericLexer<'a, PHP8> {
    pub(crate) fn new(arena: &'a Arena, data: &'a [u8], version: Version) -> Self {
        GenericLexer {
            arena,
            data,
            skipped: Vec::new(),
            flexible_heredoc: version >= Version::new(7, 3),
            p: 0,
            ts: 0,
            te: 0,
            state: State::Main,
            cs: State::Main,
            stack: Vec::new(),
            top: 0,
            heredoc_label: &[],
            new_lines: NewLines::new(),
            errors: Vec::new(),
        }
    }

    /// Next token with the whitespace, comments and open tags before it as free-floating
    /// tokens. At the end it returns a token with id 0 and no position, like Go.
    pub(crate) fn lex(&mut self) -> &'a Token<'a> {
        let mut tkn = Token::default();
        loop {
            match self.state {
                State::Error => break,
                State::QuoteResume { .. } => {}
                _ if self.p == self.data.len() => break,
                _ => self.ts = self.p,
            }
            let step = match self.state {
                State::Main => self.lex_main(&mut tkn),
                State::Html => self.lex_html(&mut tkn),
                State::Php => self.lex_php(&mut tkn),
                State::Property => self.lex_property(&mut tkn),
                State::Nowdoc => self.lex_nowdoc(),
                State::Heredoc => self.lex_heredoc(),
                State::Backquote => self.lex_template(b'`', State::Backquote),
                State::Template => self.lex_template(b'"', State::Template),
                State::HeredocEnd => self.lex_heredoc_end(&mut tkn),
                State::StringVar => self.lex_string_var(),
                State::StringVarIndex => self.lex_string_var_index(),
                State::StringVarName => self.lex_string_var_name(),
                State::HaltOpen => self.lex_halt(&mut tkn, b'(', State::HaltClose),
                State::HaltClose => self.lex_halt(&mut tkn, b')', State::HaltSemicolon),
                State::HaltSemicolon => self.lex_halt(&mut tkn, b';', State::HaltEnd),
                State::HaltEnd => self.lex_halt_end(&mut tkn),
                State::QuoteResume { escaped } => self.lex_quote_resume(escaped),
                State::Error => unreachable!(),
            };
            match step {
                Step::Emit(id) => {
                    self.cs = self.state;
                    tkn.id = id;
                    tkn.value = Some(&self.data[self.ts..self.te]);
                    tkn.position = Some(self.position());
                    tkn.free_floating = self.take_skipped();
                    return self.arena.alloc(tkn);
                }
                Step::Continue => {
                    self.ts = 0;
                    if self.p == self.data.len() {
                        self.cs = self.state;
                    }
                }
                Step::Fail => self.state = State::Error,
            }
        }
        tkn.value = Some(&self.data[self.ts..self.te]);
        tkn.free_floating = self.take_skipped();
        self.arena.alloc(tkn)
    }

    /// Moves the collected free-floating tokens into the arena.
    #[inline]
    fn take_skipped(&mut self) -> Option<&'a [Token<'a>]> {
        if self.skipped.is_empty() {
            return None;
        }
        let list = self.arena.alloc_slice_copy(&self.skipped);
        self.skipped.clear();
        Some(list)
    }

    #[inline]
    fn peek(&self, i: usize) -> Option<u8> {
        self.data.get(i).copied()
    }

    #[inline]
    fn is_name_start(&self, i: usize) -> bool {
        self.peek(i).is_some_and(is_varname_first)
    }

    #[inline]
    fn peek_is(&self, i: usize, c: u8) -> bool {
        self.data.get(i) == Some(&c)
    }

    fn position(&self) -> Position {
        Position::new(
            self.new_lines.get_line(self.ts as isize),
            self.new_lines.get_line(self.te as isize - 1),
            self.ts as i32,
            self.te as i32,
        )
    }

    fn error(&mut self, msg: String) {
        let pos = self.position();
        self.errors.push(Error::new(msg, Some(pos)));
    }

    fn unexpected_character(&mut self) {
        let c = self.data[self.te - 1];
        self.error(format!(
            "WARNING: Unexpected character in input: '{}' (ASCII={})",
            c as char, c
        ));
    }

    /// The Go `new_line` action for the byte at `i`.
    #[inline]
    fn nl(&mut self, i: usize) {
        let c = self.data[i];
        if c == b'\n' || (c == b'\r' && !self.peek_is(i + 1, b'\n')) {
            self.new_lines.append(i + 1);
        }
    }

    #[inline]
    fn emit(&mut self, end: usize, id: TokenId) -> Step {
        self.te = end;
        self.p = end;
        Step::Emit(id)
    }

    #[inline]
    fn emit_char(&mut self, end: usize) -> Step {
        let c = self.data[self.ts];
        self.emit(end, TokenId::char(c))
    }

    /// Adds `data[ts..end]` as a free-floating token and goes on scanning.
    fn skip(&mut self, _tkn: &mut Token<'a>, end: usize, id: TokenId) -> Step {
        self.te = end;
        self.p = end;
        let skipped = Token {
            id,
            value: Some(&self.data[self.ts..self.te]),
            position: Some(self.position()),
            free_floating: None,
        };
        self.skipped.push(skipped);
        Step::Continue
    }

    /// Matches nothing of the current token: the rescan starts at `ts` in `state`.
    fn rescan(&mut self, state: State) -> Step {
        self.cs = state;
        self.rescan_keeping_cs(state)
    }

    /// `rescan` for a ragel `fgoto`, which does not store the state.
    fn rescan_keeping_cs(&mut self, state: State) -> Step {
        self.te = self.ts;
        self.p = self.ts;
        self.state = state;
        Step::Continue
    }

    fn call(&mut self, back: State, next: State) {
        if self.top == self.stack.len() {
            self.stack.push(back);
        } else {
            self.stack[self.top] = back;
        }
        self.top += 1;
        self.state = next;
    }

    /// Go `ret`: an unmatched closing brace keeps the state.
    fn ret(&mut self, count: usize) {
        if self.top == 0 {
            return;
        }
        self.top = self.top.saturating_sub(count);
        self.state = self.stack[self.top];
    }

    /// ragel `fret`.
    fn fret(&mut self) {
        self.top -= 1;
        self.state = self.stack[self.top];
        self.cs = self.state;
    }

    /// End of `whitespace_line*` from `i`.
    #[inline]
    fn scan_whitespace(&mut self, mut i: usize) -> usize {
        let data = self.data;
        while i < data.len() && WHITESPACE_LINE[data[i] as usize] {
            if is_newline(data[i]) {
                self.nl(i);
            }
            i += 1;
        }
        i
    }

    /// End of an optional newline at `i`.
    fn scan_optional_newline(&mut self, i: usize) -> usize {
        match self.peek(i) {
            Some(b'\r') => {
                self.nl(i);
                if self.peek_is(i + 1, b'\n') {
                    self.nl(i + 1);
                    i + 2
                } else {
                    i + 1
                }
            }
            Some(b'\n') => {
                self.nl(i);
                i + 1
            }
            _ => i,
        }
    }

    #[inline]
    fn scan_varname(&self, mut i: usize) -> usize {
        let data = self.data;
        i += 1;
        while i < data.len() && is_varname(data[i]) {
            i += 1;
        }
        i
    }

    /// End of `('\\' varname)*` from `i`.
    fn scan_name_tail(&self, mut i: usize) -> usize {
        while self.peek_is(i, b'\\') && self.peek(i + 1).is_some_and(is_varname_first) {
            i = self.scan_varname(i + 1);
        }
        i
    }

    /// End of `[digits]+('_'[digits]+)*` from `i`, which must hold a digit.
    fn scan_digits(&self, mut i: usize, digit: DigitClass) -> usize {
        let data = self.data;
        loop {
            while i < data.len() && digit(&data[i]) {
                i += 1;
            }
            if self.peek_is(i, b'_') && self.peek(i + 1).is_some_and(|c| digit(&c)) {
                i += 1;
            } else {
                return i;
            }
        }
    }

    fn is_escaped(&self, i: usize) -> bool {
        let backslashes = self.data[..i]
            .iter()
            .rev()
            .take_while(|&&c| c == b'\\')
            .count();
        backslashes % 2 == 1
    }

    /// Go `isNotStringVar`, including its out-of-range panic at the last byte.
    fn is_not_string_var(&self, i: usize) -> bool {
        let data = self.data;
        if data[i] == b'$' && (data[i + 1] == b'{' || is_varname_first(data[i + 1])) {
            return self.is_escaped(i);
        }
        if data[i] == b'{' && data[i + 1] == b'$' {
            return self.is_escaped(i);
        }
        true
    }

    /// Go `isHeredocEnd`: the offset the cursor ends up at when a closing label is at `i`.
    fn heredoc_end_at(&self, i: usize) -> Option<usize> {
        if self.flexible_heredoc {
            self.heredoc_end_since_73(i)
        } else {
            self.heredoc_end_before_73(i)
        }
    }

    fn heredoc_end_before_73(&self, i: usize) -> Option<usize> {
        let data = self.data;
        if !is_newline(data[i - 1]) {
            return None;
        }
        let end = i + self.heredoc_label.len();
        if data.len() < end {
            return None;
        }
        if data.len() > end && !matches!(data[end], b';' | b'\r' | b'\n') {
            return None;
        }
        if data.len() > end + 1 && data[end] == b';' && !is_newline(data[end + 1]) {
            return None;
        }
        (&data[i..end] == self.heredoc_label).then_some(i)
    }

    fn heredoc_end_since_73(&self, mut i: usize) -> Option<usize> {
        let data = self.data;
        if !is_newline(data[i - 1]) {
            return None;
        }
        if i == data.len() {
            return None;
        }
        // like Go, indentation running to the end of input panics
        while data[i] == b' ' || data[i] == b'\t' {
            i += 1;
        }
        let end = i + self.heredoc_label.len();
        if data.len() < end {
            return None;
        }
        if data.len() > end && is_varname(data[end]) {
            return None;
        }
        (&data[i..end] == self.heredoc_label).then_some(i)
    }

    fn lex_main(&mut self, tkn: &mut Token<'a>) -> Step {
        let data = self.data;
        let p0 = self.p;
        if data[p0] == b'#'
            && self.peek_is(p0 + 1, b'!')
            && let Some(offset) = data[p0 + 2..].iter().position(|&c| is_newline(c))
        {
            let end = self.scan_optional_newline(p0 + 2 + offset);
            return self.skip(tkn, end, TokenId::T_COMMENT);
        }
        self.rescan(State::Html)
    }

    fn lex_html(&mut self, tkn: &mut Token<'a>) -> Step {
        let data = self.data;
        let p0 = self.p;
        if data[p0] == b'<' && self.peek_is(p0 + 1, b'?') {
            if data.len() > p0 + 5
                && data[p0 + 2..p0 + 5].eq_ignore_ascii_case(b"php")
                && matches!(data[p0 + 5], b' ' | b'\t' | b'\r' | b'\n')
            {
                self.scan_optional_newline(p0 + 5);
                self.state = State::Php;
                self.cs = State::Php;
                return self.skip(tkn, p0 + 5, TokenId::T_OPEN_TAG);
            }
            if self.peek_is(p0 + 2, b'=') {
                self.state = State::Php;
                return self.emit(p0 + 3, TokenId::T_ECHO);
            }
            let mut end = p0 + 2;
            if PHP8 && data.len() - end == 3 && data[end..].eq_ignore_ascii_case(b"php") {
                end += 3;
            }
            self.state = State::Php;
            self.cs = State::Php;
            return self.skip(tkn, end, TokenId::T_OPEN_TAG);
        }

        let mut i = p0;
        while i < data.len() {
            let c = data[i];
            if is_newline(c) {
                self.nl(i);
            }
            i += 1;
            if c == b'<' && self.peek_is(i, b'?') {
                break;
            }
        }
        if data[i - 1] == b'<' {
            i -= 1;
        }
        self.emit(i, TokenId::T_INLINE_HTML)
    }

    fn lex_php(&mut self, tkn: &mut Token<'a>) -> Step {
        let data = self.data;
        let p0 = self.p;
        let c = data[p0];
        let c1 = self.peek(p0 + 1);
        let c2 = self.peek(p0 + 2);
        match c {
            b' ' | b'\t' | 0x0b | 0x0c | b'\r' | b'\n' => {
                let end = self.scan_whitespace(p0);
                self.skip(tkn, end, TokenId::T_WHITESPACE)
            }
            b'?' => match c1 {
                Some(b'>') => {
                    let end = self.scan_optional_newline(p0 + 2);
                    self.state = State::Html;
                    self.emit(end, TokenId::char(b';'))
                }
                Some(b'?') if c2 == Some(b'=') => self.emit(p0 + 3, TokenId::T_COALESCE_EQUAL),
                Some(b'?') => self.emit(p0 + 2, TokenId::T_COALESCE),
                Some(b'-') if PHP8 && c2 == Some(b'>') => {
                    self.state = State::Property;
                    self.emit(p0 + 3, TokenId::T_NULLSAFE_OBJECT_OPERATOR)
                }
                _ => self.emit_char(p0 + 1),
            },
            b';' => {
                let i = self.scan_whitespace(p0 + 1);
                if self.peek_is(i, b'?') && self.peek_is(i + 1, b'>') {
                    let end = self.scan_optional_newline(i + 2);
                    self.state = State::Html;
                    return self.emit(end, TokenId::char(b';'));
                }
                self.emit_char(p0 + 1)
            }
            b'0'..=b'9' => self.lex_number(p0),
            b'.' => match c1 {
                Some(b'0'..=b'9') => self.lex_number(p0),
                Some(b'.') if c2 == Some(b'.') => self.emit(p0 + 3, TokenId::T_ELLIPSIS),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_CONCAT_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'\\' => {
                if PHP8 && c1.is_some_and(is_varname_first) {
                    let end = self.scan_name_tail(p0);
                    self.emit(end, TokenId::T_NAME_FULLY_QUALIFIED)
                } else {
                    self.emit(p0 + 1, TokenId::T_NS_SEPARATOR)
                }
            }
            b'$' => {
                if c1.is_some_and(is_varname_first) {
                    let end = self.scan_varname(p0 + 1);
                    self.emit(end, TokenId::T_VARIABLE)
                } else {
                    self.emit_char(p0 + 1)
                }
            }
            b'#' => {
                if !PHP8 {
                    self.line_comment(tkn, p0 + 1)
                } else if c1 == Some(b'[') {
                    self.emit(p0 + 2, TokenId::T_ATTRIBUTE)
                } else if c1.is_none() {
                    self.skip(tkn, p0 + 1, TokenId::T_COMMENT)
                } else {
                    self.line_comment(tkn, p0 + 2)
                }
            }
            b'/' => match c1 {
                Some(b'/') => self.line_comment(tkn, p0 + 2),
                Some(b'*') => match self.block_comment_end(p0 + 2) {
                    Some(end) => self.block_comment(tkn, end),
                    None => self.emit_char(p0 + 1),
                },
                Some(b'=') => self.emit(p0 + 2, TokenId::T_DIV_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'*' => match c1 {
                Some(b'*') if c2 == Some(b'=') => self.emit(p0 + 3, TokenId::T_POW_EQUAL),
                Some(b'*') => self.emit(p0 + 2, TokenId::T_POW),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_MUL_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'<' => match c1 {
                Some(b'<') => {
                    if c2 == Some(b'<')
                        && let Some(step) = self.heredoc_start(p0)
                    {
                        return step;
                    }
                    if c2 == Some(b'=') {
                        self.emit(p0 + 3, TokenId::T_SL_EQUAL)
                    } else {
                        self.emit(p0 + 2, TokenId::T_SL)
                    }
                }
                Some(b'=') if c2 == Some(b'>') => self.emit(p0 + 3, TokenId::T_SPACESHIP),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_IS_SMALLER_OR_EQUAL),
                Some(b'>') => self.emit(p0 + 2, TokenId::T_IS_NOT_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'>' => match c1 {
                Some(b'>') if c2 == Some(b'=') => self.emit(p0 + 3, TokenId::T_SR_EQUAL),
                Some(b'>') => self.emit(p0 + 2, TokenId::T_SR),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_IS_GREATER_OR_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'=' => match c1 {
                Some(b'=') if c2 == Some(b'=') => self.emit(p0 + 3, TokenId::T_IS_IDENTICAL),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_IS_EQUAL),
                Some(b'>') => self.emit(p0 + 2, TokenId::T_DOUBLE_ARROW),
                _ => self.emit_char(p0 + 1),
            },
            b'!' => match c1 {
                Some(b'=') if c2 == Some(b'=') => self.emit(p0 + 3, TokenId::T_IS_NOT_IDENTICAL),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_IS_NOT_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'&' => match c1 {
                Some(b'&') => self.emit(p0 + 2, TokenId::T_BOOLEAN_AND),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_AND_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'|' => match c1 {
                Some(b'|') => self.emit(p0 + 2, TokenId::T_BOOLEAN_OR),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_OR_EQUAL),
                Some(b'>') if PHP8 => self.emit(p0 + 2, TokenId::T_PIPE),
                _ => self.emit_char(p0 + 1),
            },
            b'+' => match c1 {
                Some(b'+') => self.emit(p0 + 2, TokenId::T_INC),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_PLUS_EQUAL),
                _ => self.emit_char(p0 + 1),
            },
            b'-' => match c1 {
                Some(b'-') => self.emit(p0 + 2, TokenId::T_DEC),
                Some(b'=') => self.emit(p0 + 2, TokenId::T_MINUS_EQUAL),
                Some(b'>') => {
                    self.state = State::Property;
                    self.emit(p0 + 2, TokenId::T_OBJECT_OPERATOR)
                }
                _ => self.emit_char(p0 + 1),
            },
            b'^' if c1 == Some(b'=') => self.emit(p0 + 2, TokenId::T_XOR_EQUAL),
            b'%' if c1 == Some(b'=') => self.emit(p0 + 2, TokenId::T_MOD_EQUAL),
            b':' if c1 == Some(b':') => self.emit(p0 + 2, TokenId::T_PAAMAYIM_NEKUDOTAYIM),
            b'(' => match self.scan_cast(p0) {
                Some((end, id)) => self.emit(end, id),
                None => self.emit_char(p0 + 1),
            },
            b',' | b'[' | b']' | b')' | b'~' | b'@' | b'^' | b'%' | b':' => self.emit_char(p0 + 1),
            b'{' => {
                self.call(State::Php, State::Php);
                self.emit(p0 + 1, TokenId::char(b'{'))
            }
            b'}' => {
                if self.top == 0 {
                    // Go leaves `cs` alone, so the next call resumes wherever it last pointed
                    self.state = self.cs;
                } else {
                    self.ret(1);
                }
                self.emit(p0 + 1, TokenId::char(b'}'))
            }
            b'\'' => match self.scan_single_quoted(p0 + 1) {
                Ok(end) => self.emit(end, TokenId::T_CONSTANT_ENCAPSED_STRING),
                Err(escaped) => {
                    // ragel stored the string state it was in at the end of input
                    self.cs = State::QuoteResume { escaped };
                    self.unexpected(p0)
                }
            },
            b'"' => match self.scan_constant_string(p0) {
                Some(end) => self.emit(end, TokenId::T_CONSTANT_ENCAPSED_STRING),
                None => {
                    self.state = State::Template;
                    self.emit(p0 + 1, TokenId::char(b'"'))
                }
            },
            b'`' => {
                self.state = State::Backquote;
                self.emit(p0 + 1, TokenId::char(b'`'))
            }
            b'b' | b'B' if c1 == Some(b'"') => match self.scan_constant_string(p0 + 1) {
                Some(end) => self.emit(end, TokenId::T_CONSTANT_ENCAPSED_STRING),
                None => self.emit(p0 + 1, TokenId::T_STRING),
            },
            b'b' | b'B' if c1 == Some(b'<') && c2 == Some(b'<') => {
                match self.heredoc_start(p0 + 1) {
                    Some(step) => step,
                    None => self.emit(p0 + 1, TokenId::T_STRING),
                }
            }
            _ if is_varname_first(c) => self.lex_identifier(p0),
            _ => self.unexpected(p0),
        }
    }

    /// `any_line` catch-all: reports the byte and goes on after it.
    fn unexpected(&mut self, p0: usize) -> Step {
        self.te = p0 + 1;
        self.p = p0 + 1;
        self.unexpected_character();
        Step::Continue
    }

    fn lex_identifier(&mut self, p0: usize) -> Step {
        let data = self.data;
        let end = self.scan_varname(p0);
        let word = &data[p0..end];
        if PHP8 {
            let name_end = self.scan_name_tail(end);
            if name_end > end {
                let id = if word.eq_ignore_ascii_case(b"namespace") {
                    TokenId::T_NAME_RELATIVE
                } else {
                    TokenId::T_NAME_QUALIFIED
                };
                return self.emit(name_end, id);
            }
        }
        let Some(id) = keyword::<PHP8>(word) else {
            return self.emit(end, TokenId::T_STRING);
        };
        match id {
            TokenId::T_PRIVATE | TokenId::T_PUBLIC | TokenId::T_PROTECTED
                if PHP8
                    && data.len() >= end + 5
                    && data[end..end + 5].eq_ignore_ascii_case(b"(set)") =>
            {
                let id = match id {
                    TokenId::T_PRIVATE => TokenId::T_PRIVATE_SET,
                    TokenId::T_PUBLIC => TokenId::T_PUBLIC_SET,
                    _ => TokenId::T_PROTECTED_SET,
                };
                self.emit(end + 5, id)
            }
            TokenId::T_YIELD => {
                let i = self.scan_whitespace(end);
                if i > end && data.len() >= i + 4 && data[i..i + 4].eq_ignore_ascii_case(b"from") {
                    self.emit(i + 4, TokenId::T_YIELD_FROM)
                } else {
                    self.emit(end, id)
                }
            }
            TokenId::T_HALT_COMPILER => {
                self.state = State::HaltOpen;
                self.emit(end, id)
            }
            _ => self.emit(end, id),
        }
    }

    fn lex_number(&mut self, p0: usize) -> Step {
        let data = self.data;
        let is_dec: DigitClass = u8::is_ascii_digit;
        if data[p0] == b'0' {
            let prefixed: Option<(DigitClass, u32)> = match self.peek(p0 + 1) {
                Some(b'x') => Some((u8::is_ascii_hexdigit, 16)),
                Some(b'b') => Some((|c| matches!(c, b'0' | b'1'), 2)),
                Some(b'o' | b'O') if PHP8 => Some((|c| matches!(c, b'0'..=b'7'), 8)),
                _ => None,
            };
            if let Some((digit, base)) = prefixed
                && self.peek(p0 + 2).is_some_and(|c| digit(&c))
            {
                let end = self.scan_digits(p0 + 2, digit);
                return self.emit_int(p0 + 2, end, base);
            }
        }

        let int_end = is_dec(&data[p0]).then(|| self.scan_digits(p0, is_dec));
        let after_int = int_end.unwrap_or(p0);
        let mut dnum_end = None;
        if self.peek_is(after_int, b'.') {
            if self.peek(after_int + 1).is_some_and(|c| c.is_ascii_digit()) {
                dnum_end = Some(self.scan_digits(after_int + 1, is_dec));
            } else if int_end.is_some() {
                dnum_end = Some(after_int + 1);
            }
        }
        let mantissa_end = dnum_end.or(int_end).expect("number start");
        if matches!(self.peek(mantissa_end), Some(b'e' | b'E')) {
            let mut i = mantissa_end + 1;
            if matches!(self.peek(i), Some(b'+' | b'-')) {
                i += 1;
            }
            if self.peek(i).is_some_and(|c| c.is_ascii_digit()) {
                let end = self.scan_digits(i, is_dec);
                return self.emit(end, TokenId::T_DNUMBER);
            }
        }
        if let Some(end) = dnum_end {
            return self.emit(end, TokenId::T_DNUMBER);
        }
        let base = if data[p0] == b'0' { 8 } else { 10 };
        self.emit_int(p0, mantissa_end, base)
    }

    /// An integer literal is `T_DNUMBER` when Go cannot parse it into an int64.
    fn emit_int(&mut self, digits_start: usize, end: usize, base: u32) -> Step {
        let id = if fits_int(&self.data[digits_start..end], base) {
            TokenId::T_LNUMBER
        } else {
            TokenId::T_DNUMBER
        };
        self.emit(end, id)
    }

    /// `(` whitespace* type whitespace* `)`.
    fn scan_cast(&self, p0: usize) -> Option<(usize, TokenId)> {
        let data = self.data;
        let mut i = p0 + 1;
        while i < data.len() && is_whitespace(data[i]) {
            i += 1;
        }
        let word_start = i;
        while i < data.len() && data[i].is_ascii_alphabetic() {
            i += 1;
        }
        let id = cast::<PHP8>(&data[word_start..i])?;
        while i < data.len() && is_whitespace(data[i]) {
            i += 1;
        }
        (self.peek(i) == Some(b')')).then_some((i + 1, id))
    }

    /// End of a single or double quoted string without variables starting at `i`.
    fn scan_constant_string(&mut self, i: usize) -> Option<usize> {
        #[derive(Clone, Copy)]
        enum Quoted {
            Plain,
            AfterBrace,
            AfterDollar,
        }

        let data = self.data;
        let mut j = i + 1;
        if data[i] == b'\'' {
            return self.scan_single_quoted(j).ok();
        }

        let mut state = Quoted::Plain;
        loop {
            let c = *data.get(j)?;
            match c {
                b'"' => return Some(j + 1),
                b'\\' => {
                    j += 1;
                    if is_newline(*data.get(j)?) {
                        self.nl(j);
                    }
                    state = Quoted::Plain;
                }
                b'\r' | b'\n' => {
                    self.nl(j);
                    state = Quoted::Plain;
                }
                b'$' => match state {
                    Quoted::AfterBrace => return None,
                    _ => state = Quoted::AfterDollar,
                },
                b'{' => match state {
                    Quoted::AfterDollar => return None,
                    Quoted::AfterBrace => state = Quoted::Plain,
                    Quoted::Plain => state = Quoted::AfterBrace,
                },
                _ => {
                    if matches!(state, Quoted::AfterDollar) && is_varname_first(c) {
                        return None;
                    }
                    state = Quoted::Plain;
                }
            }
            j += 1;
        }
    }

    /// End of a single quoted string body from `i`, or whether input ended after a backslash.
    fn scan_single_quoted(&mut self, start: usize) -> Result<usize, bool> {
        let data = self.data;
        let mut i = start;
        let result = loop {
            match memchr::memchr2(b'\\', b'\'', &data[i..]) {
                None => break Err(false),
                Some(offset) if data[i + offset] == b'\'' => break Ok(i + offset + 1),
                // a backslash escapes the next byte
                Some(offset) if i + offset + 1 >= data.len() => break Err(true),
                Some(offset) => i += offset + 2,
            }
        };
        self.nl_range(start, result.unwrap_or(data.len()));
        result
    }

    /// The Go `new_line` action for every line break in `data[from..to]`.
    #[inline]
    fn nl_range(&mut self, from: usize, to: usize) {
        for offset in memchr::memchr2_iter(b'\n', b'\r', &self.data[from..to]) {
            self.nl(from + offset);
        }
    }

    /// Resumes the string body after a stale `cs`: a closing quote ends a string token
    /// starting at the stale `ts`, otherwise the byte before `te` is reported.
    fn lex_quote_resume(&mut self, escaped: bool) -> Step {
        let start = self.p;
        let mut i = start;
        let data = self.data;
        let mut escaped = escaped;
        while i < data.len() {
            let c = data[i];
            if is_newline(c) {
                self.nl(i);
            }
            if escaped {
                escaped = false;
            } else if c == b'\\' {
                escaped = true;
            } else if c == b'\'' {
                self.state = State::Php;
                return self.emit(i + 1, TokenId::T_CONSTANT_ENCAPSED_STRING);
            }
            i += 1;
        }
        self.cs = State::QuoteResume { escaped };
        self.state = State::Php;
        self.p = self.te;
        self.unexpected_character();
        Step::Continue
    }

    /// `<<<` [ \t]* label newline at `i`; `None` when it does not match.
    fn heredoc_start(&mut self, i: usize) -> Option<Step> {
        let data = self.data;
        if !data[i..].starts_with(b"<<<") {
            return None;
        }
        let mut j = i + 3;
        while j < data.len() && matches!(data[j], b' ' | b'\t') {
            j += 1;
        }
        let quote = match self.peek(j)? {
            q @ (b'\'' | b'"') => {
                j += 1;
                Some(q)
            }
            _ => None,
        };
        if !self.peek(j).is_some_and(is_varname_first) {
            return None;
        }
        let label_start = j;
        j = self.scan_varname(j);
        let label_end = j;
        if let Some(q) = quote {
            if !self.peek_is(j, q) {
                return None;
            }
            j += 1;
        }
        if !self.peek(j).is_some_and(is_newline) {
            return None;
        }
        let end = self.scan_optional_newline(j);

        self.heredoc_label = &data[label_start..label_end];
        self.te = end;
        self.p = end;
        if self.heredoc_end_at(end).is_some() {
            self.state = State::HeredocEnd;
        } else if data[label_start - 1] == b'\'' {
            self.state = State::Nowdoc;
        } else {
            self.state = State::Heredoc;
        }
        Some(Step::Emit(TokenId::T_START_HEREDOC))
    }

    /// `line_comment` body from `i` up to a newline or `?>`.
    fn line_comment(&mut self, tkn: &mut Token<'a>, mut i: usize) -> Step {
        let data = self.data;
        // ends after the first line break, or before a closing tag
        loop {
            let Some(offset) = memchr::memchr3(b'\n', b'\r', b'?', &data[i..]) else {
                i = data.len();
                break;
            };
            i += offset;
            if data[i] == b'?' {
                if self.peek_is(i + 1, b'>') {
                    break;
                }
                i += 1;
                continue;
            }
            self.nl(i);
            if data[i] == b'\r' && self.peek_is(i + 1, b'\n') {
                i += 1;
                self.nl(i);
            }
            i += 1;
            break;
        }
        if data[self.ts..i].ends_with(b"?>") {
            i -= 2;
        }
        self.skip(tkn, i, TokenId::T_COMMENT)
    }

    /// End of a block comment whose body starts at `i`, if it is closed.
    fn block_comment_end(&mut self, i: usize) -> Option<usize> {
        let data = self.data;
        let end = memchr::memmem::find(&data[i..], b"*/").map(|offset| i + offset + 2);
        self.nl_range(i, end.unwrap_or(data.len()));
        end
    }

    fn block_comment(&mut self, tkn: &mut Token<'a>, end: usize) -> Step {
        let id = if end - self.ts > 4 && self.data[self.ts..].starts_with(b"/**") {
            TokenId::T_DOC_COMMENT
        } else {
            TokenId::T_COMMENT
        };
        self.skip(tkn, end, id)
    }

    fn lex_property(&mut self, tkn: &mut Token<'a>) -> Step {
        let p0 = self.p;
        let c = self.data[p0];
        if WHITESPACE_LINE[c as usize] {
            let end = self.scan_whitespace(p0);
            return self.skip(tkn, end, TokenId::T_WHITESPACE);
        }
        if c == b'-' && self.peek_is(p0 + 1, b'>') {
            return self.emit(p0 + 2, TokenId::T_OBJECT_OPERATOR);
        }
        if PHP8 && c == b'?' && self.peek_is(p0 + 1, b'-') && self.peek_is(p0 + 2, b'>') {
            return self.emit(p0 + 3, TokenId::T_NULLSAFE_OBJECT_OPERATOR);
        }
        if is_varname_first(c) {
            let end = self.scan_varname(p0);
            self.state = State::Php;
            return self.emit(end, TokenId::T_STRING);
        }
        self.rescan_keeping_cs(State::Php)
    }

    fn lex_nowdoc(&mut self) -> Step {
        let data = self.data;
        let mut i = self.p;
        let end = loop {
            if i == data.len() {
                break i;
            }
            if let Some(cursor) = self.heredoc_end_at(i) {
                break cursor;
            }
            if is_newline(data[i]) {
                self.nl(i);
            }
            i += 1;
        };
        if i == self.p {
            return Step::Fail;
        }
        self.state = State::HeredocEnd;
        self.emit(end, TokenId::T_ENCAPSED_AND_WHITESPACE)
    }

    fn lex_heredoc(&mut self) -> Step {
        let data = self.data;
        let p0 = self.p;
        let mut i = p0;
        let end = loop {
            if i == data.len() {
                break i;
            }
            if let Some(cursor) = self.heredoc_end_at(i) {
                break cursor;
            }
            if !self.is_not_string_var(i) {
                break i;
            }
            if is_newline(data[i]) {
                self.nl(i);
            }
            i += 1;
        };
        let text_len = i - p0;

        let c = data[p0];
        let c1 = self.peek(p0 + 1);
        let fixed_len = match (c, c1) {
            (b'{', Some(b'$')) | (b'$', Some(b'{')) => 2,
            (b'$', _) => 1,
            _ => 0,
        };
        if text_len > fixed_len {
            if data.len() > end && data[end] != b'$' && data[end] != b'{' {
                self.state = State::HeredocEnd;
            }
            return self.emit(end, TokenId::T_ENCAPSED_AND_WHITESPACE);
        }
        match (c, c1) {
            (b'{', Some(b'$')) => {
                self.call(State::Heredoc, State::Php);
                self.emit(p0 + 1, TokenId::T_CURLY_OPEN)
            }
            (b'$', Some(b'{')) => {
                self.call(State::Heredoc, State::StringVarName);
                self.emit(p0 + 2, TokenId::T_DOLLAR_OPEN_CURLY_BRACES)
            }
            (b'$', _) => {
                self.call(State::Heredoc, State::StringVar);
                self.te = p0;
                Step::Continue
            }
            _ => Step::Fail,
        }
    }

    /// Double quoted (`quote` = `"`) or backquoted string body.
    fn lex_template(&mut self, quote: u8, state: State) -> Step {
        let data = self.data;
        let p0 = self.p;
        let mut i = p0;
        while i < data.len() {
            if data[i] == quote && !self.is_escaped(i) {
                break;
            }
            if !self.is_not_string_var(i) {
                break;
            }
            if is_newline(data[i]) {
                self.nl(i);
            }
            i += 1;
        }
        let text_len = i - p0;

        let c = data[p0];
        let c1 = self.peek(p0 + 1);
        let fixed_len = match (c, c1) {
            (b'{', Some(b'$')) | (b'$', Some(b'{')) => 2,
            (b'$', Some(n)) if is_varname_first(n) => 2,
            _ if c == quote => 1,
            _ => 0,
        };
        if text_len > fixed_len {
            return self.emit(i, TokenId::T_ENCAPSED_AND_WHITESPACE);
        }
        match (c, c1) {
            (b'{', Some(b'$')) => {
                self.call(state, State::Php);
                self.emit(p0 + 1, TokenId::T_CURLY_OPEN)
            }
            (b'$', Some(b'{')) => {
                self.call(state, State::StringVarName);
                self.emit(p0 + 2, TokenId::T_DOLLAR_OPEN_CURLY_BRACES)
            }
            (b'$', Some(n)) if is_varname_first(n) => {
                self.call(state, State::StringVar);
                self.te = p0;
                Step::Continue
            }
            _ if c == quote => {
                self.state = State::Php;
                self.emit(p0 + 1, TokenId::char(quote))
            }
            _ => Step::Fail,
        }
    }

    fn lex_heredoc_end(&mut self, tkn: &mut Token<'a>) -> Step {
        let p0 = self.p;
        // the indentation of the closing label of an empty heredoc
        let mut indent_end = p0;
        while matches!(self.peek(indent_end), Some(b' ' | b'\t')) {
            indent_end += 1;
        }
        if indent_end > p0 {
            return self.skip(tkn, indent_end, TokenId::T_WHITESPACE);
        }
        if !is_varname_first(self.data[p0]) {
            return Step::Fail;
        }
        let end = self.scan_varname(p0);
        self.state = State::Php;
        self.emit(end, TokenId::T_END_HEREDOC)
    }

    fn lex_string_var(&mut self) -> Step {
        let p0 = self.p;
        let c = self.data[p0];
        if c == b'$' && self.is_name_start(p0 + 1) {
            let end = self.scan_varname(p0 + 1);
            return self.emit(end, TokenId::T_VARIABLE);
        }
        if c == b'-' && self.peek_is(p0 + 1, b'>') && self.is_name_start(p0 + 2) {
            return self.emit(p0 + 2, TokenId::T_OBJECT_OPERATOR);
        }
        if PHP8
            && c == b'?'
            && self.peek_is(p0 + 1, b'-')
            && self.peek_is(p0 + 2, b'>')
            && self.is_name_start(p0 + 3)
        {
            return self.emit(p0 + 3, TokenId::T_NULLSAFE_OBJECT_OPERATOR);
        }
        if is_varname_first(c) {
            let end = self.scan_varname(p0);
            self.ret(1);
            return self.emit(end, TokenId::T_STRING);
        }
        if c == b'[' {
            self.call(State::StringVar, State::StringVarIndex);
            return self.emit(p0 + 1, TokenId::char(b'['));
        }
        self.te = p0;
        self.fret();
        Step::Continue
    }

    fn lex_string_var_index(&mut self) -> Step {
        let data = self.data;
        let p0 = self.p;
        let c = data[p0];
        match c {
            b'0'..=b'9' => {
                let prefixed: Option<DigitClass> = match self.peek(p0 + 1) {
                    Some(b'x') if c == b'0' => Some(u8::is_ascii_hexdigit),
                    Some(b'b') if c == b'0' => Some(|c| matches!(c, b'0' | b'1')),
                    _ => None,
                };
                let end = match prefixed {
                    Some(digit) if self.peek(p0 + 2).is_some_and(|c| digit(&c)) => {
                        self.scan_digits(p0 + 2, digit)
                    }
                    _ => self.scan_digits(p0, u8::is_ascii_digit),
                };
                self.emit(end, TokenId::T_NUM_STRING)
            }
            b'$' if self.peek(p0 + 1).is_some_and(is_varname_first) => {
                let end = self.scan_varname(p0 + 1);
                self.emit(end, TokenId::T_VARIABLE)
            }
            _ if is_varname_first(c) => {
                let end = self.scan_varname(p0);
                self.emit(end, TokenId::T_STRING)
            }
            b' ' | b'\t' | 0x0b | 0x0c | b'\r' | b'\n' | b'\\' | b'\'' | b'#' => {
                let end = if is_newline(c) {
                    self.scan_optional_newline(p0)
                } else {
                    p0 + 1
                };
                self.ret(2);
                self.emit(end, TokenId::T_ENCAPSED_AND_WHITESPACE)
            }
            b']' => {
                self.ret(2);
                self.emit(p0 + 1, TokenId::char(b']'))
            }
            b';' | b':' | b',' | b'.' | b'[' | b'(' | b')' | b'|' | b'/' | b'^' | b'&' | b'+'
            | b'-' | b'*' | b'=' | b'%' | b'!' | b'~' | b'$' | b'<' | b'>' | b'?' | b'@' => {
                self.emit_char(p0 + 1)
            }
            _ => self.unexpected(p0),
        }
    }

    fn lex_string_var_name(&mut self) -> Step {
        let p0 = self.p;
        if is_varname_first(self.data[p0]) {
            let end = self.scan_varname(p0);
            if matches!(self.peek(end), Some(b'[' | b'}')) {
                self.state = State::Php;
                return self.emit(end, TokenId::T_STRING_VARNAME);
            }
        }
        self.rescan(State::Php)
    }

    /// The states after `__halt_compiler` that expect `target`, skipping trivia.
    fn lex_halt(&mut self, tkn: &mut Token<'a>, target: u8, next: State) -> Step {
        let p0 = self.p;
        let c = self.data[p0];
        let c1 = self.peek(p0 + 1);
        if WHITESPACE_LINE[c as usize] {
            let end = self.scan_whitespace(p0);
            return self.skip(tkn, end, TokenId::T_WHITESPACE);
        }
        match (c, c1) {
            (b'/', Some(b'/')) => return self.line_comment(tkn, p0 + 2),
            (b'#', _) if !PHP8 => return self.line_comment(tkn, p0 + 1),
            (b'#', Some(n)) if n != b'[' => return self.line_comment(tkn, p0 + 2),
            (b'/', Some(b'*')) => {
                if let Some(end) = self.block_comment_end(p0 + 2) {
                    return self.block_comment(tkn, end);
                }
            }
            _ => {}
        }
        if c == target {
            self.state = next;
            return self.emit(p0 + 1, TokenId::char(c));
        }
        self.rescan(State::Php)
    }

    fn lex_halt_end(&mut self, tkn: &mut Token<'a>) -> Step {
        let data = self.data;
        for (i, &c) in data.iter().enumerate().skip(self.p) {
            if is_newline(c) {
                self.nl(i);
            }
        }
        self.skip(tkn, data.len(), TokenId::T_HALT_COMPILER)
    }
}
