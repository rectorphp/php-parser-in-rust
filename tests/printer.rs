//! Port of the Go printer tests: hand-built trees printed back.

#[macro_use]
mod common;

use common::*;
use php_parser::visitor::printer::PrinterState;

#[test]
fn test_printer_print_file() {
    let node = n!(Root {
        stmts: Some(list![
            n!(StmtNamespace {
                name: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Foo") })])
                })),
            }),
            n!(StmtClass {
                modifiers: Some(list![n!(Identifier {
                    value: b("abstract")
                })]),
                name: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Bar") })])
                })),
                extends: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Baz") })])
                })),
                stmts: Some(list![n!(StmtClassMethod {
                    modifiers: Some(list![n!(Identifier { value: b("public") })]),
                    name: Some(n!(Identifier { value: b("greet") })),
                    stmt: Some(n!(StmtStmtList {
                        stmts: Some(list![n!(StmtEcho {
                            exprs: Some(list![n!(ScalarString {
                                value: b("'Hello world'")
                            })]),
                        }),]),
                    })),
                }),]),
            }),
        ]),
    });
    let expected = "<?php namespace Foo;abstract class Bar extends Baz{public function greet(){echo'Hello world';}}";
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_printer_print_file_inline_html() {
    let node = n!(Root {
        stmts: Some(list![
            n!(StmtInlineHtml {
                value: b("<div>HTML</div>")
            }),
            n!(StmtEcho {
                exprs: Some(list![n!(ScalarString { value: b("\"a\"") })])
            }),
            n!(StmtInlineHtml {
                value: b("<div>HTML</div>")
            }),
            n!(StmtEcho {
                exprs: Some(list![n!(ScalarString { value: b("\"b\"") })])
            }),
        ]),
    });
    let expected = "<div>HTML</div><?php echo\"a\";?><div>HTML</div><?php echo\"b\";";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_file_adjacent_inline_html() {
    let node = n!(Root {
        stmts: Some(list![
            n!(StmtInlineHtml { value: b("<b>") }),
            n!(StmtInlineHtml { value: b("</b>") }),
        ]),
    });
    let expected = "<b></b>";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_identifier() {
    let node = n!(Identifier { value: b("test") });
    let expected = "test";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_parameter() {
    let node = n!(Parameter {
        r#type: Some(n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        variadic_tkn: Some(t("...")),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        default_value: Some(n!(ScalarString {
            value: b("'default'")
        })),
    });
    let expected = "\\Foo...$var='default'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_nullable() {
    let node = n!(Nullable {
        expr: Some(n!(Parameter {
            r#type: Some(n!(NameFullyQualified {
                parts: Some(list![n!(NamePart { value: b("Foo") })])
            })),
            ampersand_tkn: Some(t("&")),
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$var") }))
            })),
            default_value: Some(n!(ScalarString {
                value: b("'default'")
            })),
        })),
    });
    let expected = "?\\Foo&$var='default'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_argument() {
    let node = n!(Argument {
        variadic_tkn: Some(t("...")),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "...$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_argument_by_ref() {
    let node = n!(Argument {
        ampersand_tkn: Some(t("&")),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "&$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_attribute_group() {
    let node = n!(AttributeGroup {
        attrs: Some(list![
            n!(Attribute {
                name: Some(n!(Name {
                    parts: Some(list![n!(NamePart {
                        value: b("FooAttribute")
                    })])
                })),
            }),
            n!(Attribute {
                name: Some(n!(Name {
                    parts: Some(list![n!(NamePart {
                        value: b("BarAttribute")
                    })])
                })),
                args: Some(list![n!(Argument {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$arg") })),
                    })),
                }),]),
            }),
        ]),
    });
    let expected = "#[FooAttribute,BarAttribute($arg)]";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_name_name_part() {
    let node = n!(NamePart { value: b("foo") });
    let expected = "foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_name_name() {
    let node = n!(Name {
        parts: Some(list![
            n!(NamePart { value: b("Foo") }),
            n!(NamePart { value: b("Bar") })
        ]),
    });
    let expected = "Foo\\Bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_name_fully_qualified() {
    let node = n!(NameFullyQualified {
        parts: Some(list![
            n!(NamePart { value: b("Foo") }),
            n!(NamePart { value: b("Bar") })
        ]),
    });
    let expected = "\\Foo\\Bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_name_relative() {
    let node = n!(NameRelative {
        parts: Some(list![
            n!(NamePart { value: b("Foo") }),
            n!(NamePart { value: b("Bar") })
        ]),
    });
    let expected = "namespace\\Foo\\Bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_l_number() {
    let node = n!(ScalarLnumber { value: b("1") });
    let expected = "1";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_d_number() {
    let node = n!(ScalarDnumber { value: b(".1") });
    let expected = ".1";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_string() {
    let node = n!(ScalarString {
        value: b("'hello world'")
    });
    let expected = "'hello world'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_encapsed_string_part() {
    let node = n!(ScalarEncapsedStringPart {
        value: b("hello world")
    });
    let expected = "hello world";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_encapsed() {
    let node = n!(ScalarEncapsed {
        parts: Some(list![
            n!(ScalarEncapsedStringPart { value: b("hello ") }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$var") }))
            }),
            n!(ScalarEncapsedStringPart { value: b(" world") }),
        ]),
    });
    let expected = "\"hello $var world\"";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_heredoc() {
    let node = n!(ScalarHeredoc {
        parts: Some(list![
            n!(ScalarEncapsedStringPart { value: b("hello ") }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$var") }))
            }),
            n!(ScalarEncapsedStringPart {
                value: b(" world\n")
            }),
        ]),
    });
    let expected = r#"<<<EOT
hello $var world
EOT"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign() {
    let node = n!(ExprAssign {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_reference() {
    let node = n!(ExprAssignReference {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a=&$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_bitwise_and() {
    let node = n!(ExprAssignBitwiseAnd {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a&=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_bitwise_or() {
    let node = n!(ExprAssignBitwiseOr {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a|=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_bitwise_xor() {
    let node = n!(ExprAssignBitwiseXor {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a^=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_coalesce() {
    let node = n!(ExprAssignCoalesce {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a??=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_concat() {
    let node = n!(ExprAssignConcat {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a.=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_div() {
    let node = n!(ExprAssignDiv {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a/=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_minus() {
    let node = n!(ExprAssignMinus {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a-=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_mod() {
    let node = n!(ExprAssignMod {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a%=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_mul() {
    let node = n!(ExprAssignMul {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a*=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_plus() {
    let node = n!(ExprAssignPlus {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a+=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_pow() {
    let node = n!(ExprAssignPow {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a**=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_shift_left() {
    let node = n!(ExprAssignShiftLeft {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a<<=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_assign_shift_right() {
    let node = n!(ExprAssignShiftRight {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a>>=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_bitwise_and() {
    let node = n!(ExprBinaryBitwiseAnd {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a&$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_bitwise_or() {
    let node = n!(ExprBinaryBitwiseOr {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a|$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_bitwise_xor() {
    let node = n!(ExprBinaryBitwiseXor {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a^$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_boolean_and() {
    let node = n!(ExprBinaryBooleanAnd {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a&&$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_boolean_or() {
    let node = n!(ExprBinaryBooleanOr {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a||$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_coalesce() {
    let node = n!(ExprBinaryCoalesce {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a??$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_concat() {
    let node = n!(ExprBinaryConcat {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a.$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_div() {
    let node = n!(ExprBinaryDiv {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a/$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_equal() {
    let node = n!(ExprBinaryEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a==$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_greater_or_equal() {
    let node = n!(ExprBinaryGreaterOrEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a>=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_greater() {
    let node = n!(ExprBinaryGreater {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a>$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_identical() {
    let node = n!(ExprBinaryIdentical {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a===$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_logical_and() {
    let node = n!(ExprBinaryLogicalAnd {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a and$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_logical_or() {
    let node = n!(ExprBinaryLogicalOr {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a or$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_logical_xor() {
    let node = n!(ExprBinaryLogicalXor {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a xor$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_minus() {
    let node = n!(ExprBinaryMinus {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a-$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_mod() {
    let node = n!(ExprBinaryMod {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a%$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_mul() {
    let node = n!(ExprBinaryMul {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a*$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_not_equal() {
    let node = n!(ExprBinaryNotEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a!=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_not_identical() {
    let node = n!(ExprBinaryNotIdentical {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a!==$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_plus() {
    let node = n!(ExprBinaryPlus {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a+$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_pow() {
    let node = n!(ExprBinaryPow {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a**$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_shift_left() {
    let node = n!(ExprBinaryShiftLeft {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a<<$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_shift_right() {
    let node = n!(ExprBinaryShiftRight {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a>>$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_smaller_or_equal() {
    let node = n!(ExprBinarySmallerOrEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a<=$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_smaller() {
    let node = n!(ExprBinarySmaller {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a<$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_binary_spaceship() {
    let node = n!(ExprBinarySpaceship {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a<=>$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_array() {
    let node = n!(ExprCastArray {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(array)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_bool() {
    let node = n!(ExprCastBool {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(bool)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_double() {
    let node = n!(ExprCastDouble {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(float)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_int() {
    let node = n!(ExprCastInt {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(int)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_object() {
    let node = n!(ExprCastObject {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(object)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_string() {
    let node = n!(ExprCastString {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(string)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_unset() {
    let node = n!(ExprCastUnset {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(unset)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_array_dim_fetch() {
    let node = n!(ExprArrayDimFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        dim: Some(n!(ScalarLnumber { value: b("1") })),
    });
    let expected = "$var[1]";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_array_item_with_key() {
    let node = n!(ExprArrayItem {
        key: Some(n!(ScalarString {
            value: b("'Hello'")
        })),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$world") }))
        })),
    });
    let expected = "'Hello'=>$world";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_array_item() {
    let node = n!(ExprArrayItem {
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$world") }))
        })),
    });
    let expected = "$world";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_array_item_reference() {
    let node = n!(ExprArrayItem {
        ampersand_tkn: Some(t("&")),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$world") }))
        })),
    });
    let expected = "&$world";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_array_item_unpack() {
    let node = n!(ExprArrayItem {
        ellipsis_tkn: Some(t("...")),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$world") }))
        })),
    });
    let expected = "...$world";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_array() {
    let node = n!(ExprArray {
        array_tkn: Some(t("array")),
        items: Some(list![
            n!(ExprArrayItem {
                key: Some(n!(ScalarString {
                    value: b("'Hello'")
                })),
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$world") }))
                })),
            }),
            n!(ExprArrayItem {
                key: Some(n!(ScalarLnumber { value: b("2") })),
                ampersand_tkn: Some(t("&")),
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$var") }))
                })),
            }),
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$var") }))
                })),
            }),
        ]),
    });
    let expected = "array('Hello'=>$world,2=>&$var,$var)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_bitwise_not() {
    let node = n!(ExprBitwiseNot {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "~$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_boolean_not() {
    let node = n!(ExprBooleanNot {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "!$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_bracket() {
    let node = n!(ExprBooleanNot {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "!$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_class_const_fetch() {
    let node = n!(ExprClassConstFetch {
        class: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        r#const: Some(n!(Identifier { value: b("CONST") })),
    });
    let expected = "$var::CONST";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_binary_pipe() {
    let node = n!(ExprBinaryPipe {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a|>$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_cast_void() {
    let node = n!(ExprCastVoid {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "(void)$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_class_const_fetch_computed_name() {
    let node = n!(ExprClassConstFetch {
        class: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        open_curly_bracket_tkn: Some(t("{")),
        r#const: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$name") }))
        })),
        close_curly_bracket_tkn: Some(t("}")),
    });
    let expected = "$var::{$name}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_clone() {
    let node = n!(ExprClone {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "clone$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_closure_use() {
    let node = n!(ExprClosureUse {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    let expected = "$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_closure_use_reference() {
    let node = n!(ExprClosureUse {
        ampersand_tkn: Some(t("&")),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    let expected = "&$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_closure() {
    let node = n!(ExprClosure {
        static_tkn: Some(t("static")),
        ampersand_tkn: Some(t("&")),
        params: Some(list![n!(Parameter {
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$var") }))
            })),
        }),]),
        uses: Some(list![
            n!(ExprClosureUse {
                ampersand_tkn: Some(t("&")),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(ExprClosureUse {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        return_type: Some(n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        stmts: Some(list![n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
    });
    let expected = "static function&($var)use(&$a,$b):\\Foo{$a;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_arrow_function() {
    let node = n!(StmtExpression {
        expr: Some(n!(ExprArrowFunction {
            static_tkn: Some(t("static")),
            ampersand_tkn: Some(t("&")),
            params: Some(list![n!(Parameter {
                ampersand_tkn: Some(t("&")),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$var") }))
                })),
            }),]),
            return_type: Some(n!(NameFullyQualified {
                parts: Some(list![n!(NamePart { value: b("Foo") })])
            })),
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        })),
    });
    let expected = "static fn&(&$var):\\Foo=>$a;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_const_fetch() {
    let node = n!(ExprConstFetch {
        r#const: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("null") })])
        })),
    });
    let expected = "null";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_empty() {
    let node = n!(ExprEmpty {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "empty($var)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_pretty_printerror_suppress() {
    let node = n!(ExprErrorSuppress {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "@$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_eval() {
    let node = n!(ExprEval {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "eval($var)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_exit() {
    let node = n!(ExprExit {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "exit$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_die() {
    let node = n!(ExprExit {
        exit_tkn: Some(t("die")),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "die$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_function_call() {
    let node = n!(ExprFunctionCall {
        function: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        args: Some(list![
            n!(Argument {
                ampersand_tkn: Some(t("&")),
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Argument {
                variadic_tkn: Some(t("...")),
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$c") }))
                })),
            }),
        ]),
    });
    let expected = "$var(&$a,...$b,$c)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_include() {
    let node = n!(ExprInclude {
        expr: Some(n!(ScalarString { value: b("'path'") }))
    });
    let expected = "include'path'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_include_once() {
    let node = n!(ExprIncludeOnce {
        expr: Some(n!(ScalarString { value: b("'path'") }))
    });
    let expected = "include_once'path'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_instance_of() {
    let node = n!(ExprInstanceOf {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
    });
    let expected = "$var instanceof Foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_isset() {
    let node = n!(ExprIsset {
        vars: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    let expected = "isset($a,$b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_list() {
    let node = n!(ExprList {
        items: Some(list![
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(ExprArrayItem {
                val: Some(n!(ExprList {
                    items: Some(list![
                        n!(ExprArrayItem {
                            val: Some(n!(ExprVariable {
                                name: Some(n!(Identifier { value: b("$b") })),
                            })),
                        }),
                        n!(ExprArrayItem {
                            val: Some(n!(ExprVariable {
                                name: Some(n!(Identifier { value: b("$c") })),
                            })),
                        }),
                    ]),
                })),
            }),
        ]),
    });
    let expected = "list($a,list($b,$c))";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_method_call() {
    let node = n!(ExprMethodCall {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        method: Some(n!(Identifier { value: b("bar") })),
        args: Some(list![
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    let expected = "$foo->bar($a,$b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_new() {
    let node = n!(ExprNew {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        args: Some(list![
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    let expected = "new Foo($a,$b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_post_dec() {
    let node = n!(ExprPostDec {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "$var--";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_post_inc() {
    let node = n!(ExprPostInc {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "$var++";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_pre_dec() {
    let node = n!(ExprPreDec {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "--$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_pre_inc() {
    let node = n!(ExprPreInc {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "++$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_print() {
    let node = n!(ExprPrint {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "print$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_property_fetch() {
    let node = n!(ExprPropertyFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        prop: Some(n!(Identifier { value: b("bar") })),
    });
    let expected = "$foo->bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_require() {
    let node = n!(ExprRequire {
        expr: Some(n!(ScalarString { value: b("'path'") }))
    });
    let expected = "require'path'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_require_once() {
    let node = n!(ExprRequireOnce {
        expr: Some(n!(ScalarString { value: b("'path'") }))
    });
    let expected = "require_once'path'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_shell_exec() {
    let node = n!(ExprShellExec {
        parts: Some(list![
            n!(ScalarEncapsedStringPart { value: b("hello ") }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$world") }))
            }),
            n!(ScalarEncapsedStringPart { value: b("!") }),
        ]),
    });
    let expected = "`hello $world!`";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expr_short_array() {
    let node = n!(ExprArray {
        items: Some(list![
            n!(ExprArrayItem {
                key: Some(n!(ScalarString {
                    value: b("'Hello'")
                })),
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$world") }))
                })),
            }),
            n!(ExprArrayItem {
                key: Some(n!(ScalarLnumber { value: b("2") })),
                ampersand_tkn: Some(t("&")),
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$var") }))
                })),
            }),
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$var") }))
                })),
            }),
        ]),
    });
    let expected = "['Hello'=>$world,2=>&$var,$var]";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_short_list() {
    let node = n!(ExprList {
        open_bracket_tkn: Some(t("[")),
        items: Some(list![
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(ExprArrayItem {
                val: Some(n!(ExprList {
                    items: Some(list![
                        n!(ExprArrayItem {
                            val: Some(n!(ExprVariable {
                                name: Some(n!(Identifier { value: b("$b") })),
                            })),
                        }),
                        n!(ExprArrayItem {
                            val: Some(n!(ExprVariable {
                                name: Some(n!(Identifier { value: b("$c") })),
                            })),
                        }),
                    ]),
                })),
            }),
        ]),
        close_bracket_tkn: Some(t("]")),
    });
    let expected = "[$a,list($b,$c)]";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_static_call() {
    let node = n!(ExprStaticCall {
        class: Some(n!(Identifier { value: b("Foo") })),
        call: Some(n!(Identifier { value: b("bar") })),
        args: Some(list![
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    let expected = "Foo::bar($a,$b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_static_property_fetch() {
    let node = n!(ExprStaticPropertyFetch {
        class: Some(n!(Identifier { value: b("Foo") })),
        prop: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    let expected = "Foo::$bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_ternary() {
    let node = n!(ExprTernary {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        if_false: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
    });
    let expected = "$a?:$b";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_ternary_full() {
    let node = n!(ExprTernary {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        if_true: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })),
        if_false: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$c") }))
        })),
    });
    let expected = "$a?$b:$c";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_unary_minus() {
    let node = n!(ExprUnaryMinus {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "-$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_unary_plus() {
    let node = n!(ExprUnaryPlus {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "+$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_variable() {
    let node = n!(ExprVariable {
        dollar_tkn: Some(t("$")),
        open_curly_bracket_tkn: Some(t("{")),
        name: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        close_curly_bracket_tkn: Some(t("}")),
    });
    let expected = "${$var}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_yield_from() {
    let node = n!(ExprYieldFrom {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "yield from$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_yield() {
    let node = n!(ExprYield {
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "yield$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_yield_full() {
    let node = n!(ExprYield {
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$k") }))
        })),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "yield$k=>$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_else_if() {
    let node = n!(StmtElseIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),]),
        })),
    });
    let expected = "elseif($a):$b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_else_if_empty() {
    let node = n!(StmtElseIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {})),
    });
    let expected = "elseif($a):";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_else() {
    let node = n!(StmtElse {
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),]),
        })),
    });
    let expected = "else:$b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_else_empty() {
    let node = n!(StmtElse {
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {}))
    });
    let expected = "else:";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_for() {
    let node = n!(StmtFor {
        init: Some(list![n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })]),
        cond: Some(list![n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$b") }))
        })]),
        r#loop: Some(list![n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$c") }))
        })]),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$d") }))
                })),
            }),]),
        })),
    });
    let expected = "for($a;$b;$c):$d;endfor;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_foreach() {
    let node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$key") }))
        })),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$val") }))
        })),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$d") }))
                })),
            }),]),
        })),
    });
    let expected = "foreach($var as$key=>$val):$d;endforeach;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_foreach_reference() {
    let node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$key") }))
        })),
        ampersand_tkn: Some(t("&")),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$val") }))
        })),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$d") }))
                })),
            }),]),
        })),
    });
    let expected = "foreach($var as$key=>&$val):$d;endforeach;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_if() {
    let node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$d") }))
                })),
            }),]),
        })),
        else_if: Some(list![
            n!(StmtElseIf {
                cond: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
                colon_tkn: Some(t(":")),
                stmt: Some(n!(StmtStmtList {
                    stmts: Some(list![n!(StmtExpression {
                        expr: Some(n!(ExprVariable {
                            name: Some(n!(Identifier { value: b("$b") })),
                        })),
                    }),]),
                })),
            }),
            n!(StmtElseIf {
                cond: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$c") }))
                })),
                colon_tkn: Some(t(":")),
                stmt: Some(n!(StmtStmtList {})),
            }),
        ]),
        r#else: Some(n!(StmtElse {
            colon_tkn: Some(t(":")),
            stmt: Some(n!(StmtStmtList {
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$b") }))
                    })),
                }),]),
            })),
        })),
    });
    let expected = "if($a):$d;elseif($b):$b;elseif($c):else:$b;endif;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_alt_switch() {
    let node = n!(StmtSwitch {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        colon_tkn: Some(t(":")),
        cases: Some(list![
            n!(StmtCase {
                cond: Some(n!(ScalarString { value: b("'a'") })),
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$a") }))
                    })),
                }),]),
            }),
            n!(StmtCase {
                cond: Some(n!(ScalarString { value: b("'b'") })),
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$b") }))
                    })),
                }),]),
            }),
        ]),
    });
    let expected = "switch($var):case'a':$a;case'b':$b;endswitch;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_alt_while() {
    let node = n!(StmtWhile {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        colon_tkn: Some(t(":")),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),]),
        })),
    });
    let expected = "while($a):$b;endwhile;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_break() {
    let node = n!(StmtBreak {
        expr: Some(n!(ScalarLnumber { value: b("1") }))
    });
    let expected = "break 1;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_case() {
    let node = n!(StmtCase {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmts: Some(list![n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
    });
    let expected = "case$a:$a;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_case_empty() {
    let node = n!(StmtCase {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmts: Some(list![]),
    });
    let expected = "case$a:";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_catch() {
    let node = n!(StmtCatch {
        types: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart {
                    value: b("Exception")
                })])
            }),
            n!(NameFullyQualified {
                parts: Some(list![n!(NamePart {
                    value: b("RuntimeException")
                })]),
            }),
        ]),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$e") }))
        })),
        stmts: Some(list![n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
    });
    let expected = "catch(Exception|\\RuntimeException$e){$a;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_class_method() {
    let node = n!(StmtClassMethod {
        modifiers: Some(list![n!(Identifier { value: b("public") })]),
        ampersand_tkn: Some(t("&")),
        name: Some(n!(Identifier { value: b("foo") })),
        params: Some(list![
            n!(Parameter {
                r#type: Some(n!(Nullable {
                    expr: Some(n!(Name {
                        parts: Some(list![n!(NamePart { value: b("int") })])
                    })),
                })),
                ampersand_tkn: Some(t("&")),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
                default_value: Some(n!(ExprConstFetch {
                    r#const: Some(n!(Name {
                        parts: Some(list![n!(NamePart { value: b("null") })])
                    })),
                })),
            }),
            n!(Parameter {
                variadic_tkn: Some(t("...")),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        return_type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("void") })])
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),]),
        })),
    });
    let expected = "public function&foo(?int&$a=null,...$b):void{$a;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_abstract_class_method() {
    let node = n!(StmtClassMethod {
        modifiers: Some(list![
            n!(Identifier { value: b("public") }),
            n!(Identifier { value: b("static") })
        ]),
        ampersand_tkn: Some(t("&")),
        name: Some(n!(Identifier { value: b("foo") })),
        params: Some(list![
            n!(Parameter {
                r#type: Some(n!(Nullable {
                    expr: Some(n!(Name {
                        parts: Some(list![n!(NamePart { value: b("int") })])
                    })),
                })),
                ampersand_tkn: Some(t("&")),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
                default_value: Some(n!(ExprConstFetch {
                    r#const: Some(n!(Name {
                        parts: Some(list![n!(NamePart { value: b("null") })])
                    })),
                })),
            }),
            n!(Parameter {
                variadic_tkn: Some(t("...")),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        return_type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("void") })])
        })),
        stmt: Some(n!(StmtNop {})),
    });
    let expected = "public static function&foo(?int&$a=null,...$b):void;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_class() {
    let node = n!(StmtClass {
        modifiers: Some(list![n!(Identifier {
            value: b("abstract")
        })]),
        name: Some(n!(Identifier { value: b("Foo") })),
        extends: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Bar") })])
        })),
        implements: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Baz") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Quuz") })])
            }),
        ]),
        stmts: Some(list![n!(StmtClassConstList {
            modifiers: Some(list![
                n!(Identifier { value: b("public") }),
                n!(Identifier { value: b("static") }),
            ]),
            consts: Some(list![n!(StmtConstant {
                name: Some(n!(Identifier { value: b("FOO") })),
                expr: Some(n!(ScalarString { value: b("'bar'") })),
            }),]),
        }),]),
    });
    let expected =
        "abstract class Foo extends Bar implements Baz,Quuz{public static const FOO='bar';}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_anonymous_class() {
    let node = n!(StmtClass {
        modifiers: Some(list![n!(Identifier {
            value: b("abstract")
        })]),
        args: Some(list![
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        extends: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Bar") })])
        })),
        implements: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Baz") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Quuz") })])
            }),
        ]),
        stmts: Some(list![n!(StmtClassConstList {
            modifiers: Some(list![n!(Identifier { value: b("public") })]),
            consts: Some(list![n!(StmtConstant {
                name: Some(n!(Identifier { value: b("FOO") })),
                expr: Some(n!(ScalarString { value: b("'bar'") })),
            }),]),
        }),]),
    });
    let expected = "abstract class($a,$b)extends Bar implements Baz,Quuz{public const FOO='bar';}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_class_const_list() {
    let node = n!(StmtClassConstList {
        modifiers: Some(list![n!(Identifier { value: b("public") })]),
        consts: Some(list![
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("FOO") })),
                expr: Some(n!(ScalarString { value: b("'a'") })),
            }),
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("BAR") })),
                expr: Some(n!(ScalarString { value: b("'b'") })),
            }),
        ]),
    });
    let expected = "public const FOO='a',BAR='b';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_const_list() {
    let node = n!(StmtConstList {
        consts: Some(list![
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("FOO") })),
                expr: Some(n!(ScalarString { value: b("'a'") })),
            }),
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("BAR") })),
                expr: Some(n!(ScalarString { value: b("'b'") })),
            }),
        ]),
    });
    let expected = "const FOO='a',BAR='b';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_constant() {
    let node = n!(StmtConstant {
        name: Some(n!(Identifier { value: b("FOO") })),
        expr: Some(n!(ScalarString { value: b("'BAR'") })),
    });
    let expected = "FOO='BAR'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_continue() {
    let node = n!(StmtContinue {
        expr: Some(n!(ScalarLnumber { value: b("1") }))
    });
    let expected = "continue 1;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_declare_stmts() {
    let node = n!(StmtDeclare {
        consts: Some(list![n!(StmtConstant {
            name: Some(n!(Identifier { value: b("FOO") })),
            expr: Some(n!(ScalarString { value: b("'bar'") })),
        }),]),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    let expected = "declare(FOO='bar'){;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_declare_expr() {
    let node = n!(StmtDeclare {
        consts: Some(list![n!(StmtConstant {
            name: Some(n!(Identifier { value: b("FOO") })),
            expr: Some(n!(ScalarString { value: b("'bar'") })),
        }),]),
        stmt: Some(n!(StmtExpression {
            expr: Some(n!(ScalarString { value: b("'bar'") }))
        })),
    });
    let expected = "declare(FOO='bar')'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_declare_nop() {
    let node = n!(StmtDeclare {
        consts: Some(list![n!(StmtConstant {
            name: Some(n!(Identifier { value: b("FOO") })),
            expr: Some(n!(ScalarString { value: b("'bar'") })),
        }),]),
        stmt: Some(n!(StmtNop {})),
    });
    let expected = "declare(FOO='bar');";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_defalut() {
    let node = n!(StmtDefault {
        stmts: Some(list![n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
    });
    let expected = "default:$a;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_defalut_empty() {
    let node = n!(StmtDefault {
        stmts: Some(list![])
    });
    let expected = "default:";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_do_expression() {
    let node = n!(StmtDo {
        cond: Some(n!(ScalarLnumber { value: b("1") })),
        stmt: Some(n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        })),
    });
    let expected = "do$a;while(1);";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_do_stmt_list() {
    let node = n!(StmtDo {
        cond: Some(n!(ScalarLnumber { value: b("1") })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),]),
        })),
    });
    let expected = "do{$a;}while(1);";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_echo_html_state() {
    let node = n!(Root {
        stmts: Some(list![n!(StmtEcho {
            exprs: Some(list![
                n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                }),
                n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                }),
            ]),
        }),]),
    });
    let expected = "<?php echo$a,$b;";
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_printer_print_stmt_echo_php_state() {
    let node = n!(StmtEcho {
        exprs: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    let expected = "echo$a,$b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_else_if_stmts() {
    let node = n!(StmtElseIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    let expected = "elseif($a){;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_else_if_expr() {
    let node = n!(StmtElseIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtExpression {
            expr: Some(n!(ScalarString { value: b("'bar'") }))
        })),
    });
    let expected = "elseif($a)'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_else_if_nop() {
    let node = n!(StmtElseIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtNop {})),
    });
    let expected = "elseif($a);";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_else_stmts() {
    let node = n!(StmtElse {
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        }))
    });
    let expected = "else{;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_else_expr() {
    let node = n!(StmtElse {
        stmt: Some(n!(StmtExpression {
            expr: Some(n!(ScalarString { value: b("'bar'") }))
        })),
    });
    let expected = "else'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_else_nop() {
    let node = n!(StmtElse {
        stmt: Some(n!(StmtNop {}))
    });
    let expected = "else;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_expression() {
    let node = n!(StmtExpression {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
    });
    let expected = "$a;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_finally() {
    let node = n!(StmtFinally {
        stmts: Some(list![n!(StmtNop {})])
    });
    let expected = "finally{;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_for() {
    let node = n!(StmtFor {
        init: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
        cond: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$c") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$d") }))
            }),
        ]),
        r#loop: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$e") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$f") }))
            }),
        ]),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    let expected = "for($a,$b;$c,$d;$e,$f){;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_foreach() {
    let node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$k") }))
        })),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$v") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    let expected = "foreach($a as$k=>$v){;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_foreach_reference() {
    let node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$k") }))
        })),
        ampersand_tkn: Some(t("&")),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$v") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    let expected = "foreach($a as$k=>&$v){;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_function() {
    let node = n!(StmtFunction {
        ampersand_tkn: Some(t("&")),
        name: Some(n!(Identifier { value: b("foo") })),
        params: Some(list![n!(Parameter {
            ampersand_tkn: Some(t("&")),
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$var") }))
            })),
        }),]),
        return_type: Some(n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    let expected = "function&foo(&$var):\\Foo{;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_global() {
    let node = n!(StmtGlobal {
        vars: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    let expected = "global$a,$b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_goto() {
    let node = n!(StmtGoto {
        label: Some(n!(Identifier { value: b("FOO") }))
    });
    let expected = "goto FOO;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_halt_compiler() {
    let node = n!(StmtHaltCompiler {});
    let expected = "__halt_compiler();";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_if_expression() {
    let node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            })),
        })),
        else_if: Some(list![
            n!(StmtElseIf {
                cond: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$c") }))
                })),
                stmt: Some(n!(StmtStmtList {
                    stmts: Some(list![n!(StmtExpression {
                        expr: Some(n!(ExprVariable {
                            name: Some(n!(Identifier { value: b("$d") })),
                        })),
                    }),]),
                })),
            }),
            n!(StmtElseIf {
                cond: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$e") }))
                })),
                stmt: Some(n!(StmtNop {})),
            }),
        ]),
        r#else: Some(n!(StmtElse {
            stmt: Some(n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$f") }))
                })),
            })),
        })),
    });
    let expected = "if($a)$b;elseif($c){$d;}elseif($e);else$f;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_if_stmt_list() {
    let node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),]),
        })),
    });
    let expected = "if($a){$b;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_if_nop() {
    let node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtNop {})),
    });
    let expected = "if($a);";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_inline_html() {
    let node = n!(Root {
        stmts: Some(list![n!(StmtInlineHtml { value: b("test") })])
    });
    let expected = "test";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_interface() {
    let node = n!(StmtInterface {
        name: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        extends: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Bar") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Baz") })])
            }),
        ]),
        stmts: Some(list![n!(StmtClassMethod {
            modifiers: Some(list![n!(Identifier { value: b("public") })]),
            name: Some(n!(Identifier { value: b("foo") })),
            params: Some(list![]),
            stmt: Some(n!(StmtStmtList {
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$a") })),
                    })),
                }),]),
            })),
        }),]),
    });
    let expected = "interface Foo extends Bar,Baz{public function foo(){$a;}}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_label() {
    let node = n!(StmtLabel {
        name: Some(n!(Identifier { value: b("FOO") }))
    });
    let expected = "FOO:";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_namespace() {
    let node = n!(StmtNamespace {
        name: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
    });
    let expected = "namespace Foo;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_namespace_with_stmts() {
    let node = n!(StmtNamespace {
        name: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        stmts: Some(list![n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
    });
    let expected = "namespace Foo{$a;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_nop() {
    let node = n!(StmtNop {});
    let expected = ";";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_property_list() {
    let node = n!(StmtPropertyList {
        modifiers: Some(list![
            n!(Identifier { value: b("public") }),
            n!(Identifier { value: b("static") })
        ]),
        r#type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        props: Some(list![
            n!(StmtProperty {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
                expr: Some(n!(ScalarString { value: b("'a'") })),
            }),
            n!(StmtProperty {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    let expected = "public static Foo$a='a',$b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_property() {
    let node = n!(StmtProperty {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ScalarLnumber { value: b("1") })),
    });
    let expected = "$a=1";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_return() {
    let node = n!(StmtReturn {
        expr: Some(n!(ScalarLnumber { value: b("1") }))
    });
    let expected = "return 1;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_static_var() {
    let node = n!(StmtStaticVar {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        expr: Some(n!(ScalarLnumber { value: b("1") })),
    });
    let expected = "$a=1";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_static() {
    let node = n!(StmtStatic {
        vars: Some(list![
            n!(StmtStaticVar {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(StmtStaticVar {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    let expected = "static$a,$b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_list() {
    let node = n!(StmtStmtList {
        stmts: Some(list![
            n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    let expected = "{$a;$b;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_list_nested() {
    let node = n!(StmtStmtList {
        stmts: Some(list![
            n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(StmtStmtList {
                stmts: Some(list![
                    n!(StmtExpression {
                        expr: Some(n!(ExprVariable {
                            name: Some(n!(Identifier { value: b("$b") }))
                        })),
                    }),
                    n!(StmtStmtList {
                        stmts: Some(list![n!(StmtExpression {
                            expr: Some(n!(ExprVariable {
                                name: Some(n!(Identifier { value: b("$c") })),
                            })),
                        }),]),
                    }),
                ]),
            }),
        ]),
    });
    let expected = "{$a;{$b;{$c;}}}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_switch() {
    let node = n!(StmtSwitch {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        cases: Some(list![
            n!(StmtCase {
                cond: Some(n!(ScalarString { value: b("'a'") })),
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$a") }))
                    })),
                }),]),
            }),
            n!(StmtCase {
                cond: Some(n!(ScalarString { value: b("'b'") })),
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$b") }))
                    })),
                }),]),
            }),
        ]),
    });
    let expected = "switch($var){case'a':$a;case'b':$b;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_throw() {
    let node = n!(StmtThrow {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    let expected = "throw$var;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_trait_use_alias() {
    let node = n!(StmtTraitUseAlias {
        r#trait: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        method: Some(n!(Identifier { value: b("a") })),
        modifier: Some(n!(Identifier { value: b("public") })),
        alias: Some(n!(Identifier { value: b("b") })),
    });
    let expected = "Foo::a as public b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_trait_use_precedence() {
    let node = n!(StmtTraitUsePrecedence {
        r#trait: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        method: Some(n!(Identifier { value: b("a") })),
        insteadof: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Bar") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Baz") })])
            }),
        ]),
    });
    let expected = "Foo::a insteadof Bar,Baz;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_trait_use() {
    let node = n!(StmtTraitUse {
        traits: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Foo") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Bar") })])
            }),
        ]),
    });
    let expected = "use Foo,Bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_trait_adaptations() {
    let node = n!(StmtTraitUse {
        traits: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Foo") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("Bar") })])
            }),
        ]),
        adaptations: Some(list![n!(StmtTraitUseAlias {
            r#trait: Some(n!(Name {
                parts: Some(list![n!(NamePart { value: b("Foo") })])
            })),
            method: Some(n!(Identifier { value: b("a") })),
            alias: Some(n!(Identifier { value: b("b") })),
        }),]),
    });
    let expected = "use Foo,Bar{Foo::a as b;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_trait() {
    let node = n!(StmtTrait {
        name: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        stmts: Some(list![n!(StmtClassMethod {
            modifiers: Some(list![n!(Identifier { value: b("public") })]),
            name: Some(n!(Identifier { value: b("foo") })),
            params: Some(list![]),
            stmt: Some(n!(StmtStmtList {
                stmts: Some(list![n!(StmtExpression {
                    expr: Some(n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$a") })),
                    })),
                }),]),
            })),
        }),]),
    });
    let expected = "trait Foo{public function foo(){$a;}}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_try() {
    let node = n!(StmtTry {
        stmts: Some(list![n!(StmtExpression {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
        catches: Some(list![n!(StmtCatch {
            types: Some(list![
                n!(Name {
                    parts: Some(list![n!(NamePart {
                        value: b("Exception")
                    })])
                }),
                n!(NameFullyQualified {
                    parts: Some(list![n!(NamePart {
                        value: b("RuntimeException")
                    })]),
                }),
            ]),
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$e") }))
            })),
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),]),
        }),]),
        finally: Some(n!(StmtFinally {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    let expected = "try{$a;}catch(Exception|\\RuntimeException$e){$b;}finally{;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_unset() {
    let node = n!(StmtUnset {
        vars: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    let expected = "unset($a,$b);";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_use() {
    let node = n!(StmtUseList {
        r#type: Some(n!(Identifier {
            value: b("function")
        })),
        uses: Some(list![
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Foo") })])
                })),
                alias: Some(n!(Identifier { value: b("Bar") })),
            }),
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Baz") })])
                })),
            }),
        ]),
    });
    let expected = "use function Foo as Bar,Baz;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_stmt_group_use() {
    let node = n!(StmtGroupUseList {
        r#type: Some(n!(Identifier {
            value: b("function")
        })),
        prefix: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        uses: Some(list![
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Foo") })])
                })),
                alias: Some(n!(Identifier { value: b("Bar") })),
            }),
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("Baz") })])
                })),
            }),
        ]),
    });
    let expected = "use function Foo\\{Foo as Bar,Baz};";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_use_declaration() {
    let node = n!(StmtUse {
        r#type: Some(n!(Identifier {
            value: b("function")
        })),
        r#use: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Foo") })])
        })),
        alias: Some(n!(Identifier { value: b("Bar") })),
    });
    let expected = "function Foo as Bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_while_stmt_list() {
    let node = n!(StmtWhile {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtExpression {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),]),
        })),
    });
    let expected = "while($a){$a;}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_printer_print_scalar_magic_constant() {
    let node = n!(ScalarMagicConstant {
        value: b("__DIR__")
    });
    assert_eq!(print(&node, PrinterState::Php), "__DIR__");
}
