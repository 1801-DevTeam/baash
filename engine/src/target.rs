// SPDX-License-Identifier: GPL-3.0-or-later
//! Observations only. No network probes, container clients or VCS commands.
use crate::{context, history::clean, project};
use std::{env, path::Path};

pub fn label(value: &str) -> &'static str {
    match value {
        "production" => "PRODUCTION",
        "staging" => "STAGING",
        "development" => "DEVELOPMENT",
        _ => "unknown",
    }
}
fn present(name: &str) -> bool {
    env::var_os(name).is_some_and(|s| !s.is_empty())
}
fn transport() -> &'static str {
    if present("SSH_CONNECTION") {
        "SSH (SSH_CONNECTION)"
    } else if present("SSH_TTY") {
        "SSH (SSH_TTY)"
    } else if present("SSH_CLIENT") {
        "SSH (SSH_CLIENT)"
    } else {
        "unknown (no SSH indicator)"
    }
}
fn host() -> String {
    let mut name = [0u8; 256];
    if unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len()) } == 0 {
        if let Ok(s) = std::str::from_utf8(name.split(|&v| v == 0).next().unwrap_or_default()) {
            if clean(s) {
                return s.into();
            }
        }
    }
    "unknown".into()
}
fn container() -> &'static str {
    if present("container") {
        "possible (container environment variable)"
    } else if Path::new("/run/.containerenv").is_file() {
        "possible (/run/.containerenv)"
    } else if Path::new("/.dockerenv").is_file() {
        "possible (/.dockerenv)"
    } else {
        "unknown (no local marker)"
    }
}
fn environment() -> String {
    for name in ["VIRTUAL_ENV", "CONDA_PREFIX"] {
        if let Some(value) = env::var_os(name) {
            if let Some(s) = Path::new(&value)
                .file_name()
                .and_then(|v| v.to_str())
                .filter(|v| clean(v) && v.len() <= 80)
            {
                return format!("{s:?} ({name})");
            }
        }
    }
    "unknown (no usable VIRTUAL_ENV or CONDA_PREFIX)".into()
}
fn target() -> &'static str {
    label(&env::var("BAASH_TARGET").unwrap_or_default())
}
pub fn summary() -> String {
    format!(
        "host {:?}, uid {}, {}, target {} (BAASH_TARGET)",
        host(),
        unsafe { libc::geteuid() },
        transport(),
        target()
    )
}
pub fn show() {
    println!("Local host   {:?} (gethostname)", host());
    println!("Effective uid   {} (geteuid)", unsafe { libc::geteuid() });
    println!("Connection   {}", transport());
    println!("Container   {}", container());
    println!("Virtual environment   {}", environment());
    println!("Target label   {} (BAASH_TARGET, user supplied)", target());
    let mut worktree = "unknown";
    let mut branch = "unknown".to_owned();
    if let Ok(cwd) = env::current_dir() {
        if let Some(root) = context::roots(&cwd).repository {
            if project::git_dir(root).is_some() {
                worktree = if root.join(".git").is_file() {
                    "linked (verified .git and gitdir links)"
                } else {
                    "main (.git directory)"
                };
                let value = project::branch(&cwd);
                if clean(&value) {
                    branch = value
                }
            }
        }
    }
    println!("Worktree   {worktree}");
    println!("Branch or revision   {branch:?} (Git HEAD)");
    println!("Indicators describe this process. Verify the destination before applying changes.");
}
