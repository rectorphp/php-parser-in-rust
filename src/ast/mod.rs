use std::any::Any;
use std::collections::HashMap;
use std::fmt;

mod name;
mod nodes;

pub use name::{is_reserved_type, to_string};
pub use nodes::*;

/// Metadata assigned to a node after parsing, such as a resolved type. The map
/// is allocated lazily, so a node that never gets one costs a single word.
#[derive(Default)]
#[allow(clippy::box_collection)]
pub struct Attributes(Option<Box<HashMap<String, Box<dyn Any>>>>);

impl Attributes {
    /// Store `value` under `key`.
    pub fn set<T: Any>(&mut self, key: impl Into<String>, value: T) {
        self.0
            .get_or_insert_with(Default::default)
            .insert(key.into(), Box::new(value));
    }

    /// Value stored under `key`, if present and of type `T`.
    pub fn get<T: Any>(&self, key: &str) -> Option<&T> {
        self.0.as_ref()?.get(key)?.downcast_ref()
    }

    /// Whether a value is stored under `key`.
    pub fn has(&self, key: &str) -> bool {
        self.0.as_ref().is_some_and(|map| map.contains_key(key))
    }

    pub fn is_empty(&self) -> bool {
        self.0.as_ref().is_none_or(|map| map.is_empty())
    }
}

impl fmt::Debug for Attributes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            None => f.write_str("{}"),
            Some(map) => f.debug_set().entries(map.keys()).finish(),
        }
    }
}
