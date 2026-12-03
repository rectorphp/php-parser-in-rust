use std::fmt;

use crate::position::Position;

/// Parse error with the position of the token it was reported at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub msg: String,
    pub pos: Option<Position>,
}

impl Error {
    pub fn new(msg: impl Into<String>, pos: Option<Position>) -> Self {
        Error {
            msg: msg.into(),
            pos,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.pos {
            Some(pos) => write!(f, "{} at line {}", self.msg, pos.start_line),
            None => write!(f, "{}", self.msg),
        }
    }
}

impl std::error::Error for Error {}
