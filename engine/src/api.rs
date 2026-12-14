// SPDX-License-Identifier: GPL-3.0-or-later
//! Core v1. A request borrows no editing state and never reads user history.
//! The caller owns cancellation, insertion, and the lifetime of the result.
use crate::{
    context,
    history::{self, Entry},
    project,
    settings::Settings,
};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

pub const VERSION: u32 = 1;
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    pub command: String,
    pub cwd: String,
    pub status: u8,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub api: u32,
    pub cwd: PathBuf,
    pub private: bool,
    #[serde(default)]
    pub history: Vec<Outcome>,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub candidates: Vec<String>,
}
#[derive(Serialize, Deserialize)]
pub struct Item {
    pub command: String,
    pub reason: String,
}
#[derive(Serialize, Deserialize)]
pub struct Reply {
    pub api: u32,
    pub root: PathBuf,
    pub package: PathBuf,
    pub repository: Option<PathBuf>,
    pub branch: String,
    pub items: Vec<Item>,
    pub completions: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq)]
pub enum Failure {
    Invalid,
    Version,
    Cancelled,
    Unavailable,
}
impl Request {
    pub fn query(&self, cancel: &AtomicBool) -> Result<Reply, Failure> {
        let check = || {
            if cancel.load(Ordering::Acquire) {
                Err(Failure::Cancelled)
            } else {
                Ok(())
            }
        };
        check()?;
        if self.api != VERSION {
            return Err(Failure::Version);
        }
        if !self.cwd.is_absolute()
            || !self.cwd.to_str().is_some_and(history::clean)
            || self.prefix.len() > 4096
            || self.history.len() > 2048
            || self
                .history
                .iter()
                .any(|r| !std::path::Path::new(&r.cwd).is_absolute())
            || self.candidates.len() > 3000
            || !self.candidates.iter().all(|s| history::clean(s))
            || self.candidates.iter().map(String::len).sum::<usize>() > 128 * 1024
        {
            return Err(Failure::Invalid);
        }
        let cwd = self.cwd.canonicalize().map_err(|_| Failure::Unavailable)?;
        if !cwd.is_dir() || !cwd.to_str().is_some_and(history::clean) {
            return Err(Failure::Unavailable);
        }
        let roots = context::roots(&cwd);
        let cfg = Settings::default();
        let mut records = vec![];
        if !self.private {
            for r in &self.history {
                check()?;
                if !history::allowed(&cfg, &r.command)
                    || !history::clean(&r.cwd)
                    || std::path::Path::new(&r.cwd)
                        .components()
                        .any(|c| c == std::path::Component::ParentDir)
                {
                    continue;
                }
                records.push(Entry {
                    command: r.command.clone(),
                    cwd: r.cwd.clone(),
                    status: r.status as i32,
                    time: 0,
                    branch: String::new(),
                    elapsed: 0,
                    session: String::new(),
                    pipeline: String::new(),
                    snapshot: None,
                });
            }
        }
        let rows = context::rows(records.iter(), roots.package, &cfg);
        check()?;
        let items = context::ranked(&cwd, &cfg, &["shell.start", "prompt"], &rows)
            .into_iter()
            .filter(|(cmd, label)| history::clean(cmd) && history::clean(label))
            .map(|(command, reason)| Item { command, reason })
            .collect();
        check()?;
        let branch = project::branch(&cwd);
        let completions = self
            .candidates
            .iter()
            .filter(|s| s.starts_with(&self.prefix))
            .cloned()
            .collect();
        check()?;
        Ok(Reply {
            api: VERSION,
            root: roots.root.into(),
            package: roots.package.into(),
            repository: roots.repository.map(Into::into),
            branch,
            items,
            completions,
        })
    }
}

pub fn capabilities() -> serde_json::Value {
    serde_json::json!({"api":VERSION,"library":"baash-engine","features":["project","outcomes","completion-prefix","private"],"widgets":["bash","zsh","fish","powershell"],"insertion":"review"})
}

pub(crate) fn stdin_query() -> i32 {
    use std::io::Read;
    let mut input = vec![];
    if std::io::stdin()
        .take(1048577)
        .read_to_end(&mut input)
        .is_err()
        || input.len() > 1048576
    {
        eprintln!("Invalid core request size");
        return 2;
    }
    let Ok(req) = serde_json::from_slice::<Request>(&input) else {
        eprintln!("Invalid core request");
        return 2;
    };
    match crate::worker::request(300, -1, || req.query(&AtomicBool::new(false))) {
        Ok(Ok(reply)) => {
            println!("{}", serde_json::to_string(&reply).unwrap());
            0
        }
        Ok(Err(Failure::Version)) => {
            eprintln!("Unsupported core API version");
            2
        }
        Ok(Err(Failure::Invalid)) => {
            eprintln!("Invalid core request");
            2
        }
        _ => {
            eprintln!("Core lookup unavailable");
            1
        }
    }
}

// A framed, NUL-delimited reply lets a shell reject incomplete output
// without evaluating JSON, interpolating text or requiring another tool.
pub(crate) fn widget(adapter: Option<&str>, private: bool) -> i32 {
    use std::io::Write;
    let Some(shell @ ("bash" | "zsh" | "fish" | "powershell")) = adapter else {
        return 2;
    };
    let Ok(Some(items)) = crate::worker::request(300, -1, || {
        let mut cfg = Settings::load();
        if shell != "bash" {
            // User-authored Bash fragments are never portable by assumption.
            cfg.plugins.clear();
            cfg.actions.clear();
            cfg.test_overrides.clear();
        }
        let cwd = std::env::current_dir().ok()?;
        let root = context::roots(&cwd).package;
        let history = if !private && cfg.history {
            history::project(root, cfg.retention.min(2048), true).unwrap_or_default()
        } else {
            vec![]
        };
        let rows = context::rows(history.iter(), root, &cfg);
        let mut items = context::ranked(&cwd, &cfg, &["shell.start", "prompt"], &rows);
        items.retain(|(cmd, reason)| history::clean(cmd) && history::clean(reason));
        if matches!(shell, "fish" | "powershell") {
            items = items
                .into_iter()
                .filter_map(|(cmd, label)| native(shell, &cwd, &cmd).map(|s| (s, label)))
                .collect();
        }
        Some(items)
    }) else {
        return 1;
    };
    let mut out = std::io::stdout().lock();
    let result = (|| -> std::io::Result<()> {
        write!(out, "baash-widget-{VERSION}-{shell}\0")?;
        for (command, reason) in items {
            write!(out, "{command}\0{reason}\0")?;
        }
        write!(out, "end\0")?;
        out.flush()
    })();
    i32::from(result.is_err())
}

// Only fixed project templates with literal argv can cross this boundary.
// GNU env -C runs in the target directory without changing the caller's PWD.
fn native(shell: &str, cwd: &std::path::Path, cmd: &str) -> Option<String> {
    let (dir, inner) = context::normalize(cwd, cmd);
    let mut args = vec![];
    let levels = cwd.strip_prefix(dir).ok()?.components().count();
    let up = format!("./{}", "../".repeat(levels));
    if levels > 0 {
        args.extend(["-C", &up]);
    }
    args.push("--");
    for word in inner.split(' ') {
        if word.is_empty()
            || !word
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"./_:@+=-".contains(&b))
        {
            return None;
        }
        args.push(word);
    }
    let invoke = if shell == "fish" { "command" } else { "&" };
    let words = args
        .iter()
        .map(|w| format!("'{w}'"))
        .collect::<Vec<_>>()
        .join(" ");
    Some(format!("{invoke} '/usr/bin/env' {words}"))
}
