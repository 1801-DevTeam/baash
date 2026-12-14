// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::{cmp::Ordering, io::Write, os::unix::ffi::OsStrExt, sync::Arc, sync::Mutex};

type Rows = Box<dyn Iterator<Item = Result<V>> + Send>;
#[derive(Clone)]
pub(super) enum V {
    Unit,
    Fault(Arc<Error>),
    Closure(Arc<Routine>, Arc<HashMap<String, V>>),
    Plan(Arc<plan::Directory>),
    Bytes(Arc<Vec<u8>>),
    Process(Arc<Vec<process::Stage>>),
    Null,
    B(bool),
    N(i64),
    Size(i64),
    F(f64),
    S(String),
    P(PathBuf),
    Raw(String),
    List(Arc<Vec<V>>),
    Object(Arc<Vec<(String, V)>>),
    Stream(std::thread::ThreadId, Arc<Mutex<Option<Rows>>>),
}
fn invalid(p: usize) -> Error {
    error("B2401", p, "Invalid or out-of-range value")
}
impl V {
    pub(super) fn stream(it: impl Iterator<Item = Result<V>> + Send + 'static) -> V {
        V::Stream(
            std::thread::current().id(),
            Arc::new(Mutex::new(Some(Box::new(it)))),
        )
    }
    fn rows(self, p: usize) -> Result<Rows> {
        match self {
            Self::Stream(id, it) if id == std::thread::current().id() => it
                .lock()
                .map_err(|_| invalid(p))?
                .take()
                .ok_or_else(|| error("B2401", p, "Stream already consumed")),
            Self::List(v) => Ok(Box::new((0..v.len()).map(move |i| Ok(v[i].clone())))),
            _ => Err(invalid(p)),
        }
    }
    fn bytes(&self) -> usize {
        64 + match self {
            Self::Bytes(b) => b.len(),
            Self::Fault(e) => e.message.len() + e.stages.len() * 4 + e.cleanup.len() * 32,
            Self::S(s) | Self::Raw(s) => s.len(),
            Self::P(path) => path.as_os_str().len(),
            Self::Object(fields) => fields.iter().map(|(k, v)| k.len() + v.bytes()).sum(),
            Self::List(v) => v.iter().map(Self::bytes).sum(),
            _ => 0,
        }
    }
    pub(super) fn text(&self, p: usize) -> Result<String> {
        Ok(match self {
            Self::Null => "null".into(),
            Self::N(n) | Self::Size(n) => n.to_string(),
            Self::B(b) => b.to_string(),
            Self::F(n) => n.to_string(),
            Self::S(s) => s.clone(),
            Self::P(path) => path.to_str().ok_or_else(|| invalid(p))?.to_string(),
            _ => return Err(invalid(p)),
        })
    }
    fn path(self, p: usize) -> Result<PathBuf> {
        match self {
            Self::P(v) => Ok(v),
            #[cfg(target_os = "cygwin")]
            Self::S(v) => Ok(v.replace('\\', "/").into()),
            #[cfg(not(target_os = "cygwin"))]
            Self::S(v) => Ok(v.into()),
            _ => Err(invalid(p)),
        }
    }
    pub(super) fn field(&self, p: usize, key: &str) -> Result<V> {
        if let Self::Plan(plan) = self {
            if key == "summary" {
                return Ok(V::S(plan.summary.clone()));
            }
        }
        if let Self::Fault(e) = self {
            return Ok(match key {
                "code" => V::S(e.code.into()),
                "message" => V::S(e.message.clone()),
                "kind" => V::S(e.kind.into()),
                "status" => e.status.map_or(V::Null, |n| V::N(n as i64)),
                "stage" => e.stage.map_or(V::Null, |n| V::N(n as i64)),
                "stages" => V::List(
                    e.stages
                        .iter()
                        .map(|n| V::N(*n as i64))
                        .collect::<Vec<_>>()
                        .into(),
                ),
                _ => return Err(invalid(p)),
            });
        }
        if let Self::Object(fields) = self {
            if let Some((_, v)) = fields.iter().find(|(k, _)| k == key) {
                return Ok(v.clone());
            }
        }
        Err(invalid(p))
    }
    fn equal(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::List(a), Self::List(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.equal(y))
            }
            (Self::Object(a), Self::Object(b)) => {
                a.len() == b.len()
                    && a.iter()
                        .zip(b.iter())
                        .all(|((x, v), (y, w))| x == y && v.equal(w))
            }
            (Self::Bytes(a), Self::Bytes(b)) => a == b,
            _ => self.compare(other) == Some(Ordering::Equal),
        }
    }
    fn compare(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Self::Null, Self::Null) => Some(Ordering::Equal),
            (Self::N(a), Self::N(b)) | (Self::Size(a), Self::Size(b)) => Some(a.cmp(b)),
            (Self::F(a), Self::F(b)) => a.partial_cmp(b),
            (Self::B(a), Self::B(b)) => Some(a.cmp(b)),
            (Self::S(a), Self::S(b)) => Some(a.cmp(b)),
            (Self::P(a), Self::P(b)) => Some(a.cmp(b)),
            _ => None,
        }
    }
}
fn combine(p: usize, op: &str, a: V, b: V) -> Result<V> {
    if matches!(op, "==" | "!=" | "<" | ">" | "<=" | ">=") {
        let ord = a.compare(&b);
        return Ok(V::B(match op {
            "==" => ord == Some(Ordering::Equal),
            "!=" => ord != Some(Ordering::Equal),
            "<" => ord == Some(Ordering::Less),
            ">" => ord == Some(Ordering::Greater),
            "<=" => ord.is_some_and(Ordering::is_le),
            _ => ord.is_some_and(Ordering::is_ge),
        }));
    }
    Ok(match (a, b) {
        (V::Size(a), V::Size(b)) => V::Size(
            match op {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                _ => None,
            }
            .filter(|&n| n >= 0)
            .ok_or_else(|| invalid(p))?,
        ),
        (V::N(a), V::N(b)) => V::N(
            match op {
                "+" => a.checked_add(b),
                "-" => a.checked_sub(b),
                "*" => a.checked_mul(b),
                "/" => a.checked_div(b),
                "%" => a.checked_rem(b),
                _ => None,
            }
            .ok_or_else(|| invalid(p))?,
        ),
        (V::F(a), V::F(b)) => {
            let n = match op {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                _ => a % b,
            };
            if !n.is_finite() {
                return Err(invalid(p));
            }
            V::F(n)
        }
        (V::S(mut a), V::S(b)) => {
            if a.len() + b.len() > LIMIT {
                return Err(limit(p));
            }
            a += &b;
            V::S(a)
        }
        _ => return Err(invalid(p)),
    })
}

#[derive(Clone, Default)]
struct Env {
    vars: HashMap<String, V>,
    row: Option<V>,
    source_stdin: bool,
    jump: Option<bool>,
    returned: Option<V>,
    depth: usize,
    main_args: Option<Arc<Vec<Expr>>>,
    status: i32,
}
pub fn program(b: &Block, source_stdin: bool, main_args: Vec<Expr>) -> Result<i32> {
    let mut env = Env {
        source_stdin,
        main_args: Some(Arc::new(main_args)),
        ..Env::default()
    };
    env.block(b)?;
    Ok(env.status)
}
impl Env {
    fn invoke(&self, f: &Routine, captured: &HashMap<String, V>, args: Vec<V>) -> Result<V> {
        if self.depth >= 48 || f.params.len() != args.len() {
            return Err(invalid(f.pos));
        }
        let mut env = Env {
            vars: captured.clone(),
            source_stdin: self.source_stdin,
            depth: self.depth + 1,
            ..Env::default()
        };
        for (param, value) in f.params.iter().zip(args) {
            env.vars.insert(param.name.clone(), value);
        }
        env.block(&f.body).map_err(|mut err| {
            if err.origin.is_none() {
                err.origin = f.origin.clone()
            }
            err
        })?;
        Ok(env.returned.unwrap_or(V::Unit))
    }
    fn row_key(&mut self, x: &Expr) -> Result<V> {
        match self.expr(x)? {
            V::Closure(f, vars) => self.invoke(
                &f,
                &vars,
                vec![self.row.clone().ok_or_else(|| invalid(x.0))?],
            ),
            v => Ok(v),
        }
    }
    fn block(&mut self, block: &Block) -> Result<V> {
        let mut names = vec![];
        let mut deferred = vec![];
        let mut outcome = (|| -> Result<V> {
            let mut value = V::Unit;
            for stmt in block {
                value = V::Unit;
                match stmt {
                    Bind(_, n, _, _, e) | Set(_, n, e) => {
                        let v = self.expr(e)?;
                        if matches!(stmt, Bind(..)) {
                            names.push(n)
                        }
                        self.vars.insert(n.clone(), v);
                    }
                    Do(e) => value = self.expr(e)?,
                    Defer(e) => deferred.push(e),
                    Test(..) => (),
                    Main(f) => {
                        let args = self.main_args.take().ok_or_else(|| invalid(f.pos))?;
                        let mut defaults = Env::default();
                        let args = args
                            .iter()
                            .map(|x| defaults.expr(x))
                            .collect::<Result<Vec<_>>>()?;
                        self.status = match self.invoke(f, &self.vars, args)? {
                            V::Unit => 0,
                            V::N(n) if (0..=125).contains(&n) => n as i32,
                            _ => {
                                return Err(error(
                                    "B2401",
                                    f.pos,
                                    "main returned a status outside 0 to 125",
                                ))
                            }
                        };
                    }
                    Return(_, value) => {
                        self.returned = Some(if let Some(e) = value {
                            self.expr(e)?
                        } else {
                            V::Unit
                        });
                    }
                    Throw(e) => {
                        let V::Fault(err) = self.expr(e)? else {
                            return Err(invalid(e.0));
                        };
                        return Err((*err).clone());
                    }
                    Try(_, body, n, handler) => {
                        if let Err(e) = self.block(body) {
                            if e.kind == "Cancelled" {
                                return Err(e);
                            }
                            self.vars.insert(n.clone(), V::Fault(Arc::new(e)));
                            let result = self.block(handler);
                            self.vars.remove(n);
                            result?;
                        }
                    }
                    For(p, n, e, b) => {
                        for item in self.expr(e)?.rows(*p)? {
                            self.vars.insert(n.clone(), item?);
                            let result = self.block(b);
                            self.vars.remove(n);
                            result?;
                            if self.returned.is_some() || self.jump.take() == Some(true) {
                                break;
                            }
                        }
                    }
                    While(e, b) => {
                        while matches!(self.expr(e)?, V::B(true)) {
                            self.block(b)?;
                            if self.returned.is_some() || self.jump.take() == Some(true) {
                                break;
                            }
                        }
                    }
                    Jump(_, br) => self.jump = Some(*br),
                }
                if self.jump.is_some() || self.returned.is_some() {
                    break;
                }
            }
            Ok(value)
        })();
        let jump = self.jump.take();
        let returned = self.returned.take();
        for call in deferred.into_iter().rev() {
            if let Err(err) = process::cleanup(|| self.expr(call)) {
                if let Err(first) = &mut outcome {
                    if first.cleanup.len() < 64 {
                        first.cleanup.push((err.code, err.at, err.status));
                    }
                } else {
                    outcome = Err(err);
                }
            }
        }
        if outcome.is_ok() {
            self.returned = returned;
        }
        self.jump = if outcome.is_ok() { jump } else { None };
        for k in names {
            self.vars.remove(k);
        }
        outcome
    }
    fn expr(&mut self, e: &Expr) -> Result<V> {
        let p = e.0;
        process::check_worker(p)?;
        Ok(match &e.1 {
            Named(..) | Spread(_) => return Err(invalid(p)),
            Nil => V::Null,
            BoolLit(b) => V::B(*b),
            Real(n) => V::F(*n),
            Number(n, Size) => V::Size(*n),
            Number(n, _) => V::N(*n),
            Text(s) | Category(s) => V::S(s.clone()),
            Var(n) => self.vars.get(n).ok_or_else(|| invalid(p))?.clone(),
            Row => self.row.clone().ok_or_else(|| invalid(p))?,
            Show(x) => V::S(self.expr(x)?.text(p)?),
            Object(fields) => {
                let mut out = vec![];
                let mut left = LIMIT;
                for (n, x) in fields {
                    let v = self.expr(x)?;
                    left = left
                        .checked_sub(n.len() + v.bytes())
                        .ok_or_else(|| limit(p))?;
                    out.push((n.clone(), v))
                }
                V::Object(out.into())
            }
            Array(a) => {
                let mut out = vec![];
                let mut left = LIMIT;
                for x in a {
                    let v = self.expr(x)?;
                    left = left.checked_sub(v.bytes()).ok_or_else(|| limit(p))?;
                    out.push(v)
                }
                V::List(out.into())
            }
            Field(x, key, safe) => {
                let v = self.expr(x)?;
                if *safe && matches!(v, V::Null) {
                    v
                } else {
                    v.field(p, key)?
                }
            }
            Index(x, i) => {
                let (V::List(list), V::N(i)) = (self.expr(x)?, self.expr(i)?) else {
                    return Err(invalid(p));
                };
                list.get(i as usize).ok_or_else(|| invalid(p))?.clone()
            }
            Unary(op, x) => match self.expr(x)? {
                V::B(v) if op == "!" => V::B(!v),
                V::N(n) => V::N(n.checked_neg().ok_or_else(|| invalid(p))?),
                V::F(n) => V::F(-n),
                _ => return Err(invalid(p)),
            },
            Bin(op, x, y) => {
                let a = self.expr(x)?;
                match (op.as_str(), &a) {
                    ("&&", V::B(false)) | ("||", V::B(true)) => a,
                    ("??", V::Null) | ("&&" | "||", _) => self.expr(y)?,
                    ("??", _) => a,
                    _ => combine(p, op, a, self.expr(y)?)?,
                }
            }
            Module(body, _) => Env::default().block(body)?,
            Lambda(f) => V::Closure(f.clone(), Arc::new(self.vars.clone())),
            Match(subject, arms) => {
                let v = self.expr(subject)?;
                let mut selected = None;
                for arm in arms {
                    let mut names = vec![];
                    let mut bind = |name: &String, value: V| {
                        if name != "_" {
                            self.vars.insert(name.clone(), value);
                            names.push(name.clone())
                        }
                    };
                    match &arm.pattern {
                        Pattern::Any(name) => bind(name, v.clone()),
                        Pattern::Fields(fields) => {
                            for (field, name) in fields {
                                bind(name, v.field(p, field)?)
                            }
                        }
                        Pattern::Exact(x) => {
                            if v.compare(&self.expr(x)?) != Some(Ordering::Equal) {
                                continue;
                            }
                        }
                    }
                    let outcome = (|| -> Result<Option<V>> {
                        if let Some(guard) = &arm.guard {
                            if !matches!(self.expr(guard)?, V::B(true)) {
                                return Ok(None);
                            }
                        }
                        let value = self.expr(&arm.value)?;
                        if arm.rethrow {
                            let V::Fault(err) = value else {
                                return Err(invalid(p));
                            };
                            return Err((*err).clone());
                        }
                        Ok(Some(value))
                    })();
                    for name in names {
                        self.vars.remove(&name);
                    }
                    if let Some(value) = outcome? {
                        selected = Some(value);
                        break;
                    }
                }
                selected.ok_or_else(|| invalid(p))?
            }
            If(c, y, n) => {
                if matches!(self.expr(c)?, V::B(true)) {
                    self.block(y)?
                } else {
                    self.block(n)?
                }
            }
            Call(name, a, ty) => self.call(p, name, a, ty.as_ref())?,
        })
    }
    fn process(&mut self, p: usize, name: &str, args: &[Expr]) -> Result<V> {
        let mut specs = vec![];
        let mut stage = process::Stage {
            accept: vec![0],
            ..Default::default()
        };
        let mut bytes = 0;
        let mut push = |v: V| -> Result<()> {
            // Only Path values receive filesystem normalization. A String
            // may contain literal backslashes, such as a printf format.
            let arg = match v {
                V::S(text) => std::ffi::OsString::from(text),
                other => other.path(p)?.into_os_string(),
            };
            bytes += arg.len() + 1;
            if bytes > LIMIT {
                return Err(limit(p));
            }
            if arg.as_bytes().contains(&0) {
                return Err(error("B2401", p, "An argument contains NUL"));
            }
            stage.args.push(arg);
            Ok(())
        };
        for arg in args {
            match &arg.1 {
                Named(key, x) => match (key.as_str(), self.expr(x)?) {
                    ("cwd", V::P(path)) => stage.cwd = Some(path),
                    ("timeout", V::N(n)) if n > 0 => {
                        stage.timeout = Some(std::time::Duration::from_nanos(n as u64))
                    }
                    ("env", V::Object(fields)) => {
                        for (k, v) in fields.iter() {
                            stage.env.push((k.clone(), v.text(p)?))
                        }
                    }
                    ("accept", V::List(values)) if !values.is_empty() => {
                        stage.accept = values
                            .iter()
                            .map(|v| match v {
                                V::N(n) if (0..=255).contains(n) => Ok(*n as i32),
                                _ => Err(invalid(arg.0)),
                            })
                            .collect::<Result<_>>()?
                    }
                    _ => return Err(invalid(arg.0)),
                },
                Spread(x) => {
                    for v in self.expr(x)?.rows(p)? {
                        push(v?)?
                    }
                }
                _ => match self.expr(arg)? {
                    V::Process(v) => specs = v.as_ref().clone(),
                    arg => push(arg)?,
                },
            }
        }
        if !stage.args.is_empty() {
            if stage.args[0].is_empty() {
                return Err(invalid(p));
            }
            specs.push(stage)
        } else if let Some(timeout) = stage.timeout {
            let last = specs.last_mut().ok_or_else(|| invalid(p))?;
            last.timeout = Some(last.timeout.map_or(timeout, |old| old.min(timeout)))
        }
        if specs.len() > 64 {
            return Err(limit(p));
        }
        if name == "cmd" {
            return Ok(V::Process(specs.into()));
        }
        process::execute(&specs, name == "capture", p)
    }
    fn call(&mut self, p: usize, name: &str, a: &[Expr], ty: Option<&Ty>) -> Result<V> {
        if let Some(V::Closure(f, vars)) = self.vars.get(name).cloned() {
            let args = a.iter().map(|x| self.expr(x)).collect::<Result<Vec<_>>>()?;
            return self.invoke(&f, &vars, args);
        }
        if matches!(name, "run" | "cmd" | "capture") {
            return self.process(p, name, a);
        }
        if name == "parallel_map" {
            return self.parallel(p, a);
        }
        if name == "time.now" {
            return Ok(data::now());
        }
        if name == "read_stdin" {
            if process::worker() {
                return Err(error("B2401", p, "Parallel tasks cannot read shared stdin"));
            }
            if self.source_stdin {
                return Err(error(
                    "B2201",
                    p,
                    "Standard input already contains the script",
                ));
            }
            return Ok(V::S(read(io::stdin(), LIMIT, p)?));
        }
        let input = self.expr(&a[0])?;
        let arg = || a.get(1).ok_or_else(|| invalid(p));
        Ok(match name {
            "assert" => {
                if !matches!(input, V::B(true)) {
                    return Err(error("B2701", p, "Expected true, found false"));
                }
                V::Unit
            }
            "assert_eq" => {
                let expected = self.expr(arg()?)?;
                if !input.equal(&expected) {
                    let msg = match (&input, &expected) {
                        (V::List(a), V::List(b)) => {
                            let index = a
                                .iter()
                                .zip(b.iter())
                                .position(|(x, y)| !x.equal(y))
                                .unwrap_or(a.len().min(b.len()));
                            format!(
                                "Lists differ at index {index}. Expected {} elements, found {}",
                                b.len(),
                                a.len()
                            )
                        }
                        (V::N(a), V::N(b)) | (V::Size(a), V::Size(b)) => {
                            format!("Expected {b}, found {a}")
                        }
                        _ => "Values differ".into(),
                    };
                    return Err(error("B2701", p, msg));
                }
                V::Unit
            }
            "write_stdout" => {
                let V::Bytes(v) = input else {
                    return Err(invalid(p));
                };
                // The outer C main exits without Rust's normal stdout teardown.
                // Flush here as a subsequent run() can inherit this same fd.
                let mut out = io::stdout().lock();
                out.write_all(&v)
                    .and_then(|_| out.flush())
                    .map_err(|e| ioerr(p, e))?;
                V::Unit
            }
            "text.decode" => {
                let V::Bytes(v) = input else {
                    return Err(invalid(p));
                };
                V::S(
                    std::str::from_utf8(&v)
                        .map_err(|_| error("B2201", p, "Expected UTF-8 bytes"))?
                        .to_owned(),
                )
            }
            "fs.plan_mkdir" => V::Plan(Arc::new(plan::Directory::preview(input.path(p)?, p)?)),
            "apply" => {
                let V::Plan(plan) = input else {
                    return Err(invalid(p));
                };
                V::S(plan.apply(p)?)
            }
            "path" => V::P(input.path(p)?),
            "join" => V::P(input.path(p)?.join(self.expr(arg()?)?.path(p)?)),
            "env.get" => std::env::var(input.text(p)?)
                .ok()
                .map(V::S)
                .unwrap_or(V::Null),
            "read_text" => {
                use std::os::unix::fs::OpenOptionsExt;
                let mut options = std::fs::OpenOptions::new();
                options.read(true);
                if process::worker() {
                    options.custom_flags(libc::O_NONBLOCK);
                }
                let file = options.open(input.path(p)?).map_err(|e| ioerr(p, e))?;
                if process::worker() && !file.metadata().map_err(|e| ioerr(p, e))?.is_file() {
                    return Err(error(
                        "B2201",
                        p,
                        "Parallel read_text requires a regular file",
                    ));
                }
                V::S(read(file, LIMIT, p)?)
            }
            "files" => files(input.path(p)?, p)?,
            "print" | "warn" => {
                let s = input.text(p)?;
                if name == "warn" {
                    writeln!(io::stderr(), "{s}")
                } else {
                    writeln!(io::stdout(), "{s}")
                }
                .map_err(|e| ioerr(p, e))?;
                V::Unit
            }
            "time.parse" => data::parse_time(&input.text(p)?, p)?,
            "time.format" => {
                let V::N(n) = input else {
                    return Err(invalid(p));
                };
                data::format_time(n, p)?
            }
            "fs.parent" => input
                .path(p)?
                .parent()
                .map(|dir| V::P(dir.into()))
                .unwrap_or(V::Null),
            "fs.name" | "fs.extension" => {
                let file = input.path(p)?;
                let value = if name == "fs.name" {
                    file.file_name()
                } else {
                    file.extension()
                };
                match value {
                    None => V::Null,
                    Some(s) => V::S(s.to_str().ok_or_else(|| invalid(p))?.into()),
                }
            }
            "http.get" => {
                let (mut timeout, mut max) = (0, 0);
                for arg in &a[1..] {
                    let Named(key, x) = &arg.1 else {
                        return Err(invalid(p));
                    };
                    match (key.as_str(), self.expr(x)?) {
                        ("timeout", V::N(n)) => timeout = n,
                        ("max_bytes", V::Size(n)) => max = n,
                        _ => return Err(invalid(p)),
                    }
                }
                data::get(input.text(p)?, timeout, max, p)?
            }
            "csv.decode" => {
                let (V::S(s), Some(Record(fields))) = (input, ty) else {
                    return Err(invalid(p));
                };
                data::csv_rows(s, fields, p)?
            }
            "csv.write" => {
                data::write_csv(input.rows(p)?, p)?;
                V::Unit
            }
            "json.lines.decode" => {
                let V::S(s) = input else {
                    return Err(invalid(p));
                };
                data::lines(s, ty.cloned(), p)
            }
            "json.decode" => {
                let V::S(text) = input else {
                    return Err(invalid(p));
                };
                json::decode(&text, ty, p)?
            }
            "json.write" => {
                write_json(&input, p)?;
                V::Unit
            }
            "json.lines.write" => {
                for v in input.rows(p)? {
                    write_json(&v?, p)?
                }
                V::Unit
            }
            "table" => {
                table(input.rows(p)?, p)?;
                V::Unit
            }
            "stream" => V::stream(input.rows(p)?),
            "count" => {
                let mut n = 0i64;
                for x in input.rows(p)? {
                    x?;
                    n = n.checked_add(1).ok_or_else(|| invalid(p))?
                }
                V::N(n)
            }
            "take" => {
                let V::N(n) = self.expr(arg()?)? else {
                    return Err(invalid(p));
                };
                V::stream(
                    input
                        .rows(p)?
                        .take(usize::try_from(n).map_err(|_| invalid(p))?),
                )
            }
            "select" => {
                let keys = a[1..]
                    .iter()
                    .map(|x| {
                        if let Text(k) = &x.1 {
                            Ok(k.clone())
                        } else {
                            Err(invalid(p))
                        }
                    })
                    .collect::<Result<Vec<_>>>()?;
                V::stream(input.rows(p)?.map(move |v| {
                    let row = v?;
                    Ok(V::Object(
                        keys.iter()
                            .map(|k| Ok((k.clone(), row.field(p, k)?)))
                            .collect::<Result<Vec<_>>>()?
                            .into(),
                    ))
                }))
            }
            "where" | "map" => {
                let mut env = self.clone();
                let key = arg()?.clone();
                let filter = name == "where";
                V::stream(input.rows(p)?.filter_map(move |row| {
                    env.row = Some(match row {
                        Ok(v) => v,
                        Err(e) => return Some(Err(e)),
                    });
                    match env.row_key(&key) {
                        Ok(V::B(false)) if filter => None,
                        Ok(V::B(true)) if filter => env.row.take().map(Ok),
                        result => Some(result),
                    }
                }))
            }
            "sort_by" | "collect" => {
                let mut left = LIMIT;
                let mut out = Vec::new();
                let mut env = self.clone();
                for item in input.rows(p)? {
                    let v = item?;
                    let key = if name == "sort_by" {
                        env.row = Some(v.clone());
                        env.row_key(arg()?)?
                    } else {
                        V::Unit
                    };
                    left = left
                        .checked_sub(v.bytes() + key.bytes())
                        .ok_or_else(|| limit(p))?;
                    out.push((key, v));
                }
                if name == "sort_by" {
                    out.sort_by(|x, y| x.0.compare(&y.0).unwrap_or(Ordering::Equal))
                }
                V::List(out.into_iter().map(|(_, v)| v).collect::<Vec<_>>().into())
            }
            _ => return Err(invalid(p)),
        })
    }
}

fn files(path: PathBuf, p: usize) -> Result<V> {
    let dir = std::fs::read_dir(path).map_err(|e| ioerr(p, e))?;
    Ok(V::stream(dir.filter_map(move |entry| {
        let read = || -> Result<Option<V>> {
            let item = entry.map_err(|e| ioerr(p, e))?;
            let meta = item.metadata().map_err(|e| ioerr(p, e))?;
            if !meta.is_file() {
                return Ok(None);
            }
            let name = item.file_name();
            let label = name.to_str().map(str::to_string).unwrap_or_else(|| {
                name.as_bytes()
                    .iter()
                    .map(|b| format!("\\x{b:02x}"))
                    .collect()
            });
            Ok(Some(V::Object(
                vec![
                    ("name".into(), V::S(label)),
                    ("path".into(), V::P(item.path())),
                    (
                        "size".into(),
                        V::Size(meta.len().try_into().map_err(|_| invalid(p))?),
                    ),
                ]
                .into(),
            )))
        };
        read().transpose()
    })))
}
fn write_json(v: &V, p: usize) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, v).map_err(|_| {
        error(
            "B2201",
            p,
            "Cannot write JSON. Check paths for invalid UTF-8",
        )
    })?;
    writeln!(out).map_err(|e| ioerr(p, e))
}
fn table(rows: Rows, p: usize) -> Result<()> {
    let mut out = io::stdout().lock();
    let clean = |s: &str| {
        s.chars()
            .flat_map(|ch| {
                if ch.is_control() {
                    ch.escape_default().collect::<Vec<_>>()
                } else {
                    vec![ch]
                }
            })
            .collect::<String>()
    };
    for (i, row) in rows.enumerate() {
        let v = row?;
        let line = if let V::Object(fields) = v {
            if i == 0 {
                writeln!(
                    out,
                    "{}",
                    fields
                        .iter()
                        .map(|(n, _)| n.as_str())
                        .collect::<Vec<_>>()
                        .join("\t")
                )
                .map_err(|e| ioerr(p, e))?
            }
            fields
                .iter()
                .map(|(_, x)| Ok(clean(&x.text(p)?)))
                .collect::<Result<Vec<_>>>()?
                .join("\t")
        } else {
            clean(&v.text(p)?)
        };
        writeln!(out, "{line}").map_err(|e| ioerr(p, e))?
    }
    Ok(())
}

#[path = "parallel.rs"]
mod parallel;
