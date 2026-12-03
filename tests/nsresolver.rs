use std::vec::Vec;

use php_parser::ast::{self, *};
use php_parser::version::Version;
use php_parser::visitor::nsresolver::{NamespaceResolver, resolve_names, resolved_name};
use php_parser::visitor::traverser::traverse;
use php_parser::visitor::walk::walk;
use php_parser::{Config, parse};

fn bytes(value: &'static str) -> Option<&'static [u8]> {
    Some(value.as_bytes())
}

fn list<'a, const N: usize>(
    arena: &'a Arena,
    nodes: [Node<'a>; N],
) -> Option<ast::Vec<'a, Node<'a>>> {
    Some(ast::Vec::from_iter_in(nodes, arena))
}

fn parts<'a>(arena: &'a Arena, parts: &[&'static str]) -> Option<ast::Vec<'a, Node<'a>>> {
    Some(ast::Vec::from_iter_in(
        parts.iter().map(|part| {
            NamePart {
                value: bytes(part),
                ..Default::default()
            }
            .node(arena)
        }),
        arena,
    ))
}

fn name<'a>(arena: &'a Arena, name_parts: &[&'static str]) -> Node<'a> {
    Name {
        parts: parts(arena, name_parts),
        ..Default::default()
    }
    .node(arena)
}

fn fully_qualified<'a>(arena: &'a Arena, name_parts: &[&'static str]) -> Node<'a> {
    NameFullyQualified {
        parts: parts(arena, name_parts),
        ..Default::default()
    }
    .node(arena)
}

fn relative<'a>(arena: &'a Arena, name_parts: &[&'static str]) -> Node<'a> {
    NameRelative {
        parts: parts(arena, name_parts),
        ..Default::default()
    }
    .node(arena)
}

fn identifier<'a>(arena: &'a Arena, value: &'static str) -> Node<'a> {
    Identifier {
        value: bytes(value),
        ..Default::default()
    }
    .node(arena)
}

fn variable<'a>(arena: &'a Arena, value: &'static str) -> Node<'a> {
    ExprVariable {
        name: Some(identifier(arena, value)),
        ..Default::default()
    }
    .node(arena)
}

fn lnumber<'a>(arena: &'a Arena, value: &'static str) -> Node<'a> {
    ScalarLnumber {
        value: bytes(value),
        ..Default::default()
    }
    .node(arena)
}

fn stmt_list<'a>(arena: &'a Arena, stmts: Vec<Node<'a>>) -> Node<'a> {
    StmtStmtList {
        stmts: Some(ast::Vec::from_iter_in(stmts, arena)),
        ..Default::default()
    }
    .node(arena)
}

fn use_list<'a>(arena: &'a Arena, r#type: Option<&'static str>, uses: Vec<Node<'a>>) -> Node<'a> {
    StmtUseList {
        r#type: r#type.map(|value| identifier(arena, value)),
        uses: Some(ast::Vec::from_iter_in(uses, arena)),
        ..Default::default()
    }
    .node(arena)
}

fn use_name<'a>(arena: &'a Arena, r#use: Node<'a>) -> Node<'a> {
    StmtUse {
        r#use: Some(r#use),
        ..Default::default()
    }
    .node(arena)
}

fn namespace<'a>(arena: &'a Arena, name_parts: &[&'static str]) -> Node<'a> {
    StmtNamespace {
        name: Some(name(arena, name_parts)),
        ..Default::default()
    }
    .node(arena)
}

fn parameter<'a>(arena: &'a Arena, r#type: Node<'a>, var: &'static str) -> Node<'a> {
    Parameter {
        r#type: Some(r#type),
        var: Some(variable(arena, var)),
        ..Default::default()
    }
    .node(arena)
}

fn nullable<'a>(arena: &'a Arena, expr: Node<'a>) -> Node<'a> {
    Nullable {
        expr: Some(expr),
        ..Default::default()
    }
    .node(arena)
}

fn static_call<'a>(arena: &'a Arena, class: Node<'a>, call: &'static str) -> Node<'a> {
    ExprStaticCall {
        class: Some(class),
        call: Some(identifier(arena, call)),
        ..Default::default()
    }
    .node(arena)
}

fn constant<'a>(arena: &'a Arena, name: &'static str) -> Node<'a> {
    StmtConstant {
        name: Some(identifier(arena, name)),
        expr: Some(lnumber(arena, "1")),
        ..Default::default()
    }
    .node(arena)
}

fn stmt_expression<'a>(arena: &'a Arena, expr: Node<'a>) -> Node<'a> {
    StmtExpression {
        expr: Some(expr),
        ..Default::default()
    }
    .node(arena)
}

/// Run the resolver over `tree`.
fn resolve<'a>(arena: &'a Arena, tree: &mut Node<'a>) {
    traverse(&mut NamespaceResolver::new(arena), tree);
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

fn assert_resolved<'a>(arena: &'a Arena, mut tree: Node<'a>, entries: &[(&str, &str, &str)]) {
    resolve(arena, &mut tree);
    assert_eq!(expected(entries), resolved(&tree));
}

#[test]
fn resolve_static_call() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            static_call(&arena, name(&arena, &["B", "C"]), "foo"),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_static_property_fetch() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            ExprStaticPropertyFetch {
                class: Some(name(&arena, &["B", "C"])),
                prop: Some(identifier(&arena, "foo")),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_class_const_fetch() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            ExprClassConstFetch {
                class: Some(name(&arena, &["B", "C"])),
                r#const: Some(identifier(&arena, "FOO")),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_new() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            ExprNew {
                class: Some(name(&arena, &["B", "C"])),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_instance_of() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            ExprInstanceOf {
                expr: Some(variable(&arena, "foo")),
                class: Some(name(&arena, &["B", "C"])),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B\\C", "A\\B\\C")]);
}

#[test]
fn resolve_instance_catch() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![
                    use_name(&arena, name(&arena, &["A", "B"])),
                    StmtUse {
                        r#use: Some(name(&arena, &["D", "E"])),
                        alias: Some(identifier(&arena, "F")),
                        ..Default::default()
                    }
                    .node(&arena),
                ],
            ),
            StmtTry {
                stmts: list(&arena, []),
                catches: list(
                    &arena,
                    [StmtCatch {
                        types: list(&arena, [name(&arena, &["B", "C"]), name(&arena, &["F"])]),
                        var: Some(variable(&arena, "foo")),
                        stmts: list(&arena, []),
                        ..Default::default()
                    }
                    .node(&arena)],
                ),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
        tree,
        &[("Name", "B\\C", "A\\B\\C"), ("Name", "F", "D\\E")],
    );
}

#[test]
fn resolve_function_call() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                Some("function"),
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            ExprFunctionCall {
                function: Some(name(&arena, &["B"])),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B", "A\\B")]);
}

#[test]
fn resolve_const_fetch() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                Some("const"),
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            ExprConstFetch {
                r#const: Some(name(&arena, &["B"])),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "B", "A\\B")]);
}

#[test]
fn resolve_group_use() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            StmtGroupUseList {
                prefix: Some(name(&arena, &["A", "B"])),
                uses: list(
                    &arena,
                    [
                        StmtUse {
                            r#type: Some(identifier(&arena, "Function")),
                            r#use: Some(name(&arena, &["F"])),
                            ..Default::default()
                        }
                        .node(&arena),
                        StmtUse {
                            r#type: Some(identifier(&arena, "const")),
                            r#use: Some(name(&arena, &["C"])),
                            ..Default::default()
                        }
                        .node(&arena),
                    ],
                ),
                ..Default::default()
            }
            .node(&arena),
            StmtGroupUseList {
                prefix: Some(name(&arena, &["B", "D"])),
                r#type: Some(identifier(&arena, "Function")),
                uses: list(&arena, [use_name(&arena, name(&arena, &["E"]))]),
                ..Default::default()
            }
            .node(&arena),
            ExprConstFetch {
                r#const: Some(name(&arena, &["C"])),
                ..Default::default()
            }
            .node(&arena),
            ExprFunctionCall {
                function: Some(name(&arena, &["F"])),
                ..Default::default()
            }
            .node(&arena),
            ExprFunctionCall {
                function: Some(name(&arena, &["E"])),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, name(&arena, &["A", "B"]))],
            ),
            StmtTraitUse {
                traits: list(&arena, [name(&arena, &["B"]), relative(&arena, &["B"])]),
                adaptations: list(
                    &arena,
                    [
                        StmtTraitUsePrecedence {
                            r#trait: Some(fully_qualified(&arena, &["B"])),
                            method: Some(identifier(&arena, "foo")),
                            insteadof: list(&arena, [fully_qualified(&arena, &["B", "C"])]),
                            ..Default::default()
                        }
                        .node(&arena),
                        StmtTraitUseAlias {
                            r#trait: Some(relative(&arena, &["B", "C"])),
                            method: Some(identifier(&arena, "foo")),
                            alias: Some(identifier(&arena, "bar")),
                            ..Default::default()
                        }
                        .node(&arena),
                    ],
                ),
                ..Default::default()
            }
            .node(&arena),
            StmtTraitUse {
                traits: list(&arena, [name(&arena, &["D"])]),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            StmtClass {
                name: Some(identifier(&arena, "A")),
                extends: Some(name(&arena, &["A", "B"])),
                implements: list(&arena, [name(&arena, &["B", "C"])]),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            StmtInterface {
                name: Some(identifier(&arena, "A")),
                extends: list(
                    &arena,
                    [name(&arena, &["A", "B"]), name(&arena, &["B", "C"])],
                ),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            StmtTrait {
                name: Some(identifier(&arena, "A")),
                stmts: list(&arena, []),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(&arena, tree, &[("StmtTrait", "", "A")]);
}

#[test]
fn resolve_function_name() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            StmtFunction {
                name: Some(identifier(&arena, "A")),
                params: list(
                    &arena,
                    [parameter(&arena, name(&arena, &["A", "B"]), "foo")],
                ),
                return_type: Some(nullable(&arena, name(&arena, &["B", "C"]))),
                stmts: list(&arena, []),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = StmtClassMethod {
        name: Some(identifier(&arena, "A")),
        params: list(
            &arena,
            [parameter(&arena, name(&arena, &["A", "B"]), "foo")],
        ),
        return_type: Some(nullable(&arena, name(&arena, &["B", "C"]))),
        stmt: Some(stmt_list(&arena, vec![])),
        ..Default::default()
    }
    .node(&arena);
    assert_resolved(
        &arena,
        tree,
        &[("Name", "A\\B", "A\\B"), ("Name", "B\\C", "B\\C")],
    );
}

#[test]
fn resolve_closure_name() {
    let arena = Arena::new();
    let tree = ExprClosure {
        params: list(
            &arena,
            [parameter(&arena, name(&arena, &["A", "B"]), "foo")],
        ),
        return_type: Some(nullable(&arena, name(&arena, &["B", "C"]))),
        stmts: list(&arena, []),
        ..Default::default()
    }
    .node(&arena);
    assert_resolved(
        &arena,
        tree,
        &[("Name", "A\\B", "A\\B"), ("Name", "B\\C", "B\\C")],
    );
}

#[test]
fn resolve_arrow_function_name() {
    let arena = Arena::new();
    let tree = ExprArrowFunction {
        params: list(
            &arena,
            [parameter(&arena, name(&arena, &["A", "B"]), "foo")],
        ),
        return_type: Some(nullable(&arena, name(&arena, &["B", "C"]))),
        expr: Some(variable(&arena, "foo")),
        ..Default::default()
    }
    .node(&arena);
    assert_resolved(
        &arena,
        tree,
        &[("Name", "A\\B", "A\\B"), ("Name", "B\\C", "B\\C")],
    );
}

#[test]
fn resolve_constants_name() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            namespace(&arena, &["A", "B"]),
            StmtConstList {
                consts: list(&arena, [constant(&arena, "B"), constant(&arena, "C")]),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
        tree,
        &[
            ("StmtConstant", "", "A\\B\\B"),
            ("StmtConstant", "", "A\\B\\C"),
        ],
    );
}

#[test]
fn resolve_namespaces() {
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            namespace(&arena, &["A", "B"]),
            StmtConstList {
                consts: list(&arena, [constant(&arena, "B"), constant(&arena, "C")]),
                ..Default::default()
            }
            .node(&arena),
            static_call(&arena, name(&arena, &["F", "G"]), "foo"),
            StmtNamespace {
                stmts: list(&arena, []),
                ..Default::default()
            }
            .node(&arena),
            StmtNamespace {
                name: Some(name(&arena, &["C", "D"])),
                stmts: list(
                    &arena,
                    [
                        use_list(
                            &arena,
                            None,
                            vec![use_name(&arena, name(&arena, &["A", "C"]))],
                        ),
                        static_call(&arena, relative(&arena, &["C", "E"]), "foo"),
                        static_call(&arena, name(&arena, &["C", "F"]), "foo"),
                    ],
                ),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![static_call(&arena, variable(&arena, "foo"), "foo")],
    );
    assert_resolved(&arena, tree, &[]);
}

#[test]
fn do_not_resolve_reserved_constants() {
    let arena = Arena::new();
    let const_fetch = |value| {
        stmt_expression(
            &arena,
            ExprConstFetch {
                r#const: Some(name(&arena, &[value])),
                ..Default::default()
            }
            .node(&arena),
        )
    };
    let tree = stmt_list(
        &arena,
        vec![
            namespace(&arena, &["Foo"]),
            const_fetch("True"),
            const_fetch("False"),
            const_fetch("NULL"),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            namespace(&arena, &["Foo"]),
            StmtFunction {
                name: Some(identifier(&arena, "bar")),
                params: list(
                    &arena,
                    [
                        parameter(&arena, name(&arena, &["int"]), "Int"),
                        parameter(&arena, name(&arena, &["float"]), "Float"),
                        parameter(&arena, name(&arena, &["bool"]), "Bool"),
                        parameter(&arena, name(&arena, &["string"]), "String"),
                        parameter(&arena, name(&arena, &["void"]), "Void"),
                        parameter(&arena, name(&arena, &["iterable"]), "Iterable"),
                        parameter(&arena, name(&arena, &["object"]), "Object"),
                    ],
                ),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            namespace(&arena, &["Foo"]),
            StmtClass {
                name: Some(identifier(&arena, "Bar")),
                stmts: list(
                    &arena,
                    [
                        stmt_expression(
                            &arena,
                            static_call(&arena, name(&arena, &["Self"]), "func"),
                        ),
                        stmt_expression(
                            &arena,
                            static_call(&arena, name(&arena, &["Static"]), "func"),
                        ),
                        stmt_expression(
                            &arena,
                            static_call(&arena, name(&arena, &["Parent"]), "func"),
                        ),
                    ],
                ),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let property_list = |r#type| -> Node<'_> {
        StmtPropertyList {
            r#type: Some(r#type),
            ..Default::default()
        }
        .node(&arena)
    };
    let tree = stmt_list(
        &arena,
        vec![
            namespace(&arena, &["Foo"]),
            StmtClass {
                name: Some(identifier(&arena, "Bar")),
                stmts: list(
                    &arena,
                    [
                        property_list(name(&arena, &["A", "B"])),
                        property_list(relative(&arena, &["A", "B"])),
                        property_list(fully_qualified(&arena, &["A", "B"])),
                    ],
                ),
                ..Default::default()
            }
            .node(&arena),
        ],
    );
    assert_resolved(
        &arena,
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
    let arena = Arena::new();
    let tree = stmt_list(
        &arena,
        vec![
            use_list(
                &arena,
                None,
                vec![use_name(&arena, relative(&arena, &["App", "Mailer"]))],
            ),
            static_call(&arena, name(&arena, &["Mailer"]), "send"),
        ],
    );
    assert_resolved(&arena, tree, &[("Name", "Mailer", "App\\Mailer")]);
}

fn parse_resolved<'a>(arena: &'a Arena, source: &'a [u8], version: Version) -> Node<'a> {
    let result = parse(
        arena,
        source,
        Config {
            version: Some(version),
        },
    )
    .expect("supported version");
    let mut root = result.root.expect("root node");
    resolve_names(arena, &mut root);
    root
}

#[test]
fn resolve_attribute_name() {
    let arena = Arena::new();
    let root = parse_resolved(
        &arena,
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
    let arena = Arena::new();
    let root = parse_resolved(&arena, source.as_bytes(), version);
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
