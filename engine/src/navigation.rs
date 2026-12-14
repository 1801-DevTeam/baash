// SPDX-License-Identifier: GPL-3.0-or-later
use crate::{history::clean, project::Choices, Engine};
use std::path::Path;

#[derive(Default)]
pub struct Stack {
    entries: Vec<String>,
    cursor: usize,
}

impl Stack {
    // Update only on a changed PWD. Inserting a command, cancelling it or
    // failing to cd cannot consume a back/forward entry.
    pub fn visit(&mut self, cwd: &str) {
        if let Some(i) = self.entries.iter().position(|p| p == cwd) {
            self.cursor = i;
        } else if clean(cwd) && Path::new(cwd).is_absolute() {
            self.entries.truncate(self.cursor + 1);
            if self.entries.len() >= 64 {
                self.entries.remove(0);
            }
            self.cursor = self.entries.len();
            self.entries.push(cwd.to_owned());
        } else {
            *self = Self::default();
        }
    }
}

impl Engine {
    pub fn directories(&self, kind: i32) -> Choices {
        if self.private {
            return vec![];
        }
        let mut candidates = vec![];
        let stack = &self.stack;
        if kind == 16 {
            for (name, path) in self.cfg.bookmarks.iter().take(64) {
                if clean(name) && name.len() <= 64 {
                    candidates.push((path.as_str(), name.as_str()));
                }
            }
        }
        if kind != 18 {
            candidates.extend(
                stack
                    .entries
                    .iter()
                    .take(stack.cursor)
                    .rev()
                    .map(|p| (p.as_str(), "back")),
            );
        }
        if kind != 17 {
            candidates.extend(
                stack
                    .entries
                    .iter()
                    .skip(stack.cursor + 1)
                    .map(|p| (p.as_str(), "forward")),
            );
        }
        let mut out = vec![];
        let mut skipped = 0;
        for (path, label) in candidates {
            if path == self.cwd {
                continue;
            }
            let dir = Path::new(path);
            if !clean(path) || !dir.is_absolute() || !dir.is_dir() {
                skipped += 1;
                continue;
            }
            let quoted = path.replace('\'', "'\\''");
            let cmd = format!("\\builtin cd -- '{quoted}'");
            if clean(&cmd) {
                out.push((cmd, label.to_owned()));
            } else {
                skipped += 1;
            }
        }
        if skipped > 0 {
            for (_, label) in &mut out {
                *label = format!("Skipped {skipped} unavailable, {label}");
            }
        }
        out
    }
}
