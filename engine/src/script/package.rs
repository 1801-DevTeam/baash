// SPDX-License-Identifier: GPL-3.0-or-later
//! Offline, project-local package snapshots. Loading never resolves or installs.
use super::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::fs::OpenOptionsExt,
    path::{Component, Path as FilePath},
};

const LOCK: &str = "baash.lock";
const CACHE: &str = ".baash-cache.json";
const MANIFEST: &str = "baash.toml";
const MAX: usize = 4 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    package: Identity,
    #[serde(default)]
    dependencies: BTreeMap<String, Dependency>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Identity {
    name: String,
    edition: u32,
    version: Option<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dependency {
    path: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Snapshot {
    manifest: String,
    source: String,
}
type Bundle = BTreeMap<String, Snapshot>;

#[derive(Default)]
pub(super) struct Graph {
    modules: Bundle,
    links: BTreeMap<(String, String), String>,
    entries: BTreeMap<String, serde_json::Value>,
    bytes: usize,
}

fn problem(msg: impl Into<String>) -> Error {
    error("B1301", 0, msg)
}
fn load(path: &FilePath, max: usize) -> Result<String> {
    if !path
        .symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= max as u64)
    {
        return Err(problem(format!(
            "Missing, oversized or non-regular package file {path:?}"
        )));
    }
    let file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)
        .map_err(|e| problem(e.to_string()))?;
    read(file, max, 0).map_err(|_| problem(format!("Cannot read package file {path:?}")))
}
fn name_ok(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 80
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}
fn sha(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn snapshot(base: &FilePath, path: &str) -> Result<Snapshot> {
    let dir = base.join(path);
    if fs::canonicalize(&dir).ok().as_ref() != Some(&dir) {
        return Err(problem(format!(
            "Missing or linked package directory {path:?}"
        )));
    }
    Ok(Snapshot {
        manifest: load(&dir.join(MANIFEST), 65536)?,
        source: load(&dir.join("lib.baax"), 1024 * 1024)?,
    })
}
impl Graph {
    fn visit(
        &mut self,
        base: &FilePath,
        path: &str,
        expected: Option<&str>,
        data: Snapshot,
        cache: &mut Option<Bundle>,
        depth: usize,
    ) -> Result<()> {
        self.bytes += data.manifest.len() + data.source.len();
        if self.bytes > MAX
            || self.entries.len() >= 128
            || depth >= 24
            || path.len() > 1024
            || data.source.len() > 1024 * 1024
            || data.manifest.len() > 65536
        {
            return Err(problem("Package graph exceeds limits"));
        }
        let m: Manifest = toml::from_str(&data.manifest)
            .map_err(|_| problem(format!("Invalid {path}/{MANIFEST}")))?;
        let id = m.package;
        if id.edition != EDITION || !name_ok(&id.name) || expected.is_some_and(|n| n != id.name) {
            return Err(problem(format!(
                "Package identity or edition mismatch at {path}"
            )));
        }
        let version = id.version.as_deref().unwrap_or("local");
        if version != "local"
            && (version.len() > 64
                || version.split('.').count() != 3
                || !version
                    .split('.')
                    .all(|n| n.parse::<u32>().is_ok_and(|v| v.to_string() == n)))
        {
            return Err(problem("Expected an exact major.minor.patch version"));
        }
        let entry = json!({"name":id.name,"edition":EDITION,"version":version,"manifest_sha256":sha(&data.manifest),"source_sha256":sha(&data.source)});
        if self.entries.insert(path.into(), entry).is_some() {
            return Err(problem("Repeated package path"));
        }
        if expected.is_some() {
            self.modules.insert(path.into(), data);
        }
        for (name, dep) in m.dependencies {
            let relative = FilePath::new(&dep.path);
            if !name_ok(&name)
                || !dep.path.starts_with("./")
                || !relative
                    .components()
                    .skip(1)
                    .all(|c| matches!(c, Component::Normal(_)))
                || relative.components().count() < 2
            {
                return Err(problem(
                    "Use a named local dependency with a ./subdirectory path",
                ));
            }
            let mut child = String::from(if path == "." { "" } else { path });
            for part in relative.components().skip(1) {
                if !child.is_empty() {
                    child.push('/');
                }
                child.push_str(part.as_os_str().to_str().unwrap());
            }
            let module = match cache {
                Some(items) => items
                    .remove(&child)
                    .ok_or_else(|| problem(format!("Missing cached package {name}")))?,
                None => snapshot(base, &child)?,
            };
            self.links
                .insert((path.into(), name.clone()), child.clone());
            self.visit(base, &child, Some(&name), module, cache, depth + 1)?;
        }
        Ok(())
    }
    fn build(base: &FilePath, bundle: Option<&FilePath>) -> Result<Self> {
        let mut cache: Option<Bundle> = match bundle {
            None => None,
            Some(path) => Some(
                serde_json::from_str(&load(path, 8 * MAX)?)
                    .map_err(|_| problem("Invalid package bundle"))?,
            ),
        };
        let mut graph = Self::default();
        let data = Snapshot {
            manifest: load(&base.join(MANIFEST), 65536)?,
            source: String::new(),
        };
        graph.visit(base, ".", None, data, &mut cache, 0)?;
        if cache.is_some_and(|m| !m.is_empty()) {
            return Err(problem("Unexpected package in bundle"));
        }
        Ok(graph)
    }
    fn lock(&self) -> String {
        serde_json::to_string_pretty(&json!({"format":1,"packages":self.entries})).unwrap() + "\n"
    }
    fn verify(&self, base: &FilePath) -> Result<()> {
        if load(&base.join(LOCK), 1024 * 1024)? != self.lock() {
            return Err(problem("Package integrity mismatch. Review the manifest, dependency sources and baash.lock"));
        }
        Ok(())
    }
    pub fn open(base: &FilePath) -> Result<Self> {
        let graph = Self::build(base, Some(&base.join(CACHE)))?;
        graph.verify(base)?;
        Ok(graph)
    }
    pub fn resolve(&self, parent: &str, name: &str) -> Result<(String, String)> {
        let key = self
            .links
            .get(&(parent.into(), name.into()))
            .ok_or_else(|| problem(format!("Undeclared package {name:?}")))?;
        Ok((key.clone(), self.modules[key].source.clone()))
    }
}

fn save(path: &FilePath, text: &str) -> Result<()> {
    if path.symlink_metadata().is_ok_and(|m| !m.is_file()) {
        return Err(problem("Refusing to replace non-regular package file"));
    }
    let tmp = path.with_file_name(format!(".baash-pkg-{}", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| ioerr(0, e))?;
    let result = (|| {
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result.map_err(|e| ioerr(0, e))
}

pub fn command(args: &[&str]) -> Result<i32> {
    let base = std::env::current_dir().map_err(|e| ioerr(0, e))?;
    let (lock, bundle) = match args {
        ["lock"] => (true, None),
        ["sync", "--locked"] | ["sync", "--locked", "--offline"] => (false, None),
        ["sync", "--locked", "--offline", "--bundle", file] => (false, Some(FilePath::new(file))),
        _ => {
            return Err(problem(
                "Use pkg lock or pkg sync --locked [--offline [--bundle FILE]]",
            ))
        }
    };
    let graph = Graph::build(&base, bundle)?;
    if lock {
        save(&base.join(LOCK), &graph.lock())?;
    } else {
        graph.verify(&base)?;
        save(
            &base.join(CACHE),
            &serde_json::to_string(&graph.modules).unwrap(),
        )?;
    }
    Ok(0)
}
