//! Resolves the static type of a value expression by tracing it through the
//! function scopes of a class subtree.
//!
//! A variable resolves only when it has exactly one definition in the nearest
//! enclosing function scope - a typed parameter or a single assignment.
//! Concat is always string, modulo always int, and the other arithmetic
//! operators combine their operand types. [`Scopes::resolve_type`] also follows
//! a `$this->property` fetch to the property's declared type.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::vec::Vec;

use crate::ast::*;
use crate::position::Position;
use crate::visitor::walk::walk;

/// Function scopes and declared property and method return types of a class
/// subtree, borrowed from the tree for `'t`.
pub struct Scopes<'t, 'a> {
    function_scopes: Vec<FunctionScope<'t, 'a>>,
    property_types: HashMap<String, Option<&'t Node<'a>>>,
    method_return_types: HashMap<String, Option<&'t Node<'a>>>,
}

/// Gather every function-like scope in a class subtree, attribute each simple
/// assignment to its enclosing scope, and record the declared type of every
/// property and method return.
pub fn collect<'t, 'a>(class_node: &'t Node<'a>) -> Scopes<'t, 'a> {
    let mut scopes = Scopes {
        function_scopes: Vec::new(),
        property_types: HashMap::new(),
        method_return_types: HashMap::new(),
    };
    let mut assignments = Vec::new();

    walk(class_node, &mut |node| match node {
        Node::StmtPropertyList(list) => {
            for property in list.props.iter().flatten() {
                if let Node::StmtProperty(property) = property
                    && let Some(name) = variable_name(property.var.as_ref())
                {
                    scopes.property_types.insert(name, list.r#type.as_ref());
                }
            }
        }
        // a parameter carrying a modifier declares a promoted property
        Node::Parameter(parameter) => {
            if parameter
                .modifiers
                .as_ref()
                .is_none_or(|modifiers| modifiers.is_empty())
            {
                return;
            }
            if let Some(name) = variable_name(parameter.var.as_ref()) {
                scopes
                    .property_types
                    .insert(name, parameter.r#type.as_ref());
            }
        }
        Node::StmtClassMethod(method) => {
            scopes.add_scope(method.position, &method.params);
            if let Some(name) = identifier_name(method.name.as_ref()) {
                scopes
                    .method_return_types
                    .insert(name.to_lowercase(), method.return_type.as_ref());
            }
        }
        Node::ExprClosure(closure) => scopes.add_scope(closure.position, &closure.params),
        Node::ExprArrowFunction(arrow) => scopes.add_scope(arrow.position, &arrow.params),
        Node::StmtFunction(function) => scopes.add_scope(function.position, &function.params),
        Node::ExprAssign(assign) => {
            let Some(position) = assign.position else {
                return;
            };
            let Some(Node::ExprVariable(variable)) = assign.var.as_ref() else {
                return;
            };
            if let Some(name) = identifier_name(variable.name.as_ref()) {
                assignments.push((name, assign.expr.as_ref(), position));
            }
        }
        _ => {}
    });

    for (name, value, position) in assignments {
        if let Some(index) = scopes.enclosing_scope_index(Some(&position)) {
            scopes.function_scopes[index]
                .assigned_values
                .entry(name)
                .or_default()
                .push(value);
        }
    }
    scopes
}

impl<'t, 'a> Scopes<'t, 'a> {
    /// Like [`resolve_value`](Self::resolve_value), also following a
    /// `$this->property` fetch to the property's declared type.
    pub fn resolve_type(&self, expr: &Node<'_>, at_position: Option<&Position>) -> Option<String> {
        self.resolve_property_type(expr)
            .or_else(|| self.resolve_value(expr, at_position))
    }

    /// Whether the type an expression is declared with - a property for a
    /// `$this->property` fetch, a parameter for a variable - is nullable.
    pub fn is_nullable_declaration(&self, expr: &Node<'_>, at_position: Option<&Position>) -> bool {
        matches!(
            self.declaration_of(expr, at_position),
            Some(Node::Nullable(_))
        )
    }

    fn declaration_of(
        &self,
        expr: &Node<'_>,
        at_position: Option<&Position>,
    ) -> Option<&'t Node<'a>> {
        if let Node::ExprPropertyFetch(fetch) = expr {
            let property = identifier_name(fetch.prop.as_ref())?;
            return self.property_types.get(&property).copied().flatten();
        }

        let Node::ExprVariable(variable) = expr else {
            return None;
        };
        // the parameter map is keyed by the variable name as written, `$` included
        let name = identifier_name(variable.name.as_ref())?;
        let scope = &self.function_scopes[self.enclosing_scope_index(at_position)?];
        scope.parameter_types.get(&name).copied().flatten()
    }

    /// Declared type of a `$this->property` fetch.
    fn resolve_property_type(&self, expr: &Node<'_>) -> Option<String> {
        let Node::ExprPropertyFetch(fetch) = expr else {
            return None;
        };
        if !is_this(fetch.var.as_ref()) {
            return None;
        }
        let property = identifier_name(fetch.prop.as_ref())?;
        declared_type_name(self.property_types.get(&property).copied().flatten()?)
    }

    /// Type of a literal, a resolvable variable or a type-bearing binary
    /// operator at the given position; None when no single name fits.
    pub fn resolve_value(&self, expr: &Node<'_>, at_position: Option<&Position>) -> Option<String> {
        self.infer_value_type(Some(expr), at_position, &HashSet::new())
    }

    /// Class name of an expression - a `new Foo()` or a variable tracing to
    /// one. None for builtin types.
    pub fn resolve_class(&self, expr: &Node<'_>, at_position: Option<&Position>) -> Option<String> {
        self.resolve_value(expr, at_position)
            .filter(|type_name| !is_builtin_type(type_name))
    }

    /// Trace a variable to its single definition in the nearest enclosing
    /// scope. `seen` breaks cycles such as `$a = $a + 1`.
    fn resolve_variable_type(
        &self,
        name: &str,
        at_position: Option<&Position>,
        seen: &HashSet<String>,
    ) -> Option<String> {
        if seen.contains(name) {
            return None;
        }
        let scope = &self.function_scopes[self.enclosing_scope_index(at_position)?];

        // a variable's type is a pure function of its scope, so it is memoised
        if let Some(cached) = scope.resolved_variables.borrow().get(name) {
            return cached.clone();
        }

        let resolved = self.resolve_variable_in_scope(name, scope, at_position, seen);
        scope
            .resolved_variables
            .borrow_mut()
            .insert(name.to_string(), resolved.clone());
        resolved
    }

    fn resolve_variable_in_scope(
        &self,
        name: &str,
        scope: &FunctionScope<'t, 'a>,
        at_position: Option<&Position>,
        seen: &HashSet<String>,
    ) -> Option<String> {
        let parameter_type = scope.parameter_types.get(name);
        let assigned_values = scope
            .assigned_values
            .get(name)
            .map(Vec::as_slice)
            .unwrap_or_default();

        let definition_count = assigned_values.len() + usize::from(parameter_type.is_some());
        if definition_count != 1 {
            return None;
        }

        if let Some(parameter_type) = parameter_type {
            return builtin_type_name(*parameter_type);
        }

        let mut next_seen = seen.clone();
        next_seen.insert(name.to_string());
        self.infer_value_type(assigned_values[0], at_position, &next_seen)
    }

    fn infer_value_type(
        &self,
        expr: Option<&Node<'_>>,
        at_position: Option<&Position>,
        seen: &HashSet<String>,
    ) -> Option<String> {
        let simple = |name: &str| Some(name.to_string());
        match expr? {
            Node::ScalarString(_) => simple("string"),
            Node::ScalarLnumber(_) => simple("int"),
            Node::ScalarDnumber(_) => simple("float"),
            Node::ExprArray(_) => simple("array"),
            Node::ExprConstFetch(fetch) if is_boolean_constant(fetch) => simple("bool"),
            Node::ExprVariable(variable) => {
                let name = identifier_name(variable.name.as_ref())?;
                self.resolve_variable_type(&name, at_position, seen)
            }
            Node::ExprBinaryConcat(_) => simple("string"),
            Node::ExprBinaryMod(_) => simple("int"),
            Node::ExprBinaryPlus(node) => {
                self.combine_numeric_types(&node.left, &node.right, at_position, seen)
            }
            Node::ExprBinaryMinus(node) => {
                self.combine_numeric_types(&node.left, &node.right, at_position, seen)
            }
            Node::ExprBinaryMul(node) => {
                self.combine_numeric_types(&node.left, &node.right, at_position, seen)
            }
            Node::ExprBinaryPow(node) => {
                self.combine_numeric_types(&node.left, &node.right, at_position, seen)
            }
            Node::ExprNew(new) => class_name_from_new(new),
            Node::ExprFunctionCall(call) => builtin_call_return_type(call).map(str::to_string),
            Node::ExprMethodCall(call) => self.resolve_method_return_type(call),
            _ => None,
        }
    }

    /// Declared return type of a `$this->method()` call to a method of the
    /// collected subtree, matched case-insensitively.
    fn resolve_method_return_type(&self, call: &ExprMethodCall<'_>) -> Option<String> {
        if !is_this(call.var.as_ref()) {
            return None;
        }
        let method = identifier_name(call.method.as_ref())?;
        declared_type_name(
            self.method_return_types
                .get(&method.to_lowercase())
                .copied()
                .flatten()?,
        )
    }

    /// Result type of an arithmetic operator: float when either numeric
    /// operand is float, otherwise int.
    fn combine_numeric_types(
        &self,
        left: &Option<Node<'_>>,
        right: &Option<Node<'_>>,
        at_position: Option<&Position>,
        seen: &HashSet<String>,
    ) -> Option<String> {
        let left_type = self.infer_value_type(left.as_ref(), at_position, seen);
        let right_type = self.infer_value_type(right.as_ref(), at_position, seen);
        let (left_type, right_type) = (left_type?, right_type?);
        if !is_numeric_type(&left_type) || !is_numeric_type(&right_type) {
            return None;
        }
        if left_type == "float" || right_type == "float" {
            return Some("float".to_string());
        }
        Some("int".to_string())
    }

    fn add_scope(
        &mut self,
        position: Option<Position>,
        params: &'t Option<crate::ast::Vec<'a, Node<'a>>>,
    ) {
        let Some(position) = position else {
            return;
        };
        self.function_scopes.push(FunctionScope {
            position,
            parameter_types: parameter_type_map(params),
            assigned_values: HashMap::new(),
            resolved_variables: RefCell::new(HashMap::new()),
        });
    }

    /// Index of the innermost scope whose byte range contains `target`; the
    /// first one wins among equally wide scopes.
    fn enclosing_scope_index(&self, target: Option<&Position>) -> Option<usize> {
        let target = target?;
        let mut innermost: Option<usize> = None;
        for (index, scope) in self.function_scopes.iter().enumerate() {
            if scope.position.start_pos > target.start_pos
                || scope.position.end_pos < target.end_pos
            {
                continue;
            }
            if innermost.is_none_or(|current| scope.width() < self.function_scopes[current].width())
            {
                innermost = Some(index);
            }
        }
        innermost
    }
}

/// One function-like body with the parameters it declares and the assignments
/// made directly within it.
struct FunctionScope<'t, 'a> {
    position: Position,
    /// Parameter name ($ included) -> declared type; None for an untyped one.
    parameter_types: HashMap<String, Option<&'t Node<'a>>>,
    assigned_values: HashMap<String, Vec<Option<&'t Node<'a>>>>,
    /// Memoised variable resolutions within this scope.
    resolved_variables: RefCell<HashMap<String, Option<String>>>,
}

impl FunctionScope<'_, '_> {
    fn width(&self) -> i32 {
        self.position.end_pos - self.position.start_pos
    }
}

/// Whether a resolved type name is a PHP builtin type rather than a class.
pub fn is_builtin_type(name: &str) -> bool {
    matches!(
        name,
        "int"
            | "float"
            | "string"
            | "bool"
            | "array"
            | "object"
            | "iterable"
            | "callable"
            | "void"
            | "null"
            | "false"
            | "true"
            | "mixed"
            | "never"
            | "self"
            | "static"
            | "parent"
    )
}

/// Return type of a call to an internal function with a single,
/// unconditional scalar return, read from a plain single-part name.
fn builtin_call_return_type(call: &ExprFunctionCall<'_>) -> Option<&'static str> {
    let Some(Node::Name(name)) = call.function.as_ref() else {
        return None;
    };
    let [Node::NamePart(part)] = name.parts.as_deref()? else {
        return None;
    };
    builtin_return_type(&bytes_to_string(part.value).to_lowercase())
}

/// Internal functions returning the same scalar in every case across PHP 7
/// and 8 - never a union, nullable, or an in-band `false`/`null`.
fn builtin_return_type(function: &str) -> Option<&'static str> {
    let type_name = match function {
        // string
        "sprintf"
        | "vsprintf"
        | "strtolower"
        | "strtoupper"
        | "lcfirst"
        | "ucfirst"
        | "ucwords"
        | "trim"
        | "ltrim"
        | "rtrim"
        | "str_repeat"
        | "str_pad"
        | "strrev"
        | "nl2br"
        | "addslashes"
        | "stripslashes"
        | "addcslashes"
        | "stripcslashes"
        | "quotemeta"
        | "htmlspecialchars"
        | "htmlentities"
        | "html_entity_decode"
        | "htmlspecialchars_decode"
        | "strip_tags"
        | "dechex"
        | "decoct"
        | "decbin"
        | "chr"
        | "str_rot13"
        | "number_format"
        | "serialize"
        | "base64_encode"
        | "bin2hex"
        | "urlencode"
        | "urldecode"
        | "rawurlencode"
        | "rawurldecode"
        | "implode"
        | "join"
        | "basename"
        | "dirname"
        | "uniqid"
        | "preg_quote"
        | "gettype"
        | "date"
        | "gmdate"
        | "md5"
        | "sha1"
        | "mb_strtolower"
        | "mb_strtoupper"
        | "mb_convert_case" => "string",

        // int
        "strlen"
        | "count"
        | "sizeof"
        | "strcmp"
        | "strcasecmp"
        | "strncmp"
        | "strncasecmp"
        | "strnatcmp"
        | "strnatcasecmp"
        | "ord"
        | "crc32"
        | "time"
        | "intdiv"
        | "levenshtein"
        | "similar_text"
        | "substr_count"
        | "strspn"
        | "strcspn"
        | "rand"
        | "mt_rand"
        | "random_int"
        | "getrandmax"
        | "mt_getrandmax"
        | "memory_get_usage"
        | "memory_get_peak_usage" => "int",

        // float
        "floatval" | "sqrt" | "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "atan2"
        | "sinh" | "cosh" | "tanh" | "exp" | "log" | "log10" | "deg2rad" | "rad2deg" | "hypot"
        | "fmod" | "pi" | "lcg_value" | "ceil" | "floor" | "round" => "float",

        // bool
        "ctype_alpha" | "ctype_alnum" | "ctype_digit" | "ctype_space" | "ctype_upper"
        | "ctype_lower" | "ctype_punct" | "ctype_xdigit" | "ctype_cntrl" | "ctype_graph"
        | "ctype_print" | "is_array" | "is_string" | "is_int" | "is_integer" | "is_long"
        | "is_float" | "is_double" | "is_bool" | "is_null" | "is_object" | "is_callable"
        | "is_iterable" | "is_scalar" | "is_numeric" | "is_countable" | "is_a"
        | "is_subclass_of" | "boolval" | "in_array" | "array_key_exists" | "key_exists"
        | "str_contains" | "str_starts_with" | "str_ends_with" | "function_exists"
        | "method_exists" | "property_exists" | "class_exists" | "interface_exists"
        | "trait_exists" | "enum_exists" | "defined" | "extension_loaded" | "hash_equals"
        | "fnmatch" => "bool",

        _ => return None,
    };
    Some(type_name)
}

/// Class of a `new Foo()` with a plain single-part class name, as written.
fn class_name_from_new(new: &ExprNew<'_>) -> Option<String> {
    let Some(Node::Name(name)) = new.class.as_ref() else {
        return None;
    };
    let [Node::NamePart(part)] = name.parts.as_deref()? else {
        return None;
    };
    Some(bytes_to_string(part.value))
}

fn is_numeric_type(type_name: &str) -> bool {
    type_name == "int" || type_name == "float"
}

/// A parameter's declared type as a bare name: an identifier or a single-part
/// name. Nullable, union and intersection types are unresolved.
fn builtin_type_name(type_node: Option<&Node<'_>>) -> Option<String> {
    match type_node? {
        Node::Identifier(identifier) => Some(bytes_to_string(identifier.value)),
        Node::Name(name) => {
            let [Node::NamePart(part)] = name.parts.as_deref()? else {
                return None;
            };
            Some(bytes_to_string(part.value))
        }
        _ => None,
    }
}

/// Every parameter name mapped to its declared type, untyped ones included.
fn parameter_type_map<'t, 'a>(
    params: &'t Option<crate::ast::Vec<'a, Node<'a>>>,
) -> HashMap<String, Option<&'t Node<'a>>> {
    let mut types = HashMap::new();
    for parameter in params.iter().flatten() {
        let Node::Parameter(parameter) = parameter else {
            continue;
        };
        let Some(Node::ExprVariable(variable)) = parameter.var.as_ref() else {
            continue;
        };
        if let Some(name) = identifier_name(variable.name.as_ref()) {
            types.insert(name, parameter.r#type.as_ref());
        }
    }
    types
}

/// A declared type as a bare name: an identifier, the trailing segment of a
/// class name, or the inner type of a nullable. Unions and intersections are
/// unresolved.
fn declared_type_name(type_node: &Node<'_>) -> Option<String> {
    match type_node {
        Node::Identifier(identifier) => Some(bytes_to_string(identifier.value)),
        Node::Nullable(nullable) => declared_type_name(nullable.expr.as_ref()?),
        Node::Name(name) => trailing_name_part(&name.parts),
        Node::NameFullyQualified(name) => trailing_name_part(&name.parts),
        Node::NameRelative(name) => trailing_name_part(&name.parts),
        _ => None,
    }
}

fn trailing_name_part(parts: &Option<crate::ast::Vec<'_, Node<'_>>>) -> Option<String> {
    match parts.as_deref()?.last()? {
        Node::NamePart(part) => Some(bytes_to_string(part.value)),
        _ => None,
    }
}

/// A variable's name without the leading `$`.
fn variable_name(node: Option<&Node<'_>>) -> Option<String> {
    let Some(Node::ExprVariable(variable)) = node else {
        return None;
    };
    let name = identifier_name(variable.name.as_ref())?;
    Some(name.strip_prefix('$').map(str::to_string).unwrap_or(name))
}

fn identifier_name(node: Option<&Node<'_>>) -> Option<String> {
    match node {
        Some(Node::Identifier(identifier)) => Some(bytes_to_string(identifier.value)),
        _ => None,
    }
}

/// Whether a node is the `$this` variable.
fn is_this(node: Option<&Node<'_>>) -> bool {
    let Some(Node::ExprVariable(variable)) = node else {
        return false;
    };
    identifier_name(variable.name.as_ref()).as_deref() == Some("$this")
}

/// Whether a constant fetch is `true` or `false`.
fn is_boolean_constant(fetch: &ExprConstFetch<'_>) -> bool {
    let Some(Node::Name(name)) = fetch.r#const.as_ref() else {
        return false;
    };
    trailing_name_part(&name.parts)
        .is_some_and(|name| name.eq_ignore_ascii_case("true") || name.eq_ignore_ascii_case("false"))
}

fn bytes_to_string(bytes: Option<&[u8]>) -> String {
    String::from_utf8_lossy(bytes.unwrap_or_default()).into_owned()
}
