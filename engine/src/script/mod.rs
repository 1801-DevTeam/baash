// SPDX-License-Identifier: GPL-3.0-or-later
//! Separate front end, entered only for a leading --script.
mod check;
mod cli;
mod data;
mod eval;
mod json;
mod package;
mod parse;
mod plan;
mod process;
mod tooling;
use serde_json::json;
use std::{
    collections::HashMap,
    ffi::{c_char, CStr},
    io::{self, Read},
    path::PathBuf,
};

const EDITION: u32 = 1;
const STDLIB: &str = "0.1.0";
const LIMIT: usize = 64 * 1024 * 1024;
type Origin = Option<std::sync::Arc<(String, String)>>;
type Result<T> = std::result::Result<T, Error>;
const ERROR_KINDS: &[&str] = &[
    "NotFound",
    "Io",
    "Timeout",
    "Cancelled",
    "Launch",
    "Exit",
    "Signal",
    "Limit",
    "Data",
    "Value",
    "Source",
];
#[derive(Debug, Clone)]
struct Error {
    origin: Origin,
    kind: &'static str,
    cleanup: Vec<(&'static str, usize, Option<i32>)>,
    code: &'static str,
    at: usize,
    message: String,
    field: Option<String>,
    status: Option<i32>,
    stage: Option<usize>,
    stages: Vec<i32>,
}
fn error(code: &'static str, at: usize, msg: impl Into<String>) -> Error {
    Error {
        origin: None,
        kind: match code {
            "B2201" => "Io",
            "B2601" | "B2701" | "B2702" => "Value",
            "B2301" => "Limit",
            "B2501" => "Exit",
            "B2101" | "B2104" => "Data",
            "B2401" => "Value",
            _ => "Source",
        },
        cleanup: vec![],
        code,
        at,
        message: msg.into(),
        field: None,
        status: None,
        stage: None,
        stages: vec![],
    }
}
fn syntax(at: usize, msg: impl Into<String>) -> Error {
    error("B1001", at, msg)
}
fn wrong(at: usize, msg: impl Into<String>) -> Error {
    error("B1101", at, msg)
}
fn limit(at: usize) -> Error {
    error("B2301", at, "Collection or input limit exceeded")
}
fn ioerr(at: usize, e: io::Error) -> Error {
    let mut err = error("B2201", at, format!("I/O failure ({})", e.kind()));
    if e.kind() == io::ErrorKind::NotFound {
        err.kind = "NotFound";
    }
    err
}
const GUIDE:&[(&str,&str)]=&[
 ("B1001","Check statement boundaries, delimiters and quotes. Example: print(\"hello\")."),
 ("B1302","Run baash --script version. Check the requested edition and standard library before migrating the source."),
 ("B1301","Review baash.toml and baash.lock, then run baash --script pkg sync --locked --offline from the project directory."),
 ("B1101","Check the spelling, type and scope. Compare like units, for example .size > 100MB."),
 ("B2101","Supply valid UTF-8 JSON with unique keys, for example [{\"size\":120000000}]."),
 ("B2104","Use the declared field type. Replace a string such as \"large\" with an integer byte count such as 120000000 for Size."),
 ("B2201","Check the input path, permissions and encoding, then retry."),
 ("B2301","Reduce the input or use take before collecting. The materialization budget is 64 MiB."),
 ("B2401","Check the divisor, index, range or stream lifetime. Collect a stream to reuse it."),
 ("B2501","Check the failed stage, program, working directory and timeout. Use accept: [0, 1] only for expected statuses."),
 ("B2601","Choose a directory below an existing parent. Resolve conflicts and inspect a fresh plan."),
 ("B2701","Check the failing assertion and its fixture. Use baash --script test FILE to reproduce."),
 ("B2702","Review baash --script fmt FILE, then use --write to apply formatting."),
 ("B1201","Use a supported command and check the file and arguments with baash --script --help."),
];
fn fix(code: &str) -> Option<&'static str> {
    GUIDE.iter().find(|x| x.0 == code).map(|x| x.1)
}

#[derive(Debug, Clone, PartialEq)]
enum Ty {
    Unit,
    Bool,
    Int,
    Float,
    Size,
    Duration,
    Str,
    Path,
    Bytes,
    Process,
    DirectoryPlan,
    Function(Vec<Ty>, Box<Ty>),
    Fault,
    ErrorKind,
    Json,
    Null,
    List(Box<Ty>),
    Stream(Box<Ty>),
    Optional(Box<Ty>),
    Record(Vec<(String, Ty)>),
}
use Ty::*;
impl Ty {
    fn validate(&self, p: usize) -> Result<()> {
        fn visit(t: &Ty, depth: u8, left: &mut usize) -> bool {
            if depth > 48 || *left == 0 {
                return false;
            }
            *left -= 1;
            match t {
                Optional(t) | Stream(t) | List(t) => visit(t, depth + 1, left),
                Function(params, ret) => params
                    .iter()
                    .chain([ret.as_ref()])
                    .all(|t| visit(t, depth + 1, left)),
                Record(fields) => fields.iter().all(|(_, t)| visit(t, depth + 1, left)),
                _ => true,
            }
        }
        if !visit(self, 0, &mut 4096) {
            return Err(wrong(p, "Type is too large or deeply nested"));
        }
        Ok(())
    }
    fn name(&self) -> String {
        match self {
            Str => "String".into(),
            Record(_) => "Record".into(),
            Optional(t) => format!("{}?", t.name()),
            List(t) => format!("List[{}]", t.name()),
            Stream(t) => format!("Stream[{}]", t.name()),
            _ => format!("{self:?}"),
        }
    }
    fn element(&self, p: usize) -> Result<&Ty> {
        match self {
            List(t) | Stream(t) => Ok(t),
            _ => Err(wrong(
                p,
                format!("Expected List or Stream, found {}", self.name()),
            )),
        }
    }
    fn field(&self, p: usize, k: &str) -> Result<Ty> {
        if *self == DirectoryPlan && k == "summary" {
            return Ok(Str);
        }
        if *self == Fault {
            return match k {
                "code" | "message" => Ok(Str),
                "kind" => Ok(ErrorKind),
                "status" | "stage" => Ok(Optional(Box::new(Int))),
                "stages" => Ok(List(Box::new(Int))),
                _ => Err(wrong(p, format!("Unknown error field {k}"))),
            };
        }
        if let Record(fields) = self {
            if let Some((_, t)) = fields.iter().find(|(n, _)| n == k) {
                return Ok(t.clone());
            }
        }
        Err(wrong(p, format!("Unknown field {k} on {}", self.name())))
    }
}

#[derive(Clone, Debug)]
struct Expr(usize, Kind);
#[derive(Clone, Debug)]
enum Kind {
    Number(i64, Ty),
    Real(f64),
    Text(String),
    BoolLit(bool),
    Nil,
    Var(String),
    Category(String),
    Row,
    Named(String, Box<Expr>),
    Spread(Box<Expr>),
    Show(Box<Expr>),
    Bin(String, Box<Expr>, Box<Expr>),
    Unary(String, Box<Expr>),
    Field(Box<Expr>, String, bool),
    Index(Box<Expr>, Box<Expr>),
    Array(Vec<Expr>),
    Object(Vec<(String, Expr)>),
    Call(String, Vec<Expr>, Option<Ty>),
    If(Box<Expr>, Block, Block),
    Match(Box<Expr>, Vec<Arm>),
    Lambda(std::sync::Arc<Routine>),
    Module(std::sync::Arc<Block>, Ty),
}
#[derive(Clone, Debug)]
struct Routine {
    origin: Origin,
    pos: usize,
    params: Vec<Param>,
    result: Ty,
    body: Block,
    doc: String,
}
#[derive(Clone, Debug)]
struct Param {
    pos: usize,
    name: String,
    ty: Ty,
    flag: bool,
    default: Option<Expr>,
}
#[derive(Clone, Debug)]
struct Arm {
    pos: usize,
    pattern: Pattern,
    guard: Option<Expr>,
    rethrow: bool,
    value: Expr,
}
#[derive(Clone, Debug)]
enum Pattern {
    Any(String),
    Fields(Vec<(String, String)>),
    Exact(Expr),
}
use Kind::*;
type Block = Vec<Stmt>;
#[derive(Clone, Debug)]
enum Stmt {
    Bind(usize, String, bool, Option<Ty>, Expr),
    Set(usize, String, Expr),
    Do(Expr),
    For(usize, String, Expr, Block),
    While(Expr, Block),
    Jump(usize, bool),
    Try(usize, Block, String, Block),
    Throw(Expr),
    Defer(Expr),
    Return(usize, Option<Expr>),
    Main(std::sync::Arc<Routine>),
    Test(usize, String, Block),
}
use Stmt::*;

fn read(mut r: impl Read, cap: usize, p: usize) -> Result<String> {
    let mut s = String::new();
    r.by_ref()
        .take(cap as u64 + 1)
        .read_to_string(&mut s)
        .map_err(|e| ioerr(p, e))?;
    if s.len() > cap {
        return Err(limit(p));
    }
    Ok(s)
}
fn run(args: &[&str], src: &mut String, machine: bool) -> Result<i32> {
    match args {
        ["--help"] | ["help"] | [] => {
            println!("BAASH Script (experimental)\n  baash --script [--json] run FILE [ARGS]\n  baash --script [--json] check FILE\n  baash --script test FILE\n  baash --script fmt FILE [--check | --write]\n  baash --script complete FILE\n  baash --script prompt\n  baash --script version\n  baash --script pkg lock\n  baash --script pkg sync --locked [--offline [--bundle FILE]]\n  baash --script explain CODE\nUse - for source on stdin.");
            return Ok(0);
        }
        ["version"] | ["--version"] => {
            if machine {
                println!(
                    "{}",
                    json!({"edition":EDITION,"stdlib":STDLIB,"experimental":true})
                );
            } else {
                println!(
                    "BAASH Script edition {EDITION} (experimental)\nStandard library {STDLIB}"
                );
            }
            return Ok(0);
        }
        ["pkg", rest @ ..] => package::command(rest),
        ["explain", code] => {
            println!(
                "{}  {}",
                code,
                fix(code).ok_or_else(|| error("B1201", 0, "Unknown diagnostic code"))?
            );
            return Ok(0);
        }
        [mode, file, rest @ ..]
            if *mode == "run"
                || (rest.is_empty() && matches!(*mode, "check" | "complete" | "test"))
                || (*mode == "fmt" && matches!(rest, [] | ["--check"] | ["--write"])) =>
        {
            *src = if *file == "-" {
                read(io::stdin(), 1024 * 1024, 0)?
            } else {
                read(
                    std::fs::File::open(file).map_err(|e| ioerr(0, e))?,
                    1024 * 1024,
                    0,
                )?
            };
            let program = parse::program(src, file)?;
            if *mode == "fmt" {
                return tooling::format(src, file, rest);
            }
            check::program(&program)?;
            if *mode == "test" {
                return tooling::tests(&program, *file == "-");
            }
            if *mode == "check" {
                return Ok(0);
            }
            let Some(values) = cli::arguments(&program, file, rest, *mode == "complete")? else {
                return Ok(0);
            };
            eval::program(&program, *file == "-", values)
        }
        _ => Err(error(
            "B1201",
            0,
            "Expected run FILE, check FILE or explain CODE",
        )),
    }
}
fn main(args: &[&str]) -> i32 {
    let machine = args.first() == Some(&"--json");
    let args = &args[usize::from(machine)..];
    let mut src = String::new();
    let e = match run(args, &mut src, machine) {
        Ok(status) => return status,
        Err(e) => e,
    };
    report(e, args.get(1).copied().unwrap_or("-"), &src, machine)
}
fn report(e: Error, file: &str, src: &str, machine: bool) -> i32 {
    let (file, src) = match &e.origin {
        Some(origin) => (origin.0.as_str(), origin.1.as_str()),
        None => (file, src),
    };
    let text = src.get(..e.at).unwrap_or("");
    let line = 1 + text.bytes().filter(|&b| b == b'\n').count();
    let col = 1 + text.rsplit('\n').next().unwrap().chars().count();
    let len = src
        .get(e.at..)
        .unwrap_or("")
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .count()
        .max(1);
    let hint = match e.code {
        "B2104" if !e.message.contains("Size")=>"Check the field against the declared type. Make missing fields nullable with ? only if they are optional.",
        "B1101" if e.message.contains("import")||e.message.contains("export")=>"Check the path relative to the importing file and the explicitly exported names.",
        _=>fix(e.code).unwrap_or_default()
    };
    let status = e
        .status
        .filter(|n| *n != 0)
        .unwrap_or(if e.code.starts_with("B1") { 2 } else { 1 });
    if machine {
        eprintln!(
            "{}",
            json!({"kind":e.kind,"cleanup":e.cleanup,"code":e.code,"file":file,"span":{"line":line,"column":col,"length":len},"field":e.field,"message":e.message,"fix":hint,"status":status,"stage":e.stage,"stages":e.stages})
        );
    } else {
        eprintln!(
            "{}  {:?}:{}:{}  {}\n  {}\n  {}\n  baash --script explain {}",
            e.code,
            file,
            line,
            col,
            e.field.unwrap_or_default(),
            e.message,
            hint,
            e.code
        );
        for (code, pos, status) in e.cleanup {
            eprintln!(
                "  Cleanup also failed at byte {pos} ({code}, status {})",
                status.unwrap_or(1)
            );
        }
    }
    status
}

#[no_mangle]
pub unsafe extern "C" fn engine_script(argc: i32, argv: *const *const c_char) -> i32 {
    std::panic::catch_unwind(|| {
        let args = std::slice::from_raw_parts(argv, argc as usize)
            .iter()
            .map(|&s| CStr::from_ptr(s).to_str())
            .collect::<std::result::Result<Vec<_>, _>>();
        match args {
            Ok(v) => main(&v),
            Err(_) => {
                eprintln!("B1201  Script arguments require UTF-8");
                2
            }
        }
    })
    .unwrap_or(1)
}

// Each submission is a new stdin script. Never replay previous effects.
#[no_mangle]
pub unsafe extern "C" fn engine_cell(input: *const c_char) -> i32 {
    std::panic::catch_unwind(|| {
        let Ok(src) = CStr::from_ptr(input).to_str() else {
            eprintln!("B1201  Script requires UTF-8");
            return 2;
        };
        let eval = || -> Result<i32> {
            let program = parse::program(src, "-")?;
            check::program(&program)?;
            let Some(values) = cli::arguments(&program, "-", &[], false)? else {
                return Ok(0);
            };
            eval::program(&program, true, values)
        };
        match eval() {
            Ok(status) => status,
            Err(e) => report(e, "<prompt>", src, false),
        }
    })
    .unwrap_or(1)
}
