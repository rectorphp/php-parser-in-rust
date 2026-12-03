//! Reads the `/** */` doc comment preceding a declaration.

use crate::ast::Node;
use crate::token::{Token, TokenId};

/// The doc comment immediately preceding a declaration node: a class,
/// interface, trait, enum, function, method, property list or class constant
/// list. When several precede it, the closest one wins. None for other nodes.
pub fn get_doc_comment<'n, 'a>(node: &'n Node<'a>) -> Option<&'n Token<'a>> {
    last_doc_comment(leading_tokens(node))
}

/// [`get_doc_comment`] as text, "" when there is none.
pub fn get_doc_comment_text(node: &Node<'_>) -> String {
    get_doc_comment(node)
        .map(|doc| String::from_utf8_lossy(doc.bytes()).into_owned())
        .unwrap_or_default()
}

/// Tokens that may carry the doc comment in their free-floating tokens: each
/// attribute group opener, each modifier and the declaration keyword.
fn leading_tokens<'n, 'a>(node: &'n Node<'a>) -> Vec<&'n Token<'a>> {
    match node {
        Node::StmtClass(n) => collect_leading(
            n.attr_groups.as_deref(),
            n.modifiers.as_deref(),
            n.class_tkn.as_ref(),
        ),
        Node::StmtInterface(n) => {
            collect_leading(n.attr_groups.as_deref(), None, n.interface_tkn.as_ref())
        }
        Node::StmtTrait(n) => collect_leading(n.attr_groups.as_deref(), None, n.trait_tkn.as_ref()),
        Node::StmtEnum(n) => collect_leading(n.attr_groups.as_deref(), None, n.enum_tkn.as_ref()),
        Node::StmtFunction(n) => {
            collect_leading(n.attr_groups.as_deref(), None, n.function_tkn.as_ref())
        }
        Node::StmtClassMethod(n) => collect_leading(
            n.attr_groups.as_deref(),
            n.modifiers.as_deref(),
            n.function_tkn.as_ref(),
        ),
        Node::StmtPropertyList(n) => {
            collect_leading(n.attr_groups.as_deref(), n.modifiers.as_deref(), None)
        }
        Node::StmtClassConstList(n) => collect_leading(
            n.attr_groups.as_deref(),
            n.modifiers.as_deref(),
            n.const_tkn.as_ref(),
        ),
        _ => Vec::new(),
    }
}

fn collect_leading<'n, 'a>(
    attr_groups: Option<&'n [Node<'a>]>,
    modifiers: Option<&'n [Node<'a>]>,
    keyword: Option<&'n Token<'a>>,
) -> Vec<&'n Token<'a>> {
    let mut tokens = Vec::new();
    for group in attr_groups.into_iter().flatten() {
        if let Node::AttributeGroup(group) = group {
            tokens.extend(group.open_attribute_tkn.as_ref());
        }
    }
    for modifier in modifiers.into_iter().flatten() {
        if let Node::Identifier(identifier) = modifier {
            tokens.extend(identifier.identifier_tkn.as_ref());
        }
    }
    tokens.extend(keyword);
    tokens
}

fn last_doc_comment<'n, 'a>(tokens: Vec<&'n Token<'a>>) -> Option<&'n Token<'a>> {
    tokens
        .into_iter()
        .flat_map(|token| token.free_floating.into_iter().flatten())
        .rfind(|free| free.id == TokenId::T_DOC_COMMENT)
}
