// SPDX-License-Identifier: GPL-3.0-or-later
//! Static, per-session widgets. Nothing here evaluates provider code.
use crate::{
    history,
    settings::{Plugin, Settings},
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
pub enum Widget {
    Highlight { key: String },
    Help { key: String, text: String },
    Suggest { key: String, text: String },
    Complete { key: String, text: String },
    Prompt { text: String },
}
use Widget::*;

impl Widget {
    fn identity(&self) -> (u8, &str) {
        match self {
            Highlight { key } => (0, key),
            Help { key, .. } => (1, key),
            Suggest { key, .. } => (2, key),
            Complete { text, .. } => (3, text),
            Prompt { .. } => (4, "prompt"),
        }
    }
    fn valid(&self) -> bool {
        let short = |s: &str| history::clean(s) && s.len() <= 128;
        match self {
            Highlight { key } => {
                short(key)
                    && key
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c))
            }
            Help { key, text } => short(key) && history::clean(text) && text.len() <= 256,
            Complete { key, text } | Suggest { key, text } => {
                short(key)
                    && history::clean(text)
                    && text.starts_with(key)
                    && text.len() > key.len()
            }
            Prompt { text } => {
                text.len() <= 24
                    && short(text)
                    && text
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b" _.-".contains(&c))
            }
        }
    }
}
pub fn validate(p: &Plugin) -> bool {
    p.widgets.len() <= 64 && p.widgets.iter().all(Widget::valid)
}
pub fn resolve(cfg: &mut Settings) {
    let mut keys = HashSet::new();
    for (name, plugin) in &cfg.plugins {
        for rule in &plugin.widgets {
            if cfg.widgets.len() >= 128 {
                cfg.warnings.push("Widget limit reached".into());
                return;
            }
            if !keys.insert(rule.identity()) {
                cfg.warnings
                    .push(format!("{name}: duplicate widget ignored"));
                continue;
            }
            if matches!(rule,Suggest{text,..}|Complete{text,..} if !history::allowed(cfg,text)) {
                cfg.warnings
                    .push(format!("{name}: excluded widget ignored"));
                continue;
            }
            cfg.widgets.push(rule.clone());
        }
    }
}
impl Settings {
    pub fn suggestion(&self, line: &str) -> Option<&str> {
        self.widgets.iter().find_map(|rule| match rule {
            Suggest { key, text }
                if line.starts_with(key) && text.starts_with(line) && text.len() > line.len() =>
            {
                Some(text.as_str())
            }
            _ => None,
        })
    }
    pub fn help(&self, line: &str, point: usize) -> Option<&str> {
        let left = line.get(..point)?;
        let token = &line[..left.len()
            + line[point..]
                .find(char::is_whitespace)
                .unwrap_or(line.len() - point)];
        self.widgets.iter().find_map(|rule| match rule {
            Help { key, text } if token == key => Some(text.as_str()),
            _ => None,
        })
    }
    pub fn section(&self) -> Option<&str> {
        self.widgets.iter().find_map(|rule| match rule {
            Prompt { text } => Some(text.as_str()),
            _ => None,
        })
    }
}
