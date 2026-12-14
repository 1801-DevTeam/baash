// SPDX-License-Identifier: GPL-3.0-or-later
use serde::{Deserialize, Serialize};
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

pub fn location(kind: &str, fallback: &str) -> PathBuf {
    env::var_os(kind)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| {
            env::var_os("HOME")
                .map(PathBuf::from)
                .filter(|p| p.is_absolute())
                .map(|p| p.join(fallback))
        })
        .unwrap_or_else(|| PathBuf::from("/dev/null"))
        .join("baash")
}
pub fn directory() -> PathBuf {
    location("XDG_CONFIG_HOME", ".config")
}
pub fn data() -> PathBuf {
    location("XDG_DATA_HOME", ".local/share")
}
pub fn read(path: &Path) -> io::Result<String> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("expected regular file"));
    }
    let mut text = String::new();
    file.take(262145).read_to_string(&mut text)?;
    if text.len() > 262144 {
        return Err(io::Error::other("file over 256 KiB"));
    }
    Ok(text)
}
pub fn init() -> io::Result<()> {
    let dir = directory();
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    let path = dir.join("config.toml");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&path)?;
    let template = include_str!("../../docs/config.toml");
    #[cfg(any(target_os = "cygwin", target_os = "macos"))]
    let template = template.replace("theme = \"ember\"", "theme = \"glacial\"");
    file.write_all(template.as_bytes())?;
    println!(
        "Created {:?}. SQLite history is enabled for new sessions.",
        path
    );
    Ok(())
}
#[derive(Deserialize, Serialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub label: String,
    pub command: String,
    pub marker: Option<String>,
    pub on: Option<String>,
}
#[derive(Deserialize, Serialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub struct Plugin {
    #[serde(default)]
    pub widgets: Vec<crate::widgets::Widget>,
    pub api: u32,
    #[serde(default)]
    pub commands: Vec<Item>,
    #[serde(default)]
    pub snippets: Vec<Item>,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct TestOverride {
    pub package: PathBuf,
    pub command: String,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct ContextRule {
    when: String,
    branch: Option<bool>,
    exit_status: Option<bool>,
    suggest_from: Option<Source>,
    actions: Option<Vec<Item>>,
}
#[derive(Clone, Copy, Debug, Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    #[default]
    Both,
    Bash,
    Baash,
    Off,
}
#[derive(Deserialize, Debug)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    pub appearance: crate::appearance::Appearance,
    pub history: bool,
    pub retention: usize,
    pub suggestions: bool,
    pub highlight: bool,
    pub menus: bool,
    pub snippets: Vec<Item>,
    pub completions: std::collections::BTreeMap<String, Vec<crate::catalog::Item>>,
    pub patterns: std::collections::BTreeMap<String, String>,
    pub bookmarks: std::collections::BTreeMap<String, String>,
    pub exclude: Vec<String>,
    pub test_overrides: Vec<TestOverride>,
    pub contexts: Vec<ContextRule>,
    pub suggest_from: Source,
    #[serde(skip)]
    pub matched: Vec<String>,
    #[serde(skip)]
    pub actions: Vec<Item>,
    #[serde(skip)]
    pub plugins: Vec<(String, Plugin)>,
    #[serde(skip)]
    pub widgets: Vec<crate::widgets::Widget>,
    #[serde(skip)]
    pub warnings: Vec<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Default::default(),
            history: false,
            retention: 50000,
            suggestions: true,
            highlight: true,
            menus: true,
            snippets: vec![],
            completions: Default::default(),
            patterns: Default::default(),
            bookmarks: Default::default(),
            exclude: vec![],
            test_overrides: vec![],
            contexts: vec![],
            suggest_from: Source::Both,
            matched: vec![],
            actions: vec![],
            plugins: vec![],
            widgets: vec![],
            warnings: vec![],
        }
    }
}
fn parse<T: serde::de::DeserializeOwned>(p: &Path) -> io::Result<T> {
    toml::from_str(&read(p)?).map_err(|e| {
        io::Error::other(format!(
            "invalid TOML near byte {}",
            e.span().map_or(0, |s| s.start)
        ))
    })
}
impl Settings {
    pub fn load() -> Self {
        let dir = directory();
        let mut cfg: Self = match parse(&dir.join("config.toml")) {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Self::default(),
            Err(e) => Self {
                warnings: vec![format!("config.toml: {e}")],
                ..Self::default()
            },
        };
        // Pure startup policy. A later matching rule overrides only fields
        // it names. Never enable history as a consequence of a context.
        for rule in std::mem::take(&mut cfg.contexts) {
            let present = |k: &str| env::var_os(k).is_some_and(|s| !s.is_empty());
            let matches = match rule.when.as_str() {
                "ssh" => ["SSH_CONNECTION", "SSH_TTY", "SSH_CLIENT"]
                    .iter()
                    .any(|k| present(k)),
                "venv" => present("VIRTUAL_ENV") || present("CONDA_PREFIX"),
                "container" => present("container"),
                "development" | "staging" | "production" => {
                    env::var("BAASH_TARGET").is_ok_and(|s| s == rule.when)
                }
                _ => {
                    cfg.warnings.push("Unknown context. Use ssh, container, venv, development, staging or production".into());
                    false
                }
            };
            if !matches {
                continue;
            }
            cfg.matched.push(rule.when);
            if let Some(v) = rule.branch {
                cfg.appearance.branch = v
            }
            if let Some(v) = rule.exit_status {
                cfg.appearance.exit_status = v
            }
            if let Some(v) = rule.suggest_from {
                cfg.suggest_from = v
            }
            if let Some(v) = rule.actions {
                cfg.actions = v
            }
        }
        cfg.appearance.resolve(&mut cfg.warnings);
        cfg.retention = cfg.retention.clamp(1, 1000000);
        if env::var("BAASH_HISTORY").as_deref() == Ok("0") {
            cfg.history = false
        }
        let plugins = dir.join("plugins");
        if env::var("BAASH_PLUGINS").as_deref() != Ok("0") && plugins.is_dir() {
            match crate::worker::request(40, -1, || load_plugins(&plugins)) {
                Ok((loaded, warnings)) => {
                    cfg.plugins = loaded;
                    cfg.warnings.extend(warnings);
                    crate::widgets::resolve(&mut cfg);
                }
                Err(_) => cfg.warnings.push(
                    "Plugin lookup timed out or unavailable. Continuing without plugins".into(),
                ),
            }
        }
        cfg
    }
}

fn load_plugins(dir: &Path) -> (Vec<(String, Plugin)>, Vec<String>) {
    let mut loaded = vec![];
    let mut warnings = vec![];
    if let Ok(files) = fs::read_dir(dir) {
        let mut paths: Vec<_> = files
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|s| s == "toml"))
            .take(33)
            .collect();
        if paths.len() > 32 {
            return (
                loaded,
                vec!["More than 32 plugin files. No plugins loaded".into()],
            );
        }
        paths.sort();
        for p in paths {
            let name = p
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string();
            match crate::extensions::load(&p) {
                Ok(v) if v.api != 1 => warnings.push(format!("{name}: expected api = 1")),
                Ok(v) if crate::widgets::validate(&v) => loaded.push((name, v)),
                Ok(_) => warnings.push(format!("{name}: invalid widget. Plugin disabled")),
                Err(e) => warnings.push(format!("{name}: {e}")),
            }
        }
    }
    (loaded, warnings)
}
