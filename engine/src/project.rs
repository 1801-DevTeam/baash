// SPDX-License-Identifier: GPL-3.0-or-later
use crate::context::{changed_tests, Suite};
use crate::settings::{read, Item, Settings};
use std::path::Path;
pub type Choices = Vec<(String, String)>;
pub(super) fn file(root: &Path, name: &str) -> bool {
    name.len() <= 128
        && !name.is_empty()
        && !name.contains('/')
        && name != ".."
        && root
            .join(name)
            .symlink_metadata()
            .is_ok_and(|m| m.is_file() || m.is_dir())
}
fn safe_name(s: &str) -> bool {
    s.len() <= 80
        && s.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_:.+-".contains(&c))
}
// A linked checkout has a .git text file. Only accept the reciprocal
// worktree link, never a repository-provided pointer to an arbitrary HEAD.
pub fn git_dir(root: &Path) -> Option<std::path::PathBuf> {
    let marker = root.join(".git");
    let kind = marker.symlink_metadata().ok()?;
    if kind.is_dir() {
        return Some(marker);
    }
    if !kind.is_file() {
        return None;
    }
    let link = read(&marker).ok()?;
    let admin = root
        .join(link.trim_end().strip_prefix("gitdir: ")?)
        .canonicalize()
        .ok()?;
    if admin.parent()?.file_name()? != "worktrees" {
        return None;
    }
    let back = read(&admin.join("gitdir")).ok()?;
    if admin.join(back.trim_end()).canonicalize().ok()? != marker.canonicalize().ok()? {
        return None;
    }
    Some(admin)
}
pub fn branch(cwd: &Path) -> String {
    let Some(root) = cwd.ancestors().take(16).find(|dir| file(dir, ".git")) else {
        return String::new();
    };
    let Some(head) = git_dir(root).and_then(|git| read(&git.join("HEAD")).ok()) else {
        return String::new();
    };
    let h = head.trim();
    if let Some(b) = h.strip_prefix("ref: refs/heads/") {
        if crate::history::clean(b) {
            return b.chars().take(100).collect();
        }
    }
    if h.len() >= 7 && h.bytes().all(|b| b.is_ascii_hexdigit()) {
        return h[..7].to_string();
    }
    String::new()
}
pub(super) fn add(out: &mut Choices, command: &str, label: &str) {
    if out.len() < 512 && !out.iter().any(|(s, _)| s == command) {
        out.push((command.to_owned(), label.to_owned()))
    }
}
fn custom(out: &mut Choices, items: &[Item], root: &Path, events: &[&str]) {
    for item in items {
        if item.on.as_deref().is_some_and(|ev| {
            let trigger = if ev == "prompt.render" { "prompt" } else { ev };
            !events.contains(&trigger)
        }) {
            continue;
        }
        if item.marker.as_ref().is_none_or(|m| file(root, m)) {
            add(out, &item.command, &item.label)
        }
    }
}
fn scripts(out: &mut Choices, root: &Path, manifest: &str, prefix: &str, target: bool) {
    if let Some(obj) = read(&root.join(manifest))
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
    {
        if let Some(scripts) = obj.get("scripts").and_then(|s| s.as_object()) {
            if target
                && manifest == "package.json"
                && scripts.get("test").and_then(|v| v.as_str()) == Some("node --test")
                && !scripts.contains_key("pretest")
                && !scripts.contains_key("posttest")
            {
                changed_tests(root, out, Suite::Node);
            }
            for name in scripts.keys().filter(|s| safe_name(s)).take(128) {
                add(out, &format!("{prefix} {name}"), "Project script")
            }
        }
    }
}
pub fn commands(cwd: &Path, cfg: &Settings, snippets: bool, events: &[&str]) -> Choices {
    let mut out = vec![];
    if snippets {
        custom(&mut out, &cfg.snippets, cwd, events);
        for (_, p) in &cfg.plugins {
            custom(&mut out, &p.snippets, cwd, events)
        }
        for (c, l) in [
            ("du -sh ./* | sort -h", "Disk usage"),
            ("git log -10 --oneline --decorate", "Recent commits"),
            ("find . -type f -name '{}'", "Find files"),
            ("grep -rnF -- '{}' .", "Find text"),
            ("printf '%s\\n' \"$PATH\" | tr ':' '\\n'", "Search path"),
        ] {
            add(&mut out, c, l)
        }
        return out;
    }
    custom(&mut out, &cfg.actions, cwd, events);
    let mut seen = std::collections::HashSet::new();
    for (depth, root) in cwd.ancestors().take(16).enumerate() {
        let start = out.len();
        let git = file(root, ".git");
        let mut first = |name| !seen.contains(name) && file(root, name) && seen.insert(name);
        // An override can only come from the user's own configuration.
        // Match a single absolute package path and never interpolate repository data.
        let reviewed = cfg.test_overrides.iter().find(|item| {
            item.package.is_absolute()
                && item.package == root
                && crate::history::clean(&item.command)
        });
        let target = reviewed.is_none();
        if let Some(item) = reviewed {
            add(&mut out, &item.command, "Reviewed test");
        }
        if first("artisan") {
            if target {
                crate::context::recent_tests(root, &mut out);
            }
            if file(root, "vendor")
                && root
                    .join("vendor")
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_dir())
                && root
                    .join("vendor/bin")
                    .symlink_metadata()
                    .is_ok_and(|m| m.is_dir())
            {
                for (file_name, command, label) in [
                    ("pint", "./vendor/bin/pint --test", "Laravel Pint"),
                    ("sail", "./vendor/bin/sail test", "Laravel Sail"),
                ] {
                    if file(&root.join("vendor/bin"), file_name) {
                        add(&mut out, command, label)
                    }
                }
            }
            for c in [
                "php artisan test",
                "php artisan route:list",
                "php artisan about",
                "php artisan serve",
            ] {
                add(&mut out, c, "Laravel")
            }
        }
        if first("package.json") {
            let run = if file(root, "pnpm-lock.yaml") {
                "pnpm run"
            } else if file(root, "yarn.lock") {
                "yarn run"
            } else if file(root, "bun.lock") || file(root, "bun.lockb") {
                "bun run"
            } else {
                "npm run"
            };
            let start = out.len();
            scripts(&mut out, root, "package.json", run, target);
            if ["nuxt.config.ts", "nuxt.config.js", "nuxt.config.mjs"]
                .iter()
                .any(|p| file(root, p))
            {
                for (_, label) in &mut out[start..] {
                    *label = "Nuxt script".into()
                }
            }
        }
        if first("composer.json") {
            scripts(
                &mut out,
                root,
                "composer.json",
                "composer run-script",
                false,
            )
        }
        if first("Cargo.toml") {
            if let Some(manifest) = read(&root.join("Cargo.toml"))
                .ok()
                .and_then(|s| s.parse::<toml::Table>().ok())
            {
                if target
                    && manifest
                        .get("package")
                        .and_then(|s| s.as_table())
                        .is_some_and(|p| {
                            p.get("autotests").is_none_or(|v| v.as_bool() == Some(true))
                        })
                    && !manifest.contains_key("test")
                {
                    changed_tests(root, &mut out, Suite::Cargo);
                }
            }
            for c in ["cargo check", "cargo test", "cargo build", "cargo run"] {
                add(&mut out, c, "Rust")
            }
        }
        if first("pom.xml") {
            if let Ok(pom) = read(&root.join("pom.xml")) {
                let runner = if file(root, "mvnw") { "./mvnw" } else { "mvn" };
                if target
                    && runner == "mvn"
                    && !pom.contains("<testSourceDirectory")
                    && !pom.contains("<modules")
                {
                    changed_tests(root, &mut out, Suite::Maven);
                }
                add(&mut out, &format!("{runner} test"), "Maven");
                if pom.contains("spring-boot") {
                    add(
                        &mut out,
                        &format!("{runner} spring-boot:run"),
                        "Spring Boot",
                    );
                }
            }
        }
        if first("Makefile") {
            if let Ok(text) = read(&root.join("Makefile")) {
                for target in text
                    .lines()
                    .filter_map(|s| s.split_once(':'))
                    .filter(|(_, r)| !r.starts_with('='))
                    .map(|(s, _)| s)
                    .filter(|s| safe_name(s))
                    .take(64)
                {
                    add(&mut out, &format!("make {target}"), "Make")
                }
            }
        }
        if [
            "compose.yaml",
            "compose.yml",
            "docker-compose.yaml",
            "docker-compose.yml",
        ]
        .iter()
        .any(|s| file(root, s))
        {
            for c in [
                "docker compose ps",
                "docker compose logs --tail 100",
                "docker compose config --services",
            ] {
                add(&mut out, c, "Compose")
            }
        }
        for (_, p) in &cfg.plugins {
            if depth == 0 {
                custom(&mut out, &p.commands, root, events)
            } else {
                for item in p.commands.iter().filter(|item| item.marker.is_some()) {
                    custom(&mut out, std::slice::from_ref(item), root, events);
                }
            }
        }
        // Use only fixed relative components in shell text. No directory
        // names from the filesystem are interpolated into commands.
        if depth > 0 {
            for (cmd, _) in &mut out[start..] {
                *cmd = format!("(CDPATH= cd -- ./{} && {cmd})", "../".repeat(depth))
            }
        }
        if git {
            for c in [
                "git status -sb",
                "git diff",
                "git diff --staged",
                "git log -10 --oneline",
                "git branch --show-current",
            ] {
                add(&mut out, c, "Git")
            }
            break;
        }
    }
    out
}
