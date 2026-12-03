/// Source position of a node or token: 1-based lines, 0-based byte offsets.
///
/// Values are `-1` where the Go parser would produce them, e.g. for a node built
/// from an empty list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Position {
    pub start_line: i32,
    pub end_line: i32,
    pub start_pos: i32,
    pub end_pos: i32,
}

impl Position {
    pub fn new(start_line: i32, end_line: i32, start_pos: i32, end_pos: i32) -> Self {
        Position {
            start_line,
            end_line,
            start_pos,
            end_pos,
        }
    }
}
