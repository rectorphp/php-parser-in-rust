//! Corpus benchmark for mago-syntax: parse every .php file under the given path
//! across all cores and report the wall-clock time, the same way as the
//! php-parser-in-rust and php-parser-in-go benchmarks.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use mago_allocator::LocalArena;
use mago_database::file::FileId;
use mago_syntax::parser::parse_file_content;

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());

    let mut files = Vec::new();
    collect_php_files(Path::new(&root), &mut files);

    let start = Instant::now();
    let parsed = parse_all(&files);
    let elapsed = start.elapsed();

    println!("parsed {parsed} files in {} ms", elapsed.as_millis());
}

fn parse_all(files: &[PathBuf]) -> usize {
    let next = AtomicUsize::new(0);
    let parsed = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());

    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = files.get(index) else { break };
                    let Ok(content) = std::fs::read(path) else {
                        continue;
                    };
                    // a fresh arena per file, like a fresh tree per file in the other benchmarks
                    let arena = LocalArena::new();
                    let program = parse_file_content(&arena, FileId::zero(), &content);
                    std::hint::black_box(program);
                    parsed.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });

    parsed.into_inner()
}

fn collect_php_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if file_type.is_dir() {
            collect_php_files(&path, files);
        } else if file_type.is_file() && path.extension().is_some_and(|ext| ext == "php") {
            files.push(path);
        }
    }
}
