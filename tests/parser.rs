use php_parser::version::Version;
use php_parser::{Config, parse};

/// A closing brace with nothing open is a syntax error, not a lexer panic.
#[test]
#[ignore = "needs parser"]
fn parse_unmatched_closing_brace() {
    for grammar in ["8.4", "7.4", "5.6"] {
        for source in ["<?php }", "<?php } }", "<?php { } }"] {
            let version = Version::parse(grammar).expect("valid version string");
            let result = parse(
                source.as_bytes(),
                Config {
                    version: Some(version),
                },
            )
            .expect("supported version");
            assert!(
                !result.errors.is_empty(),
                "{grammar} {source:?}: expected a syntax error"
            );
        }
    }
}
