//! Port of the Go formatter tests: hand-built trees formatted, then printed.

#[macro_use]
mod common;

use common::*;
use php_parser::token::{Token, TokenId};
use php_parser::visitor::formatter::{Formatter, FormatterState};
use php_parser::visitor::printer::PrinterState;

#[test]
fn test_formatter_root() {
    let mut node = n!(Root {
        stmts: Some(list![n!(StmtNop {})])
    });
    node.accept(&mut Formatter::new(arena()));
    let expected = r#"<?php

;"#;
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_formatter_root_trailing_open_tag() {
    let mut node = n!(Root {
        stmts: Some(list![n!(StmtNop {})]),
        end_tkn: Some(arena().alloc(Token {
            free_floating: Some(ff![
                tid(TokenId::T_OPEN_TAG, "<?php\n"),
                tid(TokenId::T_COMMENT, "// trailing"),
            ]),
            ..Default::default()
        })),
    });
    node.accept(&mut Formatter::new(arena()));
    let expected = r#"<?php

;// trailing"#;
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_formatter_nullable() {
    let mut node = n!(Nullable {
        expr: Some(n!(Identifier { value: b("array") }))
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "?array";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_parameter() {
    let mut node = n!(Parameter {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_parameter_ref() {
    let mut node = n!(Parameter {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "&$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_parameter_variadic() {
    let mut node = n!(Parameter {
        variadic_tkn: Some(arena().alloc(Token::default())),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "...$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_parameter_type() {
    let mut node = n!(Parameter {
        r#type: Some(n!(Identifier { value: b("array") })),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "array $var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_parameter_default() {
    let mut node = n!(Parameter {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        default_value: Some(n!(ScalarString {
            value: b("'default'")
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "$var = 'default'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_identifier() {
    let mut node = n!(Identifier { value: b("foo") });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_argument() {
    let mut node = n!(Argument {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_argument_ref() {
    let mut node = n!(Argument {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "&$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_argument_variadic() {
    let mut node = n!(Argument {
        variadic_tkn: Some(arena().alloc(Token::default())),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(&mut Formatter::new(arena()).with_state(FormatterState::Php));
    let expected = "...$var";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_break() {
    let mut node = n!(StmtBreak {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "break;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_break_expr() {
    let mut node = n!(StmtBreak {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "break $var;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_case() {
    let mut node = n!(StmtCase {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"case $var:
        ;"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_catch() {
    let mut node = n!(StmtCatch {
        types: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("foo") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("bar") })])
            }),
        ]),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$baz") }))
        })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"catch (foo | bar $baz) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class() {
    let mut node = n!(StmtClass {
        name: Some(n!(Identifier { value: b("foo") })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"class foo {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_modifier() {
    let mut node = n!(StmtClass {
        modifiers: Some(list![n!(Identifier { value: b("final") })]),
        name: Some(n!(Identifier { value: b("foo") })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"final class foo {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_anonymous() {
    let mut node = n!(StmtClass {
        name: Some(n!(Identifier { value: b("foo") })),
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
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"class foo($a, $b) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_extends() {
    let mut node = n!(StmtClass {
        name: Some(n!(Identifier { value: b("foo") })),
        extends: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"class foo extends bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_implements() {
    let mut node = n!(StmtClass {
        name: Some(n!(Identifier { value: b("foo") })),
        implements: Some(list![n!(Name {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"class foo implements bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_class_const_list() {
    let mut node = n!(StmtClassConstList {
        consts: Some(list![
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("foo") })),
                expr: Some(n!(ScalarString { value: b("'foo'") })),
            }),
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("bar") })),
                expr: Some(n!(ScalarString { value: b("'bar'") })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "const foo = 'foo', bar = 'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_class_const_list_modifier() {
    let mut node = n!(StmtClassConstList {
        modifiers: Some(list![n!(Identifier { value: b("public") })]),
        consts: Some(list![
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("foo") })),
                expr: Some(n!(ScalarString { value: b("'foo'") })),
            }),
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("bar") })),
                expr: Some(n!(ScalarString { value: b("'bar'") })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "public const foo = 'foo', bar = 'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_method() {
    let mut node = n!(StmtClassMethod {
        name: Some(n!(Identifier { value: b("foo") })),
        stmt: Some(n!(StmtNop {})),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "function foo() ;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_method_modifier() {
    let mut node = n!(StmtClassMethod {
        modifiers: Some(list![n!(Identifier { value: b("public") })]),
        name: Some(n!(Identifier { value: b("foo") })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"public function foo() {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_method_ref() {
    let mut node = n!(StmtClassMethod {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        name: Some(n!(Identifier { value: b("foo") })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function &foo() {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_method_params() {
    let mut node = n!(StmtClassMethod {
        name: Some(n!(Identifier { value: b("foo") })),
        params: Some(list![
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function foo($a, $b) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_class_method_return_type() {
    let mut node = n!(StmtClassMethod {
        name: Some(n!(Identifier { value: b("foo") })),
        return_type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function foo(): bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_const_list() {
    let mut node = n!(StmtConstList {
        consts: Some(list![
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("foo") })),
                expr: Some(n!(ScalarString { value: b("'foo'") })),
            }),
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("bar") })),
                expr: Some(n!(ScalarString { value: b("'bar'") })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "const foo = 'foo', bar = 'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_constant() {
    let mut node = n!(StmtConstant {
        name: Some(n!(Identifier { value: b("foo") })),
        expr: Some(n!(ScalarString { value: b("'bar'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo = 'bar'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_continue() {
    let mut node = n!(StmtContinue {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "continue;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_continue_expr() {
    let mut node = n!(StmtContinue {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "continue $var;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_declare() {
    let mut node = n!(StmtDeclare {
        stmt: Some(n!(StmtNop {}))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "declare() ;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_declare_consts() {
    let mut node = n!(StmtDeclare {
        consts: Some(list![
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("foo") })),
                expr: Some(n!(ScalarString { value: b("'foo'") })),
            }),
            n!(StmtConstant {
                name: Some(n!(Identifier { value: b("bar") })),
                expr: Some(n!(ScalarString { value: b("'bar'") })),
            }),
        ]),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"declare(foo = 'foo', bar = 'bar') {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_default() {
    let mut node = n!(StmtDefault {
        stmts: Some(list![n!(StmtNop {})])
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"default:
        ;"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_do() {
    let mut node = n!(StmtDo {
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"do {
        ;
    } while($var);"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_echo() {
    let mut node = n!(StmtEcho {
        exprs: Some(list![
            n!(ScalarString { value: b("'foo'") }),
            n!(ScalarString { value: b("'bar'") }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "echo 'foo', 'bar';";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_else() {
    let mut node = n!(StmtElse {
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"else {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_else_if() {
    let mut node = n!(StmtElseIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"elseif ($var) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_expression() {
    let mut node = n!(StmtExpression {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$var") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$var;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_finally() {
    let mut node = n!(StmtFinally {
        stmts: Some(list![n!(StmtNop {})])
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"finally {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_for() {
    let mut node = n!(StmtFor {
        init: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$foo") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            }),
        ]),
        cond: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$foo") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            }),
        ]),
        r#loop: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$foo") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            }),
        ]),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"for($foo, $bar; $foo, $bar; $foo, $bar) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_foreach() {
    let mut node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$val") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"foreach($foo as $val) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_foreach_reference() {
    let mut node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        ampersand_tkn: Some(arena().alloc(Token::default())),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$val") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"foreach($foo as &$val) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_foreach_key() {
    let mut node = n!(StmtForeach {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$key") }))
        })),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$val") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"foreach($foo as $key => $val) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_function() {
    let mut node = n!(StmtFunction {
        name: Some(n!(Identifier { value: b("foo") })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function foo() {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_function_ref() {
    let mut node = n!(StmtFunction {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        name: Some(n!(Identifier { value: b("foo") })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function &foo() {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_function_params() {
    let mut node = n!(StmtFunction {
        name: Some(n!(Identifier { value: b("foo") })),
        params: Some(list![
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function foo($a, $b) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_function_return_type() {
    let mut node = n!(StmtFunction {
        name: Some(n!(Identifier { value: b("foo") })),
        return_type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function foo(): bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_global() {
    let mut node = n!(StmtGlobal {
        vars: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "global $a, $b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_goto() {
    let mut node = n!(StmtGoto {
        label: Some(n!(Identifier { value: b("FOO") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "goto FOO;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_halt_compiler() {
    let mut node = n!(StmtHaltCompiler {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "__halt_compiler();";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_if() {
    let mut node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"if ($foo) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_if_else_if() {
    let mut node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
        else_if: Some(list![
            n!(StmtElseIf {
                cond: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$bar") }))
                })),
                stmt: Some(n!(StmtStmtList {
                    stmts: Some(list![n!(StmtNop {})])
                })),
            }),
            n!(StmtElseIf {
                cond: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$baz") }))
                })),
                stmt: Some(n!(StmtStmtList {
                    stmts: Some(list![n!(StmtNop {})])
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"if ($foo) {
        ;
    } elseif ($bar) {
        ;
    } elseif ($baz) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_if_else() {
    let mut node = n!(StmtIf {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        stmt: Some(n!(StmtStmtList {
            stmts: Some(list![n!(StmtNop {})])
        })),
        r#else: Some(n!(StmtElse {
            stmt: Some(n!(StmtStmtList {
                stmts: Some(list![n!(StmtNop {})])
            })),
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"if ($foo) {
        ;
    } else {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_inline_html() {
    let mut node = n!(Root {
        stmts: Some(list![n!(StmtStmtList {
            stmts: Some(list![
                n!(StmtNop {}),
                n!(StmtInlineHtml {
                    value: b("<div></div>")
                }),
                n!(StmtEcho {
                    exprs: Some(list![n!(ExprVariable {
                        name: Some(n!(Identifier { value: b("$foo") })),
                    }),]),
                }),
                n!(StmtInlineHtml {
                    value: b("<div></div>")
                }),
                n!(StmtNop {}),
            ]),
        }),]),
    });
    node.accept(&mut Formatter::new(arena()));
    let expected = r#"<?php

{
    ;?><div></div><?php
    echo $foo;?><div></div><?php
    ;
}"#;
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_formatter_root_starting_with_inline_html() {
    let mut node = n!(Root {
        stmts: Some(list![
            n!(StmtInlineHtml { value: b("<b>") }),
            n!(StmtInlineHtml { value: b("<i>") }),
            n!(StmtEcho {
                exprs: Some(list![n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$foo") }))
                })]),
            }),
            n!(StmtInlineHtml { value: b("</b>") }),
        ]),
    });
    node.accept(&mut Formatter::new(arena()));
    let expected = r#"<b><i><?php
echo $foo;?></b>"#;
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_formatter_stmt_interface() {
    let mut node = n!(StmtInterface {
        name: Some(n!(Identifier { value: b("foo") })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"interface foo {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_interface_extends() {
    let mut node = n!(StmtInterface {
        name: Some(n!(Identifier { value: b("foo") })),
        extends: Some(list![n!(Name {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"interface foo extends bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_label() {
    let mut node = n!(StmtLabel {
        name: Some(n!(Identifier { value: b("FOO") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "FOO:";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_namespace_name() {
    let mut node = n!(StmtNamespace {
        name: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "namespace foo;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_namespace_stmts() {
    let mut node = n!(StmtNamespace {
        stmts: Some(list![n!(StmtNop {})])
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"namespace {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_nop() {
    let mut node = n!(StmtNop {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = ";";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_property() {
    let mut node = n!(StmtProperty {
        var: Some(n!(Identifier { value: b("$foo") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_property_expr() {
    let mut node = n!(StmtProperty {
        var: Some(n!(Identifier { value: b("$foo") })),
        expr: Some(n!(Identifier { value: b("$bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo = $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_property_list() {
    let mut node = n!(StmtPropertyList {
        props: Some(list![
            n!(StmtProperty {
                var: Some(n!(Identifier { value: b("$foo") }))
            }),
            n!(StmtProperty {
                var: Some(n!(Identifier { value: b("$bar") }))
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo, $bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_property_list_hooks() {
    let mut node = n!(StmtPropertyList {
        modifiers: Some(list![n!(Identifier { value: b("public") })]),
        props: Some(list![n!(StmtProperty {
            var: Some(n!(Identifier { value: b("$foo") }))
        })]),
        hooks: Some(list![
            n!(PropertyHook {
                name: Some(n!(Identifier { value: b("get") })),
                expr: Some(n!(Identifier { value: b("$bar") })),
            }),
            n!(PropertyHook {
                name: Some(n!(Identifier { value: b("set") })),
                params: Some(list![n!(Parameter {
                    var: Some(n!(Identifier { value: b("$value") }))
                })]),
                stmt: Some(n!(StmtStmtList {
                    stmts: Some(list![n!(StmtNop {})])
                })),
            }),
            n!(PropertyHook {
                modifiers: Some(list![n!(Identifier { value: b("final") })]),
                name: Some(n!(Identifier { value: b("get") })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"public $foo {
        get => $bar;
        set($value) {
            ;
        }
        final get;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_property_list_modifiers() {
    let mut node = n!(StmtPropertyList {
        modifiers: Some(list![
            n!(Identifier { value: b("public") }),
            n!(Identifier { value: b("static") })
        ]),
        props: Some(list![
            n!(StmtProperty {
                var: Some(n!(Identifier { value: b("$foo") }))
            }),
            n!(StmtProperty {
                var: Some(n!(Identifier { value: b("$bar") }))
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "public static $foo, $bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_property_list_type() {
    let mut node = n!(StmtPropertyList {
        r#type: Some(n!(Identifier { value: b("array") })),
        props: Some(list![
            n!(StmtProperty {
                var: Some(n!(Identifier { value: b("$foo") }))
            }),
            n!(StmtProperty {
                var: Some(n!(Identifier { value: b("$bar") }))
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "array $foo, $bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_return() {
    let mut node = n!(StmtReturn {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "return;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_return_expr() {
    let mut node = n!(StmtReturn {
        expr: Some(n!(Identifier { value: b("$foo") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "return $foo;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_static() {
    let mut node = n!(StmtStatic {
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
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "static $a, $b;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_static_var() {
    let mut node = n!(StmtStaticVar {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_static_var_expr() {
    let mut node = n!(StmtStaticVar {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(Identifier { value: b("$bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo = $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_stmt_list() {
    let mut node = n!(Root {
        stmts: Some(list![n!(StmtStmtList {
            stmts: Some(list![n!(StmtStmtList {
                stmts: Some(list![n!(StmtNop {})])
            })]),
        }),]),
    });
    node.accept(&mut Formatter::new(arena()));
    let expected = r#"<?php

{
    {
        ;
    }
}"#;
    assert_eq!(print(&node, PrinterState::Html), expected);
}

#[test]
fn test_formatter_stmt_switch() {
    let mut node = n!(StmtSwitch {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        cases: Some(list![
            n!(StmtCase {
                cond: Some(n!(ScalarString { value: b("'bar'") })),
                stmts: Some(list![n!(StmtBreak {})]),
            }),
            n!(StmtDefault {
                stmts: Some(list![n!(StmtNop {})])
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"switch($foo) {
        case 'bar':
            break;
        default:
            ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_throw() {
    let mut node = n!(StmtThrow {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "throw $foo;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait() {
    let mut node = n!(StmtTrait {
        name: Some(n!(Identifier { value: b("foo") })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"trait foo {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use() {
    let mut node = n!(StmtTraitUse {
        traits: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("foo") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("bar") })])
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "use foo, bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_adaptations() {
    let mut node = n!(StmtTraitUse {
        traits: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("foo") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("bar") })])
            }),
        ]),
        adaptations: Some(list![n!(StmtTraitUseAlias {
            method: Some(n!(Identifier { value: b("foo") })),
            alias: Some(n!(Identifier { value: b("baz") })),
        }),]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"use foo, bar {
        foo as baz;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_alias() {
    let mut node = n!(StmtTraitUseAlias {
        method: Some(n!(Identifier { value: b("foo") })),
        modifier: Some(n!(Identifier { value: b("public") })),
        alias: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo as public bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_alias_trait() {
    let mut node = n!(StmtTraitUseAlias {
        r#trait: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        method: Some(n!(Identifier { value: b("bar") })),
        modifier: Some(n!(Identifier { value: b("public") })),
        alias: Some(n!(Identifier { value: b("baz") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo::bar as public baz;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_alias_alias() {
    let mut node = n!(StmtTraitUseAlias {
        method: Some(n!(Identifier { value: b("foo") })),
        alias: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo as bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_alias_modifier() {
    let mut node = n!(StmtTraitUseAlias {
        method: Some(n!(Identifier { value: b("foo") })),
        modifier: Some(n!(Identifier { value: b("public") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo as public;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_precedence() {
    let mut node = n!(StmtTraitUsePrecedence {
        method: Some(n!(Identifier { value: b("foo") })),
        insteadof: Some(list![
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("bar") })])
            }),
            n!(Name {
                parts: Some(list![n!(NamePart { value: b("baz") })])
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo insteadof bar, baz;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_trait_use_precedence_trait() {
    let mut node = n!(StmtTraitUsePrecedence {
        r#trait: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        method: Some(n!(Identifier { value: b("bar") })),
        insteadof: Some(list![n!(Name {
            parts: Some(list![n!(NamePart { value: b("baz") })])
        })]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo::bar insteadof baz;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_try() {
    let mut node = n!(StmtTry {
        stmts: Some(list![n!(StmtNop {})])
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"try {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_try_catch() {
    let mut node = n!(StmtTry {
        stmts: Some(list![n!(StmtNop {})]),
        catches: Some(list![
            n!(StmtCatch {
                types: Some(list![n!(Name {
                    parts: Some(list![n!(NamePart { value: b("foo") })])
                })]),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$bar") }))
                })),
                stmts: Some(list![n!(StmtNop {})]),
            }),
            n!(StmtCatch {
                types: Some(list![n!(Name {
                    parts: Some(list![n!(NamePart { value: b("foo") })])
                })]),
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$bar") }))
                })),
                stmts: Some(list![n!(StmtNop {})]),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"try {
        ;
    } catch (foo $bar) {
        ;
    } catch (foo $bar) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_try_finally() {
    let mut node = n!(StmtTry {
        stmts: Some(list![n!(StmtNop {})]),
        finally: Some(n!(StmtFinally {
            stmts: Some(list![n!(StmtNop {})])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"try {
        ;
    } finally {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_unset() {
    let mut node = n!(StmtUnset {
        vars: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "unset($a, $b);";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_use() {
    let mut node = n!(StmtUseList {
        uses: Some(list![
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("foo") })])
                })),
            }),
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("bar") })])
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "use foo, bar;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_use_type() {
    let mut node = n!(StmtUseList {
        r#type: Some(n!(Identifier {
            value: b("function")
        })),
        uses: Some(list![n!(StmtUse {
            r#use: Some(n!(Name {
                parts: Some(list![n!(NamePart { value: b("foo") })])
            })),
        }),]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "use function foo;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_group_use() {
    let mut node = n!(StmtGroupUseList {
        prefix: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        uses: Some(list![
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("bar") })])
                })),
            }),
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("baz") })])
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "use foo\\{bar, baz};";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_group_use_type() {
    let mut node = n!(StmtGroupUseList {
        r#type: Some(n!(Identifier {
            value: b("function")
        })),
        prefix: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        uses: Some(list![
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("bar") })])
                })),
            }),
            n!(StmtUse {
                r#use: Some(n!(Name {
                    parts: Some(list![n!(NamePart { value: b("baz") })])
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "use function foo\\{bar, baz};";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_use_declaration() {
    let mut node = n!(StmtUse {
        r#use: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_use_declaration_type() {
    let mut node = n!(StmtUse {
        r#type: Some(n!(Identifier {
            value: b("function")
        })),
        r#use: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "function foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_use_declaration_alias() {
    let mut node = n!(StmtUse {
        r#use: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        alias: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo as bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_while() {
    let mut node = n!(StmtWhile {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        stmt: Some(n!(StmtNop {})),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "while($foo) ;";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array() {
    let mut node = n!(ExprArray {
        items: Some(list![
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "array($a, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_empty() {
    let mut node = n!(ExprArray {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "array()";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_dim_fetch() {
    let mut node = n!(ExprArrayDimFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        dim: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo[$bar]";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_dim_fetch_without_dim() {
    let mut node = n!(ExprArrayDimFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo[]";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_item() {
    let mut node = n!(ExprArrayItem {
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_item_key() {
    let mut node = n!(ExprArrayItem {
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo => $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_item_variadic() {
    let mut node = n!(ExprArrayItem {
        ellipsis_tkn: Some(arena().alloc(Token::default())),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "...$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_arrow_function() {
    let mut node = n!(ExprArrowFunction {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "fn() => $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_arrow_function_ref() {
    let mut node = n!(ExprArrowFunction {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "fn&() => $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_arrow_function_params() {
    let mut node = n!(ExprArrowFunction {
        params: Some(list![
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "fn($a, $b) => $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_arrow_function_return_type() {
    let mut node = n!(ExprArrowFunction {
        return_type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "fn(): foo => $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_bitwise_not() {
    let mut node = n!(ExprBitwiseNot {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "~$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_boolean_not() {
    let mut node = n!(ExprBooleanNot {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "!$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_brackets() {
    let mut node = n!(ExprBrackets {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "($foo)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_class_const_fetch() {
    let mut node = n!(ExprClassConstFetch {
        class: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        r#const: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo::bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_pipe() {
    let mut node = n!(ExprBinaryPipe {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$value") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier {
                value: b("$callable")
            }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$value |> $callable";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_class_const_fetch_computed_name() {
    let mut node = n!(ExprClassConstFetch {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("Status") })])
        })),
        r#const: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$name") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "Status::{$name}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_clone() {
    let mut node = n!(ExprClone {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "clone $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure() {
    let mut node = n!(ExprClosure {
        stmts: Some(list![n!(StmtNop {})])
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function() {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_ref() {
    let mut node = n!(ExprClosure {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function&() {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_params() {
    let mut node = n!(ExprClosure {
        params: Some(list![
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(Parameter {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function($a, $b) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_return_type() {
    let mut node = n!(ExprClosure {
        return_type: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function(): foo {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_with_use() {
    let mut node = n!(ExprClosure {
        uses: Some(list![n!(ExprClosureUse {
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$foo") }))
            })),
        }),]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function() use($foo) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_params_and_uses() {
    let mut node = n!(ExprClosure {
        params: Some(list![n!(Parameter {
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            })),
        }),]),
        uses: Some(list![
            n!(ExprClosureUse {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$foo") }))
                })),
            }),
            n!(ExprClosureUse {
                var: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$bar") }))
                })),
            }),
        ]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"function($a) use($foo, $bar) {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_use() {
    let mut node = n!(ExprClosureUse {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$a";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_closure_use_reference() {
    let mut node = n!(ExprClosureUse {
        ampersand_tkn: Some(arena().alloc(Token::default())),
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$a") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "&$a";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_const_fetch() {
    let mut node = n!(ExprConstFetch {
        r#const: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("FOO") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "FOO";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_empty() {
    let mut node = n!(ExprEmpty {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "empty($foo)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_error_suppress() {
    let mut node = n!(ExprErrorSuppress {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "@$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_eval() {
    let mut node = n!(ExprEval {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "eval($foo)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_exit() {
    let mut node = n!(ExprExit {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "exit";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_exit_expr() {
    let mut node = n!(ExprExit {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "exit($foo)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_function_call() {
    let mut node = n!(ExprFunctionCall {
        function: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo()";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_function_call_first_class_callable() {
    let mut node = n!(ExprFunctionCall {
        function: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        args: Some(list![n!(Argument {
            variadic_tkn: Some(arena().alloc(Token::default()))
        })]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo(...)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_function_call_arguments() {
    let mut node = n!(ExprFunctionCall {
        function: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        args: Some(list![n!(Argument {
            expr: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            })),
        }),]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo($bar)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_include() {
    let mut node = n!(ExprInclude {
        expr: Some(n!(ScalarString {
            value: b("'foo.php'")
        }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "include 'foo.php'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_include_once() {
    let mut node = n!(ExprIncludeOnce {
        expr: Some(n!(ScalarString {
            value: b("'foo.php'")
        }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "include_once 'foo.php'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_instance_of() {
    let mut node = n!(ExprInstanceOf {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo instanceof bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_isset() {
    let mut node = n!(ExprIsset {
        vars: Some(list![
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$a") }))
            }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$b") }))
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "isset($a, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_list() {
    let mut node = n!(ExprList {
        items: Some(list![
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "list($a, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_list_with_skipped_item() {
    let mut node = n!(ExprList {
        items: Some(list![
            n!(ExprArrayItem {}),
            n!(ExprArrayItem {
                val: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$b") }))
                })),
            }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "list(, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_method_call() {
    let mut node = n!(ExprMethodCall {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        method: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo->bar()";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_method_call_expr() {
    let mut node = n!(ExprMethodCall {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        method: Some(n!(ScalarString { value: b("'bar'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo->{'bar'}()";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_method_call_arguments() {
    let mut node = n!(ExprMethodCall {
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
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo->bar($a, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_new() {
    let mut node = n!(ExprNew {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "new foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_new_arguments() {
    let mut node = n!(ExprNew {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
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
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "new foo($a, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_pre_dec() {
    let mut node = n!(ExprPreDec {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "--$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_pre_inc() {
    let mut node = n!(ExprPreInc {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "++$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_post_dec() {
    let mut node = n!(ExprPostDec {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo--";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_post_inc() {
    let mut node = n!(ExprPostInc {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo++";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_print() {
    let mut node = n!(ExprPrint {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "print $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_property_fetch() {
    let mut node = n!(ExprPropertyFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        prop: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo->bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_property_fetch_expr() {
    let mut node = n!(ExprPropertyFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        prop: Some(n!(ScalarString { value: b("'bar'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo->{'bar'}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_require() {
    let mut node = n!(ExprRequire {
        expr: Some(n!(ScalarString {
            value: b("'foo.php'")
        }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "require 'foo.php'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_require_once() {
    let mut node = n!(ExprRequireOnce {
        expr: Some(n!(ScalarString {
            value: b("'foo.php'")
        }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "require_once 'foo.php'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_shell_exec() {
    let mut node = n!(ExprShellExec {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "``";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_shell_exec_part() {
    let mut node = n!(ExprShellExec {
        parts: Some(list![n!(ScalarEncapsedStringPart { value: b("foo") })]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "`foo`";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_shell_exec_parts() {
    let mut node = n!(ExprShellExec {
        parts: Some(list![
            n!(ScalarEncapsedStringPart { value: b("foo ") }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            }),
            n!(ScalarEncapsedStringPart { value: b(" baz") }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "`foo $bar baz`";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_static_call() {
    let mut node = n!(ExprStaticCall {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        call: Some(n!(Identifier { value: b("bar") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo::bar()";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_static_call_expr() {
    let mut node = n!(ExprStaticCall {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        call: Some(n!(ScalarString { value: b("'bar'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo::{'bar'}()";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_static_call_arguments() {
    let mut node = n!(ExprStaticCall {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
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
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo::bar($a, $b)";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_static_property_fetch() {
    let mut node = n!(ExprStaticPropertyFetch {
        class: Some(n!(Name {
            parts: Some(list![n!(NamePart { value: b("foo") })])
        })),
        prop: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo::$bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_ternary() {
    let mut node = n!(ExprTernary {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        if_true: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
        if_false: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$baz") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ? $bar : $baz";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_ternary_short() {
    let mut node = n!(ExprTernary {
        cond: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        if_false: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ?: $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_unary_minus() {
    let mut node = n!(ExprUnaryMinus {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "-$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_unary_plus() {
    let mut node = n!(ExprUnaryPlus {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "+$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_variable() {
    let mut node = n!(ExprVariable {
        name: Some(n!(Identifier { value: b("$foo") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_variable_variable() {
    let mut node = n!(ExprVariable {
        name: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_dim_fetch_variable_variable() {
    let mut node = n!(ExprArrayDimFetch {
        var: Some(n!(ExprVariable {
            name: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$foo") }))
            })),
        })),
        dim: Some(n!(ScalarString { value: b("'bar'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "${$foo}['bar']";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_array_dim_fetch_variable_property() {
    let mut node = n!(ExprArrayDimFetch {
        var: Some(n!(ExprPropertyFetch {
            var: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$foo") }))
            })),
            prop: Some(n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            })),
        })),
        dim: Some(n!(ScalarString { value: b("'baz'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo->{$bar}['baz']";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_variable_expression() {
    let mut node = n!(ExprVariable {
        name: Some(n!(ScalarString { value: b("'foo'") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "${'foo'}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_yield() {
    let mut node = n!(ExprYield {
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "yield $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_yield_key() {
    let mut node = n!(ExprYield {
        key: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        val: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "yield $foo => $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_yield_from() {
    let mut node = n!(ExprYieldFrom {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "yield from $foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign() {
    let mut node = n!(ExprAssign {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo = $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_reference() {
    let mut node = n!(ExprAssignReference {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo =& $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_bitwise_and() {
    let mut node = n!(ExprAssignBitwiseAnd {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo &= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_bitwise_or() {
    let mut node = n!(ExprAssignBitwiseOr {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo |= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_bitwise_xor() {
    let mut node = n!(ExprAssignBitwiseXor {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ^= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_coalesce() {
    let mut node = n!(ExprAssignCoalesce {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ??= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_concat() {
    let mut node = n!(ExprAssignConcat {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo .= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_div() {
    let mut node = n!(ExprAssignDiv {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo /= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_minus() {
    let mut node = n!(ExprAssignMinus {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo -= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_mod() {
    let mut node = n!(ExprAssignMod {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo %= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_mul() {
    let mut node = n!(ExprAssignMul {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo *= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_plus() {
    let mut node = n!(ExprAssignPlus {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo += $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_pow() {
    let mut node = n!(ExprAssignPow {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo **= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_shift_left() {
    let mut node = n!(ExprAssignShiftLeft {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo <<= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_assign_shift_right() {
    let mut node = n!(ExprAssignShiftRight {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo >>= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_bitwise_and() {
    let mut node = n!(ExprBinaryBitwiseAnd {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo & $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_bitwise_or() {
    let mut node = n!(ExprBinaryBitwiseOr {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo | $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_bitwise_xor() {
    let mut node = n!(ExprBinaryBitwiseXor {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ^ $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_boolean_and() {
    let mut node = n!(ExprBinaryBooleanAnd {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo && $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_boolean_or() {
    let mut node = n!(ExprBinaryBooleanOr {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo || $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_coalesce() {
    let mut node = n!(ExprBinaryCoalesce {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ?? $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_concat() {
    let mut node = n!(ExprBinaryConcat {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo . $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_div() {
    let mut node = n!(ExprBinaryDiv {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo / $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_equal() {
    let mut node = n!(ExprBinaryEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo == $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_greater() {
    let mut node = n!(ExprBinaryGreater {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo > $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_greater_or_equal() {
    let mut node = n!(ExprBinaryGreaterOrEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo >= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_identical() {
    let mut node = n!(ExprBinaryIdentical {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo === $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_logical_and() {
    let mut node = n!(ExprBinaryLogicalAnd {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo and $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_logical_or() {
    let mut node = n!(ExprBinaryLogicalOr {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo or $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_logical_xor() {
    let mut node = n!(ExprBinaryLogicalXor {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo xor $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_minus() {
    let mut node = n!(ExprBinaryMinus {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo - $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_mod() {
    let mut node = n!(ExprBinaryMod {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo % $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_mul() {
    let mut node = n!(ExprBinaryMul {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo * $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_not_equal() {
    let mut node = n!(ExprBinaryNotEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo != $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_not_identical() {
    let mut node = n!(ExprBinaryNotIdentical {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo !== $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_plus() {
    let mut node = n!(ExprBinaryPlus {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo + $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_pow() {
    let mut node = n!(ExprBinaryPow {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo ** $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_shift_left() {
    let mut node = n!(ExprBinaryShiftLeft {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo << $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_shift_right() {
    let mut node = n!(ExprBinaryShiftRight {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo >> $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_smaller() {
    let mut node = n!(ExprBinarySmaller {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo < $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_smaller_or_equal() {
    let mut node = n!(ExprBinarySmallerOrEqual {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo <= $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_binary_spaceship() {
    let mut node = n!(ExprBinarySpaceship {
        left: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
        right: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$bar") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "$foo <=> $bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_array() {
    let mut node = n!(ExprCastArray {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(array)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_bool() {
    let mut node = n!(ExprCastBool {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(bool)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_double() {
    let mut node = n!(ExprCastDouble {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(float)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_int() {
    let mut node = n!(ExprCastInt {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(int)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_object() {
    let mut node = n!(ExprCastObject {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(object)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_string() {
    let mut node = n!(ExprCastString {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(string)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_cast_unset() {
    let mut node = n!(ExprCastUnset {
        expr: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "(unset)$foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_dnumber() {
    let mut node = n!(ScalarDnumber { value: b("1234") });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "1234";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed() {
    let mut node = n!(ScalarEncapsed {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "\"\"";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed_part() {
    let mut node = n!(ScalarEncapsed {
        parts: Some(list![n!(ScalarEncapsedStringPart { value: b("foo") })]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "\"foo\"";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed_parts() {
    let mut node = n!(ScalarEncapsed {
        parts: Some(list![
            n!(ScalarEncapsedStringPart { value: b("foo ") }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            }),
            n!(ScalarEncapsedStringPart { value: b(" baz") }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "\"foo $bar baz\"";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed_string_part() {
    let mut node = n!(ScalarEncapsedStringPart { value: b("foo") });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed_string_var() {
    let mut node = n!(ScalarEncapsedStringVar {
        name: Some(n!(Identifier { value: b("foo") }))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "${foo}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed_string_var_dim() {
    let mut node = n!(ScalarEncapsedStringVar {
        name: Some(n!(Identifier { value: b("foo") })),
        dim: Some(n!(ScalarString { value: b("'bar'") })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "${foo['bar']}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_encapsed_string_brackets() {
    let mut node = n!(ScalarEncapsedStringBrackets {
        var: Some(n!(ExprVariable {
            name: Some(n!(Identifier { value: b("$foo") }))
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "{$foo}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_heredoc() {
    let mut node = n!(ScalarHeredoc {});
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"<<<EOT
EOT"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_heredoc_part() {
    let mut node = n!(ScalarHeredoc {
        parts: Some(list![n!(ScalarEncapsedStringPart { value: b("foo\n") })]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"<<<EOT
foo
EOT"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_heredoc_parts() {
    let mut node = n!(ScalarHeredoc {
        parts: Some(list![
            n!(ScalarEncapsedStringPart { value: b("foo ") }),
            n!(ExprVariable {
                name: Some(n!(Identifier { value: b("$bar") }))
            }),
            n!(ScalarEncapsedStringPart { value: b(" baz\n") }),
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"<<<EOT
foo $bar baz
EOT"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_lnumber() {
    let mut node = n!(ScalarLnumber { value: b("1234") });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "1234";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_magic_constant() {
    let mut node = n!(ScalarMagicConstant {
        value: b("__DIR__")
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "__DIR__";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_scalar_string() {
    let mut node = n!(ScalarString { value: b("'foo'") });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "'foo'";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_name_name() {
    let mut node = n!(Name {
        parts: Some(list![
            n!(NamePart { value: b("foo") }),
            n!(NamePart { value: b("bar") })
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo\\bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_name_fully_qualified() {
    let mut node = n!(NameFullyQualified {
        parts: Some(list![
            n!(NamePart { value: b("foo") }),
            n!(NamePart { value: b("bar") })
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "\\foo\\bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_name_relative() {
    let mut node = n!(NameRelative {
        parts: Some(list![
            n!(NamePart { value: b("foo") }),
            n!(NamePart { value: b("bar") })
        ]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "namespace\\foo\\bar";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_name_name_part() {
    let mut node = n!(NamePart { value: b("foo") });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "foo";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_new_anonymous_class() {
    let mut node = n!(ExprNew {
        class: Some(n!(StmtClass {
            args: Some(list![n!(Argument {
                expr: Some(n!(ExprVariable {
                    name: Some(n!(Identifier { value: b("$a") }))
                })),
            }),]),
            extends: Some(n!(Name {
                parts: Some(list![n!(NamePart { value: b("bar") })])
            })),
            stmts: Some(list![n!(StmtNop {})]),
        })),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"new class($a) extends bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_expr_new_empty_anonymous_class() {
    let mut node = n!(ExprNew {
        class: Some(n!(StmtClass {}))
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = "new class {}";
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_class_fully_qualified_parents() {
    let mut node = n!(StmtClass {
        name: Some(n!(Identifier { value: b("foo") })),
        extends: Some(n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        })),
        implements: Some(list![n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("baz") })])
        }),]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"class foo extends \bar implements \baz {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_interface_fully_qualified_extends() {
    let mut node = n!(StmtInterface {
        name: Some(n!(Identifier { value: b("foo") })),
        extends: Some(list![n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        }),]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"interface foo extends \bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

#[test]
fn test_formatter_stmt_enum_fully_qualified_implements() {
    let mut node = n!(StmtEnum {
        name: Some(n!(Identifier { value: b("foo") })),
        implements: Some(list![n!(NameFullyQualified {
            parts: Some(list![n!(NamePart { value: b("bar") })])
        }),]),
        stmts: Some(list![n!(StmtNop {})]),
    });
    node.accept(
        &mut Formatter::new(arena())
            .with_state(FormatterState::Php)
            .with_indent(1),
    );
    let expected = r#"enum foo implements \bar {
        ;
    }"#;
    assert_eq!(print(&node, PrinterState::Php), expected);
}

// dangling_else_test.go

fn echo(value: &'static str) -> php_parser::ast::Node<'static> {
    n!(StmtEcho {
        exprs: Some(list![n!(ScalarLnumber { value: b(value) })])
    })
}

fn variable(name: &str) -> php_parser::ast::Node<'static> {
    let value = format!("${name}").into_bytes();
    n!(ExprVariable {
        name: Some(n!(Identifier {
            value: Some(arena().alloc_slice_copy(&value))
        }))
    })
}

/// Output without the open tag the formatter writes.
fn without_open_tag(out: &str) -> &str {
    out.strip_prefix("<?php")
        .unwrap_or(out)
        .trim_start_matches([' ', '\n'])
}

// An if whose body ends with an if without an else gets its body braced
// when it has an else or an elseif itself: printed without braces, the
// else would belong to the inner if.
#[test]
fn test_formatter_braces_dangling_else() {
    let inner = n!(StmtIf {
        cond: Some(variable("a")),
        stmt: Some(echo("1"))
    });
    let while_loop = n!(StmtWhile {
        cond: Some(variable("b")),
        stmt: Some(n!(StmtIf {
            cond: Some(variable("c")),
            stmt: Some(echo("2"))
        })),
    });
    let mut root = n!(Root {
        stmts: Some(list![
            n!(StmtIf {
                cond: Some(variable("p")),
                stmt: Some(inner),
                r#else: Some(n!(StmtElse {
                    stmt: Some(echo("3"))
                })),
            }),
            n!(StmtIf {
                cond: Some(variable("q")),
                stmt: Some(echo("4")),
                else_if: Some(list![n!(StmtElseIf {
                    cond: Some(variable("r")),
                    stmt: Some(while_loop)
                })]),
                r#else: Some(n!(StmtElse {
                    stmt: Some(echo("5"))
                })),
            }),
        ]),
    });
    root.accept(&mut Formatter::new(arena()));
    let out = print(&root, PrinterState::Html);

    // Without the open tag, and with elseif spaced either way.
    let actual = without_open_tag(&out).replace("elseif (", "elseif(");
    let expected = "if ($p) {\n    if ($a) echo 1;\n} else echo 3;\nif ($q) echo 4; elseif($r) {\n    while($b) if ($c) echo 2;\n} else echo 5;";
    assert_eq!(actual, expected);
}

// heredoc_test.go

/// Parses `src`, lays it out from scratch and prints it.
fn format_file(src: &str) -> String {
    let config = php_parser::Config {
        version: Some(php_parser::version::Version::new(8, 4)),
    };
    let mut root = php_parser::parse(arena(), src.as_bytes(), config)
        .unwrap()
        .root
        .expect("root node");
    root.accept(&mut Formatter::new(arena()));
    print(&root, PrinterState::Html)
}

/// `format_file` without the open tag the formatter writes.
fn format_heredoc(src: &str) -> String {
    without_open_tag(&format_file(src)).to_string()
}

// A nowdoc stays one: as a heredoc, PHP would interpolate its body.
#[test]
fn test_formatter_keeps_nowdoc() {
    let actual = format_heredoc("<?php $a = <<<'TXT'\nval $x \\t end\nTXT;\n");
    assert_eq!(actual, "$a = <<<'TXT'\nval $x \\t end\nTXT;\n");
}

// A heredoc keeps its label, and takes another where its body holds a line
// that would end it: here EOT.
#[test]
fn test_formatter_keeps_heredoc_label() {
    let actual = format_heredoc("<?php $a = <<<TXT\nEOT; x\nTXT;\n$b = <<<TXT\nTXT1\nTXT;\n");
    assert_eq!(
        actual,
        "$a = <<<TXT\nEOT; x\nTXT;\n$b = <<<TXT\nTXT1\nTXT;\n"
    );
}

// Before PHP 7.3 nothing but a semicolon may follow a heredoc's closing
// label on its line.
#[test]
fn test_formatter_heredoc_argument_ends_line() {
    let actual = format_heredoc("<?php echo strtoupper(<<<EOT\nabc\nEOT\n), 1;");
    assert_eq!(actual, "echo strtoupper(<<<EOT\nabc\nEOT\n), 1;");
}

// open_tag_test.go

// A file of comments alone is formatted as its output is: one open tag, the
// comments after it.
#[test]
fn test_formatter_open_tag_without_statements() {
    for src in [
        "<?php\n#comment\n",
        "<?php /* c */",
        "<?php\n// a\n// b\n",
        "<?php\n",
    ] {
        let once = format_file(src);
        let twice = format_file(&once);
        assert_eq!(twice, once, "{src:?}: formatted {once:?}, then {twice:?}");
        assert_eq!(
            once.matches("<?php").count(),
            1,
            "{src:?}: formatted {once:?}"
        );
        let comments = without_open_tag(src);
        assert_eq!(
            without_open_tag(&once),
            comments,
            "{src:?}: formatted {once:?}"
        );
    }
}

// A file whose statements a visitor removed, with the open tag they held, is
// formatted as a file of its comments alone.
#[test]
fn test_formatter_open_tag_of_removed_statements() {
    let config = php_parser::Config {
        version: Some(php_parser::version::Version::new(8, 4)),
    };
    let src = "<?php\necho 1;\n#comment\n";
    let mut root = php_parser::parse(arena(), src.as_bytes(), config)
        .unwrap()
        .root
        .expect("root node");
    let php_parser::ast::Node::Root(root_node) = &mut root else {
        panic!("not a root node");
    };
    root_node.stmts = None;
    root.accept(&mut Formatter::new(arena()));
    let got = print(&root, PrinterState::Html);
    assert_eq!(got, format_file("<?php\n#comment\n"), "formatted {got:?}");
    assert_eq!(got, format_file(&got), "formatted {got:?}");
}
