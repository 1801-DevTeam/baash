// SPDX-License-Identifier: GPL-3.0-or-later
//! Direct argv execution. Only the last stdout is captured, each stderr
//! is drained independently. Never wait for a producer before its consumer.
use super::{eval::V, *};
use std::{
    ffi::OsString,
    os::{
        fd::AsRawFd,
        unix::process::{CommandExt, ExitStatusExt},
    },
    process::{Child, Command, ExitStatus, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration as Span, Instant},
};

const MAX_CAPTURE: usize = 8 * 1024 * 1024;
static INTERRUPTED: AtomicBool = AtomicBool::new(false);
extern "C" fn interrupt(_: i32) {
    INTERRUPTED.store(true, Ordering::Relaxed)
}
#[derive(Clone, Default)]
pub(super) struct Stage {
    pub args: Vec<OsString>,
    pub cwd: Option<PathBuf>,
    pub env: Vec<(String, String)>,
    pub accept: Vec<i32>,
    pub timeout: Option<Span>,
}
pub(super) fn output_type(capture: bool) -> Ty {
    let mut status = vec![("code".into(), Int), ("stages".into(), List(Box::new(Int)))];
    if capture {
        status.extend([
            ("stdout".into(), Bytes),
            ("stderr".into(), Bytes),
            ("errors".into(), List(Box::new(Bytes))),
        ])
    }
    Record(status)
}

struct Running {
    children: Vec<Child>,
    groups: bool,
    done: bool,
}
impl Drop for Running {
    fn drop(&mut self) {
        if !self.done {
            for child in &mut self.children {
                #[cfg(target_os = "cygwin")]
                if matches!(child.try_wait(), Ok(Some(_))) {
                    continue; // Already reaped. Its PID can be reused.
                }
                if self.groups {
                    // Each child is a process group leader. No terminal or parent shell
                    // is in that group. Also close descendants holding a capture open.
                    unsafe {
                        libc::kill(-(child.id() as i32), libc::SIGKILL);
                    }
                } else {
                    let _ = child.kill();
                }
            }
            for child in &mut self.children {
                let _ = child.wait();
            }
        }
    }
}
struct Pipe {
    file: Box<dyn Read>,
    fd: i32,
    bytes: Vec<u8>,
    eof: bool,
}
impl Pipe {
    fn new(file: impl Read + AsRawFd + 'static, p: usize) -> Result<Self> {
        let fd = file.as_raw_fd();
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            if flags < 0 || libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) < 0 {
                return Err(ioerr(p, io::Error::last_os_error()));
            }
        }
        Ok(Self {
            fd,
            file: Box::new(file),
            bytes: vec![],
            eof: false,
        })
    }
    fn drain(&mut self, p: usize, total: &mut usize, cap: Option<usize>) -> Result<()> {
        let mut buf = [0u8; 16384];
        match self.file.read(&mut buf) {
            Ok(0) => self.eof = true,
            Ok(n) => {
                *total += n;
                if cap.is_some_and(|max| self.bytes.len() + n > max) {
                    return Err(error("B2301", p, "HTTP response exceeds max_bytes"));
                }
                if self.bytes.len() + n > cap.unwrap_or(MAX_CAPTURE) || *total > LIMIT {
                    return Err(error(
                        "B2301",
                        p,
                        "Capture exceeds 8 MiB per stream or 64 MiB total",
                    ));
                }
                self.bytes.extend_from_slice(&buf[..n])
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ) =>
            {
                ()
            }
            Err(e) => return Err(ioerr(p, e)),
        }
        Ok(())
    }
}
fn failure(p: usize, stage: Option<usize>, status: i32, message: &str) -> Error {
    let mut err = error(
        "B2501",
        p,
        match stage {
            Some(i) => format!("Stage {} {message}", i + 1),
            None => message.to_string(),
        },
    );
    if stage.is_none() {
        err.kind = if status == 130 {
            "Cancelled"
        } else {
            "Timeout"
        };
    }
    err.stage = stage.map(|i| i + 1);
    err.status = Some(status);
    err
}
fn code(status: ExitStatus) -> i32 {
    status
        .code()
        .unwrap_or_else(|| 128 + status.signal().unwrap_or(0))
}
pub(super) fn execute(stages: &[Stage], capture: bool, p: usize) -> Result<V> {
    execute_limited(stages, capture, p, None)
}
pub(super) fn execute_limited(
    stages: &[Stage],
    capture: bool,
    p: usize,
    cap: Option<usize>,
) -> Result<V> {
    let start = Instant::now();
    let deadline = stages.iter().filter_map(|s| s.timeout).min();
    let groups = worker() || capture || unsafe { libc::isatty(0) } == 0;
    let _guard = if worker() {
        None
    } else {
        Some(InterruptGuard::new(p)?)
    };
    let mut running = Running {
        children: vec![],
        groups,
        done: false,
    };
    let mut pipes = vec![];
    let mut previous = None;
    let check = || {
        if interrupted() {
            return Err(failure(p, None, 130, "Interrupted"));
        }
        if deadline.is_some_and(|d| start.elapsed() >= d) {
            return Err(failure(p, None, 124, "Pipeline deadline elapsed"));
        }
        Ok(())
    };
    for (i, s) in stages.iter().enumerate() {
        check()?;
        let mut cmd = Command::new(&s.args[0]);
        cmd.args(&s.args[1..])
            .envs(s.env.iter().map(|(k, v)| (k, v)));
        if let Some(dir) = &s.cwd {
            cmd.current_dir(dir);
        }
        if groups {
            cmd.process_group(0);
        }
        if let Some(pipe) = previous.take() {
            cmd.stdin(Stdio::from(pipe));
        } else if capture || worker() {
            cmd.stdin(Stdio::null());
        }
        if capture || i + 1 < stages.len() {
            cmd.stdout(Stdio::piped());
        }
        if capture {
            cmd.stderr(Stdio::piped());
        }
        let child = cmd.spawn().map_err(|e| {
            if e.kind() == io::ErrorKind::NotFound {
                let mut e = failure(p, Some(i), 127, "program or working directory not found");
                e.kind = "NotFound";
                e
            } else {
                let mut e = failure(p, Some(i), 126, "could not start");
                e.kind = "Launch";
                e
            }
        })?;
        running.children.push(child);
        let child = &mut running.children[i];
        if let Some(stderr) = child.stderr.take() {
            pipes.push(Pipe::new(stderr, p)?)
        }
        previous = child.stdout.take();
    }
    if let Some(stdout) = previous {
        pipes.push(Pipe::new(stdout, p)?)
    }
    let mut completed = vec![false; stages.len()];
    let mut total = 0;
    loop {
        check()?;
        for (slot, child) in completed.iter_mut().zip(&mut running.children) {
            if !*slot {
                // MSYS has no waitid(WNOWAIT). Reserve the group leaders
                // until the last inherited output handle closes. try_wait
                // caches the result for the final Child::wait below.
                #[cfg(target_os = "cygwin")]
                if pipes.iter().all(|pipe| pipe.eof) {
                    *slot = child.try_wait().map_err(|e| ioerr(p, e))?.is_some();
                }
                // Keep each leader waitable until all pipes close. Its PID must
                // stay reserved while cancellation can still target its group.
                #[cfg(not(target_os = "cygwin"))]
                unsafe {
                    let mut info = std::mem::zeroed::<libc::siginfo_t>();
                    if libc::waitid(
                        libc::P_PID,
                        child.id(),
                        &mut info,
                        libc::WEXITED | libc::WNOHANG | libc::WNOWAIT,
                    ) < 0
                    {
                        let e = io::Error::last_os_error();
                        if e.kind() != io::ErrorKind::Interrupted {
                            return Err(ioerr(p, e));
                        }
                    } else {
                        *slot = info.si_pid() != 0;
                    }
                }
            }
        }
        let mut fds = pipes
            .iter()
            .map(|s| libc::pollfd {
                fd: if s.eof { -1 } else { s.fd },
                events: libc::POLLIN,
                revents: 0,
            })
            .collect::<Vec<_>>();
        let drained = pipes.iter().all(|s| s.eof);
        if drained && completed.iter().all(|v| *v) {
            break;
        }
        let wait = if drained { 2 } else { 10 };
        let n = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, wait) };
        if n < 0 {
            let e = io::Error::last_os_error();
            if e.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(ioerr(p, e));
        }
        for (fd, pipe) in fds.iter().zip(&mut pipes) {
            if fd.revents != 0 {
                pipe.drain(p, &mut total, cap)?
            }
        }
    }
    running.done = true;
    let statuses = running
        .children
        .iter_mut()
        .map(Child::wait)
        .collect::<io::Result<Vec<_>>>()
        .map_err(|e| ioerr(p, e))?;
    let codes = statuses.iter().copied().map(code).collect::<Vec<_>>();
    for (i, status) in statuses.iter().enumerate().rev() {
        if status.signal().is_some() || !stages[i].accept.contains(&codes[i]) {
            let mut e = failure(
                p,
                Some(i),
                codes[i],
                &format!("failed with status {}. Pipeline {codes:?}", codes[i]),
            );
            if let Some(sig) = status.signal() {
                e.kind = if sig == libc::SIGINT {
                    "Cancelled"
                } else {
                    "Signal"
                };
            }
            e.stages = codes;
            return Err(e);
        }
    }
    let mut result = vec![
        ("code".into(), V::N(*codes.last().unwrap() as i64)),
        (
            "stages".into(),
            V::List(
                codes
                    .into_iter()
                    .map(|n| V::N(n as i64))
                    .collect::<Vec<_>>()
                    .into(),
            ),
        ),
    ];
    if capture {
        let stdout = pipes.pop().unwrap().bytes;
        let errors = pipes
            .into_iter()
            .map(|s| V::Bytes(s.bytes.into()))
            .collect::<Vec<_>>();
        result.extend([
            ("stdout".into(), V::Bytes(stdout.into())),
            ("stderr".into(), errors.last().unwrap().clone()),
            ("errors".into(), V::List(errors.into())),
        ]);
    }
    Ok(V::Object(result.into()))
}

thread_local! {
    static STOP: std::cell::OnceCell<std::sync::Arc<AtomicBool>> = const { std::cell::OnceCell::new() };
    static CLEANUP: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
pub(super) fn set_worker(stop: std::sync::Arc<AtomicBool>) {
    STOP.with(|slot| slot.set(stop).unwrap());
}
pub(super) fn worker() -> bool {
    STOP.with(|slot| slot.get().is_some())
}
pub(super) fn cleanup<T>(f: impl FnOnce() -> T) -> T {
    let before = CLEANUP.replace(true);
    let result = f();
    CLEANUP.set(before);
    result
}
pub(super) fn interrupted() -> bool {
    if worker() && CLEANUP.get() {
        return false;
    }
    INTERRUPTED.load(Ordering::Relaxed)
        || STOP.with(|slot| slot.get().is_some_and(|s| s.load(Ordering::Acquire)))
}
pub(super) fn check_worker(p: usize) -> Result<()> {
    if worker() && interrupted() {
        Err(failure(p, None, 130, "Interrupted"))
    } else {
        Ok(())
    }
}
// Only the calling thread changes the process-wide handler. Batch workers
// observe the signal and their shared stop flag without resetting either.
pub(super) struct InterruptGuard(libc::sighandler_t);
impl InterruptGuard {
    pub fn new(p: usize) -> Result<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        let old =
            unsafe { libc::signal(libc::SIGINT, interrupt as *const () as libc::sighandler_t) };
        if old == libc::SIG_ERR {
            return Err(ioerr(p, io::Error::last_os_error()));
        }
        Ok(Self(old))
    }
}
impl Drop for InterruptGuard {
    fn drop(&mut self) {
        unsafe {
            libc::signal(libc::SIGINT, self.0);
        }
    }
}
pub(super) fn cancelled(p: usize) -> Error {
    failure(p, None, 130, "Interrupted")
}
