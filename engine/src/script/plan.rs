// SPDX-License-Identifier: GPL-3.0-or-later
//! One explicit, descriptor-relative operation. No command simulation.
use super::*;
use std::{
    ffi::CString,
    fs::{File, OpenOptions},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::{
            ffi::OsStrExt,
            fs::{MetadataExt, OpenOptionsExt},
        },
    },
    path::Path as FsPath,
};

pub(super) struct Directory {
    original: PathBuf,
    parent: File,
    name: CString,
    observed: Option<File>,
    pub summary: String,
}

fn stale(p: usize) -> Error {
    error(
        "B2601",
        p,
        "Directory or parent changed. Preview again before applying",
    )
}

fn observe(parent: &File, name: &CString, p: usize) -> Result<Option<File>> {
    let fd = unsafe {
        libc::openat(
            parent.as_raw_fd(),
            name.as_ptr(),
            libc::O_DIRECTORY | libc::O_PATH | libc::O_NOFOLLOW | libc::O_CLOEXEC,
        )
    };
    if fd >= 0 {
        return Ok(Some(unsafe { File::from_raw_fd(fd) }));
    }
    let e = io::Error::last_os_error();
    match e.raw_os_error() {
        Some(libc::ENOENT) => Ok(None),
        Some(libc::ENOTDIR | libc::ELOOP) => Err(error(
            "B2601",
            p,
            "Target conflicts with a file or symbolic link",
        )),
        _ => Err(ioerr(p, e)),
    }
}
fn same(a: &File, b: &File, p: usize) -> Result<bool> {
    let a = a.metadata().map_err(|e| ioerr(p, e))?;
    let b = b.metadata().map_err(|e| ioerr(p, e))?;
    Ok((a.dev(), a.ino()) == (b.dev(), b.ino()))
}
fn open(dir: &FsPath, p: usize) -> Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_PATH | libc::O_DIRECTORY)
        .open(dir)
        .map_err(|e| ioerr(p, e))
}
fn context() -> String {
    let mut host = [0u8; 256];
    let host = if unsafe { libc::gethostname(host.as_mut_ptr().cast(), host.len()) } == 0 {
        String::from_utf8_lossy(host.split(|&v| v == 0).next().unwrap_or_default()).into_owned()
    } else {
        "unknown".into()
    };
    let session = if std::env::var_os("SSH_CONNECTION").is_some() {
        "SSH_CONNECTION set"
    } else {
        "SSH unknown"
    };
    format!("host {host:?}, uid {}, {session}", unsafe {
        libc::geteuid()
    })
}
impl Directory {
    pub fn preview(path: PathBuf, p: usize) -> Result<Self> {
        let bad = || {
            error(
                "B2601",
                p,
                "Specify one named directory beneath an existing parent",
            )
        };
        let leaf = path.file_name().ok_or_else(bad)?;
        if path
            .as_os_str()
            .as_bytes()
            .split(|&b| b == b'/')
            .rev()
            .find(|s| !s.is_empty())
            != Some(leaf.as_bytes())
        {
            return Err(bad());
        }
        let name = CString::new(leaf.as_bytes()).map_err(|_| bad())?;
        let original = std::env::current_dir()
            .map_err(|e| ioerr(p, e))?
            .join(path.parent().ok_or_else(bad)?);
        let parent = open(&original, p)?;
        let canonical = original.canonicalize().map_err(|e| ioerr(p, e))?;
        if !same(&parent, &open(&canonical, p)?, p)? {
            return Err(stale(p));
        }
        let observed = observe(&parent, &name, p)?;
        let action = if observed.is_some() {
            "Already a directory, no change"
        } else {
            "Create one directory (0700 subject to umask)"
        };
        let summary = format!("{} | {action} | {:?}", context(), canonical.join(leaf));
        Ok(Self {
            original,
            parent,
            name,
            observed,
            summary,
        })
    }
    pub fn apply(&self, p: usize) -> Result<String> {
        let current = open(&self.original, p).map_err(|_| stale(p))?;
        if !same(&self.parent, &current, p)? {
            return Err(stale(p));
        }
        let now = observe(&self.parent, &self.name, p).map_err(|_| stale(p))?;
        match (&self.observed, now) {
            (Some(old), Some(new)) if same(old, &new, p)? => Ok("Unchanged".into()),
            (None, None) => {
                // mkdirat on a pinned parent never follows a replacement at
                // the final component and never overwrites an existing entry.
                if unsafe { libc::mkdirat(self.parent.as_raw_fd(), self.name.as_ptr(), 0o700) } == 0
                {
                    Ok("Created".into())
                } else {
                    let e = io::Error::last_os_error();
                    if e.kind() == io::ErrorKind::AlreadyExists {
                        Err(stale(p))
                    } else {
                        Err(ioerr(p, e))
                    }
                }
            }
            _ => Err(stale(p)),
        }
    }
}
