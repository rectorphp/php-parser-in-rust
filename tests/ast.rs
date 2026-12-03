use php_parser::ast::*;

#[test]
fn attribute_bag_set_get() {
    let arena = Arena::new();
    let mut bag = Attributes::default();

    assert!(bag.get("type").is_none(), "empty bag reported a value");

    bag.set(&arena, "type", "User");
    assert_eq!(Some("User"), bag.get("type"));

    bag.set(&arena, "type", "Admin");
    assert_eq!(Some("Admin"), bag.get("type"), "overwrite failed");
}

/// Every node carries attributes.
#[test]
fn node_carries_attributes() {
    let arena = Arena::new();
    let mut node: Node<'_> = ExprVariable::default().node(&arena);
    node.attributes_mut().set(&arena, "type", "string");
    assert_eq!(Some("string"), node.attributes().get("type"));
}

fn name_part<'a>(arena: &'a Arena, value: &'static str) -> Node<'a> {
    NamePart {
        value: Some(value.as_bytes()),
        ..Default::default()
    }
    .node(arena)
}

#[test]
fn to_string_of_names() {
    let arena = Arena::new();
    let name: Node<'_> = Name {
        parts: Some(Vec::from_iter_in(
            [
                name_part(&arena, "App"),
                name_part(&arena, "Entity"),
                name_part(&arena, "User"),
            ],
            &arena,
        )),
        ..Default::default()
    }
    .node(&arena);
    assert_eq!("App\\Entity\\User", to_string(&name));

    let fully_qualified: Node<'_> = NameFullyQualified {
        parts: Some(Vec::from_iter_in(
            [name_part(&arena, "App"), name_part(&arena, "User")],
            &arena,
        )),
        ..Default::default()
    }
    .node(&arena);
    assert_eq!("App\\User", to_string(&fully_qualified));

    assert_eq!("User", to_string(&name_part(&arena, "User")));
    let identifier: Node<'_> = Identifier {
        value: Some(b"string"),
        ..Default::default()
    }
    .node(&arena);
    assert_eq!("string", to_string(&identifier));
    assert_eq!("", to_string(&Root::default().node(&arena)));
}

#[test]
fn is_reserved_type_matches_keywords() {
    for reserved in [
        "int", "STRING", "Bool", "void", "iterable", "self", "static", "mixed", "never",
    ] {
        assert!(is_reserved_type(reserved), "expected {reserved:?} reserved");
    }
    for class_name in ["App\\User", "Closure", "Iterator", "Stringable"] {
        assert!(
            !is_reserved_type(class_name),
            "expected {class_name:?} not reserved"
        );
    }
}
