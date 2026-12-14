// SPDX-License-Identifier: GPL-3.0-or-later
//! Separate on-demand catalog. Bash Tab owns its provider results and quoting.
use crate::{history, project::Choices, settings::Settings};
use serde::Deserialize;

#[derive(Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
#[serde(rename_all = "lowercase")]
enum Group {
    Subcommand,
    Flag,
    Value,
    Path,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    group: Group,
    text: String,
    help: String,
}

fn builtin(head: &str) -> Vec<Item> {
    use Group::*;
    let rows: &[(Group, &str, &str)] = match head {
        "git" => &[
            (Subcommand, "status", "Show worktree changes"),
            (Subcommand, "diff", "Compare changes"),
            (Subcommand, "log", "Show commit history"),
            (Flag, "--version", "Show Git version"),
        ],
        "git diff" => &[
            (Flag, "--stat", "Summary by file"),
            (Flag, "--staged", "Compare staged changes"),
            (Flag, "--name-only", "List changed paths"),
        ],
        "git status" => &[
            (Flag, "-sb", "Short status and branch"),
            (Flag, "--porcelain", "Stable output for scripts"),
        ],
        "git log" => &[
            (Flag, "--oneline", "One line per commit"),
            (Flag, "--decorate", "Show ref names"),
        ],
        "git log --format" => &[
            (Value, "oneline", "One line per commit"),
            (Value, "short", "Concise commit details"),
        ],
        "cargo" => &[
            (Subcommand, "test", "Run tests"),
            (Subcommand, "check", "Check without building"),
            (Subcommand, "build", "Compile package"),
            (Flag, "--version", "Show Cargo version"),
        ],
        "cargo test" => &[
            (Flag, "--lib", "Library tests"),
            (Flag, "--release", "Use release profile"),
        ],
        "php artisan test" => &[
            (Flag, "--filter", "Select matching tests"),
            (Flag, "--parallel", "Run in parallel"),
        ],
        "ls" => &[
            (Flag, "-a", "Include hidden entries"),
            (Flag, "-l", "Long format"),
        ],
        "grep --color" => &[
            (Value, "auto", "Only on a terminal"),
            (Value, "always", "Force color"),
            (Value, "never", "Disable color"),
        ],
        _ => &[],
    };
    rows.iter()
        .map(|(group, text, help)| Item {
            group: *group,
            text: text.to_string(),
            help: help.to_string(),
        })
        .collect()
}

fn literal(s: &str) -> bool {
    s.bytes()
        .all(|c| c.is_ascii_alphanumeric() || b"_./=:-+".contains(&c))
}

pub fn choices(cfg: &Settings, line: &str) -> Choices {
    if !history::allowed(cfg, line) {
        return vec![];
    }
    let Some(i) = line.rfind([' ', '=']) else {
        return vec![];
    };
    let (head, prefix) = line.split_at(i + 1);
    let key = &line[..i];
    if !head.split(' ').all(literal) || !literal(prefix) {
        return vec![];
    }
    if matches!(key, "git log --format" | "grep --color") != head.ends_with('=')
        && !cfg.completions.contains_key(key)
    {
        return vec![];
    }
    let defaults;
    let items = if let Some(custom) = cfg.completions.get(key) {
        custom
    } else {
        defaults = builtin(key);
        &defaults
    };
    let mut ranked = vec![];
    let mut consider = |item: &Item| {
        if !history::clean(&item.text)
            || !history::clean(&item.help)
            || item.help.len() > 100
            || !item.text.starts_with(prefix)
        {
            return;
        }
        let word = if literal(&item.text) {
            item.text.clone()
        } else {
            format!("'{}'", item.text.replace('\'', "'\\''"))
        };
        let command = format!("{head}{word}");
        if !history::allowed(cfg, &command) {
            return;
        }
        let group = match item.group {
            Group::Subcommand => "Subcommand",
            Group::Flag => "Flag",
            Group::Value => "Value",
            Group::Path => "Path",
        };
        ranked.push((
            item.group,
            item.text.len(),
            command,
            format!("{group}  {}", item.help),
        ));
    };
    for item in items.iter().take(128) {
        consider(item);
    }
    if !cfg.completions.contains_key(key)
        && matches!(
            key,
            "cat" | "cd" | "ls" | "head" | "tail" | "less" | "wc" | "git diff --"
        )
    {
        if let Ok(files) = std::fs::read_dir(".") {
            for entry in files.take(512).flatten() {
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                if name.starts_with('-') || (name.starts_with('.') && !prefix.starts_with('.')) {
                    continue;
                }
                let Ok(kind) = entry.file_type() else {
                    continue;
                };
                if key == "cd" && !kind.is_dir() {
                    continue;
                }
                consider(&Item {
                    group: Group::Path,
                    text: name,
                    help: if kind.is_dir() { "Directory" } else { "File" }.into(),
                })
            }
        }
    }
    ranked.sort_unstable();
    ranked
        .into_iter()
        .take(128)
        .map(|(_, _, cmd, label)| (cmd, label))
        .collect()
}
