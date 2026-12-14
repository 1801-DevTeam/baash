// SPDX-License-Identifier: GPL-3.0-or-later
//! Local declarative extension snapshots. Only explicit CLI operations write.
use crate::{
    history::clean,
    settings::{self, Plugin},
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    os::{fd::AsRawFd, unix::fs::DirBuilderExt, unix::fs::OpenOptionsExt},
    path::Path,
};

const HEADER: &str = "# baash-pin-v1 ";
fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text))
}
fn invalid(msg: &str) -> io::Error {
    io::Error::other(msg.to_string())
}
fn verify<'a>(text: &'a str, hash: &str) -> io::Result<&'a str> {
    if digest(text) != hash {
        return Err(invalid("Pin mismatch. Inspect the file again."));
    }
    Ok(text)
}
fn unpack(text: &str) -> io::Result<&str> {
    let (pin, body) = text
        .strip_prefix(HEADER)
        .and_then(|x| x.split_once('\n'))
        .ok_or_else(|| invalid("Unmanaged plugin. Keep the original file."))?;
    verify(body, pin)
}
pub(super) fn load(path: &Path) -> io::Result<Plugin> {
    let text = settings::read(path)?;
    let body = if text.starts_with(HEADER) {
        unpack(&text)?
    } else {
        &text
    };
    toml::from_str(body).map_err(|_| invalid("Invalid plugin TOML"))
}
fn inspect(text: &str) -> io::Result<Plugin> {
    if text.len() > 250 * 1024 || text.starts_with(HEADER) {
        return Err(invalid("Expected unpinned source up to 250 KiB"));
    }
    let plugin: Plugin = toml::from_str(text).map_err(|_| invalid("Invalid plugin TOML"))?;
    if plugin.api != 1
        || !crate::widgets::validate(&plugin)
        || plugin.commands.len() + plugin.snippets.len() > 128
        || plugin.commands.iter().chain(&plugin.snippets).any(|p| {
            !clean(&p.command)
                || !clean(&p.label)
                || p.marker
                    .as_ref()
                    .is_some_and(|s| !clean(s) || s.contains('/') || s == "..")
                || p.on.as_ref().is_some_and(|s| !clean(s))
        })
    {
        return Err(invalid("Unsupported API or invalid plugin entry"));
    }
    Ok(plugin)
}
fn describe(body: &str) -> io::Result<serde_json::Value> {
    Ok(serde_json::json!({"sha256":digest(body),"plugin":inspect(body)?}))
}

fn directory(path: &Path) -> io::Result<()> {
    fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(path)?;
    if !path.symlink_metadata()?.is_dir() {
        return Err(invalid("Expected a directory without a link"));
    }
    Ok(())
}
fn atomic(path: &Path, text: &str, replace: bool) -> io::Result<()> {
    let temp = path.with_extension(format!("tmp-{}", std::process::id()));
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)?;
    let result = (|| {
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        if replace {
            fs::rename(&temp, path)
        } else {
            fs::hard_link(&temp, path)
        }
    })();
    if !replace || result.is_err() {
        let _ = fs::remove_file(temp);
    }
    result
}
fn checked_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
}
pub fn command(args: &[&str]) -> io::Result<()> {
    let usage = || {
        invalid("Use --plugin inspect FILE | review NAME FILE | install NAME FILE PIN | update NAME OLD_PIN FILE PIN | remove NAME PIN | restore NAME PIN")
    };
    if let ["inspect", file] = args {
        println!("{}", describe(&settings::read(Path::new(file))?)?);
        return Ok(());
    }
    let [action, name, rest @ ..] = args else {
        return Err(usage());
    };
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
    {
        return Err(invalid("Expected a short plugin name"));
    }
    let base = settings::directory();
    let dir = base.join("plugins");
    let cache = base.join("plugin-snapshots");
    let active = dir.join(format!("{name}.toml"));
    if let ("review", [file]) = (*action, rest) {
        let now = settings::read(&active)?;
        let new = settings::read(Path::new(file))?;
        println!(
            "{}",
            serde_json::json!({"current":describe(unpack(&now)?)?,"proposed":describe(&new)?})
        );
        return Ok(());
    }
    let (previous, source, pin) = match (*action, rest) {
        ("install", [file, hash]) => (None, Some(*file), *hash),
        ("update", [old, file, hash]) => (Some(*old), Some(*file), *hash),
        ("remove", [old]) => (Some(*old), None, *old),
        ("restore", [hash]) => (None, None, *hash),
        _ => return Err(usage()),
    };
    if !checked_hash(pin) {
        return Err(invalid("Expected SHA-256 pin"));
    }
    directory(&base)?;
    directory(&dir)?;
    let lock = fs::File::open(&dir)?;
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(invalid("Plugin directory busy"));
    }
    if let Some(old) = previous {
        verify(unpack(&settings::read(&active)?)?, old)?;
    } else {
        if active.try_exists()? {
            return Err(invalid("Name already installed. Use review and update."));
        }
        if fs::read_dir(&dir)?
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "toml"))
            .take(32)
            .count()
            >= 32
        {
            return Err(invalid("Plugin limit reached"));
        }
    }
    if *action == "remove" {
        fs::remove_file(active)?;
    } else {
        directory(&cache)?;
        let snapshot = cache.join(pin);
        let text = settings::read(source.map(Path::new).unwrap_or(&snapshot))?;
        verify(&text, pin)?;
        inspect(&text)?;
        if snapshot.try_exists()? {
            verify(&settings::read(&snapshot)?, pin)?;
        } else {
            atomic(&snapshot, &text, false)?;
        }
        atomic(
            &active,
            &format!("{HEADER}{pin}\n{text}"),
            previous.is_some(),
        )?;
    }
    println!("{name}  {pin}  {action} complete. Open a new shell.");
    Ok(())
}
