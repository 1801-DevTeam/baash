// SPDX-License-Identifier: GPL-3.0-or-later
//! Isolate optional I/O from the single-threaded shell. Each request gets
//! a private snapshot and channel. No shared locks, timer or idle thread.
use serde::{de::DeserializeOwned, Serialize};
use std::{
    cell::Cell,
    io::{Read, Write},
    os::fd::AsRawFd,
    time::{Duration, Instant},
};

thread_local! {
    static GENERATION: Cell<u64> = const { Cell::new(0) };
    #[cfg(not(target_os = "macos"))]
    static RETIRING: Cell<i32> = const { Cell::new(0) };
}

// Darwin can report a killed lookup after the bounded reap window.
// Bash may reap it after SIGCHLD is unblocked. Match only this process's
// private child and consume the marker before its PID can be reused.
// The handler must not access TLS, allocate, lock, or run destructors.
#[cfg(target_os = "macos")]
mod darwin {
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

    static RETIRING: AtomicU64 = AtomicU64::new(0);

    fn key(pid: i32) -> u64 {
        ((unsafe { libc::getpid() } as u64) << 32) | pid as u32 as u64
    }

    pub fn pending() -> i32 {
        let pair = RETIRING.load(Relaxed);
        if pair >> 32 == key(0) >> 32 { pair as i32 } else { 0 }
    }

    pub fn mark(pid: i32) {
        RETIRING.store(key(pid), Relaxed);
    }

    #[no_mangle]
    pub extern "C" fn engine_private_child(pid: i32, finished: i32) -> i32 {
        let expected = key(pid);
        if RETIRING.load(Relaxed) != expected {
            return 0;
        }
        if finished != 0 {
            RETIRING.store(0, Relaxed);
        }
        1
    }
}

const MAX_REPLY: usize = 8 * 1024 * 1024;

#[derive(Debug, PartialEq)]
pub enum Failure {
    Input,
    Unavailable,
}
use Failure::*;

// Linux clone with no exit signal keeps internal requests out of Bash's
// waitpid(-1), job list, $? and CHLD traps. No CLONE_VM or CLONE_FILES.
// This is the fork-like, same-stack form on Linux x86-64 only. Keep the
// shell single threaded. A future threaded host needs an exec boundary.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn spawn(f: impl FnOnce()) -> Result<i32, Failure> {
    unsafe {
        let mut all = std::mem::zeroed();
        let mut old = std::mem::zeroed();
        libc::sigfillset(&mut all);
        if libc::sigprocmask(libc::SIG_BLOCK, &all, &mut old) != 0 {
            return Err(Unavailable);
        }
        let owner = libc::getpid();
        let pid = libc::syscall(libc::SYS_clone, 0usize, 0usize, 0usize, 0usize, 0usize) as i32;
        if pid == 0 {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
            if libc::getppid() == owner {
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
            }
            libc::_exit(0)
        }
        libc::sigprocmask(libc::SIG_SETMASK, &old, std::ptr::null_mut());
        if pid < 0 {
            Err(Unavailable)
        } else {
            Ok(pid)
        }
    }
}

// Block Bash's SIGCHLD reaper while a private picker child is
// outstanding. Restore the exact previous mask on every return path.
#[cfg(any(target_os = "cygwin", target_os = "macos"))]
struct Mask(libc::sigset_t);
#[cfg(any(target_os = "cygwin", target_os = "macos"))]
impl Mask {
    fn block() -> Result<Self, Failure> {
        unsafe {
            let mut set = std::mem::zeroed();
            let mut old = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, libc::SIGCHLD);
            if libc::sigprocmask(libc::SIG_BLOCK, &set, &mut old) != 0 {
                return Err(Unavailable);
            }
            Ok(Self(old))
        }
    }
}
#[cfg(any(target_os = "cygwin", target_os = "macos"))]
impl Drop for Mask {
    fn drop(&mut self) {
        unsafe { libc::sigprocmask(libc::SIG_SETMASK, &self.0, std::ptr::null_mut()); }
    }
}
#[cfg(any(target_os = "cygwin", target_os = "macos"))]
fn spawn(f: impl FnOnce()) -> Result<i32, Failure> {
    unsafe {
        match libc::fork() {
            -1 => Err(Unavailable),
            0 => {
                let mut all = std::mem::zeroed();
                libc::sigfillset(&mut all);
                libc::sigprocmask(libc::SIG_BLOCK, &all, std::ptr::null_mut());
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
                libc::_exit(0)
            }
            pid => Ok(pid),
        }
    }
}

#[cfg(not(any(target_os = "cygwin", target_os = "macos", all(target_os = "linux", target_arch = "x86_64"))))]
fn spawn(_: impl FnOnce()) -> Result<i32, Failure> {
    Err(Unavailable)
}

fn retired(pid: i32) -> bool {
    if pid == 0 {
        return true;
    }
    #[cfg(any(target_os = "cygwin", target_os = "macos"))]
    let flags = libc::WNOHANG;
    #[cfg(not(any(target_os = "cygwin", target_os = "macos")))]
    let flags = libc::WNOHANG | libc::__WCLONE;
    let result = unsafe { libc::waitpid(pid, std::ptr::null_mut(), flags) };
    result == pid
        || (result < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ECHILD))
}

struct Child(i32);
impl Drop for Child {
    fn drop(&mut self) {
        if !retired(self.0) {
            unsafe {
                libc::kill(self.0, libc::SIGKILL);
            }
            // Never block waiting for a process in an uninterruptible
            // filesystem call. Admit no more requests until it retires.
            let until = Instant::now() + Duration::from_micros(300);
            while Instant::now() < until {
                if retired(self.0) {
                    return;
                }
                std::thread::yield_now();
            }
            #[cfg(target_os = "macos")]
            darwin::mark(self.0);
            #[cfg(not(target_os = "macos"))]
            RETIRING.set(self.0);
        }
    }
}

pub fn request<T: Serialize + DeserializeOwned>(
    ms: u64,
    input: i32,
    work: impl FnOnce() -> T,
) -> Result<T, Failure> {
    #[cfg(any(target_os = "cygwin", target_os = "macos"))]
    let _mask = Mask::block()?;
    #[cfg(target_os = "cygwin")]
    let ms = ms.max(180);
    #[cfg(not(target_os = "cygwin"))]
    let start = Instant::now();
    #[cfg(target_os = "macos")]
    let pending = darwin::pending();
    // A just-finished lookup may still be leaving the kernel when
    // typeahead submits the next command. Let it retire within the
    // existing deadline. Never start overlapping workers or delay input.
    #[cfg(target_os = "macos")]
    while !retired(pending) {
        if input >= 0 || start.elapsed() >= Duration::from_millis(ms.min(4)) {
            return Err(Unavailable);
        }
        std::thread::sleep(Duration::from_micros(100));
    }
    #[cfg(not(target_os = "macos"))]
    if !retired(RETIRING.get()) {
        return Err(Unavailable);
    }
    #[cfg(target_os = "macos")]
    darwin::mark(0);
    #[cfg(not(target_os = "macos"))]
    RETIRING.set(0);
    let id = GENERATION.get().wrapping_add(1);
    GENERATION.set(id);
    #[cfg(target_os = "cygwin")]
    let (mut reader, mut writer) = std::io::pipe().map_err(|_| Unavailable)?;
    #[cfg(not(target_os = "cygwin"))]
    let (mut reader, mut writer) = std::os::unix::net::UnixStream::pair().map_err(|_| Unavailable)?;
    let _child = Child(spawn(move || {
        let Ok(bytes) = serde_json::to_vec(&(id, work())) else {
            return;
        };
        if bytes.len() <= MAX_REPLY {
            let _ = writer.write_all(&bytes);
        }
    })?);
    // A cold MSYS fork can exceed the entire I/O budget. Begin the
    // receive deadline once the child exists and can be cancelled.
    #[cfg(target_os = "cygwin")]
    let start = Instant::now();
    let mut bytes = Vec::new();
    let mut chunk = [0; 16384];
    loop {
        let Some(left) = Duration::from_millis(ms).checked_sub(start.elapsed()) else {
            return Err(Unavailable);
        };
        let mut fds = [
            libc::pollfd {
                fd: reader.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: input,
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        let n = unsafe { libc::poll(fds.as_mut_ptr(), 2, left.as_millis() as i32 + 1) };
        if n < 0 && std::io::Error::last_os_error().kind() == std::io::ErrorKind::Interrupted {
            // Return to Readline so it can process the pending signal.
            return Err(Unavailable);
        }
        if n <= 0 {
            return Err(Unavailable);
        }
        if fds[1].revents != 0 {
            return Err(Input);
        }
        let n = reader.read(&mut chunk).map_err(|_| Unavailable)?;
        if n == 0 {
            break;
        }
        if bytes.len() + n > MAX_REPLY {
            return Err(Unavailable);
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
    let (received, value): (u64, T) = serde_json::from_slice(&bytes).map_err(|_| Unavailable)?;
    if received == id && GENERATION.get() == id {
        Ok(value)
    } else {
        Err(Unavailable)
    }
}
