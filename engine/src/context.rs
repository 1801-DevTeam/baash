// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only project context. Discovery and file checks only run on request.
use crate::{
    history::{self, Entry},
    project::{self, Choices},
    settings::Settings,
};
use std::{
    collections::{HashMap, VecDeque},
    fs,
    path::Path,
    time::UNIX_EPOCH,
};

pub fn root(cwd: &Path) -> &Path {
    let mut project = None;
    for dir in cwd.ancestors().take(16) {
        if project::file(dir, ".git") {
            return dir;
        }
        if project.is_none()
            && [
                "artisan",
                "package.json",
                "Cargo.toml",
                "composer.json",
                "Makefile",
                "pom.xml",
            ]
            .iter()
            .any(|m| project::file(dir, m))
        {
            project = Some(dir)
        }
    }
    project.unwrap_or(cwd)
}
fn safe_component(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with('.')
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
}
fn test_file(path: &str) -> bool {
    path.starts_with("tests/")
        && path.ends_with("Test.php")
        && path.len() <= 220
        && path.split('/').all(safe_component)
}
// Use modification time as a hint, not a claim about a Git diff.
// Bound both directory depth and entries inspected across the entire scan.
pub fn recent_tests(root: &Path, out: &mut Choices) {
    let mut candidates = vec![];
    let mut dirs = VecDeque::from([("tests".to_string(), 0)]);
    let mut remaining = 1024;
    let now = crate::now();
    while let Some((prefix, depth)) = dirs.pop_front() {
        let dir = root.join(&prefix);
        if !dir.symlink_metadata().is_ok_and(|m| m.is_dir()) {
            continue;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for item in entries.take(remaining) {
            remaining -= 1;
            let Ok(item) = item else { continue };
            let Ok(name) = item.file_name().into_string() else {
                continue;
            };
            if !safe_component(&name) {
                continue;
            }
            let rel = format!("{prefix}/{name}");
            let Ok(kind) = item.file_type() else { continue };
            if kind.is_dir() && depth < 5 {
                dirs.push_back((rel, depth + 1))
            } else if kind.is_file() && test_file(&rel) {
                let Some(t) = item
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                else {
                    continue;
                };
                if t.as_secs() <= now && now - t.as_secs() <= 86400 {
                    candidates.push((std::cmp::Reverse(t), rel))
                }
            }
        }
        if remaining == 0 {
            break;
        }
    }
    candidates.sort();
    for (_, rel) in candidates.into_iter().take(3) {
        project::add(out, &format!("php artisan test {rel}"), "Recent test")
    }
}

// Recognize only our literal wrappers. Never interpret shell input.
fn normalize<'a>(cwd: &'a Path, cmd: &'a str) -> (&'a Path, &'a str) {
    if let Some((up, inner)) = cmd
        .strip_prefix("(CDPATH= cd -- ./")
        .and_then(|s| s.strip_suffix(')'))
        .and_then(|s| s.split_once(" && "))
    {
        let mut dir = cwd;
        let mut rest = up;
        while let Some(next) = rest.strip_prefix("../") {
            let Some(parent) = dir.parent() else {
                return (cwd, cmd);
            };
            dir = parent;
            rest = next;
        }
        if rest.is_empty() {
            return (dir, inner);
        }
    }
    (cwd, cmd)
}
pub fn stale(row: &Entry) -> bool {
    let (dir, cmd) = normalize(Path::new(&row.cwd), &row.command);
    let Some(file) = cmd
        .strip_prefix("php artisan test ")
        .and_then(|s| s.split_whitespace().next())
        .filter(|s| test_file(s))
    else {
        return false;
    };
    let mut path = dir.to_path_buf();
    for name in file.split('/') {
        path.push(name);
        if !path
            .symlink_metadata()
            .is_ok_and(|m| m.is_dir() || m.is_file())
        {
            return true;
        }
    }
    !path.is_file()
}
pub fn rows<'a>(
    recent: impl Iterator<Item = &'a Entry>,
    root: &Path,
    cfg: &Settings,
) -> Vec<&'a Entry> {
    recent
        .filter(|r| {
            Path::new(&r.cwd).starts_with(root)
                && history::allowed(cfg, &r.command)
                && history::clean(&r.cwd)
                && history::clean(&r.label())
        })
        .collect()
}
pub fn ranked(cwd: &Path, cfg: &Settings, events: &[&str], recent: &[&Entry]) -> Choices {
    let mut items = project::commands(cwd, cfg, false, events);
    let mut runs = HashMap::new();
    for row in recent {
        let key = normalize(Path::new(&row.cwd), &row.command);
        let counts = runs.entry(key).or_insert((0usize, 0usize));
        if row.status == 0 {
            counts.0 += 1
        } else {
            counts.1 += 1
        }
    }
    let mut scored = vec![];
    for (command, label) in &mut items {
        let (wins, losses) = runs
            .get(&normalize(cwd, command))
            .copied()
            .unwrap_or_default();
        let targeted = label == "Recent test";
        let score = (wins as i32 * 2 - losses as i32).clamp(-25, 25);
        if wins > 0 {
            label.push_str(&format!(" · {wins} ok"))
        }
        if losses > 0 {
            label.push_str(&format!(" · {losses} failed"))
        }
        scored.push((targeted, score))
    }
    let mut pairs: Vec<_> = scored.into_iter().zip(items).collect();
    pairs.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
    pairs.into_iter().map(|(_, item)| item).collect()
}
pub fn timeline(rows: &[&Entry]) -> Choices {
    rows.iter()
        .take(100)
        .enumerate()
        .map(|(i, r)| {
            let flag = if stale(r) { "STALE " } else { "" };
            (
                format!(
                    "{flag}{}  {}  {}",
                    i + 1,
                    r.label(),
                    normalize(Path::new(&r.cwd), &r.command).1
                ),
                String::new(),
            )
        })
        .collect()
}
