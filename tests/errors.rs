use php_parser::errors::Error;
use php_parser::position::Position;

#[test]
fn constructor() {
    let pos = Some(Position::new(1, 2, 3, 4));

    let actual = Error::new("message", pos);

    let expected = Error {
        msg: "message".to_string(),
        pos,
    };
    assert_eq!(expected, actual);
}

#[test]
fn print() {
    let error = Error::new("message", Some(Position::new(1, 2, 3, 4)));
    assert_eq!("message at line 1", error.to_string());
}

#[test]
fn print_without_pos() {
    let error = Error::new("message", None);
    assert_eq!("message", error.to_string());
}
