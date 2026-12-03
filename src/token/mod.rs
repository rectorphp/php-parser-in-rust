use std::borrow::Cow;
use std::fmt;

use crate::position::Position;

mod ids;

/// Token text: borrowed from the source, or owned when a visitor rewrites it.
pub type Bytes<'a> = Cow<'a, [u8]>;

/// Token id. Named tokens start at 57346; single-character tokens use their byte value.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct TokenId(pub i32);

impl TokenId {
    /// Id of a single-character token such as `;`.
    pub const fn char(c: u8) -> TokenId {
        TokenId(c as i32)
    }

    /// Go stringer name, e.g. `T_VARIABLE`, or `ID(59)` for a character token.
    pub fn name(self) -> Cow<'static, str> {
        let index = self.0 - ids::FIRST_NAMED;
        if index >= 0 && (index as usize) < ids::NAMES.len() {
            Cow::Borrowed(ids::NAMES[index as usize])
        } else {
            Cow::Owned(format!("ID({})", self.0))
        }
    }
}

impl fmt::Debug for TokenId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

impl fmt::Display for TokenId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

/// Lexed token with the whitespace and comments that precede it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Token<'a> {
    pub id: TokenId,
    pub value: Option<Bytes<'a>>,
    pub position: Option<Position>,
    pub free_floating: Option<Vec<Token<'a>>>,
}

impl<'a> Token<'a> {
    /// Token text, empty when the token has none.
    pub fn bytes(&self) -> &[u8] {
        self.value.as_deref().unwrap_or(&[])
    }
}
