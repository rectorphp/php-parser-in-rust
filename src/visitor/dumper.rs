use crate::ast::Node;
use crate::position::Position;
use crate::token::{Bytes, Token};

/// Dumps a tree as Go-literal text, byte-identical to the Go dumper, so dumps
/// of both parsers can be diffed.
#[derive(Default)]
pub struct Dumper {
    out: String,
    pub(crate) indent: usize,
    with_tokens: bool,
    with_positions: bool,
}

impl Dumper {
    pub fn new() -> Self {
        Dumper::default()
    }

    pub fn with_tokens(mut self) -> Self {
        self.with_tokens = true;
        self
    }

    pub fn with_positions(mut self) -> Self {
        self.with_positions = true;
        self
    }

    /// Dump `node` and return the text.
    pub fn dump(mut self, node: &Node<'_>) -> String {
        self.dump_node(node);
        self.out
    }

    pub(crate) fn print(&mut self, indent: usize, text: &str) {
        for _ in 0..indent {
            self.out.push('\t');
        }
        self.out.push_str(text);
    }

    pub(crate) fn dump_vertex(&mut self, key: &str, node: Option<&Node<'_>>) {
        let Some(node) = node else { return };
        self.print(self.indent, key);
        self.out.push_str(": ");
        self.dump_node(node);
    }

    pub(crate) fn dump_vertex_list(&mut self, key: &str, list: Option<&Vec<Node<'_>>>) {
        let Some(list) = list else { return };
        if list.is_empty() {
            self.print(self.indent, &format!("{key}: []ast.Vertex{{}},\n"));
            return;
        }
        self.print(self.indent, &format!("{key}: []ast.Vertex{{\n"));
        self.indent += 1;
        for node in list {
            self.print(self.indent, "");
            self.dump_node(node);
        }
        self.indent -= 1;
        self.print(self.indent, "},\n");
    }

    pub(crate) fn dump_token(&mut self, key: &str, token: Option<&Token<'_>>) {
        if !self.with_tokens {
            return;
        }
        let Some(token) = token else { return };
        if key.is_empty() {
            self.print(self.indent, "{\n");
        } else {
            self.print(self.indent, &format!("{key}: &token.Token{{\n"));
        }
        self.indent += 1;
        if token.id.0 > 0 {
            self.print(self.indent, &format!("ID: token.{},\n", token.id.name()));
        }
        if let Some(value) = &token.value {
            self.print(
                self.indent,
                &format!("Value: []byte({}),\n", go_quote(value)),
            );
        }
        self.dump_position(token.position.as_ref());
        self.dump_token_list("FreeFloating", token.free_floating.as_ref());
        self.indent -= 1;
        self.print(self.indent, "},\n");
    }

    pub(crate) fn dump_token_list(&mut self, key: &str, list: Option<&Vec<Token<'_>>>) {
        if !self.with_tokens {
            return;
        }
        let Some(list) = list else { return };
        if list.is_empty() {
            self.print(self.indent, &format!("{key}: []*token.Token{{}},\n"));
            return;
        }
        self.print(self.indent, &format!("{key}: []*token.Token{{\n"));
        self.indent += 1;
        for token in list {
            self.dump_token("", Some(token));
        }
        self.indent -= 1;
        self.print(self.indent, "},\n");
    }

    pub(crate) fn dump_position(&mut self, position: Option<&Position>) {
        if !self.with_positions {
            return;
        }
        let Some(position) = position else { return };
        self.print(self.indent, "Position: &position.Position{\n");
        self.indent += 1;
        self.print(
            self.indent,
            &format!("StartLine: {},\n", position.start_line),
        );
        self.print(self.indent, &format!("EndLine:   {},\n", position.end_line));
        self.print(
            self.indent,
            &format!("StartPos:  {},\n", position.start_pos),
        );
        self.print(self.indent, &format!("EndPos:    {},\n", position.end_pos));
        self.indent -= 1;
        self.print(self.indent, "},\n");
    }

    pub(crate) fn dump_value(&mut self, key: &str, value: Option<&Bytes<'_>>) {
        let Some(value) = value else { return };
        self.print(
            self.indent,
            &format!("{key}: []byte({}),\n", go_quote(value)),
        );
    }
}

/// Port of Go's `strconv.Quote` applied to `string(bytes)`.
pub fn go_quote(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() + 2);
    out.push('"');
    let mut rest = bytes;
    while !rest.is_empty() {
        let (ch, width) = decode_rune(rest);
        let Some(ch) = ch else {
            out.push_str(&format!("\\x{:02x}", rest[0]));
            rest = &rest[1..];
            continue;
        };
        rest = &rest[width..];
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x07' => out.push_str("\\a"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\x0b' => out.push_str("\\v"),
            c if is_go_printable(c) => out.push(c),
            c if (c as u32) < 0x20 || c == '\x7f' => out.push_str(&format!("\\x{:02x}", c as u32)),
            c if (c as u32) < 0x10000 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push_str(&format!("\\U{:08x}", c as u32)),
        }
    }
    out.push('"');
    out
}

/// Decode one UTF-8 rune like Go's `utf8.DecodeRune`; `None` for an invalid byte.
fn decode_rune(bytes: &[u8]) -> (Option<char>, usize) {
    let width = match bytes[0] {
        0x00..=0x7f => 1,
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return (None, 1),
    };
    if bytes.len() < width {
        return (None, 1);
    }
    match std::str::from_utf8(&bytes[..width]) {
        Ok(s) => (s.chars().next(), width),
        Err(_) => (None, 1),
    }
}

/// Go's `strconv.IsPrint`.
fn is_go_printable(c: char) -> bool {
    use super::isprint_tables::*;
    let r = c as u32;
    if r <= 0xff {
        return (0x20..=0x7e).contains(&r) || ((0xa1..=0xff).contains(&r) && r != 0xad);
    }
    if r < 0x10000 {
        let rr = r as u16;
        let i = IS_PRINT16.partition_point(|&x| x < rr);
        if i >= IS_PRINT16.len() || rr < IS_PRINT16[i & !1] || IS_PRINT16[i | 1] < rr {
            return false;
        }
        let j = IS_NOT_PRINT16.partition_point(|&x| x < rr);
        return j >= IS_NOT_PRINT16.len() || IS_NOT_PRINT16[j] != rr;
    }
    let i = IS_PRINT32.partition_point(|&x| x < r);
    if i >= IS_PRINT32.len() || r < IS_PRINT32[i & !1] || IS_PRINT32[i | 1] < r {
        return false;
    }
    if r >= 0x20000 {
        return true;
    }
    let rr = (r - 0x10000) as u16;
    let j = IS_NOT_PRINT32.partition_point(|&x| x < rr);
    j >= IS_NOT_PRINT32.len() || IS_NOT_PRINT32[j] != rr
}
