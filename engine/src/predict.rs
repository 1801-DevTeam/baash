// SPDX-License-Identifier: GPL-3.0-or-later
//! Rank complete commands for review, never splice learned values into a line.
use crate::{
    context,
    history::{self, Entry},
    project::Choices,
    Engine,
};
use std::collections::HashMap;
use std::path::Path;

#[derive(Default)]
struct Evidence {
    count: usize,
    newest: usize,
    location: usize,
    failed: bool,
}

impl Engine {
    pub fn predict(&self, prefix: &str) -> Choices {
        if self.private
            || (prefix.is_empty() && self.last.is_empty())
            || (!prefix.is_empty() && !history::allowed(&self.cfg, prefix))
        {
            return vec![];
        }
        let cwd = Path::new(&self.cwd);
        let package = context::roots(cwd).package;
        let saved;
        let rows: Vec<&Entry> = if self.cfg.history {
            let Ok(entries) = history::project(package, self.cfg.retention.min(2048), true) else {
                return vec![];
            };
            saved = entries;
            saved.iter().collect()
        } else {
            self.recent.iter().collect()
        };
        // Input is newest first. Link only adjacent commands within one session.
        // Another terminal can have written between two rows in this one.
        let mut next = HashMap::new();
        let mut evidence = HashMap::<&str, Evidence>::new();
        let mut latest = HashMap::new();
        for (index, &row) in rows.iter().enumerate() {
            let valid = Path::new(&row.cwd).starts_with(package)
                && history::allowed(&self.cfg, &row.command);
            let session = row.session.as_str();
            if !valid {
                next.remove(session);
                continue;
            }
            latest.entry(row.command.as_str()).or_insert(row.status);
            let candidate = if prefix.is_empty() {
                let future = next.insert(session, (index, row));
                if row.command != self.last {
                    continue;
                }
                let Some(future) = future else { continue };
                future
            } else {
                if row.command.len() <= prefix.len() || !row.command.starts_with(prefix) {
                    continue;
                }
                (index, row)
            };
            let (rank, r) = candidate;
            let stat = evidence.entry(&r.command).or_insert_with(|| Evidence {
                newest: rank,
                failed: latest.get(r.command.as_str()) != Some(&0),
                ..Default::default()
            });
            if r.status != 0 {
                continue;
            }
            stat.count += 1;
            stat.newest = stat.newest.min(rank);
            let location = usize::from(r.cwd == self.cwd) * 2
                + usize::from(!self.branch.is_empty() && self.branch == r.branch);
            stat.location = stat.location.max(location);
        }
        let mut choices = Vec::new();
        for (cmd, stat) in evidence {
            if stat.failed || stat.count == 0 {
                continue;
            }
            let why = ["package", "branch", "directory", "directory and branch"][stat.location];
            let score =
                stat.location * 8 + stat.count.min(8) * 2 + 8usize.saturating_sub(stat.newest / 4);
            choices.push((
                std::cmp::Reverse(score),
                stat.newest,
                cmd,
                format!("{why}, {} successful", stat.count),
            ));
        }
        choices.sort_unstable();
        choices
            .into_iter()
            .take(50)
            .map(|(_, _, cmd, label)| (cmd.to_owned(), label))
            .collect()
    }
}
