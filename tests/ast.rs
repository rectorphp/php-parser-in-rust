use std::borrow::Cow;

use php_parser::ast::*;

#[test]
fn attribute_bag_set_get() {
    let mut bag = Attributes::default();

    assert!(
        bag.get::<&str>("type").is_none(),
        "empty bag reported a value"
    );

    bag.set("type", "User");
    assert_eq!(Some(&"User"), bag.get::<&str>("type"));

    bag.set("type", "Admin");
    assert_eq!(Some(&"Admin"), bag.get::<&str>("type"), "overwrite failed");
}

/// Every node carries attributes.
#[test]
fn node_carries_attributes() {
    let mut node: Node<'_> = ExprVariable::default().into();
    node.attributes_mut().set("type", "string");
    assert_eq!(Some(&"string"), node.attributes().get::<&str>("type"));
}

fn name_part(value: &'static str) -> Node<'static> {
    NamePart {
        value: Some(Cow::Borrowed(value.as_bytes())),
        ..Default::default()
    }
    .into()
}

#[test]
fn to_string_of_names() {
    let name: Node<'_> = Name {
        parts: Some(vec![
            name_part("App"),
            name_part("Entity"),
            name_part("User"),
        ]),
        ..Default::default()
    }
    .into();
    assert_eq!("App\\Entity\\User", to_string(&name));

    let fully_qualified: Node<'_> = NameFullyQualified {
        parts: Some(vec![name_part("App"), name_part("User")]),
        ..Default::default()
    }
    .into();
    assert_eq!("App\\User", to_string(&fully_qualified));

    assert_eq!("User", to_string(&name_part("User")));
    let identifier: Node<'_> = Identifier {
        value: Some(Cow::Borrowed(b"string")),
        ..Default::default()
    }
    .into();
    assert_eq!("string", to_string(&identifier));
    assert_eq!("", to_string(&Root::default().into()));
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
