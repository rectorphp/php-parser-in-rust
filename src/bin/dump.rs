//! Dump files with the Rust parser in the same layout as `tools/go-oracle`:
//!
//!     dump <version> <out-dir> <file>...

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use php_parser::visitor::dumper::Dumper;
use php_parser::{Config, meta, version::Version};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!("usage: dump <version> <out-dir> <file>...");
        std::process::exit(2);
    }
    let version = Version::parse(&args[1]).unwrap_or_else(|error| {
        eprintln!("{error}");
        std::process::exit(2);
    });
    let out_dir = Path::new(&args[2]);
    let files = &args[3..];

    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(path) = files.get(index) else { break };
                    dump_file(path, out_dir, version, &args[1]);
                }
            });
        }
    });
}

fn dump_file(path: &str, out_dir: &Path, version: Version, version_string: &str) {
    let source = match std::fs::read(path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("{path}: {error}");
            return;
        }
    };
    let arena = php_parser::Arena::new();
    let result = php_parser::parse(
        &arena,
        &source,
        Config {
            version: Some(version),
        },
    )
    .expect("supported version");
    let dump = match &result.root {
        Some(root) => Dumper::new().with_tokens().with_positions().dump(root),
        None => "<nil>\n".to_string(),
    };
    // keep absolute inputs under out_dir, like Go's filepath.Join
    let target = out_dir.join(path.trim_start_matches('/'));
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(format!("{}.dump", target.display()), dump).unwrap();
    std::fs::write(
        format!("{}.meta", target.display()),
        meta::render(version_string, &result.errors),
    )
    .unwrap();
}
