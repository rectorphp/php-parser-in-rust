//! Text form of a parse result shared by the fixture tests, the `dump` binary
//! and the Go oracle: the version line plus one line per error.

use std::fmt::Write;

use crate::errors::Error;

/// Meta text in the Go oracle's format.
pub fn render(version: &str, errors: &[Error]) -> String {
    let mut out = format!("version: {version}\n");
    for error in errors {
        match error.pos {
            Some(pos) => writeln!(
                out,
                "error: {} {} {} {} {}",
                pos.start_line,
                pos.end_line,
                pos.start_pos,
                pos.end_pos,
                crate::visitor::dumper::go_quote(error.msg.as_bytes())
            ),
            None => writeln!(
                out,
                "error: nil {}",
                crate::visitor::dumper::go_quote(error.msg.as_bytes())
            ),
        }
        .unwrap();
    }
    out
}
