//! Corpus benchmark: parse every .php file under the given path across all
//! cores and report the wall-clock time, like the Go benchmark.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use php_parser::{Config, version::Version};

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let config = Config {
        version: Some(Version::new(8, 3)),
    };

    let mut files = Vec::new();
    collect_php_files(Path::new(&root), &mut files);

    let start = Instant::now();
    let parsed = parse_all(&files, config);
    let elapsed = start.elapsed();

    println!("parsed {parsed} files in {} ms", elapsed.as_millis());
}

fn parse_all(files: &[PathBuf], config: Config) -> usize {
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
                    // broken fixtures return errors; the parse work is what we time
                    let arena = php_parser::Arena::new();
                    let result = php_parser::parse(&arena, &content, config);
                    std::hint::black_box(&result);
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
