//! Resolves class, function and constant names to fully qualified names.

use std::collections::HashMap;

use crate::ast::*;
use crate::visitor::Visitor;
use crate::visitor::traverser::traverse;

/// Attribute key under which the resolved name is stored.
pub const RESOLVED_NAME: &str = "resolvedName";

/// Fully qualified name the resolver stored on `node`, if any.
pub fn resolved_name<'a>(node: &Node<'a>) -> Option<&'a str> {
    attributes_resolved_name(node.attributes())
}

/// Like [`resolved_name`], for a node struct's own attributes.
pub fn attributes_resolved_name<'a>(attributes: &Attributes<'a>) -> Option<&'a str> {
    attributes.get(RESOLVED_NAME)
}

/// Run a [`NamespaceResolver`] over `root`.
pub fn resolve_names<'a>(arena: &'a Arena, root: &mut Node<'a>) {
    traverse(&mut NamespaceResolver::new(arena), root);
}

/// Visitor storing the fully qualified name of every resolvable name and
/// declaration in the node's attributes under [`RESOLVED_NAME`].
#[derive(Debug)]
pub struct NamespaceResolver<'a> {
    arena: &'a Arena,
    pub namespace: Namespace,
}

impl<'a> NamespaceResolver<'a> {
    pub fn new(arena: &'a Arena) -> Self {
        NamespaceResolver {
            arena,
            namespace: Namespace::new(""),
        }
    }

    /// Register the alias a `use` declaration introduces.
    pub fn add_alias<'n>(&mut self, use_type: &str, use_node: &Node<'n>, prefix: &[Node<'n>]) {
        let Node::StmtUse(r#use) = use_node else {
            return;
        };
        let use_type = match &r#use.r#type {
            Some(r#type) => identifier_value(r#type),
            None => use_type.to_string(),
        };

        let use_name_parts = name_node_parts(r#use.r#use.as_ref());
        let Some(Node::NamePart(last)) = use_name_parts.last() else {
            return;
        };

        let alias = match &r#use.alias {
            None => name_part_value(last),
            Some(alias) => identifier_value(alias),
        };

        self.namespace.add_alias(
            &use_type,
            &concat_name_parts(&[prefix, use_name_parts]),
            &alias,
        );
    }

    /// Store `node_name` prefixed by the current namespace on `attributes`.
    pub fn add_namespaced_name(&self, attributes: &mut Attributes<'a>, node_name: &str) {
        let resolved = if self.namespace.namespace.is_empty() {
            node_name.to_string()
        } else {
            format!("{}\\{}", self.namespace.namespace, node_name)
        };
        attributes.set(self.arena, RESOLVED_NAME, &resolved);
    }

    /// Resolve a name node and store the result on it.
    pub fn resolve_name(&self, name_node: Option<&mut Node<'a>>, alias_type: &str) {
        let Some(name_node) = name_node else {
            return;
        };
        if let Some(resolved) = self.namespace.resolve_name(name_node, alias_type) {
            name_node
                .attributes_mut()
                .set(self.arena, RESOLVED_NAME, &resolved);
        }
    }

    /// Resolve a type declaration, descending into nullable, union and
    /// intersection types.
    pub fn resolve_type(&self, node: Option<&mut Node<'a>>) {
        let Some(node) = node else {
            return;
        };
        match node {
            Node::Nullable(type_node) => self.resolve_type(type_node.expr.as_mut()),
            Node::Union(type_node) => {
                for member_type in type_node.types.iter_mut().flatten() {
                    self.resolve_type(Some(member_type));
                }
            }
            Node::Intersection(type_node) => {
                for member_type in type_node.types.iter_mut().flatten() {
                    self.resolve_type(Some(member_type));
                }
            }
            Node::Name(type_node) => {
                if let Some(builtin_type) = type_only_builtin(type_node) {
                    type_node
                        .attributes
                        .set(self.arena, RESOLVED_NAME, &builtin_type);
                    return;
                }
                self.resolve_name(Some(node), "");
            }
            Node::NameRelative(_) | Node::NameFullyQualified(_) => {
                self.resolve_name(Some(node), "")
            }
            _ => {}
        }
    }

    fn resolve_parameter_types(&self, params: &mut Option<Vec<'a, Node<'a>>>) {
        for parameter in params.iter_mut().flatten() {
            if let Node::Parameter(parameter) = parameter {
                self.resolve_type(parameter.r#type.as_mut());
            }
        }
    }

    fn resolve_names(&self, names: &mut Option<Vec<'a, Node<'a>>>) {
        for name in names.iter_mut().flatten() {
            self.resolve_name(Some(name), "");
        }
    }

    fn add_declared_name(&self, attributes: &mut Attributes<'a>, name: &Option<Node<'_>>) {
        if let Some(name) = name {
            self.add_namespaced_name(attributes, &identifier_value(name));
        }
    }
}

impl<'a> Visitor<'a> for NamespaceResolver<'a> {
    fn stmt_namespace(&mut self, node: &mut StmtNamespace<'a>) {
        self.namespace = match &node.name {
            Some(name) => Namespace::new(&concat_name_parts(&[name_node_parts(Some(name))])),
            None => Namespace::new(""),
        };
    }

    fn stmt_use(&mut self, node: &mut StmtUseList<'a>) {
        let use_type = node
            .r#type
            .as_ref()
            .map(identifier_value)
            .unwrap_or_default();
        for r#use in node.uses.iter().flatten() {
            self.add_alias(&use_type, r#use, &[]);
        }
    }

    fn stmt_group_use(&mut self, node: &mut StmtGroupUseList<'a>) {
        let use_type = node
            .r#type
            .as_ref()
            .map(identifier_value)
            .unwrap_or_default();
        let prefix = name_node_parts(node.prefix.as_ref());
        for r#use in node.uses.iter().flatten() {
            self.add_alias(&use_type, r#use, prefix);
        }
    }

    fn stmt_class(&mut self, node: &mut StmtClass<'a>) {
        self.resolve_name(node.extends.as_mut(), "");
        self.resolve_names(&mut node.implements);
        self.add_declared_name(&mut node.attributes, &node.name);
    }

    fn stmt_enum(&mut self, node: &mut StmtEnum<'a>) {
        self.resolve_names(&mut node.implements);
        self.add_declared_name(&mut node.attributes, &node.name);
    }

    fn stmt_interface(&mut self, node: &mut StmtInterface<'a>) {
        self.resolve_names(&mut node.extends);
        self.add_declared_name(&mut node.attributes, &node.name);
    }

    fn stmt_trait(&mut self, node: &mut StmtTrait<'a>) {
        self.add_declared_name(&mut node.attributes, &node.name);
    }

    fn stmt_function(&mut self, node: &mut StmtFunction<'a>) {
        self.add_declared_name(&mut node.attributes, &node.name);
        self.resolve_parameter_types(&mut node.params);
        self.resolve_type(node.return_type.as_mut());
    }

    fn stmt_class_method(&mut self, node: &mut StmtClassMethod<'a>) {
        self.resolve_parameter_types(&mut node.params);
        self.resolve_type(node.return_type.as_mut());
    }

    fn expr_closure(&mut self, node: &mut ExprClosure<'a>) {
        self.resolve_parameter_types(&mut node.params);
        self.resolve_type(node.return_type.as_mut());
    }

    fn expr_arrow_function(&mut self, node: &mut ExprArrowFunction<'a>) {
        self.resolve_parameter_types(&mut node.params);
        self.resolve_type(node.return_type.as_mut());
    }

    fn stmt_property_list(&mut self, node: &mut StmtPropertyList<'a>) {
        self.resolve_type(node.r#type.as_mut());
    }

    fn property_hook(&mut self, node: &mut PropertyHook<'a>) {
        self.resolve_parameter_types(&mut node.params);
    }

    fn stmt_class_const_list(&mut self, node: &mut StmtClassConstList<'a>) {
        self.resolve_type(node.r#type.as_mut());
    }

    fn stmt_const_list(&mut self, node: &mut StmtConstList<'a>) {
        for constant in node.consts.iter_mut().flatten() {
            if let Node::StmtConstant(constant) = constant {
                self.add_declared_name(&mut constant.attributes, &constant.name);
            }
        }
    }

    fn expr_static_call(&mut self, node: &mut ExprStaticCall<'a>) {
        self.resolve_name(node.class.as_mut(), "");
    }

    fn expr_static_property_fetch(&mut self, node: &mut ExprStaticPropertyFetch<'a>) {
        self.resolve_name(node.class.as_mut(), "");
    }

    fn expr_class_const_fetch(&mut self, node: &mut ExprClassConstFetch<'a>) {
        self.resolve_name(node.class.as_mut(), "");
    }

    fn expr_new(&mut self, node: &mut ExprNew<'a>) {
        self.resolve_name(node.class.as_mut(), "");
    }

    fn expr_instance_of(&mut self, node: &mut ExprInstanceOf<'a>) {
        self.resolve_name(node.class.as_mut(), "");
    }

    fn stmt_catch(&mut self, node: &mut StmtCatch<'a>) {
        self.resolve_names(&mut node.types);
    }

    fn expr_function_call(&mut self, node: &mut ExprFunctionCall<'a>) {
        self.resolve_name(node.function.as_mut(), "function");
    }

    fn expr_const_fetch(&mut self, node: &mut ExprConstFetch<'a>) {
        self.resolve_name(node.r#const.as_mut(), "const");
    }

    fn attribute(&mut self, node: &mut Attribute<'a>) {
        self.resolve_name(node.name.as_mut(), "");
    }

    fn stmt_trait_use(&mut self, node: &mut StmtTraitUse<'a>) {
        self.resolve_names(&mut node.traits);

        for adaptation in node.adaptations.iter_mut().flatten() {
            match adaptation {
                Node::StmtTraitUsePrecedence(precedence) => {
                    self.resolve_name(precedence.r#trait.as_mut(), "");
                    self.resolve_names(&mut precedence.insteadof);
                }
                Node::StmtTraitUseAlias(alias) => {
                    self.resolve_name(alias.r#trait.as_mut(), "");
                }
                _ => {}
            }
        }
    }
}

/// Lowercase name of a type that is a builtin only in type position: PHP 7
/// code may still declare a class named Mixed or Never.
fn type_only_builtin(name: &Name<'_>) -> Option<String> {
    let [Node::NamePart(part)] = name.parts.as_deref()? else {
        return None;
    };
    let lowered = name_part_lowercase(part);
    matches!(
        lowered.as_str(),
        "null" | "false" | "true" | "mixed" | "never"
    )
    .then_some(lowered)
}

/// Namespace context: the current namespace and its `use` aliases.
#[derive(Debug, Clone)]
pub struct Namespace {
    pub namespace: String,
    /// Alias type ("", "const" or "function") -> alias -> aliased name.
    pub aliases: HashMap<String, HashMap<String, String>>,
}

impl Namespace {
    pub fn new(namespace_name: &str) -> Self {
        let aliases = ["", "const", "function"]
            .into_iter()
            .map(|alias_type| (alias_type.to_string(), HashMap::new()))
            .collect();
        Namespace {
            namespace: namespace_name.to_string(),
            aliases,
        }
    }

    /// Register `alias` for `alias_name`; only constant aliases are case-sensitive.
    pub fn add_alias(&mut self, alias_type: &str, alias_name: &str, alias: &str) {
        let alias_type = alias_type.to_lowercase();
        let key = if alias_type == "const" {
            alias.to_string()
        } else {
            alias.to_lowercase()
        };
        self.aliases
            .entry(alias_type)
            .or_default()
            .insert(key, alias_name.to_string());
    }

    /// Fully qualified name of a name node, or None for any other node.
    pub fn resolve_name(&self, name_node: &Node<'_>, alias_type: &str) -> Option<String> {
        match name_node {
            Node::NameFullyQualified(name) => Some(concat_name_parts(&[parts(&name.parts)])),
            Node::NameRelative(name) => {
                Some(self.prefixed(&concat_name_parts(&[parts(&name.parts)])))
            }
            Node::Name(name) => {
                let name_parts = parts(&name.parts);
                if let [Node::NamePart(part)] = name_parts {
                    let part = name_part_lowercase(part);
                    if alias_type == "const" && matches!(part.as_str(), "true" | "false" | "null") {
                        return Some(part);
                    }
                    if alias_type.is_empty()
                        && matches!(
                            part.as_str(),
                            "self"
                                | "static"
                                | "parent"
                                | "int"
                                | "float"
                                | "bool"
                                | "string"
                                | "void"
                                | "iterable"
                                | "object"
                        )
                    {
                        return Some(part);
                    }
                }

                let Some(alias_name) = self.resolve_alias(name_node, alias_type) else {
                    // resolve as relative name if alias not found
                    return Some(self.prefixed(&concat_name_parts(&[name_parts])));
                };

                if name_parts.len() > 1 {
                    // if name qualified, replace first part by alias
                    return Some(format!(
                        "{}\\{}",
                        alias_name,
                        concat_name_parts(&[&name_parts[1..]])
                    ));
                }
                Some(alias_name.to_string())
            }
            _ => None,
        }
    }

    /// Aliased name for the first part of a Name node, if an alias matches.
    pub fn resolve_alias(&self, name_node: &Node<'_>, alias_type: &str) -> Option<&str> {
        let Node::Name(name) = name_node else {
            return None;
        };
        let name_parts = parts(&name.parts);
        let Some(Node::NamePart(first_part)) = name_parts.first() else {
            return None;
        };

        let mut alias_type = alias_type.to_lowercase();
        let mut first_part = name_part_value(first_part);
        if name_parts.len() > 1 {
            // resolve aliases for qualified names, always against class alias type
            first_part = first_part.to_lowercase();
            alias_type = String::new();
        } else if alias_type != "const" {
            // constants are case-sensitive
            first_part = first_part.to_lowercase();
        }

        self.aliases
            .get(&alias_type)?
            .get(&first_part)
            .map(String::as_str)
    }

    fn prefixed(&self, name: &str) -> String {
        if self.namespace.is_empty() {
            name.to_string()
        } else {
            format!("{}\\{}", self.namespace, name)
        }
    }
}

fn parts<'n, 'a>(parts: &'n Option<Vec<'a, Node<'a>>>) -> &'n [Node<'a>] {
    parts.as_deref().unwrap_or_default()
}

/// Parts of a Name, NameRelative or NameFullyQualified node; empty for anything else.
fn name_node_parts<'n, 'a>(node: Option<&'n Node<'a>>) -> &'n [Node<'a>] {
    match node {
        Some(Node::Name(name)) => parts(&name.parts),
        Some(Node::NameRelative(name)) => parts(&name.parts),
        Some(Node::NameFullyQualified(name)) => parts(&name.parts),
        _ => &[],
    }
}

fn concat_name_parts(groups: &[&[Node<'_>]]) -> String {
    let mut segments = std::vec::Vec::new();
    for group in groups {
        for part in group.iter() {
            if let Node::NamePart(part) = part {
                segments.push(name_part_value(part));
            }
        }
    }
    segments.join("\\")
}

fn name_part_value(part: &NamePart<'_>) -> String {
    String::from_utf8_lossy(part.value.unwrap_or_default()).into_owned()
}

fn name_part_lowercase(part: &NamePart<'_>) -> String {
    name_part_value(part).to_lowercase()
}

fn identifier_value(node: &Node<'_>) -> String {
    match node {
        Node::Identifier(identifier) => {
            String::from_utf8_lossy(identifier.value.unwrap_or_default()).into_owned()
        }
        _ => String::new(),
    }
}
