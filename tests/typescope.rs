use php_parser::ast::{self, *};
use php_parser::position::Position;
use php_parser::typescope::{self, Scopes};
use php_parser::version::Version;
use php_parser::visitor::walk::walk;
use php_parser::{Config, parse};

/// Parse a source holding one class with one assignment and run `check` on
/// the class scopes and the assignment.
fn with_class_and_assign(source: &str, check: impl FnOnce(&Scopes<'_, '_>, &ExprAssign<'_>)) {
    let arena = Arena::new();
    let result = parse(
        &arena,
        source.as_bytes(),
        Config {
            version: Some(Version::new(8, 1)),
        },
    )
    .expect("supported version");
    let root = result.root.expect("root node");

    let mut class = None;
    let mut assign = None;
    walk(&root, &mut |node| match node {
        Node::StmtClass(_) if class.is_none() => class = Some(node),
        Node::ExprAssign(expr_assign) if assign.is_none() => assign = Some(&**expr_assign),
        _ => {}
    });
    let (Some(class), Some(assign)) = (class, assign) else {
        panic!("source must hold one class with one assignment");
    };

    check(&typescope::collect(class), assign);
}

fn assign_expr<'n, 'a>(assign: &'n ExprAssign<'a>) -> &'n Node<'a> {
    assign.expr.as_ref().expect("assigned expression")
}

/// What resolve_type adds over resolve_value: the declared type of a
/// `$this->property` fetch, declared on its own or promoted in the constructor.
#[test]
fn resolve_type_property() {
    let cases: &[(&str, &str, Option<&str>)] = &[
        (
            "a declared class-typed property",
            "<?php
class OrderService
{
    private LeadRepository $repository;

    public function boot()
    {
        $local = $this->repository;
    }
}",
            Some("LeadRepository"),
        ),
        (
            "a promoted class-typed property",
            "<?php
class OrderService
{
    public function __construct(private readonly LeadRepository $repository)
    {
        $local = $this->repository;
    }
}",
            Some("LeadRepository"),
        ),
        (
            "a nullable property keeps the inner type",
            "<?php
class OrderService
{
    private ?LeadRepository $repository;

    public function boot()
    {
        $local = $this->repository;
    }
}",
            Some("LeadRepository"),
        ),
        (
            "a fully qualified type keeps its trailing segment",
            "<?php
class OrderService
{
    private \\Mautic\\LeadBundle\\Entity\\LeadRepository $repository;

    public function boot()
    {
        $local = $this->repository;
    }
}",
            Some("LeadRepository"),
        ),
        (
            "a scalar property resolves to its built-in type",
            "<?php
class Email
{
    private string $body;

    public function boot()
    {
        $local = $this->body;
    }
}",
            Some("string"),
        ),
        (
            "an untyped property is unresolved",
            "<?php
class OrderService
{
    private $repository;

    public function boot()
    {
        $local = $this->repository;
    }
}",
            None,
        ),
        (
            "a union type is unresolved",
            "<?php
class OrderService
{
    private LeadRepository|OrderRepository $repository;

    public function boot()
    {
        $local = $this->repository;
    }
}",
            None,
        ),
        (
            "a property of another object is unresolved",
            "<?php
class OrderService
{
    private LeadRepository $repository;

    public function boot($other)
    {
        $local = $other->repository;
    }
}",
            None,
        ),
    ];

    for (name, source, expected) in cases {
        with_class_and_assign(source, |scopes, assign| {
            let resolved = scopes.resolve_type(assign_expr(assign), assign.position.as_ref());
            assert_eq!(expected.map(str::to_string), resolved, "{name}");
        });
    }
}

/// resolve_value keeps inferring from exactly what it did before the property
/// lookup existed.
#[test]
fn resolve_value_leaves_properties_alone() {
    with_class_and_assign(
        "<?php
class OrderService
{
    private LeadRepository $repository;

    public function boot()
    {
        $local = $this->repository;
    }
}",
        |scopes, assign| {
            assert_eq!(
                None,
                scopes.resolve_value(assign_expr(assign), assign.position.as_ref())
            );
        },
    );
}

/// A builtin with a single, unconditional scalar return resolves to it; a
/// function that can return false in-band is left unresolved.
#[test]
fn resolve_value_builtin_call() {
    let cases: &[(&str, &str, Option<&str>)] = &[
        (
            "sprintf resolves to string",
            "sprintf('%s', $x)",
            Some("string"),
        ),
        ("trim resolves to string", "trim($x)", Some("string")),
        (
            "implode resolves to string",
            "implode(',', $x)",
            Some("string"),
        ),
        (
            "case-insensitive name resolves",
            "STRTOLOWER($x)",
            Some("string"),
        ),
        ("strlen resolves to int", "strlen($x)", Some("int")),
        ("count resolves to int", "count($x)", Some("int")),
        ("round resolves to float", "round($x)", Some("float")),
        ("sqrt resolves to float", "sqrt($x)", Some("float")),
        ("is_array resolves to bool", "is_array($x)", Some("bool")),
        (
            "str_contains resolves to bool",
            "str_contains($x, 'a')",
            Some("bool"),
        ),
        ("strpos is int|false, left alone", "strpos($x, 'a')", None),
        (
            "json_encode is string|false, left alone",
            "json_encode($x)",
            None,
        ),
        (
            "substr is version-dependent, left alone",
            "substr($x, 1)",
            None,
        ),
        ("abs is int|float, left alone", "abs($x)", None),
        ("an unknown function is left alone", "my_helper($x)", None),
        (
            "a namespaced call is left alone",
            "\\Foo\\sprintf('%s', $x)",
            None,
        ),
    ];

    for (name, call, expected) in cases {
        let source = format!(
            "<?php\nclass Service\n{{\n    public function boot($x)\n    {{\n        $local = {call};\n    }}\n}}"
        );
        with_class_and_assign(&source, |scopes, assign| {
            let resolved = scopes.resolve_value(assign_expr(assign), assign.position.as_ref());
            assert_eq!(expected.map(str::to_string), resolved, "{name}");
        });
    }
}

/// A value that may be null is not certainly anything.
#[test]
fn is_nullable_declaration() {
    let cases: &[(&str, &str, bool)] = &[
        (
            "a nullable property",
            "<?php
class ApiMetadataDriver
{
    private ?ClassMetadata $metadata = null;

    public function load()
    {
        $local = $this->metadata;
    }
}",
            true,
        ),
        (
            "a plain property",
            "<?php
class ApiMetadataDriver
{
    private ClassMetadata $metadata;

    public function load()
    {
        $local = $this->metadata;
    }
}",
            false,
        ),
        (
            "a nullable parameter",
            "<?php
class OrderService
{
    public function load(?LeadRepository $repository)
    {
        $local = $repository;
    }
}",
            true,
        ),
        (
            "an untyped parameter",
            "<?php
class OrderService
{
    public function load($repository)
    {
        $local = $repository;
    }
}",
            false,
        ),
    ];

    for (name, source, expected) in cases {
        with_class_and_assign(source, |scopes, assign| {
            let nullable =
                scopes.is_nullable_declaration(assign_expr(assign), assign.position.as_ref());
            assert_eq!(*expected, nullable, "{name}");
        });
    }
}

/// `$this->method()` resolves to a single declared return type; a missing,
/// union or non-$this return is left alone, a nullable keeps its inner type.
#[test]
fn resolve_type_method_return() {
    let cases: &[(&str, &str, Option<&str>)] = &[
        (
            "a class-typed return",
            "<?php
class OrderService
{
    public function boot()
    {
        $local = $this->getUser();
    }

    private function getUser(): User
    {
        return $this->user;
    }
}",
            Some("User"),
        ),
        (
            "a nullable return keeps the inner type",
            "<?php
class OrderService
{
    public function boot()
    {
        $local = $this->getUser();
    }

    private function getUser(): ?User
    {
    }
}",
            Some("User"),
        ),
        (
            "a scalar return",
            "<?php
class OrderService
{
    public function boot()
    {
        $local = $this->name();
    }

    private function name(): string
    {
    }
}",
            Some("string"),
        ),
        (
            "a union return is unresolved",
            "<?php
class OrderService
{
    public function boot()
    {
        $local = $this->getUser();
    }

    private function getUser(): User|Admin
    {
    }
}",
            None,
        ),
        (
            "a method with no return type is unresolved",
            "<?php
class OrderService
{
    public function boot()
    {
        $local = $this->getUser();
    }

    private function getUser()
    {
    }
}",
            None,
        ),
        (
            "a call on another object is unresolved",
            "<?php
class OrderService
{
    public function boot($other)
    {
        $local = $other->getUser();
    }

    private function getUser(): User
    {
    }
}",
            None,
        ),
    ];

    for (name, source, expected) in cases {
        with_class_and_assign(source, |scopes, assign| {
            let resolved = scopes.resolve_type(assign_expr(assign), assign.position.as_ref());
            assert_eq!(expected.map(str::to_string), resolved, "{name}");
        });
    }
}

fn list<'a, const N: usize>(
    arena: &'a Arena,
    nodes: [Node<'a>; N],
) -> Option<ast::Vec<'a, Node<'a>>> {
    Some(ast::Vec::from_iter_in(nodes, arena))
}

fn identifier<'a>(arena: &'a Arena, value: &'static str) -> Option<Node<'a>> {
    Some(
        Identifier {
            value: Some(value.as_bytes()),
            ..Default::default()
        }
        .node(arena),
    )
}

fn variable<'a>(arena: &'a Arena, value: &'static str) -> Node<'a> {
    ExprVariable {
        name: identifier(arena, value),
        ..Default::default()
    }
    .node(arena)
}

/// A hand-built `function boot(int $x) { $y = $x + 1.5; }`: `$y` traces
/// through the assignment and the typed parameter to float.
#[test]
fn resolve_value_hand_built_arithmetic() {
    let arena = Arena::new();
    let class: Node<'_> = StmtClass {
        name: identifier(&arena, "Service"),
        stmts: list(
            &arena,
            [StmtClassMethod {
                position: Some(Position::new(1, 5, 0, 100)),
                name: identifier(&arena, "boot"),
                params: list(
                    &arena,
                    [Parameter {
                        r#type: identifier(&arena, "int"),
                        var: Some(variable(&arena, "$x")),
                        ..Default::default()
                    }
                    .node(&arena)],
                ),
                stmt: Some(
                    StmtStmtList {
                        stmts: list(
                            &arena,
                            [StmtExpression {
                                expr: Some(
                                    ExprAssign {
                                        position: Some(Position::new(2, 2, 10, 20)),
                                        var: Some(variable(&arena, "$y")),
                                        expr: Some(
                                            ExprBinaryPlus {
                                                left: Some(variable(&arena, "$x")),
                                                right: Some(
                                                    ScalarDnumber {
                                                        value: Some(b"1.5"),
                                                        ..Default::default()
                                                    }
                                                    .node(&arena),
                                                ),
                                                ..Default::default()
                                            }
                                            .node(&arena),
                                        ),
                                        ..Default::default()
                                    }
                                    .node(&arena),
                                ),
                                ..Default::default()
                            }
                            .node(&arena)],
                        ),
                        ..Default::default()
                    }
                    .node(&arena),
                ),
                ..Default::default()
            }
            .node(&arena)],
        ),
        ..Default::default()
    }
    .node(&arena);

    let scopes = typescope::collect(&class);
    let inside = Position::new(3, 3, 30, 32);
    let outside = Position::new(9, 9, 200, 202);

    assert_eq!(
        Some("float".to_string()),
        scopes.resolve_value(&variable(&arena, "$y"), Some(&inside))
    );
    assert_eq!(
        Some("int".to_string()),
        scopes.resolve_value(&variable(&arena, "$x"), Some(&inside))
    );
    assert_eq!(
        None,
        scopes.resolve_class(&variable(&arena, "$y"), Some(&inside))
    );
    assert_eq!(
        None,
        scopes.resolve_value(&variable(&arena, "$y"), Some(&outside))
    );
    assert!(typescope::is_builtin_type("float"));
}
