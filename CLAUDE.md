# php-parser-in-rust

- When a change moves the performance numbers, update the benchmark table in `README.md` in the same PR. Take the numbers from the **Summary** of the Benchmark workflow run on that PR, not from a local run.
- The dump must stay byte-identical to the Go parser. Check with `tools/diff-corpus.sh <version> <dir>` and `cargo test`.
