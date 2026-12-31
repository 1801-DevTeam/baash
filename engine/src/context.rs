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

pub struct Roots<'a> {
    pub root: &'a Path,
    pub package: &'a Path,
    pub repository: Option<&'a Path>,
}
pub fn roots(cwd: &Path) -> Roots<'_> {
    let mut package = None;
    let mut repository = None;
    for dir in cwd.ancestors().take(16) {
        if package.is_none()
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
            package = Some(dir)
        }
        if project::file(dir, ".git") {
            repository = Some(dir);
            break;
        }
    }
    let root = repository.or(package).unwrap_or(cwd);
    Roots {
        root,
        repository,
        package: package.unwrap_or(root),
    }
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
fn regular(root: &Path, rel: &str) -> bool {
    let mut path = root.to_path_buf();
    for name in rel.split('/') {
        path.push(name);
        if !path
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() || m.is_dir())
        {
            return false;
        }
    }
    path.is_file()
}

#[derive(Clone, Copy)]
pub enum Suite {
    Laravel,
    Node,
    Cargo,
    Maven,
}
impl Suite {
    fn directory(self) -> &'static str {
        match self {
            Self::Laravel | Self::Cargo => "tests",
            Self::Node => "test",
            Self::Maven => "src/test/java",
        }
    }
    fn command(self, path: &str) -> Option<String> {
        if path.len() > 220 || !path.split('/').all(safe_component) {
            return None;
        }
        let relative = path.strip_prefix(self.directory())?.strip_prefix('/')?;
        match self {
            Self::Laravel if test_file(path) => Some(format!("php artisan test {path}")),
            Self::Node
                if [".test.js", ".test.mjs", ".test.cjs"]
                    .iter()
                    .any(|suffix| relative.ends_with(suffix)) =>
            {
                Some(format!("node --test {path}"))
            }
            Self::Cargo => {
                let name = relative.strip_suffix(".rs")?;
                if !name.starts_with('-')
                    && !name.is_empty()
                    && name
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
                {
                    Some(format!("cargo test --test {name}"))
                } else {
                    None
                }
            }
            Self::Maven if relative.ends_with("Test.java") => {
                let class = relative.strip_suffix(".java")?;
                if !class.split('/').all(|segment| {
                    segment.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                        && segment
                            .bytes()
                            .all(|c| c.is_ascii_alphanumeric() || c == b'_')
                }) {
                    return None;
                }
                Some(format!("mvn -Dtest={} test", class.replace('/', ".")))
            }
            _ => None,
        }
    }
}

// Limit status to the runner's conventional directory. Never execute
// manifests, hooks or test runners to infer a target.
pub fn changed_tests(package: &Path, out: &mut Choices, suite: Suite) -> Option<()> {
    let root = roots(package).repository?;
    project::git_dir(root)?;
    let repo = git2::Repository::open(root).ok()?;
    if repo.workdir()?.canonicalize().ok()? != root.canonicalize().ok()? {
        return None;
    }
    let prefix = package.strip_prefix(root).ok()?;
    let mut options = git2::StatusOptions::new();
    options
        .include_untracked(true)
        .recurse_untracked_dirs(true)
        .exclude_submodules(true)
        .renames_head_to_index(true)
        .renames_index_to_workdir(true)
        .no_refresh(true)
        .disable_pathspec_match(true)
        .pathspec(prefix.join(suite.directory()));
    // Status failures in a real checkout must not turn a clean checkout into
    // a list of mtime guesses.
    let Ok(statuses) = repo.statuses(Some(&mut options)) else {
        return Some(());
    };
    let mut candidates = vec![];
    for item in statuses.iter().take(1024) {
        let state = item.status();
        let Some(delta) = item.index_to_workdir().or_else(|| item.head_to_index()) else {
            continue;
        };
        let Some(path) = delta
            .new_file()
            .path()
            .and_then(|p| p.strip_prefix(prefix).ok())
            .and_then(Path::to_str)
        else {
            continue;
        };
        let Some(command) = suite.command(path) else {
            continue;
        };
        if !regular(package, path) || state.is_conflicted() {
            continue;
        }
        let reason = if state.is_index_renamed() || state.is_wt_renamed() {
            "Renamed test"
        } else if state.is_wt_new() {
            "Untracked test"
        } else if state.is_wt_modified() {
            "Unstaged test"
        } else if state.is_index_modified() || state.is_index_new() {
            "Staged test"
        } else {
            continue;
        };
        let time = package
            .join(path)
            .symlink_metadata()
            .and_then(|m| m.modified())
            .unwrap_or(UNIX_EPOCH);
        candidates.push((std::cmp::Reverse(time), command, reason));
    }
    candidates.sort();
    for (_, command, reason) in candidates.into_iter().take(5) {
        project::add(out, &command, reason)
    }
    Some(())
}
// Use modification time as a hint, not a claim about a Git diff.
// Bound both directory depth and entries inspected across the entire scan.
pub fn recent_tests(root: &Path, out: &mut Choices) {
    if changed_tests(root, out, Suite::Laravel).is_some() {
        return;
    }
    let mut candidates = vec![];
    let mut dirs = VecDeque::from([("tests".to_string(), 0)]);
    // Give the full suite a chance to appear on slow mounts. A partial
    // mtime sample cannot support a reliable "recent" label.
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(25);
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
            if std::time::Instant::now() >= deadline {
                return;
            }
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
pub(crate) fn normalize<'a>(cwd: &'a Path, cmd: &'a str) -> (&'a Path, &'a str) {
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
// Distinguish a missing literal from a dynamic or unreadable target.
// Do not expand variables, source files, follow script links or contact services.
fn target(row: &Entry) -> &'static str {
    let cwd = Path::new(&row.cwd);
    if !cwd.is_absolute() {
        return "unknown";
    }
    let (dir, cmd) = normalize(cwd, &row.command);
    match cwd.metadata() {
        Ok(m) if m.is_dir() => (),
        Ok(_) => return "STALE directory",
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return "STALE directory",
        Err(_) => return "unknown",
    }
    let mut parts = cmd.split_ascii_whitespace();
    let first = parts.next().unwrap_or("");
    let file = match first {
        "php" if cmd.starts_with("php artisan test ") => {
            cmd.split_ascii_whitespace().nth(3).filter(|s| test_file(s))
        }
        "node" | "python" | "python3" | "ruby" | "php" | "bash" | "sh" => {
            parts.next().filter(|s| !s.starts_with('-'))
        }
        _ => first.strip_prefix("./"),
    };
    let Some(file) = file else { return "unknown" };
    let file = file.strip_prefix("./").unwrap_or(file);
    if file.len() > 256 || !file.split('/').all(safe_component) {
        return "unknown";
    }
    let mut path = dir.to_owned();
    for component in file.split('/') {
        path.push(component);
        match path.symlink_metadata() {
            Ok(m) if m.is_symlink() => return "unknown",
            Ok(_) => (),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return "STALE file",
            Err(_) => return "unknown",
        }
    }
    if path.is_file() {
        "file present"
    } else {
        "unknown"
    }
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
        let targeted = matches!(
            label.as_str(),
            "Reviewed test"
                | "Recent test"
                | "Staged test"
                | "Unstaged test"
                | "Renamed test"
                | "Untracked test"
        );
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
#[derive(Default)]
struct Runs {
    failures: usize,
    success: Option<u64>,
    elapsed: Vec<u64>,
}
impl Runs {
    fn summary(&mut self) -> String {
        self.elapsed.sort_unstable();
        let n = self.elapsed.len();
        let mean = self.elapsed.iter().map(|&v| v as u128).sum::<u128>() as f64 / n as f64;
        let median = (self.elapsed[(n - 1) / 2] as u128 + self.elapsed[n / 2] as u128) as f64 / 2.0;
        let last = self
            .success
            .map(|v| v.to_string())
            .unwrap_or_else(|| "unknown".into());
        format!(
            "{} runs, {} failed, median {median:.1}ms, mean {mean:.1}ms, last success {last}",
            n, self.failures
        )
    }
}
// The latest successful literal operation is historical evidence only.
// A container may be recreated outside this history or on a different host.
fn container(command: &str) -> Option<(&str, &str, &str)> {
    if !command
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b" ._/-".contains(&b))
    {
        return None;
    }
    let mut words = command.split_ascii_whitespace();
    let engine = words.next()?;
    if !matches!(engine, "docker" | "podman") {
        return None;
    }
    let verb = words.next()?;
    if !matches!(
        verb,
        "exec" | "logs" | "inspect" | "start" | "stop" | "restart" | "rm"
    ) {
        return None;
    }
    let name = words.next()?;
    if !safe_component(name) || name.starts_with('-') || (verb == "rm" && words.next().is_some()) {
        return None;
    }
    Some((engine, verb, name))
}

pub fn timeline(rows: &[&Entry], detailed: bool) -> Choices {
    let mut runs = HashMap::new();
    for row in rows {
        let series: &mut Runs = runs
            .entry(normalize(Path::new(&row.cwd), &row.command))
            .or_default();
        if row.status == 0 {
            series.success = Some(row.time.max(series.success.unwrap_or_default()))
        } else {
            series.failures += 1
        }
        series.elapsed.push(row.elapsed);
    }
    let summaries: HashMap<_, _> = runs
        .into_iter()
        .map(|(key, mut v)| (key, v.summary()))
        .collect();
    let mut shown = std::collections::HashSet::new();
    let mut latest = HashMap::new();
    rows.iter()
        .take(100)
        .enumerate()
        .map(|(i, r)| {
            let key = normalize(Path::new(&r.cwd), &r.command);
            let state = target(r);
            let mut stale_container = false;
            let mut container_note = "";
            if let Some((engine, verb, name)) = container(key.1) {
                let identity = (engine, name, key.0);
                stale_container = latest.get(&identity) == Some(&"rm");
                container_note = if stale_container {
                    "possibly STALE container (later successful rm in this directory, live state unknown)"
                } else {
                    "container state unknown"
                };
                if r.status == 0 {
                    latest.entry(identity).or_insert(verb);
                }
            }
            let flag = if state.starts_with("STALE") {
                "STALE "
            } else if stale_container {
                "STALE? "
            } else {
                ""
            };
            let line = if detailed {
                format!("{flag}{}  {}  {}  {}", r.time, r.label(), r.cwd, r.command)
            } else {
                format!("{flag}{}  {}  {}", i + 1, r.label(), key.1)
            };
            let mut detail = if shown.insert(key) {
                summaries[&key].clone()
            } else {
                String::new()
            };
            if detailed {
                if !detail.is_empty() {
                    detail.push_str("  ");
                }
                let branch = if r.branch.is_empty() {
                    "unknown"
                } else {
                    r.branch.as_str()
                };
                detail.push_str(&format!("branch {branch}  target {state}"));
                for note in [container_note, &history::evidence::describe(r)] {
                    if !note.is_empty() {
                        detail.push_str("  ");
                        detail.push_str(note);
                    }
                }
            }
            (line, detail)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TempDir(std::path::PathBuf);
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn changed_tests_lists_untracked_cargo_test() {
        let base = std::env::temp_dir();
        let dir = (0..100)
            .map(|n| base.join(format!("baash-changed-{}-{n}", std::process::id())))
            .find(|dir| std::fs::create_dir(dir).is_ok())
            .map(TempDir)
            .unwrap();
        let root = &dir.0;
        std::fs::create_dir(root.join("tests")).unwrap();
        let repo = git2::Repository::init(root).unwrap();
        // Keep global excludes from hiding the fixture.
        repo.config()
            .unwrap()
            .set_str("core.excludesFile", "")
            .unwrap();
        std::fs::write(root.join("Cargo.toml"), "").unwrap();
        std::fs::write(root.join("tests/smoke.rs"), "").unwrap();
        let mut out = Choices::new();
        assert_eq!(changed_tests(root, &mut out, Suite::Cargo), Some(()));
        assert!(out
            .iter()
            .any(|(command, reason)| command == "cargo test --test smoke"
                && reason == "Untracked test"));
    }
}
