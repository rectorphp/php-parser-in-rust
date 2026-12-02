use std::borrow::Cow;

use php_parser::ast::*;
use php_parser::version::Version;
use php_parser::visitor::nsresolver::{NamespaceResolver, resolve_names, resolved_name};
use php_parser::visitor::traverser::traverse;
use php_parser::visitor::walk::walk;
use php_parser::{Config, parse};

fn bytes(value: &'static str) -> Option<Cow<'static, [u8]>> {
    Some(Cow::Borrowed(value.as_bytes()))
}

fn parts(parts: &[&'static str]) -> Option<Vec<Node<'static>>> {
    Some(
        parts
            .iter()
            .map(|part| {
                NamePart {
                    value: bytes(part),
                    ..Default::default()
                }
                .into()
            })
            .collect(),
    )
}

fn name(name_parts: &[&'static str]) -> Node<'static> {
    Name {
        parts: parts(name_parts),
        ..Default::default()
    }
    .into()
}

fn fully_qualified(name_parts: &[&'static str]) -> Node<'static> {
    NameFullyQualified {
        parts: parts(name_parts),
        ..Default::default()
    }
    .into()
}

fn relative(name_parts: &[&'static str]) -> Node<'static> {
    NameRelative {
        parts: parts(name_parts),
        ..Default::default()
    }
    .into()
}

fn identifier(value: &'static str) -> Node<'static> {
    Identifier {
        value: bytes(value),
        ..Default::default()
    }
    .into()
}

fn variable(value: &'static str) -> Node<'static> {
    ExprVariable {
        name: Some(identifier(value)),
        ..Default::default()
    }
    .into()
}

fn lnumber(value: &'static str) -> Node<'static> {
    ScalarLnumber {
        value: bytes(value),
        ..Default::default()
    }
    .into()
}

fn stmt_list(stmts: Vec<Node<'static>>) -> Node<'static> {
    StmtStmtList {
        stmts: Some(stmts),
        ..Default::default()
    }
    .into()
}

fn use_list(r#type: Option<&'static str>, uses: Vec<Node<'static>>) -> Node<'static> {
    StmtUseList {
        r#type: r#type.map(identifier),
        uses: Some(uses),
        ..Default::default()
    }
    .into()
}

fn use_name(r#use: Node<'static>) -> Node<'static> {
    StmtUse {
        r#use: Some(r#use),
        ..Default::default()
    }
    .into()
}

fn namespace(name_parts: &[&'static str]) -> Node<'static> {
    StmtNamespace {
        name: Some(name(name_parts)),
        ..Default::default()
    }
    .into()
}

fn parameter(r#type: Node<'static>, var: &'static str) -> Node<'static> {
    Parameter {
        r#type: Some(r#type),
        var: Some(variable(var)),
        ..Default::default()
    }
    .into()
}

fn nullable(expr: Node<'static>) -> Node<'static> {
    Nullable {
        expr: Some(expr),
        ..Default::default()
    }
    .into()
}

fn static_call(class: Node<'static>, call: &'static str) -> Node<'static> {
    ExprStaticCall {
        class: Some(class),
        call: Some(identifier(call)),
        ..Default::default()
    }
    .into()
}

fn constant(name: &'static str) -> Node<'static> {
    StmtConstant {
        name: Some(identifier(name)),
        expr: Some(lnumber("1")),
        ..Default::default()
    }
    .into()
}

fn stmt_expression(expr: Node<'static>) -> Node<'static> {
    StmtExpression {
        expr: Some(expr),
        ..Default::default()
    }
    .into()
}

/// Run the resolver over `tree`.
fn resolve(tree: &mut Node<'_>) {
    traverse(&mut NamespaceResolver::new(), tree);
}

/// Every resolved node in pre-order as (kind, source name, resolved name).
fn resolved(tree: &Node<'_>) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    walk(tree, &mut |node| {
        if let Some(resolved) = resolved_name(node) {
            found.push((
                node.kind().to_string(),
                to_string(node),
                resolved.to_string(),
            ));
        }
    });
    found
}

fn expected(entries: &[(&str, &str, &str)]) -> Vec<(String, String, String)> {
    entries
        .iter()
        .map(|(kind, source, resolved)| {
            (kind.to_string(), source.to_string(), resolved.to_string())
        })
        .collect()
}

fn assert_resolved(mut tree: Node<'_>, entries: &[(&str, &str, &str)]) {
    resolve(&mut tree);
    assert_eq!(expected(entries), resolved(&tree));
}

#[test]
fn resolve_static_call() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(name(&["A", "B"]))]),
        static_call(name(&["B", "C"]), "foo"),
    ]);
    assert_resolved(tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_static_property_fetch() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(name(&["A", "B"]))]),
        ExprStaticPropertyFetch {
            class: Some(name(&["B", "C"])),
            prop: Some(identifier("foo")),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_class_const_fetch() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(name(&["A", "B"]))]),
        ExprClassConstFetch {
            class: Some(name(&["B", "C"])),
            r#const: Some(identifier("FOO")),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_new() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(name(&["A", "B"]))]),
        ExprNew {
            class: Some(name(&["B", "C"])),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_instance_of() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(name(&["A", "B"]))]),
        ExprInstanceOf {
            expr: Some(variable("foo")),
            class: Some(name(&["B", "C"])),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_instance_catch() {
    let tree = stmt_list(vec![
        use_list(
            None,
            vec![
                use_name(name(&["A", "B"])),
                StmtUse {
                    r#use: Some(name(&["D", "E"])),
                    alias: Some(identifier("F")),
                    ..Default::default()
                }
                .into(),
            ],
        ),
        StmtTry {
            stmts: Some(vec![]),
            catches: Some(vec![
                StmtCatch {
                    types: Some(vec![name(&["B", "C"]), name(&["F"])]),
                    var: Some(variable("foo")),
                    stmts: Some(vec![]),
                    ..Default::default()
                }
                .into(),
            ]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B\\C", "A\\B\\C"), ("Name", "F", "D\\E")]);
}

#[test]
fn resolve_function_call() {
    let tree = stmt_list(vec![
        use_list(Some("function"), vec![use_name(name(&["A", "B"]))]),
        ExprFunctionCall {
            function: Some(name(&["B"])),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B", "A\\B")]);
}

#[test]
fn resolve_const_fetch() {
    let tree = stmt_list(vec![
        use_list(Some("const"), vec![use_name(name(&["A", "B"]))]),
        ExprConstFetch {
            r#const: Some(name(&["B"])),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("Name", "B", "A\\B")]);
}

#[test]
fn resolve_group_use() {
    let tree = stmt_list(vec![
        StmtGroupUseList {
            prefix: Some(name(&["A", "B"])),
            uses: Some(vec![
                StmtUse {
                    r#type: Some(identifier("Function")),
                    r#use: Some(name(&["F"])),
                    ..Default::default()
                }
                .into(),
                StmtUse {
                    r#type: Some(identifier("const")),
                    r#use: Some(name(&["C"])),
                    ..Default::default()
                }
                .into(),
            ]),
            ..Default::default()
        }
        .into(),
        StmtGroupUseList {
            prefix: Some(name(&["B", "D"])),
            r#type: Some(identifier("Function")),
            uses: Some(vec![use_name(name(&["E"]))]),
            ..Default::default()
        }
        .into(),
        ExprConstFetch {
            r#const: Some(name(&["C"])),
            ..Default::default()
        }
        .into(),
        ExprFunctionCall {
            function: Some(name(&["F"])),
            ..Default::default()
        }
        .into(),
        ExprFunctionCall {
            function: Some(name(&["E"])),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("Name", "C", "A\\B\\C"),
            ("Name", "F", "A\\B\\F"),
            ("Name", "E", "B\\D\\E"),
        ],
    );
}

#[test]
fn resolve_trait_use() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(name(&["A", "B"]))]),
        StmtTraitUse {
            traits: Some(vec![name(&["B"]), relative(&["B"])]),
            adaptations: Some(vec![
                StmtTraitUsePrecedence {
                    r#trait: Some(fully_qualified(&["B"])),
                    method: Some(identifier("foo")),
                    insteadof: Some(vec![fully_qualified(&["B", "C"])]),
                    ..Default::default()
                }
                .into(),
                StmtTraitUseAlias {
                    r#trait: Some(relative(&["B", "C"])),
                    method: Some(identifier("foo")),
                    alias: Some(identifier("bar")),
                    ..Default::default()
                }
                .into(),
            ]),
            ..Default::default()
        }
        .into(),
        StmtTraitUse {
            traits: Some(vec![name(&["D"])]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("Name", "B", "A\\B"),
            ("NameRelative", "B", "B"),
            ("NameFullyQualified", "B", "B"),
            ("NameFullyQualified", "B\\C", "B\\C"),
            ("NameRelative", "B\\C", "B\\C"),
            ("Name", "D", "D"),
        ],
    );
}

#[test]
fn resolve_class_name() {
    let tree = stmt_list(vec![
        StmtClass {
            name: Some(identifier("A")),
            extends: Some(name(&["A", "B"])),
            implements: Some(vec![name(&["B", "C"])]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtClass", "", "A"),
            ("Name", "A\\B", "A\\B"),
            ("Name", "B\\C", "B\\C"),
        ],
    );
}

#[test]
fn resolve_interface_name() {
    let tree = stmt_list(vec![
        StmtInterface {
            name: Some(identifier("A")),
            extends: Some(vec![name(&["A", "B"]), name(&["B", "C"])]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtInterface", "", "A"),
            ("Name", "A\\B", "A\\B"),
            ("Name", "B\\C", "B\\C"),
        ],
    );
}

#[test]
fn resolve_trait_name() {
    let tree = stmt_list(vec![
        StmtTrait {
            name: Some(identifier("A")),
            stmts: Some(vec![]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(tree, &[("StmtTrait", "", "A")]);
}

#[test]
fn resolve_function_name() {
    let tree = stmt_list(vec![
        StmtFunction {
            name: Some(identifier("A")),
            params: Some(vec![parameter(name(&["A", "B"]), "foo")]),
            return_type: Some(nullable(name(&["B", "C"]))),
            stmts: Some(vec![]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtFunction", "", "A"),
            ("Name", "A\\B", "A\\B"),
            ("Name", "B\\C", "B\\C"),
        ],
    );
}

#[test]
fn resolve_method_name() {
    let tree = StmtClassMethod {
        name: Some(identifier("A")),
        params: Some(vec![parameter(name(&["A", "B"]), "foo")]),
        return_type: Some(nullable(name(&["B", "C"]))),
        stmt: Some(stmt_list(vec![])),
        ..Default::default()
    }
    .into();
    assert_resolved(tree, &[("Name", "A\\B", "A\\B"), ("Name", "B\\C", "B\\C")]);
}

#[test]
fn resolve_closure_name() {
    let tree = ExprClosure {
        params: Some(vec![parameter(name(&["A", "B"]), "foo")]),
        return_type: Some(nullable(name(&["B", "C"]))),
        stmts: Some(vec![]),
        ..Default::default()
    }
    .into();
    assert_resolved(tree, &[("Name", "A\\B", "A\\B"), ("Name", "B\\C", "B\\C")]);
}

#[test]
fn resolve_arrow_function_name() {
    let tree = ExprArrowFunction {
        params: Some(vec![parameter(name(&["A", "B"]), "foo")]),
        return_type: Some(nullable(name(&["B", "C"]))),
        expr: Some(variable("foo")),
        ..Default::default()
    }
    .into();
    assert_resolved(tree, &[("Name", "A\\B", "A\\B"), ("Name", "B\\C", "B\\C")]);
}

#[test]
fn resolve_constants_name() {
    let tree = stmt_list(vec![
        namespace(&["A", "B"]),
        StmtConstList {
            consts: Some(vec![constant("B"), constant("C")]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtConstant", "", "A\\B\\B"),
            ("StmtConstant", "", "A\\B\\C"),
        ],
    );
}

#[test]
fn resolve_namespaces() {
    let tree = stmt_list(vec![
        namespace(&["A", "B"]),
        StmtConstList {
            consts: Some(vec![constant("B"), constant("C")]),
            ..Default::default()
        }
        .into(),
        static_call(name(&["F", "G"]), "foo"),
        StmtNamespace {
            stmts: Some(vec![]),
            ..Default::default()
        }
        .into(),
        StmtNamespace {
            name: Some(name(&["C", "D"])),
            stmts: Some(vec![
                use_list(None, vec![use_name(name(&["A", "C"]))]),
                static_call(relative(&["C", "E"]), "foo"),
                static_call(name(&["C", "F"]), "foo"),
            ]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtConstant", "", "A\\B\\B"),
            ("StmtConstant", "", "A\\B\\C"),
            ("Name", "F\\G", "A\\B\\F\\G"),
            ("NameRelative", "C\\E", "C\\D\\C\\E"),
            ("Name", "C\\F", "A\\C\\F"),
        ],
    );
}

#[test]
fn resolve_static_call_dinamic_class_name() {
    let tree = stmt_list(vec![static_call(variable("foo"), "foo")]);
    assert_resolved(tree, &[]);
}

#[test]
fn do_not_resolve_reserved_constants() {
    let const_fetch = |value| {
        stmt_expression(
            ExprConstFetch {
                r#const: Some(name(&[value])),
                ..Default::default()
            }
            .into(),
        )
    };
    let tree = stmt_list(vec![
        namespace(&["Foo"]),
        const_fetch("True"),
        const_fetch("False"),
        const_fetch("NULL"),
    ]);
    assert_resolved(
        tree,
        &[
            ("Name", "True", "true"),
            ("Name", "False", "false"),
            ("Name", "NULL", "null"),
        ],
    );
}

#[test]
fn do_not_resolve_reserved_names() {
    let tree = stmt_list(vec![
        namespace(&["Foo"]),
        StmtFunction {
            name: Some(identifier("bar")),
            params: Some(vec![
                parameter(name(&["int"]), "Int"),
                parameter(name(&["float"]), "Float"),
                parameter(name(&["bool"]), "Bool"),
                parameter(name(&["string"]), "String"),
                parameter(name(&["void"]), "Void"),
                parameter(name(&["iterable"]), "Iterable"),
                parameter(name(&["object"]), "Object"),
            ]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtFunction", "", "Foo\\bar"),
            ("Name", "int", "int"),
            ("Name", "float", "float"),
            ("Name", "bool", "bool"),
            ("Name", "string", "string"),
            ("Name", "void", "void"),
            ("Name", "iterable", "iterable"),
            ("Name", "object", "object"),
        ],
    );
}

#[test]
fn do_not_resolve_reserved_special_names() {
    let tree = stmt_list(vec![
        namespace(&["Foo"]),
        StmtClass {
            name: Some(identifier("Bar")),
            stmts: Some(vec![
                stmt_expression(static_call(name(&["Self"]), "func")),
                stmt_expression(static_call(name(&["Static"]), "func")),
                stmt_expression(static_call(name(&["Parent"]), "func")),
            ]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtClass", "", "Foo\\Bar"),
            ("Name", "Self", "self"),
            ("Name", "Static", "static"),
            ("Name", "Parent", "parent"),
        ],
    );
}

#[test]
fn resolve_property_type_name() {
    let property_list = |r#type| -> Node<'static> {
        StmtPropertyList {
            r#type: Some(r#type),
            ..Default::default()
        }
        .into()
    };
    let tree = stmt_list(vec![
        namespace(&["Foo"]),
        StmtClass {
            name: Some(identifier("Bar")),
            stmts: Some(vec![
                property_list(name(&["A", "B"])),
                property_list(relative(&["A", "B"])),
                property_list(fully_qualified(&["A", "B"])),
            ]),
            ..Default::default()
        }
        .into(),
    ]);
    assert_resolved(
        tree,
        &[
            ("StmtClass", "", "Foo\\Bar"),
            ("Name", "A\\B", "Foo\\A\\B"),
            ("NameRelative", "A\\B", "Foo\\A\\B"),
            ("NameFullyQualified", "A\\B", "A\\B"),
        ],
    );
}

/// The parser emits a NameRelative for the common unqualified `use App\Mailer;`;
/// the alias must still be registered from it.
#[test]
fn resolve_use_with_relative_name() {
    let tree = stmt_list(vec![
        use_list(None, vec![use_name(relative(&["App", "Mailer"]))]),
        static_call(name(&["Mailer"]), "send"),
    ]);
    assert_resolved(tree, &[("Name", "Mailer", "App\\Mailer")]);
}

fn parse_resolved<'a>(source: &'a [u8], version: Version) -> Node<'a> {
    let result = parse(
        source,
        Config {
            version: Some(version),
        },
    )
    .expect("supported version");
    let mut root = result.root.expect("root node");
    resolve_names(&mut root);
    root
}

#[test]
#[ignore = "needs parser"]
fn resolve_attribute_name() {
    let root = parse_resolved(
        b"<?php
namespace App;
use App\\Attribute\\AsThing;
#[AsThing]
final class Controller
{
}
",
        Version::new(8, 4),
    );

    let mut attributes = Vec::new();
    walk(&root, &mut |node| {
        if let Node::Attribute(attribute) = node {
            attributes.push(attribute);
        }
    });
    assert_eq!(1, attributes.len());

    let attribute_name = attributes[0].name.as_ref().expect("attribute name");
    assert_eq!(
        Some("App\\Attribute\\AsThing"),
        resolved_name(attribute_name)
    );
}

/// Sorted resolved names of every Name node in `source`.
fn resolve_type_names(source: &str, version: Version) -> Vec<String> {
    let root = parse_resolved(source.as_bytes(), version);
    let mut resolved_names = Vec::new();
    walk(&root, &mut |node| {
        if let Node::Name(_) = node
            && let Some(resolved) = resolved_name(node)
        {
            resolved_names.push(resolved.to_string());
        }
    });
    resolved_names.sort();
    resolved_names
}

#[test]
#[ignore = "needs parser"]
fn do_not_resolve_builtin_type_in_param() {
    let resolved_names = resolve_type_names(
        "<?php
namespace App;
function run(null $a, false $b, true $c, mixed $d) {}
",
        Version::new(8, 4),
    );
    assert_eq!(vec!["false", "mixed", "null", "true"], resolved_names);
}

#[test]
#[ignore = "needs parser"]
fn do_not_resolve_builtin_type_in_return() {
    let resolved_names = resolve_type_names(
        "<?php
namespace App;
function first(): null {}
function second(): false {}
function third(): true {}
function fourth(): mixed {}
function fifth(): never {}
",
        Version::new(8, 4),
    );
    assert_eq!(
        vec!["false", "mixed", "never", "null", "true"],
        resolved_names
    );
}

#[test]
#[ignore = "needs parser"]
fn do_not_resolve_builtin_type_in_property() {
    let resolved_names = resolve_type_names(
        "<?php
namespace App;
final class Holder
{
    public null $a;
    public false $b;
    public true $c;
    public mixed $d;
}
",
        Version::new(8, 4),
    );
    assert_eq!(vec!["false", "mixed", "null", "true"], resolved_names);
}

#[test]
#[ignore = "needs parser"]
fn do_not_resolve_builtin_type_in_union_and_nullable() {
    let resolved_names = resolve_type_names(
        "<?php
namespace App;
final class Holder
{
    public function run(Item|NULL $item, ?Mixed $value): Item|False {}
}
",
        Version::new(8, 4),
    );
    assert_eq!(
        vec!["App\\Item", "App\\Item", "false", "mixed", "null"],
        resolved_names
    );
}

#[test]
#[ignore = "needs parser"]
fn resolve_class_named_like_builtin_type() {
    let resolved_names = resolve_type_names(
        "<?php
namespace App;
function run(Nullable $a, Mixedness $b): Never\\Type {}
",
        Version::new(8, 4),
    );
    assert_eq!(
        vec!["App\\Mixedness", "App\\Never\\Type", "App\\Nullable"],
        resolved_names
    );
}

#[test]
#[ignore = "needs parser"]
fn resolve_mixed_and_never_as_class_outside_type_position() {
    let resolved_names = resolve_type_names(
        "<?php
namespace App;
class Mixed {}
class Never {}
class Child extends Mixed {}
function run($value) {
    new Never();
    return $value instanceof Mixed;
}
",
        Version::new(7, 4),
    );
    assert_eq!(
        vec!["App\\Mixed", "App\\Mixed", "App\\Never"],
        resolved_names
    );
}
