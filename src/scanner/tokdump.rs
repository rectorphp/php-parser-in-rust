//! Token stream dump for differential checks against the Go lexers.
//!
//! `TOKDUMP_KIND=php8|legacy TOKDUMP_VERSION=8.4 TOKDUMP_LIST=files.txt TOKDUMP_OUT=out.txt \
//!  cargo test --release --lib tokdump -- --ignored`

use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::ast::Arena;
use crate::token::Token;
use crate::version::Version;

fn quote(out: &mut String, bytes: &[u8]) {
    out.push('"');
    for &c in bytes {
        match c {
            b'\\' | b'"' => {
                out.push('\\');
                out.push(c as char);
            }
            0x20..=0x7e => out.push(c as char),
            _ => {
                let _ = write!(out, "\\x{c:02x}");
            }
        }
    }
    out.push('"');
}

fn dump_token(out: &mut String, token: &Token<'_>, indent: usize) {
    out.push_str(&" ".repeat(indent));
    let name = if token.id.0 == 0 {
        "ID(0)".into()
    } else {
        token.id.name()
    };
    out.push_str(&name);
    out.push(' ');
    quote(out, token.bytes());
    match token.position {
        Some(p) => {
            let _ = writeln!(
                out,
                " [{} {} {} {}]",
                p.start_line, p.end_line, p.start_pos, p.end_pos
            );
        }
        None => out.push_str(" [nil]\n"),
    }
    for child in token.free_floating.into_iter().flatten() {
        dump_token(out, child, indent + 2);
    }
}

/// Dumps one file in the format of the Go `cmd/tokdump` tool.
pub(crate) fn dump_file(out: &mut String, path: &str, data: &[u8], kind: &str, version: &str) {
    let _ = writeln!(out, "== {kind} {version} {path}");
    let parsed = Version::parse(version).expect("version");
    let limit = 2 * data.len() + 100;
    let arena = Arena::new();
    let mut body = String::new();
    macro_rules! run {
        ($lexer:expr) => {{
            let mut lexer = $lexer;
            let result = catch_unwind(AssertUnwindSafe(|| {
                for _ in 0..=limit {
                    let token = lexer.lex();
                    dump_token(&mut body, &token, 0);
                    if token.id.0 == 0 {
                        return;
                    }
                }
                body.push_str("LOOP\n");
            }));
            (result, std::mem::take(&mut lexer.errors))
        }};
    }
    let (result, errors) = if kind == "php8" {
        run!(crate::php8::lexer::Lexer::new(&arena, data, parsed))
    } else {
        run!(super::Lexer::new(&arena, data, parsed))
    };
    out.push_str(&body);
    if result.is_err() {
        out.push_str("PANIC\n");
    }
    for error in &errors {
        out.push_str("ERR ");
        quote(out, error.msg.as_bytes());
        let p = error.pos.expect("lexer errors have a position");
        let _ = writeln!(
            out,
            " [{} {} {} {}]",
            p.start_line, p.end_line, p.start_pos, p.end_pos
        );
    }
}

#[test]
#[ignore]
fn tokdump() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("{name} is not set"));
    let (kind, version) = (var("TOKDUMP_KIND"), var("TOKDUMP_VERSION"));
    let list = std::fs::read_to_string(var("TOKDUMP_LIST")).expect("file list");
    // cases the Go lexer never finishes, listed to avoid leaking spinning threads
    let hangs = std::env::var("TOKDUMP_HANGS")
        .map(|file| std::fs::read_to_string(file).expect("hang list"))
        .unwrap_or_default();
    let hangs: std::collections::HashSet<&str> = hangs.lines().collect();
    std::panic::set_hook(Box::new(|_| {}));
    let mut out = String::new();
    for file in list.lines() {
        let raw = std::fs::read(file).expect("source file");
        let mut cases = Vec::new();
        if file.ends_with(".pack") {
            let mut rest = &raw[..];
            while !rest.is_empty() {
                let nl = rest.iter().position(|&c| c == b'\n').expect("pack length");
                let len: usize = std::str::from_utf8(&rest[..nl]).unwrap().parse().unwrap();
                cases.push((
                    format!("{file}#{}", cases.len()),
                    rest[nl + 1..nl + 1 + len].to_vec(),
                ));
                rest = &rest[nl + 1 + len..];
            }
        } else {
            cases.push((file.to_string(), raw));
        }
        for (path, data) in cases {
            if hangs.contains(path.as_str()) {
                let _ = writeln!(out, "== {kind} {version} {path}\nHANG");
                continue;
            }
            let (sender, receiver) = std::sync::mpsc::channel();
            let (path_owned, kind_owned, version_owned) =
                (path.clone(), kind.clone(), version.clone());
            // a hung lexer thread is leaked, as the Go tool leaks its goroutine
            std::thread::spawn(move || {
                let mut dump = String::new();
                dump_file(&mut dump, &path_owned, &data, &kind_owned, &version_owned);
                let _ = sender.send(dump);
            });
            match receiver.recv_timeout(std::time::Duration::from_secs(3)) {
                Ok(dump) => out.push_str(&dump),
                Err(_) => {
                    let _ = writeln!(out, "== {kind} {version} {path}\nHANG");
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    std::fs::write(var("TOKDUMP_OUT"), out).expect("output");
}

#[test]
#[ignore]
fn tokbench() {
    let list = std::fs::read_to_string(std::env::var("TOKDUMP_LIST").unwrap()).unwrap();
    let files: Vec<Vec<u8>> = list
        .lines()
        .map(|path| std::fs::read(path).unwrap())
        .collect();
    let version = Version::new(8, 4);
    for php8 in [true, false] {
        let mut best = std::time::Duration::MAX;
        let mut count = 0;
        for _ in 0..5 {
            let start = std::time::Instant::now();
            count = 0;
            for data in &files {
                let arena = Arena::new();
                macro_rules! run {
                    ($lexer:expr) => {{
                        let mut lexer = $lexer;
                        loop {
                            count += 1;
                            if lexer.lex().id.0 == 0 {
                                break;
                            }
                        }
                    }};
                }
                if php8 {
                    run!(crate::php8::lexer::Lexer::new(&arena, data, version))
                } else {
                    run!(super::Lexer::new(&arena, data, version))
                }
            }
            best = best.min(start.elapsed());
        }
        println!("php8={php8}: {count} tokens, best of 5: {best:?}");
    }
}
