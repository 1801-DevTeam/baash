// SPDX-License-Identifier: GPL-3.0-or-later
//! Optional full-screen edit. No history, startup files or command execution.
use std::{
    ffi::{c_char, CStr, CString},
    fs::File,
    io::{self, Read, Seek, Write},
    os::fd::FromRawFd,
    process::Command,
};

// Only the synchronous editor inherits these anonymous files. Even an
// abrupt terminal close cannot leave a named copy of the user's draft.
#[cfg(not(any(target_os = "cygwin", target_os = "macos")))]
fn scratch(bytes: &[u8]) -> io::Result<(File, String)> {
    let fd = unsafe { libc::memfd_create(c"baash-edit".as_ptr(), 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut file = unsafe { File::from_raw_fd(fd) };
    file.write_all(bytes)?;
    file.rewind()?;
    Ok((file, format!("/proc/self/fd/{fd}")))
}

// Darwin and MSYS duplicate open descriptors via /dev/fd. Remove the empty
// scratch file before writing anything, including private drafts.
#[cfg(any(target_os = "cygwin", target_os = "macos"))]
fn scratch(bytes: &[u8]) -> io::Result<(File, String)> {
    use std::os::unix::ffi::OsStrExt;
    let path = std::env::temp_dir().join("baash-edit-XXXXXX");
    let mut name = CString::new(path.as_os_str().as_bytes())?.into_bytes_with_nul();
    let fd = unsafe { libc::mkstemp(name.as_mut_ptr().cast()) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let mut file = unsafe { File::from_raw_fd(fd) };
    if unsafe { libc::unlink(name.as_ptr().cast()) } != 0 {
        return Err(io::Error::last_os_error());
    }
    file.write_all(bytes)?;
    file.rewind()?;
    Ok((file, format!("/dev/fd/{fd}")))
}

fn edit(input: &str, point: usize) -> io::Result<Option<String>> {
    if input.len() > 65536 || !input.is_char_boundary(point) || input.contains('\r') {
        return Err(io::Error::other(
            "Expected a UTF-8 draft up to 64 KiB with LF line endings",
        ));
    }
    let (_draft, src) = scratch(format!("{input}\n").as_bytes())?;
    let (_config, script) = scratch(include_bytes!("editor.vim"))?;
    let (mut output, dest) = scratch(&[])?;
    let before = &input[..point];
    let row = 1 + before.bytes().filter(|c| *c == b'\n').count();
    let col = 1 + before.rsplit('\n').next().unwrap().len();
    let status = Command::new("/usr/bin/vim")
        .current_dir("/")
        .env_clear()
        .env("HOME", "/dev/null")
        .env("BAASH_EDIT_RESULT", dest)
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", std::env::var("TERM").unwrap_or_default())
        .env("LC_ALL", if cfg!(target_os = "macos") { "en_US.UTF-8" } else { "C.UTF-8" })
        .args([
            "-Nu",
            "NONE",
            "-i",
            "NONE",
            "-n",
            "-X",
            "--noplugin",
            "-Z",
            "--cmd",
            "set nomodeline nobackup nowritebackup noundofile fileformats=unix",
            "-S",
            &script,
            "-c",
            &format!("call cursor({row},{col})"),
            "--",
            &src,
        ])
        .status()?;
    if !status.success() {
        return if status.code() == Some(3) {
            Ok(None)
        } else {
            Err(io::Error::other("Vim exited without acceptance"))
        };
    }
    let mut text = String::new();
    output.rewind()?;
    output.take(65538).read_to_string(&mut text)?;
    if text.is_empty() {
        return Ok(None);
    }
    let Some(text) = text.strip_suffix('\n') else {
        return Err(io::Error::other("Incomplete editor result"));
    };
    if text.len() > 65536
        || text
            .chars()
            .any(|c| c.is_control() && !matches!(c, '\n' | '\t'))
    {
        return Err(io::Error::other(
            "Draft exceeds 64 KiB or contains control characters",
        ));
    }
    Ok((text != input).then(|| text.to_string()))
}

#[no_mangle]
pub unsafe extern "C" fn engine_editor(
    line: *const c_char,
    point: i32,
    apply: extern "C" fn(i32, i32, i32, *const c_char),
) {
    let _ = std::panic::catch_unwind(|| {
        let Ok(line) = CStr::from_ptr(line).to_str() else {
            eprintln!("Expected UTF-8 input");
            return;
        };
        match edit(line, point as usize) {
            Ok(Some(text)) => {
                let len = text.len();
                if let Ok(new) = CString::new(text) {
                    apply(0, line.len() as i32, len as i32, new.as_ptr())
                }
            }
            Ok(None) => (),
            Err(err) => eprintln!("baash: {err}. Kept the original draft."),
        }
    });
}
