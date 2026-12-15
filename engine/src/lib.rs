// SPDX-License-Identifier: GPL-3.0-or-later
pub mod api;
mod appearance;
mod catalog;
mod context;
mod edit;
mod editor;
mod explain;
mod extensions;
mod history;
mod inspect;
mod navigation;
mod patterns;
mod predict;
mod project;
mod review;
mod runbook;
mod script;
mod settings;
mod target;
mod widgets;
mod worker;
use history::{allowed, clean, Entry};
use project::Choices;
use settings::{Settings, Source};
use std::{
    cell::RefCell,
    collections::{HashSet, VecDeque},
    ffi::{c_char, CStr, CString},
    panic::{catch_unwind, AssertUnwindSafe},
    path::Path,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
type Emit = extern "C" fn(*const c_char, *const c_char);
fn emit(cb: Emit, cmd: &str, label: &str) {
    if clean(cmd) && (label.is_empty() || clean(label)) {
        if let (Ok(c), Ok(l)) = (CString::new(cmd), CString::new(label)) {
            cb(c.as_ptr(), l.as_ptr())
        }
    }
}
fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
struct Engine {
    cfg: Settings,
    recent: VecDeque<Entry>,
    stack: navigation::Stack,
    session: String,
    cwd: String,
    branch: String,
    pending: Option<(Instant, Entry)>,
    events: VecDeque<String>,
    pipeline: String,
    stages: Vec<String>,
    stage_names: String,
    spans: Vec<std::ops::Range<usize>>,
    pipefail: bool,
    last: String,
    triggers: Vec<&'static str>,
    greeted: bool,
    warned: bool,
    private: bool,
}
impl Engine {
    fn new(private: bool) -> Self {
        let mut cfg = Settings::load();
        if private {
            cfg.history = false
        }
        let mut recent = VecDeque::new();
        if cfg.history {
            let read = || history::query("", cfg.retention.min(2048)).map_err(|e| e.to_string());
            // MSYS console forks can fail before SQLite is even opened.
            // Keep the opt-in local database on the shell thread on Windows.
            #[cfg(target_os = "cygwin")]
            let rows = read();
            #[cfg(not(target_os = "cygwin"))]
            let rows = worker::request(if cfg!(target_os = "macos") { 40 } else { 20 }, -1, read)
                .unwrap_or_else(|_| Err("reader unavailable".into()));
            match rows {
                Ok(rows) => recent.extend(rows.into_iter().filter(|r| allowed(&cfg, &r.command))),
                Err(e) => cfg.warnings.push(format!("history unavailable: {e}")),
            }
        }
        for warning in &cfg.warnings {
            eprintln!("baash: {warning:?}")
        }
        let mut e = Self {
            cfg,
            recent,
            stack: Default::default(),
            session: format!("{}-{}", now(), std::process::id()),
            cwd: String::new(),
            branch: String::new(),
            pending: None,
            events: VecDeque::new(),
            pipeline: String::new(),
            stages: vec![],
            stage_names: String::new(),
            spans: vec![],
            pipefail: false,
            last: String::new(),
            triggers: vec!["shell.start", "prompt"],
            greeted: false,
            warned: false,
            private,
        };
        e.event("shell.start".into());
        e
    }
    fn event(&mut self, s: String) {
        if self.events.len() == 64 {
            self.events.pop_back();
        }
        self.events.push_front(s)
    }
    fn prompt(&mut self, cwd: &str) {
        if cwd != self.cwd {
            if !self.cwd.is_empty() {
                self.triggers.push("directory.change");
                self.event("directory.change".into())
            }
            self.cwd = cwd.to_owned();
            if !self.private {
                self.stack.visit(cwd);
            }
            self.branch.clear();
        }
        self.event("prompt".into());
    }
    fn begin(&mut self, s: &str, record: bool) {
        self.triggers = vec!["command.start", "prompt"];
        self.event("command.start".into());
        let keep = record && !self.private && allowed(&self.cfg, s);
        self.pending = Some((
            Instant::now(),
            Entry {
                snapshot: None,
                command: if keep { s.into() } else { String::new() },
                cwd: self.cwd.clone(),
                branch: self.branch.clone(),
                session: self.session.clone(),
                time: now(),
                status: 0,
                elapsed: 0,
                pipeline: String::new(),
            },
        ));
    }
    fn finish(&mut self, status: i32, pipeline: &str, record: bool) {
        let Some((started, mut r)) = self.pending.take() else {
            return;
        };
        r.elapsed = started.elapsed().as_millis() as u64;
        r.status = status;
        r.pipeline = pipeline.into();
        self.pipeline = format!("Stages [{}]   exit {}   {}ms", pipeline, status, r.elapsed);
        self.stages = if record && !r.command.is_empty() {
            explain::stages(&self.stage_names, pipeline, self.pipefail)
        } else {
            vec![]
        };
        if record && !r.command.is_empty() && !pipeline.contains('|') {
            let hint = match status {
                126 => Some("May not be executable. Check permissions and interpreter."),
                127 => Some("Possible missing command. Check spelling and PATH."),
                130 => Some("Interrupted or explicitly exited with 130."),
                _ => None,
            };
            if let Some(hint) = hint {
                self.stages.push(hint.into());
            }
        }
        self.spans = if record {
            explain::spans(&r.command, &self.stage_names, pipeline)
        } else {
            vec![]
        };
        for ((range, name), label) in self
            .spans
            .iter()
            .zip(self.stage_names.split('|'))
            .zip(&mut self.stages)
        {
            let typed = r.command[range.clone()]
                .split_ascii_whitespace()
                .next()
                .unwrap_or("");
            if name != "unknown" && name.strip_prefix("function ").unwrap_or(name) != typed {
                label.push_str(&format!("   typed {typed}"))
            }
        }
        self.stage_names.clear();
        self.triggers.push("command.finish");
        self.triggers.push(if status == 0 {
            "command.success"
        } else {
            "command.failure"
        });
        if pipeline.contains('|') {
            self.triggers.push("pipeline.finish");
            self.event(format!("pipeline.finish  {pipeline}"))
        }
        self.event(format!("command.finish  exit {status}  {}ms", r.elapsed));
        self.last.clear();
        if r.command.is_empty() || !record {
            return;
        }
        self.last = r.command.clone();
        if self.cfg.history {
            // On Darwin a journal flush can outlast 75 ms on a busy
            // volume. Give commits the same outer bound as a picker.
            // The SQLite lock wait remains 3 ms. This never runs per key.
            let write = || history::store(&r, self.cfg.retention).map_err(|e| e.to_string());
            #[cfg(target_os = "cygwin")]
            let stored = write();
            #[cfg(not(target_os = "cygwin"))]
            let stored = worker::request(if cfg!(target_os = "macos") { 300 } else { 25 }, -1, write)
                .unwrap_or_else(|_| Err("writer unavailable".into()));
            if let Err(e) = stored {
                if !self.warned {
                    eprintln!("baash: history write skipped ({:?})", e.to_string());
                    self.warned = true
                }
            }
        }
        self.recent.push_front(r);
        self.recent.truncate(self.cfg.retention.min(2048));
    }
    // Scan only the resident window. Ties resolve to the most recent entry.
    fn best(&self, prefix: &str) -> Option<&str> {
        let mut best = None;
        let mut high = 0;
        for (i, r) in self.recent.iter().enumerate() {
            if r.status != 0 || r.command.len() <= prefix.len() || !r.command.starts_with(prefix) {
                continue;
            }
            let follows = !self.last.is_empty()
                && self
                    .recent
                    .get(i + 1)
                    .is_some_and(|p| p.session == r.session && p.command == self.last);
            let local = r.cwd == self.cwd;
            let score = 1
                + (local as usize) * 4
                + (follows as usize) * 8
                + (!self.branch.is_empty() && self.branch == r.branch) as usize;
            if score > high {
                best = Some(r.command.as_str());
                high = score
            }
        }
        best
    }
    fn choices(&self, kind: i32, prefix: &str) -> Choices {
        match kind {
            1 | 7 | 11..=14 => {
                let cwd = Path::new(&self.cwd);
                let scope = match kind {
                    12 => Some(context::roots(cwd).package),
                    13 => Some(context::roots(cwd).root),
                    7 => Some(cwd),
                    _ => None,
                };
                let limit = self.cfg.retention.min(2048);
                let fresh = if self.cfg.history && !matches!(kind, 1 | 11) {
                    let result = match scope {
                        Some(root) => history::project(root, limit, false),
                        None => history::query("", limit),
                    };
                    match result {
                        Ok(rows) => Some(rows),
                        Err(_) => return vec![],
                    }
                } else {
                    None
                };
                let mut seen = HashSet::new();
                let rows: Box<dyn Iterator<Item = &Entry>> = if let Some(ref rows) = fresh {
                    Box::new(rows.iter())
                } else {
                    Box::new(self.recent.iter())
                };
                rows.filter(|r| match kind {
                    7 => r.cwd == self.cwd,
                    11 => r.session == self.session,
                    _ => scope.is_none_or(|root| Path::new(&r.cwd).starts_with(root)),
                })
                .filter(|r| allowed(&self.cfg, &r.command) && seen.insert(&r.command))
                .map(|r| (r.command.clone(), r.label()))
                .collect()
            }
            2 | 8 | 10 => {
                let cwd = Path::new(&self.cwd);
                let roots = context::roots(cwd);
                let root = if kind == 8 { roots.root } else { roots.package };
                let fresh = if self.cfg.history && kind != 10 {
                    history::project(root, self.cfg.retention.min(2048), kind != 8).ok()
                } else {
                    None
                };
                let records = if kind == 10 {
                    vec![]
                } else if let Some(ref rows) = fresh {
                    context::rows(rows.iter(), root, &self.cfg)
                } else {
                    context::rows(self.recent.iter(), root, &self.cfg)
                };
                if kind == 8 {
                    context::timeline(&records, false)
                } else {
                    context::ranked(cwd, &self.cfg, &self.triggers, &records)
                }
            }
            3 => {
                let cwd = Path::new(&self.cwd);
                let mut out = if self.private {
                    vec![]
                } else {
                    patterns::choices(cwd, &self.cfg, prefix)
                };
                if prefix.is_empty() || out.is_empty() {
                    out.extend(project::commands(cwd, &self.cfg, true, &self.triggers));
                }
                out
            }
            4 => vec![(
                if self.pipeline.is_empty() {
                    "No completed command".into()
                } else {
                    self.pipeline.clone()
                },
                String::new(),
            )]
            .into_iter()
            .chain(self.stages.iter().map(|s| (s.clone(), String::new())))
            .collect(),
            5 => self
                .events
                .iter()
                .cloned()
                .map(|s| (s, String::new()))
                .collect(),
            6 => self.predict(prefix),
            20 => catalog::choices(&self.cfg, prefix),
            16..=18 => self.directories(kind),
            _ => KEYS
                .lines()
                .map(|s| (s.to_string(), String::new()))
                .collect(),
        }
    }
}
const KEYS: &str = "Ctrl-R       Search recent history
Ctrl-T/Y     In history, switch scope or refresh
Ctrl-O       Toggle wide Ridge or Glacial preview
Ctrl-X o     Edit draft in Vim and return
Ctrl-X [     Park current draft
Ctrl-X ]     Restore draft on an empty line
Ctrl-X p     Project commands
Ctrl-X j     Project timeline
Ctrl-X h     Explain flag at cursor
Ctrl-X l     Grouped completions at line end
Ctrl-X w     Review draft before submission
Ctrl-X ;     Local completion widgets
Ctrl-X x     Disable plugins for this session
Ctrl-X d     History in this directory
Ctrl-X k     Directories and bookmarks
Ctrl-X -/+   Directory back or forward
Ctrl-X n     Snippets or named abbreviation
Ctrl-X a     Next command or matching arguments
Ctrl-X i     Last pipeline status
Ctrl-X ,/.   Move in recalled pipeline
Ctrl-X v     Session events
Ctrl-X ?     Keyboard help
Ctrl-X r     Bash reverse search
Ctrl-X b/f   Previous or next argument
Ctrl-X t     Transpose arguments
Ctrl-X m/u   Select or duplicate argument
Ctrl-X </>   Move argument left or right
Ctrl-X q     Cycle literal quoting
Ctrl-X { / } Move in draft pipeline
Right        Accept suggestion
Alt-F        Accept next word
Tab          Complete or move in menu
Tab Tab      Browse ambiguous matches by default
Enter        Insert selection
Esc          Close menu
Ctrl-_       Undo insertion";
thread_local! {static CORE:RefCell<Option<Engine>>=const{RefCell::new(None)};}
fn run<T: Default>(f: impl FnOnce(&mut Engine) -> T) -> T {
    catch_unwind(AssertUnwindSafe(|| {
        CORE.with(|c| c.borrow_mut().as_mut().map(f).unwrap_or_default())
    }))
    .unwrap_or_default()
}
// All input strings are NUL-terminated and borrowed only for the duration
// of one call. C copies each result synchronously before returning.
unsafe fn string<'a>(s: *const c_char) -> &'a str {
    if s.is_null() {
        ""
    } else {
        CStr::from_ptr(s).to_str().unwrap_or("")
    }
}
#[no_mangle]
pub unsafe extern "C" fn engine_prompt(cwd: *const c_char, private: i32) -> i32 {
    catch_unwind(|| {
        CORE.with(|c| {
            let mut borrow = c.borrow_mut();
            let e = borrow.get_or_insert_with(|| Engine::new(private != 0));
            e.prompt(string(cwd));
            if e.cfg.appearance.theme == "plain" {
                return 0;
            }
            if !e.greeted {
                e.greeted = true;
                if e.cfg.appearance.greeting
                    && !e.private
                    && std::io::IsTerminal::is_terminal(&std::io::stdout())
                {
                    if let Err(msg) = e.cfg.appearance.show("--fetch", None) {
                        eprintln!("baash: {msg}")
                    }
                }
            }
            let sources = e.cfg.suggest_from;
            e.cfg.highlight as i32
                | ((e.cfg.suggestions && sources != Source::Off) as i32) << 1
                | (e.cfg.menus as i32) << 2
                | ((sources == Source::Bash) as i32) << 3
                | ((sources == Source::Baash) as i32) << 4
                | ((!e.cfg.widgets.is_empty()) as i32) << 5
                | (e.cfg.appearance.preview_menu() as i32) << 6
                | ((e.cfg.appearance.menu_background == "opaque") as i32) << 7
                | ((e.cfg.appearance.preview == "auto") as i32) << 8
                | (appearance::indexed() as i32) << 9
                | ((e.cfg.appearance.theme == "ridge") as i32) << 10
        })
    })
    .unwrap_or_default()
}
#[no_mangle]
pub unsafe extern "C" fn engine_display(stock: i32, status: i32, target: *const c_char, cb: Emit) {
    run(|e| {
        let wants_branch = e.cfg.history
            || e.cfg.appearance.branch
                && match e.cfg.appearance.prompt.as_str() {
                    "classic" => false,
                    "auto" => stock != 0,
                    _ => true,
                };
        e.branch = if wants_branch {
            // A Windows fork copies the address space. Keep the bounded
            // ancestor walk local to avoid one fork per prompt.
            #[cfg(target_os = "cygwin")]
            let branch = project::branch(Path::new(&e.cwd));
            #[cfg(not(target_os = "cygwin"))]
            let branch = worker::request(5, -1, || project::branch(Path::new(&e.cwd))).unwrap_or_default();
            branch
        } else {
            String::new()
        };
        if let Some(line) = e
            .cfg
            .appearance
            .prompt_line(&e.cwd, &e.branch, stock != 0, status)
        {
            let line = match e.cfg.section() {
                Some(label) if !e.private => format!("[{label}] {line}"),
                _ => line,
            };
            let label = target::label(string(target));
            let line = if label == "unknown" {
                line
            } else {
                format!("[{label}] {line}")
            };
            if let Ok(result) = CString::new(line) {
                cb(result.as_ptr(), std::ptr::null())
            }
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn engine_begin(
    s: *const c_char,
    record: i32,
    stages: *const c_char,
    pipefail: i32,
) {
    run(|e| {
        e.begin(string(s), record != 0);
        e.stage_names = if e
            .pending
            .as_ref()
            .is_some_and(|(_, r)| !r.command.is_empty())
        {
            string(stages).to_owned()
        } else {
            String::new()
        };
        e.pipefail = pipefail != 0;
    })
}
#[no_mangle]
pub unsafe extern "C" fn engine_finish(status: i32, pipeline: *const c_char, record: i32) {
    run(|e| e.finish(status, string(pipeline), record != 0))
}
#[no_mangle]
pub unsafe extern "C" fn engine_allowed(s: *const c_char) -> i32 {
    run(|e| (!e.private && allowed(&e.cfg, string(s))) as i32)
}
#[no_mangle]
pub unsafe extern "C" fn engine_hint(prefix: *const c_char, cb: Emit) {
    run(|e| {
        let p = string(prefix);
        if !p.is_empty() {
            if let Some(s) = e.cfg.suggestion(p).or_else(|| e.best(p)) {
                emit(cb, s, "")
            }
        }
    })
}
#[no_mangle]
pub extern "C" fn engine_forget() {
    run(|e| {
        e.recent.clear();
        e.stack = Default::default();
        if !e.private {
            e.stack.visit(&e.cwd);
        }
        e.stages.clear();
        e.spans.clear();
        e.last.clear();
        if let Some((_, r)) = &mut e.pending {
            r.command.clear()
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn engine_stage(line: *const c_char, point: i32, next: i32) -> i32 {
    run(|e| {
        if e.private || point < 0 || string(line) != e.last {
            return None;
        }
        let mut positions = e.spans.iter().map(|s| s.start as i32);
        if next != 0 {
            positions.find(|p| *p > point)
        } else {
            positions.rev().find(|p| *p < point)
        }
    })
    .unwrap_or(-1)
}
#[no_mangle]
pub unsafe extern "C" fn engine_describe(line: *const c_char, cb: Emit) {
    run(|e| {
        let line = string(line);
        if let Some(msg) = e
            .cfg
            .help(line, line.len())
            .or_else(|| explain::preview(line))
        {
            emit(cb, msg, "");
        }
    });
}
#[no_mangle]
pub unsafe extern "C" fn engine_flag(line: *const c_char, point: i32, cb: Emit) {
    run(|e| {
        let line = string(line);
        let point = point as usize;
        let msg = e
            .cfg
            .help(line, point)
            .unwrap_or_else(|| explain::flag(line, point));
        emit(cb, msg, "");
    });
}
#[no_mangle]
pub unsafe extern "C" fn engine_choices(
    kind: i32,
    input: i32,
    prefix: *const c_char,
    cb: Emit,
) -> i32 {
    let prefix = string(prefix);
    run(|e| {
        let options = if matches!(kind, 2 | 3 | 6 | 7 | 8 | 10 | 12..=14 | 16..=18 | 20) {
            match worker::request(300, input, || e.choices(kind, prefix)) {
                Ok(items) => items,
                Err(worker::Failure::Input) => return -1,
                Err(_) => return -2,
            }
        } else {
            e.choices(kind, prefix)
        };
        for (cmd, label) in options {
            emit(cb, &cmd, &label)
        }
        0
    })
}
#[no_mangle]
pub unsafe extern "C" fn engine_cli(flag: *const c_char, arg: *const c_char) -> i32 {
    catch_unwind(|| cli(string(flag), (!arg.is_null()).then(|| string(arg)))).unwrap_or(1)
}
fn cli(flag: &str, arg: Option<&str>) -> i32 {
    if matches!(flag, "--inspect" | "--measure") {
        return inspect::cli(flag, arg);
    }
    if flag == "--events-json" {
        if arg.is_some() {
            return 2;
        }
        print!("{}", include_str!("../../docs/events-v1.json"));
        return 0;
    }
    if matches!(flag, "--widget" | "--widget-private") {
        return api::widget(arg, flag == "--widget-private");
    }
    if matches!(flag, "--capabilities" | "--core") {
        if arg.is_some() {
            eprintln!("baash: unexpected argument");
            return 2;
        }
        if flag == "--core" {
            return api::stdin_query();
        }
        println!("{}", api::capabilities());
        return 0;
    }
    if !matches!(
        flag,
        "--keys"
            | "--doctor"
            | "--context"
            | "--tour"
            | "--settings"
            | "--plugins"
            | "--project"
            | "--timeline"
            | "--review-snippets"
            | "--reset-ranking"
            | "--project-json"
            | "--project0"
            | "--init"
            | "--search"
            | "--find-history"
            | "--remove-history"
            | "--export-history"
            | "--fetch"
            | "--art"
    ) {
        return -1;
    }
    if !matches!(
        flag,
        "--search" | "--art" | "--find-history" | "--remove-history" | "--export-history"
    ) && !(flag == "--fetch" && arg == Some("system"))
        && arg.is_some()
    {
        eprintln!("baash: unexpected argument");
        return 2;
    }
    if flag == "--tour" {
        println!(
            "Try BAASH in a fresh terminal
1. Type echo hello, then press Enter. Press Ctrl-R and type hello.
2. Press Ctrl-G to cancel. Ctrl-X ? lists shortcuts on enhanced prompts.
3. Press Ctrl-X p in a project. Enter inserts a choice for review.
   Ctrl-_ undoes the insertion. A separate Enter runs the command.
4. Type exit to leave the shell.

Try one change    BAASH_THEME=fern baash
Preview it        BAASH_THEME=fern baash --settings
Undo it           exit the trial shell
Disable styling   NO_COLOR=1 baash
Standard editing  baash --vanilla
These commands do not rewrite startup files."
        );
        return 0;
    }
    if flag == "--context" {
        target::show();
        return 0;
    }
    if flag == "--keys" {
        println!("{KEYS}");
        return 0;
    }
    if flag == "--init" {
        return match settings::init() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("baash: setup failed ({e})");
                1
            }
        };
    }
    let cfg = Settings::load();
    for w in &cfg.warnings {
        eprintln!("baash: {w:?}")
    }
    match flag {
        "--review-snippets" => {
            if let Err(e) = patterns::review(&cfg) {
                eprintln!("baash: {e}");
                return 1;
            }
        }
        "--settings" => {
            let off = |k: &str| std::env::var(k).as_deref() == Ok("0");
            let a = &cfg.appearance;
            let enabled = a.theme != "plain"
                && std::env::var_os("NO_COLOR").is_none_or(|s| s.is_empty())
                && std::env::var("TERM").as_deref() != Ok("dumb");
            let menu = if enabled && a.preview_menu() && cfg.menus && !off("BAASH_MENU") {
                format!(
                    "\n{} menus   {}    Preview   {}",
                    if a.theme == "ridge" { "Ridge" } else { "Glacial" },
                    a.menu_background,
                    a.preview
                )
            } else {
                String::new()
            };
            let source = if enabled && cfg.suggestions && !off("BAASH_SUGGESTIONS") {
                cfg.suggest_from
            } else {
                Source::Off
            };
            let names = if cfg.matched.is_empty() {
                "none".into()
            } else {
                cfg.matched.join(", ")
            };
            println!(
                "Settings preview for a new interactive terminal
Matched contexts   {names}
Theme   {}    Prompt   {}
Prompt integration   {enabled}
Branch   {}    Exit status   {}
Highlight   {}    Menus   {}{menu}
Suggestions   {source:?}
Context actions   {}
SQLite history configured   {}
Custom PS1, private and vanilla modes can further restrict these settings.
Use --tour to try a change in a disposable session.",
                a.theme,
                a.prompt,
                enabled && a.prompt != "classic" && a.branch,
                enabled && a.prompt != "classic" && a.exit_status,
                enabled && cfg.highlight && !off("BAASH_HIGHLIGHT"),
                enabled && cfg.menus && !off("BAASH_MENU"),
                cfg.actions.len(),
                cfg.history
            );
        }
        "--art" | "--fetch" => {
            if let Err(msg) = cfg.appearance.show(flag, arg) {
                eprintln!("baash: {msg}");
                return 1;
            }
        }
        "--doctor" | "--plugins" => {
            if flag == "--doctor" {
                let platform = match std::env::consts::OS {
                    "cygwin" => "Windows (MSYS2)",
                    "macos" => "macOS",
                    "linux" => "Linux",
                    other => other,
                };
                println!("BAASH {}   {platform} {}\nConfig  {:?}\nData    {:?}\nSQLite history  {}   retention {}\nHighlight  {}   Suggestions  {}   Menus  {}",
                    env!("CARGO_PKG_VERSION"),std::env::consts::ARCH,settings::directory().join("config.toml"),settings::data(),
                    if cfg.history{"on"}else{"off"},cfg.retention,cfg.highlight,cfg.suggestions,cfg.menus);
                println!(
                    "Theme  {}   Prompt  {}   Art  {}   Greeting  {}",
                    cfg.appearance.theme,
                    cfg.appearance.prompt,
                    cfg.appearance.art,
                    cfg.appearance.greeting
                );
                if cfg.history {
                    if let Err(e) = history::query("", 1) {
                        eprintln!("History error: {:?}", e.to_string());
                        return 1;
                    }
                }
                println!("Use --keys for shortcuts, --private for a session without history, --vanilla for standard editing.");
            }
            println!("Plugins  {} (API 1)", cfg.plugins.len());
            for (name, p) in cfg.plugins {
                println!(
                    "{name:?}  {} commands  {} snippets",
                    p.commands.len(),
                    p.snippets.len()
                )
            }
        }
        "--reset-ranking" => {
            if !cfg.history {
                eprintln!("Saved history is off. No stored ranking to reset.");
                return 1;
            }
            let Ok(cwd) = std::env::current_dir() else {
                return 1;
            };
            let package = context::roots(&cwd).package;
            if let Err(e) = history::reset_ranking(package) {
                eprintln!("Could not reset ranking: {:?}", e.to_string());
                return 1;
            }
            println!("Reset ranking for {package:?}. History is unchanged.");
        }
        "--project" | "--project-json" | "--project0" | "--timeline" => {
            let Ok(cwd) = std::env::current_dir() else {
                return 1;
            };
            let roots = context::roots(&cwd);
            let root = if flag == "--timeline" {
                roots.root
            } else {
                roots.package
            };
            let records = if cfg.history {
                match history::project(root, cfg.retention.min(2048), flag != "--timeline") {
                    Ok(rows) => rows,
                    Err(e) => {
                        eprintln!("baash: project history unavailable: {:?}", e.to_string());
                        if flag == "--timeline" {
                            return 1;
                        }
                        vec![]
                    }
                }
            } else {
                vec![]
            };
            let rows = context::rows(records.iter(), root, &cfg);
            if flag == "--timeline" {
                if !cfg.history {
                    eprintln!(
                        "SQLite history is off. Ctrl-X j shows this session. Use --init to opt in."
                    );
                    return 1;
                }
                if rows.is_empty() {
                    println!("No project history yet.")
                }
                if !rows.is_empty() {
                    println!(
                        "Project timeline · {} recent records · times in Unix seconds",
                        rows.len()
                    );
                }
                for (line, detail) in context::timeline(&rows, true) {
                    println!("{line}\n  {detail}");
                }
                return 0;
            }
            let mut commands = context::ranked(&cwd, &cfg, &["shell.start", "prompt"], &rows);
            commands.retain(|(cmd, label)| clean(cmd) && clean(label));
            let branch = project::branch(&cwd);
            match flag {
                "--project-json" => {
                    let items=commands.iter().map(|(command,reason)|serde_json::json!({"command":command,"reason":reason})).collect::<Vec<_>>();
                    println!(
                        "{}",
                        serde_json::json!({"api":1,"root":roots.root,"repository":roots.repository,"package":roots.package,"branch":branch,"items":items})
                    )
                }
                "--project0" => {
                    use std::io::Write;
                    for (cmd, reason) in commands {
                        print!("{cmd}\0{reason}\0")
                    }
                    if std::io::stdout().flush().is_err() {
                        return 1;
                    }
                }
                _ => {
                    if let Some(repo) = roots.repository {
                        println!("Repository  {repo:?}")
                    }
                    println!("Package  {:?}", roots.package);
                    if clean(&branch) {
                        println!("Branch  {branch}")
                    }
                    if commands.is_empty() {
                        println!("No project commands found.")
                    }
                    for (cmd, reason) in commands {
                        println!("{reason:16} {cmd}")
                    }
                }
            }
        }
        "--find-history" | "--remove-history" | "--export-history" => {
            if !cfg.history || !cfg.warnings.is_empty() {
                eprintln!("History unavailable. Requires an enabled, valid local configuration.");
                return 1;
            }
            let Some(query) = arg else {
                eprintln!("Supply one quoted history query or a record key.");
                return 2;
            };
            let result = if flag == "--remove-history" {
                history::search::remove(&cfg, query)
            } else {
                history::search::find(&cfg, query, flag == "--export-history")
            };
            if let Err(e) = result {
                eprintln!("History error: {:?}", e.to_string());
                return 1;
            }
        }
        "--search" => {
            if !cfg.history {
                eprintln!("SQLite history is off. Use --init to opt in.");
                return 1;
            }
            match history::query(arg.unwrap_or_default(), 100) {
                Ok(rows) => {
                    for r in rows {
                        if allowed(&cfg, &r.command) && clean(&r.cwd) && clean(&r.label()) {
                            println!("{}  {}  {}  {}", r.time, r.label(), r.cwd, r.command)
                        }
                    }
                }
                Err(e) => {
                    eprintln!("History error: {:?}", e.to_string());
                    return 1;
                }
            }
        }
        _ => unreachable!(),
    }
    if cfg.warnings.is_empty() {
        0
    } else {
        1
    }
}

#[no_mangle]
pub extern "C" fn engine_disable_plugins() {
    run(|e| {
        e.cfg.widgets.clear();
        e.cfg.plugins.clear();
        e.event("plugins.disabled".into());
    })
}
#[no_mangle]
pub unsafe extern "C" fn engine_highlight(line: *const c_char) -> i32 {
    run(|e| {
        let name = string(line)
            .split(|c: char| c.is_ascii_whitespace())
            .next()
            .unwrap_or("");
        if e.cfg
            .widgets
            .iter()
            .any(|w| matches!(w,widgets::Widget::Highlight{key} if key==name))
        {
            name.len() as i32
        } else {
            0
        }
    })
}
#[no_mangle]
pub unsafe extern "C" fn engine_complete(line: *const c_char, cb: Emit) {
    run(|e| {
        let prefix = string(line);
        for w in &e.cfg.widgets {
            if let widgets::Widget::Complete { key, text } = w {
                if prefix.starts_with(key) && text.starts_with(prefix) {
                    emit(cb, text, "Local widget");
                }
            }
        }
    })
}

#[no_mangle]
pub unsafe extern "C" fn engine_edit(
    line: *const c_char,
    point: i32,
    key: i32,
    apply: extern "C" fn(i32, i32, i32, *const c_char),
) {
    use edit::Edit;
    run(
        |_| match edit::edit(string(line), point as usize, key as u8) {
            Ok(Edit::Select(span)) => {
                apply(span.start as i32, span.end as i32, -1, std::ptr::null())
            }
            Ok(Edit::Move(pos)) => apply(-1, -1, pos as i32, std::ptr::null()),
            Ok(Edit::Replace(span, text, pos)) => {
                if let Ok(text) = CString::new(text) {
                    apply(
                        span.start as i32,
                        span.end as i32,
                        pos as i32,
                        text.as_ptr(),
                    )
                }
            }
            Err(message) => {
                if let Ok(text) = CString::new(message) {
                    apply(-1, -1, -1, text.as_ptr())
                }
            }
        },
    )
}

#[no_mangle]
pub unsafe extern "C" fn engine_tools(argc: i32, argv: *const *const c_char) -> i32 {
    catch_unwind(|| {
        let Ok(args) = std::slice::from_raw_parts(argv, argc as usize)
            .iter()
            .map(|&s| CStr::from_ptr(s).to_str())
            .collect::<Result<Vec<_>, _>>()
        else {
            eprintln!("baash: expected UTF-8 arguments");
            return 2;
        };
        let result = match &args[..] {
            ["--plugin", rest @ ..] => extensions::command(rest).map(|_| 0),
            ["--runbook", rest @ ..] => runbook::command(rest),
            _ => return 2,
        };
        match result {
            Ok(status) => status,
            Err(e) => {
                eprintln!("baash: {e}");
                2
            }
        }
    })
    .unwrap_or(1)
}
