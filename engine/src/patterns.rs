// SPDX-License-Identifier: GPL-3.0-or-later
//! Count only fixed, reviewed command shapes. Never copy a value from history.
use crate::{context, history, project::Choices, settings::Settings};
use std::path::Path;

struct Pattern {
    id: &'static str,
    examples: &'static [&'static str],
    template: &'static str,
}

const PATTERNS: &[Pattern] = &[
    Pattern {
        id: "git_status",
        examples: &["git status", "git status -sb"],
        template: "git -C {repository} status -sb",
    },
    Pattern {
        id: "git_log",
        examples: &["git log --oneline", "git log -10 --oneline"],
        template: "git -C {repository} log -10 --oneline",
    },
    Pattern {
        id: "git_diff",
        examples: &["git diff", "git diff --stat"],
        template: "git -C {repository} diff --stat",
    },
    Pattern {
        id: "npm_test",
        examples: &["npm test", "npm run test"],
        template: "npm --prefix {package} test",
    },
    Pattern {
        id: "cargo_test",
        examples: &["cargo test"],
        template: "cargo test --manifest-path {manifest}",
    },
];

pub fn review(cfg: &Settings) -> std::result::Result<(), String> {
    if !cfg.history {
        return Err("Review requires opt-in structured history".into());
    }
    let cwd = std::env::current_dir().map_err(|e| e.to_string())?;
    let package = context::roots(&cwd).package;
    let rows =
        history::project(package, cfg.retention.min(2048), true).map_err(|e| e.to_string())?;
    println!("# Review only. In [patterns] set a name or use \"dismiss\" to dismiss.");
    for pattern in PATTERNS {
        if cfg.patterns.contains_key(pattern.id) {
            continue;
        }
        let n = rows
            .iter()
            .filter(|r| {
                r.status == 0
                    && pattern.examples.contains(&r.command.as_str())
                    && history::allowed(cfg, &r.command)
            })
            .count();
        if n >= 3 {
            println!(
                "# {} successful matches. {}\n# {} = \"choose_name\"",
                n, pattern.template, pattern.id
            );
        }
    }
    Ok(())
}

pub fn choices(cwd: &Path, cfg: &Settings, prefix: &str) -> Choices {
    if cfg.patterns.is_empty() {
        return vec![];
    }
    let roots = context::roots(cwd);
    let mut out = vec![];
    for pattern in PATTERNS {
        let Some(name) = cfg.patterns.get(pattern.id) else {
            continue;
        };
        if name == "dismiss"
            || name.is_empty()
            || name.len() > 24
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
            || (!prefix.is_empty() && prefix != name)
        {
            continue;
        }
        let (key, path) = match pattern.id {
            "npm_test" if crate::project::file(roots.package, "package.json") => {
                ("{package}", roots.package.to_owned())
            }
            "cargo_test" if crate::project::file(roots.package, "Cargo.toml") => {
                ("{manifest}", roots.package.join("Cargo.toml"))
            }
            "git_status" | "git_log" | "git_diff" if roots.repository.is_some() => {
                ("{repository}", roots.root.to_owned())
            }
            _ => continue,
        };
        let Some(s) = path.to_str() else { continue };
        if !path.is_absolute() || !history::clean(s) {
            continue;
        }
        let literal = format!("'{}'", s.replace('\'', "'\\''"));
        let cmd = pattern.template.replace(key, &literal);
        if history::allowed(cfg, &cmd) {
            out.push((cmd, format!("{name}  {}", pattern.id)));
        }
    }
    out
}
