# php-parser-in-rust

A PHP parser written in Rust, a port of [rectorphp/php-parser-in-go](https://github.com/rectorphp/php-parser-in-go). It lexes and parses PHP 5, 7 and 8 source into the same AST as the Go parser, so both can be compared on speed.

## Benchmark

Parsing the full Laravel framework (`src/` + Composer `vendor/`, 18157 files) as PHP 8.3 on 4 cores, average wall-clock over 5 runs, in CI:

| Parser | Avg (5 runs) | Peak mem |
|:-------|-------------:|---------:|
| Rust | 820 ms | 176 MB |
| Go | 1776 ms | 4428 MB |

The Go benchmark runs with the GC disabled, which explains most of its memory. CI reruns this on every push and every 12 hours, see the **Summary** of the Benchmark workflow.

```bash
cargo build --release --bin benchmark
./target/release/benchmark ./laravel
# parsed 18157 files in 820 ms
```

## Usage

```rust
use php_parser::{parse, Config, version::Version};
use php_parser::visitor::dumper::Dumper;

let source = b"<?php echo 'hi';";
let result = parse(source, Config { version: Some(Version::new(8, 3)) }).unwrap();

for error in &result.errors {
    eprintln!("{error}");
}

if let Some(root) = &result.root {
    print!("{}", Dumper::new().dump(root));
}
```

## Modules

- `parse(source, Config)` - entry point, picks the PHP 5, 7 or 8 grammar by version.
- `ast` - AST nodes, one struct per Go node, wrapped in the `Node` enum.
- `visitor` - `Visitor` trait, traverser, printer, dumper, formatter, namespace and class resolvers, doc comments.
- `typescope` - static type of value expressions inside a class.
- `token`, `position`, `version`, `errors`.

## Same output as Go

The dumper prints trees byte-identical to the Go dumper, so both parsers can be diffed:

- `tests/fixtures` - every source the Go test suite parses, with the Go dump and errors; `cargo test` compares them.
- `tools/diff-corpus.sh <version> <dir>` - dumps a whole corpus with the Go oracle (`tools/go-oracle`) and the Rust parser and diffs them. CI runs it on Laravel at PHP 8.4 and 7.4.

Valid files go through hand-written recursive descent parsers. A file with a syntax error is parsed again by a port of the Go grammar tables, so error messages and recovered trees match Go too.

## Credits

Port of [rectorphp/php-parser-in-go](https://github.com/rectorphp/php-parser-in-go), which is based on [z7zmey/php-parser](https://github.com/z7zmey/php-parser).
