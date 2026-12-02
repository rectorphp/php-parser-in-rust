use std::borrow::Cow;

use php_parser::ast::*;
use php_parser::version::Version;
use php_parser::visitor::classresolver::{Registry, resolve_names};
use php_parser::{Config, parse};

fn parse_root(source: &str, version: Version) -> Node<'_> {
    let result = parse(
        source.as_bytes(),
        Config {
            version: Some(version),
        },
    )
    .expect("supported version");
    result.root.expect("root node")
}

/// Collect `source` parsed as PHP 7.2 and run `check` on the registry.
fn with_registry(source: &str, check: impl FnOnce(&Registry<'_, '_>)) {
    with_registry_version(source, Version::new(7, 2), check);
}

fn with_registry_version(source: &str, version: Version, check: impl FnOnce(&Registry<'_, '_>)) {
    let mut root = parse_root(source, version);
    let mut registry = Registry::new();
    registry.collect(&mut root);
    check(&registry);
}

fn identifier(value: &'static str) -> Option<Node<'static>> {
    Some(
        Identifier {
            value: Some(Cow::Borrowed(value.as_bytes())),
            ..Default::default()
        }
        .into(),
    )
}

fn method(name: &'static str, params: &[&'static str]) -> Node<'static> {
    let params = params
        .iter()
        .map(|param| {
            Parameter {
                var: Some(
                    ExprVariable {
                        name: identifier(param),
                        ..Default::default()
                    }
                    .into(),
                ),
                ..Default::default()
            }
            .into()
        })
        .collect();
    StmtClassMethod {
        name: identifier(name),
        params: Some(params),
        ..Default::default()
    }
    .into()
}

/// A hand-built tree: `class Base { function sum($a, $b) {} } class Child extends Base {}`.
#[test]
fn registry_hand_built_inherited_method() {
    let mut root: Node<'static> = Root {
        stmts: Some(vec![
            StmtClass {
                name: identifier("Base"),
                stmts: Some(vec![method("sum", &["$a", "$b"])]),
                ..Default::default()
            }
            .into(),
            StmtClass {
                name: identifier("Child"),
                extends: Some(
                    Name {
                        parts: Some(vec![
                            NamePart {
                                value: Some(Cow::Borrowed(b"Base")),
                                ..Default::default()
                            }
                            .into(),
                        ]),
                        ..Default::default()
                    }
                    .into(),
                ),
                ..Default::default()
            }
            .into(),
        ]),
        ..Default::default()
    }
    .into();

    let mut registry = Registry::new();
    registry.collect(&mut root);

    assert_eq!(
        Some(2),
        registry.lookup_method_parameter_count("Child", "sum")
    );
    assert_eq!(
        Some(&["$a".to_string(), "$b".to_string()][..]),
        registry.lookup_method_parameter_names("Base", "sum")
    );
    assert_eq!(
        (true, true),
        registry.inherits_visible_method("Base", "sum")
    );
    assert_eq!(
        (false, true),
        registry.descendant_declares_method("Base", "sum")
    );
    assert_eq!(
        Some(0),
        registry
            .descendant_overrides("Base", "sum")
            .map(|overrides| overrides.len())
    );
    assert!(registry.extended_class_names().contains("Base"));
    assert!(registry.is_subtype_of("Child", "Base"));
}

#[test]
#[ignore = "needs parser"]
fn registry_own_method() {
    with_registry(
        "<?php
class Calculator
{
    private function sum($first, $second) {}
}",
        |registry| {
            assert_eq!(
                Some(2),
                registry.lookup_method_parameter_count("Calculator", "sum")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherited_method() {
    with_registry(
        "<?php
class Base
{
    protected function change($reservation) {}
}

class Child extends Base {}",
        |registry| {
            assert_eq!(
                Some(1),
                registry.lookup_method_parameter_count("Child", "change")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_ambiguous_name() {
    with_registry(
        "<?php
class Ledger
{
    private function record($entity, $data) {}
}

class Ledger
{
    private function record($row) {}
}",
        |registry| {
            assert_eq!(
                None,
                registry.lookup_method_parameter_count("Ledger", "record")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_unknown_method() {
    with_registry(
        "<?php
class Calculator
{
    private function sum($first) {}
}",
        |registry| {
            assert_eq!(
                None,
                registry.lookup_method_parameter_count("Calculator", "missing")
            );
            assert_eq!(
                None,
                registry.lookup_method_parameter_count("Unknown", "sum")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_namespaced_inheritance() {
    let mut base_root = parse_root(
        "<?php
namespace App\\Base;

class Controller
{
    protected function handle($request) {}
}",
        Version::new(7, 2),
    );
    let mut child_root = parse_root(
        "<?php
namespace App\\Web;

use App\\Base\\Controller;

class RoomController extends Controller {}",
        Version::new(7, 2),
    );

    let mut registry = Registry::new();
    registry.collect(&mut base_root);
    registry.collect(&mut child_root);

    assert_eq!(
        Some(1),
        registry.lookup_method_parameter_count("App\\Web\\RoomController", "handle")
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_method_protected() {
    with_registry(
        "<?php
class Base
{
    protected function run() {}
}

class Child extends Base {}",
        |registry| {
            assert_eq!(
                (true, true),
                registry.inherits_visible_method("Child", "run")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_method_private_imposes_no_constraint() {
    with_registry(
        "<?php
class Base
{
    private function run() {}
}

class Child extends Base {}",
        |registry| {
            assert_eq!(
                (false, true),
                registry.inherits_visible_method("Child", "run")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_method_unknown_ancestor() {
    with_registry(
        "<?php
class Child extends \\Vendor\\Base {}",
        |registry| {
            let (_, resolvable) = registry.inherits_visible_method("Vendor\\Base", "run");
            assert!(
                !resolvable,
                "expected an unknown ancestor to be unresolvable"
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_property_protected() {
    with_registry(
        "<?php
class Base
{
    protected $value;
}

class Child extends Base {}",
        |registry| {
            assert_eq!(
                (true, true),
                registry.inherits_visible_property("Child", "value")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_property_private_imposes_no_constraint() {
    with_registry(
        "<?php
class Base
{
    private $value;
}

class Child extends Base {}",
        |registry| {
            assert_eq!(
                (false, true),
                registry.inherits_visible_property("Child", "value")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_property_unknown_ancestor() {
    with_registry(
        "<?php
class Child extends \\Vendor\\Base {}",
        |registry| {
            let (_, resolvable) = registry.inherits_visible_property("Vendor\\Base", "value");
            assert!(
                !resolvable,
                "expected an unknown ancestor to be unresolvable"
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_inherits_visible_property_promoted() {
    with_registry_version(
        "<?php
class Base
{
    public function __construct(protected string $value) {}
}

class Child extends Base {}",
        Version::new(8, 0),
        |registry| {
            assert_eq!(
                (true, true),
                registry.inherits_visible_property("Child", "value")
            );
        },
    );
}

const BASE_WITH_CHILD_OVERRIDE: &str = "<?php
class Base
{
    protected function setFilters($name) {}
}

class Child extends Base
{
    protected function setFilters($name) {}
}";

const BASE_WITH_UNRELATED_CHILD: &str = "<?php
class Base
{
    protected function setFilters($name) {}
}

class Child extends Base
{
    protected function other($name) {}
}";

const BASE_ONLY: &str = "<?php
class Base
{
    protected function setFilters($name) {}
}";

const BASE_WITH_ANONYMOUS_CHILD: &str = "<?php
class Base
{
    protected function setFilters($name) {}
}

$extension = new class extends Base {};";

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_direct_child() {
    with_registry(BASE_WITH_CHILD_OVERRIDE, |registry| {
        assert_eq!(
            (true, true),
            registry.descendant_declares_method("Base", "setFilters")
        );
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_grandchild() {
    with_registry(
        "<?php
class Base
{
    protected function setFilters($name) {}
}

class Middle extends Base {}

class Leaf extends Middle
{
    protected function setFilters($name) {}
}",
        |registry| {
            assert_eq!(
                (true, true),
                registry.descendant_declares_method("Base", "setFilters")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_unrelated_name() {
    with_registry(BASE_WITH_UNRELATED_CHILD, |registry| {
        assert_eq!(
            (false, true),
            registry.descendant_declares_method("Base", "setFilters")
        );
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_unknown_class() {
    with_registry(BASE_ONLY, |registry| {
        assert_eq!(
            (false, false),
            registry.descendant_declares_method("Missing", "setFilters")
        );
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_anonymous_child() {
    with_registry(BASE_WITH_ANONYMOUS_CHILD, |registry| {
        assert_eq!(
            (false, false),
            registry.descendant_declares_method("Base", "setFilters")
        );
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_cyclic_extends() {
    with_registry(
        "<?php
class First extends Second {}

class Second extends First {}",
        |registry| {
            assert_eq!(
                (false, true),
                registry.descendant_declares_method("First", "setFilters")
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_overrides_direct_child() {
    with_registry(BASE_WITH_CHILD_OVERRIDE, |registry| {
        let overrides = registry.descendant_overrides("Base", "setFilters");
        assert_eq!(Some(1), overrides.map(|overrides| overrides.len()));
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_overrides_unrelated_name() {
    with_registry(BASE_WITH_UNRELATED_CHILD, |registry| {
        let overrides = registry.descendant_overrides("Base", "setFilters");
        assert_eq!(Some(0), overrides.map(|overrides| overrides.len()));
    });
}

/// A variadic override is unrecorded in the parameter map, so
/// descendant_declares_method misses it; descendant_overrides keeps the node.
#[test]
#[ignore = "needs parser"]
fn registry_descendant_overrides_variadic() {
    with_registry(
        "<?php
class Base
{
    protected function setFilters($name) {}
}

class Child extends Base
{
    protected function setFilters(...$names) {}
}",
        |registry| {
            let overrides = registry.descendant_overrides("Base", "setFilters");
            assert_eq!(Some(1), overrides.map(|overrides| overrides.len()));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_overrides_unknown_class() {
    with_registry(BASE_ONLY, |registry| {
        assert!(
            registry
                .descendant_overrides("Missing", "setFilters")
                .is_none()
        );
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_overrides_anonymous_child() {
    with_registry(BASE_WITH_ANONYMOUS_CHILD, |registry| {
        assert!(
            registry
                .descendant_overrides("Base", "setFilters")
                .is_none()
        );
    });
}

#[test]
#[ignore = "needs parser"]
fn registry_is_subtype_of() {
    with_registry(
        "<?php
namespace App;

use Symfony\\Component\\Console\\Command\\Command;
use Symfony\\Contracts\\EventDispatcher\\EventSubscriberInterface;

abstract class BaseCommand extends Command {}

class ImportCommand extends BaseCommand {}

interface AuditableInterface extends LoggableInterface {}

class Lead implements AuditableInterface {}

class Listener implements EventSubscriberInterface {}

class Plain {}",
        |registry| {
            let cases = [
                (
                    "App\\ImportCommand",
                    "Symfony\\Component\\Console\\Command\\Command",
                    true,
                ),
                (
                    "App\\BaseCommand",
                    "Symfony\\Component\\Console\\Command\\Command",
                    true,
                ),
                ("App\\ImportCommand", "App\\BaseCommand", true),
                ("App\\ImportCommand", "App\\ImportCommand", true),
                (
                    "App\\Plain",
                    "Symfony\\Component\\Console\\Command\\Command",
                    false,
                ),
                (
                    "App\\Listener",
                    "Symfony\\Contracts\\EventDispatcher\\EventSubscriberInterface",
                    true,
                ),
                ("App\\Lead", "App\\AuditableInterface", true),
                ("App\\Lead", "App\\LoggableInterface", true),
                ("App\\Lead", "App\\ImportCommand", false),
                ("App\\Unknown", "App\\BaseCommand", false),
                ("", "App\\BaseCommand", false),
            ];
            for (class_fqn, ancestor_fqn, expected) in cases {
                assert_eq!(
                    expected,
                    registry.is_subtype_of(class_fqn, ancestor_fqn),
                    "is_subtype_of({class_fqn:?}, {ancestor_fqn:?})"
                );
            }
        },
    );
}

/// A name declared twice cannot be climbed through.
#[test]
#[ignore = "needs parser"]
fn registry_is_subtype_of_stops_at_ambiguous_name() {
    with_registry(
        "<?php
class Base extends \\Vendor\\Root {}
class Base extends \\Vendor\\Root {}
class Child extends Base {}",
        |registry| {
            assert!(!registry.is_subtype_of("Child", "Vendor\\Root"));
            assert!(registry.is_subtype_of("Child", "Base"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_interface_is_no_extended_class() {
    with_registry(
        "<?php
interface ChildInterface extends ParentInterface {}
class Service implements ChildInterface {}",
        |registry| {
            assert!(!registry.extended_class_names().contains("ParentInterface"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_uses_trait_declaring_property() {
    with_registry(
        "<?php
trait HasCache
{
    private array $cache = [];
}
class Service
{
    use HasCache;
}",
        |registry| {
            assert!(registry.uses_trait_declaring_property("Service"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_uses_trait_declaring_property_nested() {
    with_registry(
        "<?php
trait HasCache
{
    private array $cache = [];
}
trait Cacheable
{
    use HasCache;
}
class Service
{
    use Cacheable;
}",
        |registry| {
            assert!(registry.uses_trait_declaring_property("Service"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_uses_trait_declaring_property_no_property() {
    with_registry(
        "<?php
trait Greets
{
    public function greet(): string { return 'hi'; }
}
class Service
{
    use Greets;
}",
        |registry| {
            assert!(!registry.uses_trait_declaring_property("Service"));
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_has_unresolved_trait_reference() {
    with_registry(
        "<?php
class Service
{
    use HasCache;
}",
        |registry| {
            assert!(registry.has_unresolved_trait_reference());
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_has_unresolved_trait_reference_resolved() {
    with_registry(
        "<?php
trait HasCache
{
    private array $cache = [];
}
class Service
{
    use HasCache;
}",
        |registry| {
            assert!(!registry.has_unresolved_trait_reference());
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_collect_traits_resolves_reference() {
    let mut class_root = parse_root(
        "<?php
class Service
{
    use HasCache;
}",
        Version::new(8, 2),
    );
    let mut trait_root = parse_root(
        "<?php
trait HasCache
{
    private array $cache = [];
}",
        Version::new(8, 2),
    );

    let mut registry = Registry::new();
    registry.collect(&mut class_root);
    assert!(registry.has_unresolved_trait_reference());

    resolve_names(&mut trait_root);
    registry.collect_traits_with_resolved_names(&trait_root);

    assert!(!registry.has_unresolved_trait_reference());
    assert!(registry.uses_trait_declaring_property("Service"));
}

#[test]
#[ignore = "needs parser"]
fn registry_collect_traits_skips_classes() {
    let mut root = parse_root(
        "<?php
trait HasCache
{
    private array $cache = [];
}
class VendorClass
{
    public function handle($request) {}
}",
        Version::new(8, 2),
    );

    resolve_names(&mut root);
    let mut registry = Registry::new();
    registry.collect_traits_with_resolved_names(&root);

    assert_eq!(
        None,
        registry.lookup_method_parameter_names("VendorClass", "handle")
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_method_reading_func_get_args() {
    with_registry(
        "<?php
class Logger
{
    private function log($message) { return implode(',', func_get_args()); }
    private function count($message) { return \\func_num_args(); }
    private function second($message) { return FUNC_GET_ARG(1); }
    private function nested($message) { return function () { return func_get_args(); }; }
    private function plain($message) { return $message; }
}

class ChildLogger extends Logger {}",
        |registry| {
            for method_name in ["log", "count", "second", "nested"] {
                assert_eq!(
                    None,
                    registry.lookup_method_parameter_names("Logger", method_name),
                    "expected {method_name}() reading its arguments to be unresolvable"
                );
            }
            assert_eq!(
                None,
                registry.lookup_method_parameter_names("ChildLogger", "log")
            );
            assert_eq!(
                Some(1),
                registry
                    .lookup_method_parameter_names("Logger", "plain")
                    .map(<[String]>::len)
            );
        },
    );
}

#[test]
#[ignore = "needs parser"]
fn registry_descendant_declares_method_reading_func_get_args() {
    with_registry(
        "<?php
class Base
{
    protected function log($message) {}
}

class Child extends Base
{
    protected function log($message) { return func_get_args(); }
}",
        |registry| {
            assert_eq!(
                (true, true),
                registry.descendant_declares_method("Base", "log")
            );
        },
    );
}
