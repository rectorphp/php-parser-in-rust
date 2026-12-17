use php_parser::ast::{Arena, Node};
use php_parser::token::Token;
use php_parser::version::Version;
use php_parser::visitor::leading::{leading_token, leading_token_mut};
use php_parser::visitor::printer::Printer;
use php_parser::visitor::walk::walk;
use php_parser::visitor::walk_mut::walk_mut;
use php_parser::{Config, parse};

fn parse_root<'a>(arena: &'a Arena, source: &'a str) -> Node<'a> {
    let config = Config {
        version: Some(Version::new(8, 3)),
    };
    let result = parse(arena, source.as_bytes(), config).expect("supported version");
    result.root.expect("root node")
}

fn print(root: &Node<'_>) -> String {
    let mut printer = Printer::new(Vec::new());
    printer.print(root).expect("print");
    String::from_utf8(printer.into_inner()).expect("utf-8")
}

#[test]
fn walk_mut_visits_the_nodes_of_walk_in_order() {
    let arena = Arena::new();
    let mut root = parse_root(
        &arena,
        "<?php\nfinal class Some extends Other {\n    public function run(int $a): ?int {\n        return $this->call($a, [1, 2]) ?? null;\n    }\n}\n",
    );

    let mut read_only = Vec::new();
    walk(&root, &mut |node| read_only.push(node.kind()));
    let mut mutable = Vec::new();
    walk_mut(&mut root, &mut |node| mutable.push(node.kind()));

    assert!(read_only.len() > 20);
    assert_eq!(read_only, mutable);
}

#[test]
fn walk_mut_renames_a_method_call() {
    let arena = Arena::new();
    let mut root = parse_root(&arena, "<?php\n$this->old($value);\n");

    walk_mut(&mut root, &mut |node| {
        if let Node::ExprMethodCall(call) = node
            && let Some(Node::Identifier(method)) = &mut call.method
        {
            method.value = Some(b"renamed");
            method.identifier_tkn = Some(arena.alloc(Token {
                value: Some(b"renamed"),
                ..*method.identifier_tkn.expect("name token")
            }));
        }
    });

    assert_eq!(print(&root), "<?php\n$this->renamed($value);\n");
}

#[test]
fn leading_token_carries_the_whitespace_before_a_node() {
    let arena = Arena::new();
    let root = parse_root(&arena, "<?php\nfoo(  $first, $second);\n");

    let mut leading = Vec::new();
    walk(&root, &mut |node| {
        if let Node::Argument(_) = node {
            let token = leading_token(node).expect("argument token");
            let free_floating = token.free_floating.unwrap_or_default();
            leading.push((
                token.bytes(),
                free_floating.first().map(|trivia| trivia.bytes()),
            ));
        }
    });

    assert_eq!(
        leading,
        vec![
            (&b"$first"[..], Some(&b"  "[..])),
            (&b"$second"[..], Some(&b" "[..])),
        ]
    );
}

#[test]
fn leading_token_mut_swaps_the_first_token() {
    let arena = Arena::new();
    let mut root = parse_root(&arena, "<?php\nfoo(  $first);\n");

    walk_mut(&mut root, &mut |node| {
        if let Node::Argument(_) = node {
            let slot = leading_token_mut(node).expect("argument token");
            *slot = arena.alloc(Token {
                free_floating: None,
                ..**slot
            });
        }
    });

    assert_eq!(print(&root), "<?php\nfoo($first);\n");
}

#[test]
fn walk_visits_the_hooks_of_a_property() {
    let arena = Arena::new();
    let config = Config {
        version: Some(Version::new(8, 4)),
    };
    let source =
        "<?php\nclass Some {\n    public array $items {\n        get => $this->map;\n    }\n}\n";
    let mut root = parse(&arena, source.as_bytes(), config)
        .expect("supported version")
        .root
        .expect("root node");

    let mut read_only = Vec::new();
    walk(&root, &mut |node| read_only.push(node.kind()));
    let mut mutable = Vec::new();
    walk_mut(&mut root, &mut |node| mutable.push(node.kind()));

    assert!(read_only.contains(&"PropertyHook"));
    assert!(read_only.contains(&"ExprPropertyFetch"));
    assert_eq!(read_only, mutable);
}
