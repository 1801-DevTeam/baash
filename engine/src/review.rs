// SPDX-License-Identifier: GPL-3.0-or-later
//! On-demand diagnostics. Only complete, supported literal forms get fixes.
use crate::{explain, history, settings::Settings, worker, Emit};
use std::ffi::c_char;
use std::path::Path;

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Review {
    start: i32,
    end: i32,
    reason: String,
    replacement: Option<String>,
}
fn message(reason: &str) -> Review {
    Review {
        reason: reason.into(),
        ..Default::default()
    }
}

fn typo(a: &str, b: &str) -> bool {
    let (a, b) = if a.len() >= b.len() {
        (a.as_bytes(), b.as_bytes())
    } else {
        (b.as_bytes(), a.as_bytes())
    };
    if a.len() - b.len() > 1 || a.len() < 4 {
        return false;
    }
    let n = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    if a.len() != b.len() {
        return a[n + 1..] == b[n..];
    }
    n < a.len()
        && (a[n + 1..] == b[n + 1..]
            || (n + 1 < a.len()
                && a[n] == b[n + 1]
                && a[n + 1] == b[n]
                && a[n + 2..] == b[n + 2..]))
}

fn simple(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_.-".contains(&b))
}

fn review(cfg: &Settings, line: &str) -> Review {
    if !history::clean(line) {
        return message("Review a single line of plain text.");
    }
    if !history::allowed(cfg, line.trim_start()) {
        return message("Possibly sensitive or excluded input. Bash history may keep it.");
    }
    let unknown = || message("No check for this form. Review manually.");
    let Some((head, arg)) = line.rsplit_once(' ') else {
        return unknown();
    };
    if arg.is_empty() {
        return unknown();
    }
    let mut report = Review {
        start: (head.len() + 1) as i32,
        end: line.len() as i32,
        ..Default::default()
    };
    let options: &[&str] = match head {
        "git diff" => &["--stat", "--staged", "--cached"],
        "git log" => &["--oneline"],
        "php artisan test" => &["--filter", "--parallel", "--stop-on-failure", "--testsuite"],
        "cargo test" => &["--lib"],
        _ => &[],
    };
    if !options.is_empty() && arg.starts_with("--") && simple(arg) {
        if options.contains(&arg) {
            return message(explain::flag(line, line.len()));
        }
        // Known transpositions only. An unknown option may be valid in a newer version.
        let fixed = match (head, arg) {
            ("git diff", "--stgaed" | "--satged") => "--staged",
            ("git diff", "--satt") => "--stat",
            ("git log", "--onleine" | "--onlelin" | "--onelinee") => "--oneline",
            ("php artisan test", "--fitler") => "--filter",
            ("cargo test", "--ilb") => "--lib",
            _ => return unknown(),
        };
        let replacement = format!("{head} {fixed}");
        report.reason = format!(
            "Possible typo. {}",
            explain::flag(&replacement, replacement.len())
        );
        report.replacement = Some(replacement);
        return report;
    }
    // A readable, completely enumerated local parent is positive evidence.
    // Unknown, dynamic and inaccessible paths never get a missing-file label.
    if !matches!(head, "cat" | "less" | "head" | "tail" | "wc" | "ls")
        || arg.starts_with('-')
        || !simple(arg)
        || arg == "."
        || arg == ".."
        || arg.len() > 255
    {
        return unknown();
    }
    if Path::new(arg).symlink_metadata().is_ok() {
        return message("Literal path exists. Check the intended target.");
    }
    let Ok(entries) = std::fs::read_dir(".") else {
        return unknown();
    };
    let mut matches = vec![];
    for (i, entry) in entries.enumerate() {
        if i >= 512 {
            return unknown();
        }
        let Ok(item) = entry else { return unknown() };
        let Ok(name) = item.file_name().into_string() else {
            continue;
        };
        if name == arg {
            return unknown();
        }
        if !name.starts_with(['-', '.']) && simple(&name) && typo(&name, arg) {
            matches.push(name)
        }
    }
    if !Path::new(arg)
        .symlink_metadata()
        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
    {
        return unknown();
    }
    report.reason = "Missing literal path in this directory".into();
    if matches.len() == 1 {
        let candidate = format!("{head} {}", matches[0]);
        if history::allowed(cfg, &candidate) {
            report.replacement = Some(candidate);
        }
    }
    report
}

#[no_mangle]
pub unsafe extern "C" fn engine_review(
    line: *const c_char,
    input: i32,
    start: *mut i32,
    end: *mut i32,
    cb: Emit,
) -> i32 {
    crate::run(|e| {
        let line = crate::string(line);
        match worker::request(100, input, || review(&e.cfg, line)) {
            Ok(report) => {
                *start = report.start;
                *end = report.end;
                if let Some(text) = report.replacement {
                    crate::emit(cb, &text, &report.reason);
                    1
                } else {
                    crate::emit(cb, &report.reason, "");
                    0
                }
            }
            Err(worker::Failure::Input) => -1,
            Err(_) => -2,
        }
    })
}
