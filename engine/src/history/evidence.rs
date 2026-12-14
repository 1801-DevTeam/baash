// SPDX-License-Identifier: GPL-3.0-or-later
//! Optional history observations. Never execute a runtime or read config contents.
use super::Entry;
use std::{env, fs, os::unix::fs::MetadataExt, path::Path};

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq)]
struct Stamp(u64, u64, u64, i64, i64);

#[derive(serde::Serialize, serde::Deserialize, PartialEq, Eq)]
enum Fact {
    Unknown,
    Missing,
    Present(Stamp),
}
use Fact::*;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    runtime: Fact,
    config: Fact,
}

fn stat(m: fs::Metadata) -> Fact {
    Present(Stamp(m.dev(), m.ino(), m.size(), m.mtime(), m.mtime_nsec()))
}
fn tools(command: &str) -> Option<(&str, &'static str)> {
    let name = command.split_ascii_whitespace().next()?;
    let file = match name {
        "python" | "python3" | "pytest" => "pyproject.toml",
        "node" | "npm" | "pnpm" | "yarn" => "package.json",
        "php" | "composer" => "composer.json",
        "cargo" | "rustc" => "Cargo.toml",
        "ruby" | "bundle" => "Gemfile",
        "mvn" | "java" => "pom.xml",
        "go" => "go.mod",
        "make" => "Makefile",
        "baash" => "baash.toml",
        _ => return None,
    };
    Some((name, file))
}
fn runtime(name: &str) -> Fact {
    let Some(path) = env::var_os("PATH") else {
        return Unknown;
    };
    for (i, dir) in env::split_paths(&path).enumerate() {
        if !dir.is_absolute() || i >= 64 {
            return Unknown;
        }
        match fs::metadata(dir.join(name)) {
            Ok(meta) if meta.is_file() && meta.mode() & 0o111 != 0 => return stat(meta),
            Ok(_) => continue,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Unknown,
        }
    }
    Missing
}
pub fn capture(row: &Entry) -> Option<Snapshot> {
    let (dir, command) = crate::context::normalize(Path::new(&row.cwd), &row.command);
    let (tool, manifest) = tools(command)?;
    if !dir.is_absolute() || !dir.is_dir() {
        return None;
    }
    let config = match dir.join(manifest).symlink_metadata() {
        Ok(meta) if meta.is_file() => stat(meta),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Missing,
        _ => Unknown,
    };
    Some(Snapshot {
        runtime: runtime(tool),
        config,
    })
}
fn change(before: &Fact, after: &Fact) -> &'static str {
    match (before, after) {
        (Unknown, _) | (_, Unknown) | (Missing, Missing) => "unknown",
        (Present(_), Missing) => "missing",
        (Missing, Present(_)) => "appeared",
        _ if before == after => "same metadata",
        _ => "changed",
    }
}
pub fn describe(row: &Entry) -> String {
    let (_, command) = crate::context::normalize(Path::new(&row.cwd), &row.command);
    let Some((tool, manifest)) = tools(command) else {
        return String::new();
    };
    let Some(then) = &row.snapshot else {
        return "runtime and config unknown".into();
    };
    let Some(now) = capture(row) else {
        return "runtime and config unknown".into();
    };
    format!(
        "PATH candidate {tool} {}  cwd {manifest} {} (file metadata at save vs now)",
        change(&then.runtime, &now.runtime),
        change(&then.config, &now.config)
    )
}
