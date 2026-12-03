use std::fmt;

mod name;
mod nodes;

pub use name::{is_reserved_type, to_string};
pub use nodes::*;

/// Memory block that owns every node, token and list of the trees parsed into
/// it. Dropping it frees them all at once.
pub type Arena = bumpalo::Bump;

/// List allocated in an [`Arena`].
pub type Vec<'a, T> = bumpalo::collections::Vec<'a, T>;

/// Moves a node struct into the arena and wraps it in its [`Node`] variant.
pub trait IntoNode<'a> {
    fn node(self, arena: &'a Arena) -> Node<'a>;
}

/// Metadata assigned to a node after parsing, such as a resolved name. The list
/// is allocated lazily, so a node that never gets one costs a single word.
#[derive(Default)]
pub struct Attributes<'a>(Option<&'a mut Vec<'a, (&'a str, &'a str)>>);

impl<'a> Attributes<'a> {
    /// Store `value` under `key`.
    pub fn set(&mut self, arena: &'a Arena, key: &str, value: &str) {
        let value = &*arena.alloc_str(value);
        let list = self
            .0
            .get_or_insert_with(|| arena.alloc(Vec::new_in(arena)));
        match list.iter_mut().find(|(k, _)| *k == key) {
            Some(entry) => entry.1 = value,
            None => list.push((arena.alloc_str(key), value)),
        }
    }

    /// Value stored under `key`.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        let list = self.0.as_ref()?;
        list.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }

    /// Whether a value is stored under `key`.
    pub fn has(&self, key: &str) -> bool {
        self.get(key).is_some()
    }

    pub fn is_empty(&self) -> bool {
        self.0.as_ref().is_none_or(|list| list.is_empty())
    }
}

impl fmt::Debug for Attributes<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            None => f.write_str("{}"),
            Some(list) => f.debug_set().entries(list.iter().map(|(k, _)| k)).finish(),
        }
    }
}
