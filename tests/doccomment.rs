use php_parser::ast::Node;
use php_parser::version::Version;
use php_parser::visitor::doccomment::{get_doc_comment, get_doc_comment_text};
use php_parser::{Config, parse};

/// Parse `source` and run `check` on its first class, top-level or in a namespace.
fn with_first_class(source: &str, check: impl FnOnce(&Node<'_>)) {
    let result = parse(
        source.as_bytes(),
        Config {
            version: Some(Version::new(8, 4)),
        },
    )
    .expect("supported version");
    let root = result.root.expect("root node");
    let Node::Root(root) = &root else {
        panic!("expected a root node");
    };

    for stmt in root.stmts.iter().flatten() {
        if let Node::StmtClass(_) = stmt {
            return check(stmt);
        }
        if let Node::StmtNamespace(namespace) = stmt {
            for inner in namespace.stmts.iter().flatten() {
                if let Node::StmtClass(_) = inner {
                    return check(inner);
                }
            }
        }
    }
    panic!("no class found");
}

#[test]
#[ignore = "needs parser"]
fn get_doc_comment_of_class() {
    with_first_class(
        "<?php
/**
 * @api
 */
final class Foo
{
}
",
        |class| {
            let doc = get_doc_comment(class).expect("doc comment");
            assert!(String::from_utf8_lossy(doc.bytes()).contains("@api"));
            assert!(get_doc_comment_text(class).contains("@api"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn get_doc_comment_with_attribute() {
    with_first_class(
        "<?php
/** @deprecated */
#[SomeAttribute]
final class Bar
{
}
",
        |class| {
            assert!(get_doc_comment_text(class).contains("@deprecated"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn get_doc_comment_none() {
    with_first_class(
        "<?php
final class Baz
{
}
",
        |class| {
            assert!(get_doc_comment(class).is_none());
            assert_eq!("", get_doc_comment_text(class));
        },
    );
}
