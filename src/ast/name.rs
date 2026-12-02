use crate::ast::Node;

/// Source text of a name node - a Name, NameFullyQualified or NameRelative
/// joined by "\", a NamePart or Identifier value, or "" for any other node. The
/// leading separator of a fully qualified name is not included.
pub fn to_string(node: &Node<'_>) -> String {
    match node {
        Node::Name(n) => parts_to_string(n.parts.as_deref()),
        Node::NameFullyQualified(n) => parts_to_string(n.parts.as_deref()),
        Node::NameRelative(n) => parts_to_string(n.parts.as_deref()),
        Node::NamePart(n) => lossy(n.value.as_deref()),
        Node::Identifier(n) => lossy(n.value.as_deref()),
        _ => String::new(),
    }
}

fn lossy(value: Option<&[u8]>) -> String {
    String::from_utf8_lossy(value.unwrap_or_default()).into_owned()
}

fn parts_to_string(parts: Option<&[Node<'_>]>) -> String {
    let mut segments = Vec::new();
    for part in parts.unwrap_or_default() {
        if let Node::NamePart(name_part) = part {
            segments.push(lossy(name_part.value.as_deref()));
        }
    }
    segments.join("\\")
}

const RESERVED_TYPES: [&str; 17] = [
    "int", "float", "string", "bool", "void", "array", "iterable", "callable", "object", "mixed",
    "never", "null", "false", "true", "self", "static", "parent",
];

/// Whether `name` is a PHP reserved type keyword (a scalar, array, callable,
/// void, never, mixed, or a self/static/parent relative type), matched
/// case-insensitively. Such a name is a builtin type, not a class reference.
pub fn is_reserved_type(name: &str) -> bool {
    RESERVED_TYPES
        .iter()
        .any(|reserved| reserved.eq_ignore_ascii_case(name))
}
