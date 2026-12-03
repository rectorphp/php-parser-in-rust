//! Registry of class hierarchies and method signatures, keyed by fully
//! qualified class name and gathered from one or more trees.
//!
//! Names come from the namespace resolver. A name declared more than once is
//! marked ambiguous and lookups against it fail.

use std::cell::OnceCell;
use std::collections::{HashMap, HashSet};
use std::vec::Vec;

use crate::ast::*;
use crate::visitor::nsresolver::{attributes_resolved_name, resolved_name};
use crate::visitor::walk::walk;

pub use crate::visitor::nsresolver::resolve_names;

/// Resolved information for a single class name.
#[derive(Default)]
struct ClassData<'t, 'a> {
    /// Fully qualified parent name, empty when none.
    parent: String,
    /// Fully qualified names implemented, or extended by an interface.
    interfaces: Vec<String>,
    is_interface: bool,
    /// Method name -> declared parameter names (with leading $).
    methods: HashMap<String, Vec<String>>,
    /// Method name -> declaring node, for body inspection.
    method_nodes: HashMap<String, &'t StmtClassMethod<'a>>,
    /// Methods whose body reads its arguments via func_get_args() and friends.
    reads_arguments: HashSet<String>,
    /// Method name -> "public"/"protected"/"private".
    visibility: HashMap<String, &'static str>,
    /// Fully qualified names of the traits used here.
    traits: Vec<String>,
    /// Property names declared here (no leading $), promotion included.
    properties: HashSet<String>,
    /// Property name -> "public"/"protected"/"private".
    property_visibility: HashMap<String, &'static str>,
    /// Set when the name was declared more than once.
    ambiguous: bool,
}

/// Resolved class signatures and hierarchy, plus the names instantiated with
/// `new`. Borrows the collected trees for `'t` to keep method nodes.
#[derive(Default)]
pub struct Registry<'t, 'a> {
    classes: HashMap<String, ClassData<'t, 'a>>,
    instantiated: HashSet<String>,
    anonymous_parents: HashSet<String>,
    extended_names: OnceCell<HashSet<String>>,
    children_by_parent: OnceCell<HashMap<String, Vec<String>>>,
}

impl<'t, 'a> Registry<'t, 'a> {
    pub fn new() -> Self {
        Registry::default()
    }

    /// Resolve the names of `root`, then record every class declared under it.
    /// Variadic methods are omitted so calls to them are never matched.
    pub fn collect(&mut self, arena: &'a Arena, root: &'t mut Node<'a>) {
        resolve_names(arena, root);
        self.collect_with_resolved_names(root);
    }

    /// [`collect`](Self::collect) for a tree the namespace resolver already ran on.
    pub fn collect_with_resolved_names(&mut self, root: &'t Node<'a>) {
        self.collect_nodes(root, false);
    }

    /// Record only the trait declarations under an already resolved `root`,
    /// leaving its classes and interfaces out of the registry.
    pub fn collect_traits_with_resolved_names(&mut self, root: &'t Node<'a>) {
        self.collect_nodes(root, true);
    }

    fn collect_nodes(&mut self, root: &'t Node<'a>, traits_only: bool) {
        walk(root, &mut |node| match node {
            Node::StmtClass(class) if !traits_only => self.collect_class(node, class),
            Node::StmtInterface(interface) if !traits_only => self.collect_interface(interface),
            Node::StmtTrait(r#trait) => self.collect_trait(r#trait),
            Node::ExprNew(new) => {
                if let Some(instantiated) = new.class.as_ref().and_then(resolved_name) {
                    self.instantiated.insert(instantiated.to_string());
                }
            }
            _ => {}
        });
    }

    fn collect_class(&mut self, class_node: &'t Node<'a>, node: &'t StmtClass<'a>) {
        let parent = node
            .extends
            .as_ref()
            .and_then(resolved_name)
            .unwrap_or_default()
            .to_string();

        let Some(class_fqn) = attributes_resolved_name(&node.attributes) else {
            // An anonymous class has no name to key the classes map by; only
            // what it extends is worth keeping.
            if !parent.is_empty() {
                self.add_anonymous_parent(parent);
            }
            return;
        };

        if has_self_instantiation(class_node) {
            self.instantiated.insert(class_fqn.to_string());
        }

        let stmts = node.stmts.as_deref().unwrap_or_default();
        let mut data = ClassData {
            parent,
            interfaces: resolved_list(&node.implements),
            traits: trait_fqns(stmts),
            properties: property_names_from_stmts(stmts),
            property_visibility: property_visibilities_from_stmts(stmts),
            ..ClassData::default()
        };

        for stmt in stmts {
            let Node::StmtClassMethod(method) = stmt else {
                continue;
            };
            let Some(method_name) = identifier_name(method.name.as_ref()) else {
                continue;
            };

            // Visibility and the node are kept for variadic methods too.
            data.visibility
                .insert(method_name.clone(), modifiers_visibility(&method.modifiers));
            data.method_nodes.insert(method_name.clone(), method);

            // A variadic swallows any argument count, so it is left unrecorded.
            if is_variadic(&method.params) {
                continue;
            }

            data.methods
                .insert(method_name.clone(), parameter_names(&method.params));
            if reads_arguments(method) {
                data.reads_arguments.insert(method_name);
            }
        }

        self.add(class_fqn.to_string(), data);
    }

    /// An interface declares no method bodies, so only the hierarchy is kept.
    fn collect_interface(&mut self, node: &'t StmtInterface<'a>) {
        let Some(interface_fqn) = attributes_resolved_name(&node.attributes) else {
            return;
        };
        self.add(
            interface_fqn.to_string(),
            ClassData {
                is_interface: true,
                interfaces: resolved_list(&node.extends),
                ..ClassData::default()
            },
        );
    }

    /// A trait keeps its property names and the traits it uses in turn.
    fn collect_trait(&mut self, node: &'t StmtTrait<'a>) {
        let Some(trait_fqn) = attributes_resolved_name(&node.attributes) else {
            return;
        };
        let stmts = node.stmts.as_deref().unwrap_or_default();
        self.add(
            trait_fqn.to_string(),
            ClassData {
                traits: trait_fqns(stmts),
                properties: property_names_from_stmts(stmts),
                ..ClassData::default()
            },
        );
    }

    /// Whether any collected class or trait uses a trait the registry does not
    /// hold. An ambiguous trait name counts as resolved.
    pub fn has_unresolved_trait_reference(&self) -> bool {
        self.classes
            .values()
            .flat_map(|data| &data.traits)
            .any(|trait_fqn| !self.classes.contains_key(trait_fqn))
    }

    /// Declared parameter count of `method_name`, looked up from `class_fqn`
    /// up the parent chain.
    pub fn lookup_method_parameter_count(
        &self,
        class_fqn: &str,
        method_name: &str,
    ) -> Option<usize> {
        self.lookup_method_parameter_names(class_fqn, method_name)
            .map(<[String]>::len)
    }

    /// Declared parameter names (with $) of `method_name`, looked up from
    /// `class_fqn` up the parent chain. None when a class in the chain is unknown
    /// or ambiguous, the method is not found, or it reads func_get_args().
    pub fn lookup_method_parameter_names(
        &self,
        class_fqn: &str,
        method_name: &str,
    ) -> Option<&[String]> {
        let mut seen = HashSet::new();
        let mut class_fqn = class_fqn;

        while !class_fqn.is_empty() && seen.insert(class_fqn) {
            let data = self.unambiguous(class_fqn)?;
            if let Some(parameter_names) = data.methods.get(method_name) {
                // a method reading func_get_args() takes more arguments than it declares
                if data.reads_arguments.contains(method_name) {
                    return None;
                }
                return Some(parameter_names);
            }
            class_fqn = &data.parent;
        }

        None
    }

    /// Whether a trait used by `class_fqn`, directly or through another trait,
    /// declares a property named `property_name` (without $). Best effort.
    pub fn trait_declares_property(&self, class_fqn: &str, property_name: &str) -> bool {
        self.any_used_trait(class_fqn, &mut HashSet::new(), &|data| {
            data.properties.contains(property_name)
        })
    }

    /// Whether `class_fqn` draws in a trait, directly or through another trait,
    /// that declares any property at all.
    pub fn uses_trait_declaring_property(&self, class_fqn: &str) -> bool {
        self.any_used_trait(class_fqn, &mut HashSet::new(), &|data| {
            !data.properties.is_empty()
        })
    }

    /// Whether a known, unambiguous trait reachable from `fqn` matches `matches`.
    fn any_used_trait<'s>(
        &'s self,
        fqn: &str,
        seen: &mut HashSet<&'s str>,
        matches: &dyn Fn(&ClassData<'t, 'a>) -> bool,
    ) -> bool {
        let Some(data) = self.unambiguous(fqn) else {
            return false;
        };
        for trait_fqn in &data.traits {
            if !seen.insert(trait_fqn) {
                continue;
            }
            if self.unambiguous(trait_fqn).is_some_and(matches) {
                return true;
            }
            if self.any_used_trait(trait_fqn, seen, matches) {
                return true;
            }
        }
        false
    }

    /// Whether `class_fqn` draws in a trait, directly or through another trait,
    /// whose declaration was not collected. An unknown or ambiguous class is
    /// unresolved too.
    pub fn uses_unresolved_trait(&self, class_fqn: &str) -> bool {
        self.uses_unresolved_trait_seen(class_fqn, &mut HashSet::new())
    }

    fn uses_unresolved_trait_seen<'s>(&'s self, fqn: &str, seen: &mut HashSet<&'s str>) -> bool {
        let Some(data) = self.unambiguous(fqn) else {
            return true;
        };
        for trait_fqn in &data.traits {
            if seen.insert(trait_fqn) && self.uses_unresolved_trait_seen(trait_fqn, seen) {
                return true;
            }
        }
        false
    }

    /// Walk up from `start_fqn` (the parent of the class in question) and report
    /// `(found, resolvable)`: found once an ancestor declares the method
    /// protected or public; not resolvable when a class in the chain is unknown
    /// or ambiguous.
    pub fn inherits_visible_method(&self, start_fqn: &str, method_name: &str) -> (bool, bool) {
        self.inherits_visible(start_fqn, |data| data.visibility.get(method_name).copied())
    }

    /// [`inherits_visible_method`](Self::inherits_visible_method) for a property.
    pub fn inherits_visible_property(&self, start_fqn: &str, property_name: &str) -> (bool, bool) {
        self.inherits_visible(start_fqn, |data| {
            data.property_visibility.get(property_name).copied()
        })
    }

    fn inherits_visible(
        &self,
        start_fqn: &str,
        visibility_of: impl Fn(&ClassData<'t, 'a>) -> Option<&'static str>,
    ) -> (bool, bool) {
        let mut seen = HashSet::new();
        let mut start_fqn = start_fqn;

        while !start_fqn.is_empty() && seen.insert(start_fqn) {
            let Some(data) = self.unambiguous(start_fqn) else {
                return (false, false);
            };
            if matches!(visibility_of(data), Some("protected" | "public")) {
                return (true, true);
            }
            start_fqn = &data.parent;
        }

        (false, true)
    }

    /// Fully qualified names that at least one collected class extends,
    /// anonymous classes included. Memoized until the next collect.
    pub fn extended_class_names(&self) -> &HashSet<String> {
        self.extended_names.get_or_init(|| {
            let mut extended: HashSet<String> = self
                .classes
                .values()
                // an interface extending interfaces says nothing about a class having a child
                .filter(|data| !data.is_interface && !data.parent.is_empty())
                .map(|data| data.parent.clone())
                .collect();
            extended.extend(self.anonymous_parents.iter().cloned());
            extended
        })
    }

    /// `(declared, resolvable)`: whether a collected class below `class_fqn`
    /// declares `method_name`. Not resolvable when `class_fqn` or a descendant
    /// is unknown or ambiguous, or an anonymous class extends one of them.
    pub fn descendant_declares_method(&self, class_fqn: &str, method_name: &str) -> (bool, bool) {
        let mut declared = false;
        let resolvable = self.walk_descendants(class_fqn, |child| {
            declared = child.methods.contains_key(method_name);
            declared
        });
        match resolvable {
            Some(_) => (declared, true),
            None => (false, false),
        }
    }

    /// The declaring node of every collected class below `class_fqn` that
    /// declares `method_name`, or None when unresolvable under the same
    /// conditions as [`descendant_declares_method`](Self::descendant_declares_method).
    pub fn descendant_overrides(
        &self,
        class_fqn: &str,
        method_name: &str,
    ) -> Option<Vec<&'t StmtClassMethod<'a>>> {
        let mut overrides = Vec::new();
        self.walk_descendants(class_fqn, |child| {
            if let Some(method) = child.method_nodes.get(method_name) {
                overrides.push(*method);
            }
            false
        })?;
        Some(overrides)
    }

    /// Visit every descendant of `class_fqn` until `visit` returns true. None
    /// when the hierarchy below is not provable.
    fn walk_descendants(
        &self,
        class_fqn: &str,
        mut visit: impl FnMut(&ClassData<'t, 'a>) -> bool,
    ) -> Option<()> {
        self.unambiguous(class_fqn)?;

        let children = self.child_names();

        let mut seen: HashSet<&str> = HashSet::from([class_fqn]);
        let mut pending = vec![class_fqn];
        while let Some(current_fqn) = pending.pop() {
            if self.anonymous_parents.contains(current_fqn) {
                return None;
            }

            for child_fqn in children.get(current_fqn).into_iter().flatten() {
                if !seen.insert(child_fqn) {
                    continue;
                }
                let child = self.unambiguous(child_fqn)?;
                if visit(child) {
                    return Some(());
                }
                pending.push(child_fqn);
            }
        }

        Some(())
    }

    /// Collected classes indexed by their parent, memoized alongside
    /// [`extended_class_names`](Self::extended_class_names).
    fn child_names(&self) -> &HashMap<String, Vec<String>> {
        self.children_by_parent.get_or_init(|| {
            let mut children: HashMap<String, Vec<String>> = HashMap::new();
            for (class_fqn, data) in &self.classes {
                if !data.parent.is_empty() {
                    children
                        .entry(data.parent.clone())
                        .or_default()
                        .push(class_fqn.clone());
                }
            }
            children
        })
    }

    /// Whether `class_fqn` is `ancestor_fqn` itself, extends it or implements
    /// it, through any number of collected declarations. A lower bound: false
    /// only means "not provable from the collected files".
    pub fn is_subtype_of(&self, class_fqn: &str, ancestor_fqn: &str) -> bool {
        if class_fqn.is_empty() || ancestor_fqn.is_empty() {
            return false;
        }
        self.is_subtype_of_seen(class_fqn, ancestor_fqn, &mut HashSet::new())
    }

    fn is_subtype_of_seen<'s>(
        &'s self,
        class_fqn: &'s str,
        ancestor_fqn: &str,
        seen: &mut HashSet<&'s str>,
    ) -> bool {
        if class_fqn == ancestor_fqn {
            return true;
        }
        if !seen.insert(class_fqn) {
            return false;
        }
        let Some(data) = self.unambiguous(class_fqn) else {
            return false;
        };
        if !data.parent.is_empty() && self.is_subtype_of_seen(&data.parent, ancestor_fqn, seen) {
            return true;
        }
        data.interfaces
            .iter()
            .any(|interface_fqn| self.is_subtype_of_seen(interface_fqn, ancestor_fqn, seen))
    }

    /// Every interface `class_fqn` implements, directly, through a parent class
    /// or through interface inheritance, sorted.
    pub fn interfaces_of(&self, class_fqn: &str) -> Vec<String> {
        let mut interfaces = HashSet::new();
        self.collect_interfaces(class_fqn, &mut interfaces, &mut HashSet::new());
        let mut result: Vec<String> = interfaces.into_iter().map(str::to_string).collect();
        result.sort();
        result
    }

    fn collect_interfaces<'s>(
        &'s self,
        fqn: &'s str,
        interfaces: &mut HashSet<&'s str>,
        seen: &mut HashSet<&'s str>,
    ) {
        if fqn.is_empty() || !seen.insert(fqn) {
            return;
        }
        let Some(data) = self.unambiguous(fqn) else {
            return;
        };
        for interface_fqn in &data.interfaces {
            interfaces.insert(interface_fqn);
            // pull in the interfaces it extends
            self.collect_interfaces(interface_fqn, interfaces, seen);
        }
        // inherit the parent class's interfaces
        self.collect_interfaces(&data.parent, interfaces, seen);
    }

    /// Whether the name was collected as an interface declaration.
    pub fn is_interface(&self, interface_fqn: &str) -> bool {
        self.unambiguous(interface_fqn)
            .is_some_and(|data| data.is_interface)
    }

    /// Whether `class_fqn` was declared exactly once.
    pub fn is_unique(&self, class_fqn: &str) -> bool {
        self.unambiguous(class_fqn).is_some()
    }

    /// Whether `class_fqn` is the target of a `new` anywhere in the collected
    /// files; `new self` / `new static` count for the enclosing class.
    pub fn is_instantiated(&self, class_fqn: &str) -> bool {
        self.instantiated.contains(class_fqn)
    }

    fn unambiguous(&self, fqn: &str) -> Option<&ClassData<'t, 'a>> {
        self.classes.get(fqn).filter(|data| !data.ambiguous)
    }

    fn invalidate(&mut self) {
        self.extended_names = OnceCell::new();
        self.children_by_parent = OnceCell::new();
    }

    fn add_anonymous_parent(&mut self, parent_fqn: String) {
        self.invalidate();
        self.anonymous_parents.insert(parent_fqn);
    }

    fn add(&mut self, class_fqn: String, data: ClassData<'t, 'a>) {
        self.invalidate();
        if let Some(existing) = self.classes.get_mut(&class_fqn) {
            existing.ambiguous = true;
            return;
        }
        self.classes.insert(class_fqn, data);
    }
}

/// Fully qualified names of the traits pulled in by `use` statements in `stmts`.
fn trait_fqns(stmts: &[Node<'_>]) -> Vec<String> {
    stmts
        .iter()
        .filter_map(|stmt| match stmt {
            Node::StmtTraitUse(trait_use) => Some(resolved_list(&trait_use.traits)),
            _ => None,
        })
        .flatten()
        .collect()
}

/// Resolved names of `name_nodes`, dropping the unresolved ones.
fn resolved_list(name_nodes: &Option<crate::ast::Vec<'_, Node<'_>>>) -> Vec<String> {
    name_nodes
        .iter()
        .flatten()
        .filter_map(resolved_name)
        .map(str::to_string)
        .collect()
}

fn property_names_from_stmts(stmts: &[Node<'_>]) -> HashSet<String> {
    declared_properties(stmts)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

fn property_visibilities_from_stmts(stmts: &[Node<'_>]) -> HashMap<String, &'static str> {
    declared_properties(stmts).into_iter().collect()
}

/// Every declared property (without $) with its visibility: plain declarations
/// and constructor-promoted parameters, in declaration order.
fn declared_properties(stmts: &[Node<'_>]) -> Vec<(String, &'static str)> {
    let mut properties = Vec::new();
    for stmt in stmts {
        match stmt {
            Node::StmtPropertyList(list) => {
                let visibility = modifiers_visibility(&list.modifiers);
                for property in list.props.iter().flatten() {
                    if let Node::StmtProperty(property) = property
                        && let Some(name) = property_variable_name(property.var.as_ref())
                    {
                        properties.push((name, visibility));
                    }
                }
            }
            Node::StmtClassMethod(method) => {
                let is_constructor = identifier_name(method.name.as_ref())
                    .is_some_and(|name| name.eq_ignore_ascii_case("__construct"));
                if !is_constructor {
                    continue;
                }
                for parameter in method.params.iter().flatten() {
                    let Node::Parameter(promoted) = parameter else {
                        continue;
                    };
                    // a parameter with no modifier promotes nothing
                    if promoted
                        .modifiers
                        .as_ref()
                        .is_none_or(|modifiers| modifiers.is_empty())
                    {
                        continue;
                    }
                    if let Some(name) = property_variable_name(promoted.var.as_ref()) {
                        properties.push((name, modifiers_visibility(&promoted.modifiers)));
                    }
                }
            }
            _ => {}
        }
    }
    properties
}

/// Visibility a modifier list declares, "public" when none is present.
fn modifiers_visibility(modifiers: &Option<crate::ast::Vec<'_, Node<'_>>>) -> &'static str {
    for modifier in modifiers.iter().flatten() {
        let Node::Identifier(identifier) = modifier else {
            continue;
        };
        let value = identifier.value.unwrap_or_default();
        for visibility in ["public", "protected", "private"] {
            if value.eq_ignore_ascii_case(visibility.as_bytes()) {
                return visibility;
            }
        }
    }
    "public"
}

/// A property variable's name without its $.
fn property_variable_name(node: Option<&Node<'_>>) -> Option<String> {
    let Some(Node::ExprVariable(variable)) = node else {
        return None;
    };
    let name = identifier_name(variable.name.as_ref())?;
    Some(name.strip_prefix('$').map(str::to_string).unwrap_or(name))
}

/// Whether the class body instantiates itself with `new self` or `new static`.
/// Nested classes count too, which only makes the answer more conservative.
fn has_self_instantiation(class_node: &Node<'_>) -> bool {
    let mut found = false;
    walk(class_node, &mut |node| {
        let Node::ExprNew(new) = node else {
            return;
        };
        match new.class.as_ref() {
            // `static` is an Identifier the namespace resolver leaves untouched
            Some(Node::Identifier(identifier)) => {
                let value = identifier.value.unwrap_or_default();
                if value.eq_ignore_ascii_case(b"self") || value.eq_ignore_ascii_case(b"static") {
                    found = true;
                }
            }
            Some(class) => {
                if matches!(resolved_name(class), Some("self" | "static")) {
                    found = true;
                }
            }
            None => {}
        }
    });
    found
}

/// Whether the method body calls func_get_args(), func_get_arg() or
/// func_num_args(), nested closures included.
fn reads_arguments(method: &StmtClassMethod<'_>) -> bool {
    let Some(stmt) = &method.stmt else {
        return false;
    };
    let mut found = false;
    walk(stmt, &mut |node| {
        let Node::ExprFunctionCall(call) = node else {
            return;
        };
        let parts = match call.function.as_ref() {
            Some(Node::Name(name)) => &name.parts,
            Some(Node::NameFullyQualified(name)) => &name.parts,
            _ => return,
        };
        if let Some([Node::NamePart(part)]) = parts.as_deref() {
            let value = String::from_utf8_lossy(part.value.unwrap_or_default()).to_lowercase();
            if matches!(
                value.as_str(),
                "func_get_args" | "func_get_arg" | "func_num_args"
            ) {
                found = true;
            }
        }
    });
    found
}

/// Variable name of each parameter in declared order; "" when unresolvable.
fn parameter_names(parameters: &Option<crate::ast::Vec<'_, Node<'_>>>) -> Vec<String> {
    parameters
        .iter()
        .flatten()
        .map(|parameter| match parameter {
            Node::Parameter(parameter) => match parameter.var.as_ref() {
                Some(Node::ExprVariable(variable)) => {
                    identifier_name(variable.name.as_ref()).unwrap_or_default()
                }
                _ => String::new(),
            },
            _ => String::new(),
        })
        .collect()
}

fn identifier_name(node: Option<&Node<'_>>) -> Option<String> {
    match node {
        Some(Node::Identifier(identifier)) => {
            Some(String::from_utf8_lossy(identifier.value.unwrap_or_default()).into_owned())
        }
        _ => None,
    }
}

fn is_variadic(parameters: &Option<crate::ast::Vec<'_, Node<'_>>>) -> bool {
    parameters
        .iter()
        .flatten()
        .any(|parameter| matches!(parameter, Node::Parameter(parameter) if parameter.variadic_tkn.is_some()))
}
