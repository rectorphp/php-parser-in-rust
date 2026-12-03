//! Parse every fixture and compare the dump and errors with the output of the
//! Go parser, recorded from its test suite by `tools/go-oracle`.

use std::path::Path;

use php_parser::visitor::dumper::Dumper;
use php_parser::{Config, meta, version::Version};

fn run(kind: &str) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(kind);
    let mut sources: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "php"))
        .collect();
    sources.sort();

    let mut failures = Vec::new();
    for source_path in &sources {
        let source = std::fs::read(source_path).unwrap();
        let expected_dump = std::fs::read_to_string(source_path.with_extension("dump")).unwrap();
        let expected_meta = std::fs::read_to_string(source_path.with_extension("meta")).unwrap();
        let version_string = expected_meta
            .lines()
            .next()
            .unwrap()
            .trim_start_matches("version: ");
        let version = if version_string == "nil" {
            None
        } else {
            Some(Version::parse(version_string).unwrap())
        };

        let outcome = std::panic::catch_unwind(|| {
            let arena = php_parser::Arena::new();
            let result = php_parser::parse(&arena, &source, Config { version }).unwrap();
            let dump = match &result.root {
                Some(root) => Dumper::new().with_tokens().with_positions().dump(root),
                None => "<nil>\n".to_string(),
            };
            (dump, meta::render(version_string, &result.errors))
        });
        let name = source_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        match outcome {
            Err(_) => failures.push(format!("{name}: panicked")),
            Ok((dump, meta)) => {
                if dump != expected_dump {
                    failures.push(format!(
                        "{name}: dump differs {}",
                        first_difference(&expected_dump, &dump)
                    ));
                } else if meta != expected_meta {
                    failures.push(format!(
                        "{name}: errors differ\n--- expected\n{expected_meta}--- actual\n{meta}"
                    ));
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} of {} {kind} fixtures fail:\n{}",
        failures.len(),
        sources.len(),
        failures.join("\n")
    );
}

fn first_difference(expected: &str, actual: &str) -> String {
    for (index, (left, right)) in expected.lines().zip(actual.lines()).enumerate() {
        if left != right {
            return format!(
                "at line {}: expected `{}`, got `{}`",
                index + 1,
                left.trim(),
                right.trim()
            );
        }
    }
    format!(
        "in length: expected {} lines, got {}",
        expected.lines().count(),
        actual.lines().count()
    )
}

#[test]
fn php5_fixtures() {
    run("php5");
}

#[test]
fn php7_fixtures() {
    run("php7");
}

#[test]
fn php8_fixtures() {
    run("php8");
}
