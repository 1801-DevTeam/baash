// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[derive(Clone, Default)]
struct Env {
    vars: HashMap<String, (Ty, bool)>,
    row: Option<Ty>,
    loops: usize,
    returns: Option<Ty>,
}
pub fn program(block: &Block) -> Result<()> {
    if let Some(main) = cli::entry(block) {
        for stmt in block {
            match stmt {
                Main(f) if std::sync::Arc::ptr_eq(f, main) => (),
                Test(..) => (),
                Bind(_, _, false, _, expr)
                    if matches!(expr.1, Lambda(_) | Module(..)) || parse::literal(expr) =>
                {
                    ()
                }
                _ => {
                    return Err(wrong(
                        main.pos,
                        "A main entry allows only declarations and literal constants at top level",
                    ))
                }
            }
        }
        cli::validate(main)?;
    }
    let mut tests = std::collections::HashSet::new();
    for s in block {
        if let Test(pos, name, _) = s {
            if !tests.insert(name) {
                return Err(wrong(*pos, "Duplicate test name"));
            }
        }
    }
    Env::default().block(block, false)?;
    if !tests.is_empty() {
        let declarations = tooling::declarations(block);
        let mut env = Env::default();
        env.block(&declarations, false)?;
        for s in block {
            if let Test(_, _, body) = s {
                env.clone().block(body, false)?;
            }
        }
    }
    Ok(())
}
fn expect(p: usize, want: &Ty, got: &Ty) -> Result<()> {
    if want == got {
        return Ok(());
    }
    if let Optional(t) = want {
        if got == &Null || got == t.as_ref() {
            return Ok(());
        }
    }
    Err(wrong(
        p,
        format!("Expected {}, found {}", want.name(), got.name()),
    ))
}
fn sequence(t: Ty) -> Ty {
    Stream(Box::new(t))
}
fn scalar(t: &Ty) -> bool {
    matches!(t, Int | Float | Size | Duration | Str | Bool | Path | Null)
}
fn comparable(t: &Ty) -> bool {
    match t {
        List(t) | Optional(t) => comparable(t),
        Record(fields) => fields.iter().all(|(_, v)| comparable(v)),
        _ => scalar(t) || matches!(t, ErrorKind | Bytes),
    }
}
fn decodable(t: &Ty) -> bool {
    match t {
        List(t) | Optional(t) => decodable(t),
        Record(fields) => fields.iter().all(|(_, t)| decodable(t)),
        _ => matches!(t, Json | Str | Int | Bool | Size),
    }
}
fn finishes(block: &Block) -> bool {
    block.iter().any(|stmt| match stmt {
        Return(..) | Throw(_) => true,
        Do(Expr(_, If(_, yes, no))) => finishes(yes) && finishes(no),
        Try(_, body, _, handler) => finishes(body) && finishes(handler),
        _ => false,
    })
}
impl Env {
    fn bind(&mut self, p: usize, name: &str, t: Ty, mutable: bool) -> Result<()> {
        if self.vars.contains_key(name) {
            return Err(wrong(p, format!("Binding {name} already exists")));
        }
        if self.vars.len() >= 1024 {
            return Err(limit(p));
        }
        t.validate(p)?;
        self.vars.insert(name.to_string(), (t, mutable));
        Ok(())
    }
    fn routine(&self, f: &Routine) -> Result<Ty> {
        let mut local = self.clone();
        local.vars.retain(|_, (_, mutable)| !*mutable);
        local.row = None;
        local.loops = 0;
        local.returns = Some(f.result.clone());
        for arg in &f.params {
            if let Some(default) = &arg.default {
                expect(arg.pos, &arg.ty, &Env::default().expr(default)?)?
            }
            local.bind(arg.pos, &arg.name, arg.ty.clone(), false)?;
        }
        local.block(&f.body, false)?;
        if f.result != Unit && !finishes(&f.body) {
            return Err(wrong(
                f.pos,
                "A non-Unit function must return on every path",
            ));
        }
        Ok(Function(
            f.params.iter().map(|arg| arg.ty.clone()).collect(),
            Box::new(f.result.clone()),
        ))
    }
    fn block(&mut self, block: &Block, yield_last: bool) -> Result<Ty> {
        let mut last = Unit;
        for (i, s) in block.iter().enumerate() {
            last = Unit;
            match s {
                Bind(p, n, m, ann, e) => {
                    let got = if matches!(&e.1,Array(a) if a.is_empty())
                        && matches!(ann, Some(List(_)))
                    {
                        ann.clone().unwrap()
                    } else {
                        self.expr(e)?
                    };
                    if let Some(t) = ann {
                        expect(e.0, t, &got)?
                    } else if got == Null {
                        return Err(wrong(*p, "Give null a nullable type"));
                    }
                    self.bind(*p, n, ann.clone().unwrap_or(got), *m)?
                }
                Set(p, n, e) => {
                    let Some((t, true)) = self.vars.get(n) else {
                        return Err(wrong(*p, "Assignment requires a var binding"));
                    };
                    expect(e.0, t, &self.expr(e)?)?
                }
                For(p, n, e, b) => {
                    let mut nested = self.clone();
                    nested.loops += 1;
                    nested.bind(*p, n, self.expr(e)?.element(e.0)?.clone(), false)?;
                    nested.block(b, false)?;
                }
                While(c, b) => {
                    expect(c.0, &Bool, &self.expr(c)?)?;
                    let mut nested = self.clone();
                    nested.loops += 1;
                    nested.block(b, false)?;
                }
                Test(..) => (),
                Main(f) => {
                    self.routine(f)?;
                }
                Return(pos, value) => {
                    let expected = self
                        .returns
                        .as_ref()
                        .ok_or_else(|| wrong(*pos, "Return requires a function body"))?;
                    let actual = if let Some(e) = value {
                        self.expr(e)?
                    } else {
                        Unit
                    };
                    expect(*pos, expected, &actual)?;
                }
                Try(p, body, n, recovery) => {
                    self.clone().block(body, false)?;
                    let mut handler = self.clone();
                    handler.bind(*p, n, Fault, false)?;
                    handler.block(recovery, false)?;
                }
                Throw(e) => expect(e.0, &Fault, &self.expr(e)?)?,
                Defer(e) => {
                    let mut cleanup = self.clone();
                    cleanup.loops = 0;
                    cleanup.returns = None;
                    if !matches!(e.1, Call(..))
                        || matches!(cleanup.expr(e)?, Stream(_) | Process | DirectoryPlan)
                    {
                        return Err(wrong(e.0, "Defer a call that performs cleanup"));
                    }
                }
                Jump(p, _) if self.loops == 0 => {
                    return Err(wrong(*p, "Loop control outside a loop"))
                }
                Jump(..) => (),
                Do(e) => {
                    let value = yield_last && i + 1 == block.len();
                    if let If(c, y, n) = &e.1 {
                        if !value {
                            self.condition(c, y, n, false)?;
                            continue;
                        }
                    }
                    last = self.expr(e)?;
                    if !value && matches!(last, Stream(_) | Process | DirectoryPlan) {
                        return Err(wrong(
                            e.0,
                            "Unused stream or command. Choose an explicit sink",
                        ));
                    }
                }
            }
        }
        Ok(last)
    }
    fn condition(&self, c: &Expr, y: &Block, n: &Block, value: bool) -> Result<Ty> {
        expect(c.0, &Bool, &self.expr(c)?)?;
        let mut yes = self.clone();
        let mut no = self.clone();
        if value {
            yes.returns = None;
            no.returns = None;
            yes.loops = 0;
            no.loops = 0;
        }
        if let Bin(op, l, r) = &c.1 {
            if let (Var(name), Nil) = (&l.1, &r.1) {
                let branch = if op == "!=" { &mut yes } else { &mut no };
                if let Some((Optional(t), false)) = self.vars.get(name) {
                    branch.vars.insert(name.clone(), (*t.clone(), false));
                }
            }
        }
        let a = yes.block(y, value)?;
        let b = no.block(n, value)?;
        if value {
            if n.is_empty() {
                return Err(wrong(c.0, "An if value requires else"));
            }
            expect(c.0, &a, &b)?;
            Ok(a)
        } else {
            Ok(Unit)
        }
    }
    fn expr(&self, e: &Expr) -> Result<Ty> {
        let p = e.0;
        Ok(match &e.1 {
            Named(..) | Spread(_) => return Err(wrong(p, "Unexpected named or spread argument")),
            Nil => Null,
            Category(_) => ErrorKind,
            BoolLit(_) => Bool,
            Number(_, t) => t.clone(),
            Real(_) => Float,
            Text(_) => Str,
            Var(n) => self
                .vars
                .get(n)
                .ok_or_else(|| wrong(p, format!("Unknown binding {n}")))?
                .0
                .clone(),
            Row => self
                .row
                .clone()
                .ok_or_else(|| wrong(p, "A row field requires a row operator"))?,
            Show(x) => {
                if !scalar(&self.expr(x)?) {
                    return Err(wrong(p, "Interpolate a scalar field"));
                }
                Str
            }
            Object(a) => Record(
                a.iter()
                    .map(|(n, x)| Ok((n.clone(), self.expr(x)?)))
                    .collect::<Result<_>>()?,
            ),
            Array(a) => {
                let t = self.expr(
                    a.first()
                        .ok_or_else(|| wrong(p, "An empty list needs a type"))?,
                )?;
                for x in &a[1..] {
                    expect(x.0, &t, &self.expr(x)?)?
                }
                List(Box::new(t))
            }
            Field(x, n, safe) => {
                let t = self.expr(x)?;
                if *safe {
                    let Optional(t) = t else {
                        return Err(wrong(p, "Safe access expects a nullable record"));
                    };
                    let f = t.field(p, n)?;
                    if matches!(f, Optional(_)) {
                        f
                    } else {
                        Optional(Box::new(f))
                    }
                } else {
                    t.field(p, n)?
                }
            }
            Index(x, i) => {
                expect(i.0, &Int, &self.expr(i)?)?;
                let List(t) = self.expr(x)? else {
                    return Err(wrong(p, "Expected List"));
                };
                *t
            }
            Lambda(f) => self.routine(f)?,
            Module(_, ty) => ty.clone(),
            Match(subject, arms) => self.match_type(p, subject, arms)?,
            If(c, y, n) => self.condition(c, y, n, true)?,
            Unary(op, x) => {
                let t = self.expr(x)?;
                if !(op == "!" && t == Bool || op == "-" && matches!(t, Int | Float)) {
                    return Err(wrong(p, "Expected !Bool or a signed number"));
                }
                t
            }
            Bin(op, x, y) => {
                let a = self.expr(x)?;
                let b = self.expr(y)?;
                match op.as_str() {
                    "??" => {
                        let Optional(t) = a else {
                            return Err(wrong(p, "Left operand must be nullable"));
                        };
                        expect(y.0, &t, &b)?;
                        *t
                    }
                    "==" | "!="
                        if matches!((&a, &b), (Optional(_), Null) | (Null, Optional(_))) =>
                    {
                        Bool
                    }
                    _ => {
                        expect(y.0, &a, &b)?;
                        match op.as_str() {
                            "&&" | "||" if a == Bool => Bool,
                            "==" | "!=" if scalar(&a) || a == ErrorKind => Bool,
                            "<" | ">" | "<=" | ">="
                                if matches!(a, Int | Float | Duration | Size | Str) =>
                            {
                                Bool
                            }
                            "+" if a == Str => Str,
                            "+" | "-" if matches!(a, Size | Duration) => a,
                            "+" | "-" | "*" | "/" | "%" if matches!(a, Int | Float) => a,
                            _ => {
                                return Err(wrong(p, format!("Cannot use {op} with {}", a.name())))
                            }
                        }
                    }
                }
            }
            Call(name, args, ty) => self.call(p, name, args, ty)?,
        })
    }
    fn match_type(&self, p: usize, subject: &Expr, arms: &[Arm]) -> Result<Ty> {
        let ty = self.expr(subject)?;
        let mut fallback = false;
        let mut covered = std::collections::HashSet::new();
        let mut result = None;
        for arm in arms {
            if fallback {
                return Err(wrong(
                    arm.pos,
                    "Unreachable arm after an unconditional match",
                ));
            }
            let mut local = self.clone();
            let mut bind = |name: &str, t: Ty| {
                if name == "_" {
                    Ok(())
                } else {
                    local.bind(arm.pos, name, t, false)
                }
            };
            match &arm.pattern {
                Pattern::Any(name) => {
                    bind(name, ty.clone())?;
                    fallback = arm.guard.is_none();
                }
                Pattern::Fields(fields) => {
                    if !matches!(ty, Record(_)) {
                        return Err(wrong(arm.pos, "Destructuring requires a record"));
                    }
                    for (field, name) in fields {
                        bind(name, ty.field(arm.pos, field)?)?;
                    }
                    fallback = arm.guard.is_none();
                }
                Pattern::Exact(x) => {
                    expect(arm.pos, &ty, &self.expr(x)?)?;
                    let key = match &x.1 {
                        Category(name) => name.clone(),
                        BoolLit(v) => v.to_string(),
                        other => format!("{other:?}"),
                    };
                    if covered.contains(&key) {
                        return Err(wrong(arm.pos, "Pattern already covered"));
                    }
                    if arm.guard.is_none() {
                        covered.insert(key);
                    }
                }
            }
            if let Some(g) = &arm.guard {
                expect(g.0, &Bool, &local.expr(g)?)?
            }
            let value = local.expr(&arm.value)?;
            if arm.rethrow {
                expect(arm.value.0, &Fault, &value)?
            } else if let Some(prev) = &result {
                expect(arm.value.0, prev, &value)?
            } else {
                result = Some(value)
            }
        }
        let cases: &[&str] = match ty {
            Bool => &["true", "false"],
            ErrorKind => ERROR_KINDS,
            _ => &[],
        };
        if !fallback {
            let missing = cases
                .iter()
                .copied()
                .filter(|k| !covered.contains(*k))
                .collect::<Vec<_>>();
            if cases.is_empty() || !missing.is_empty() {
                let reason = if missing.is_empty() {
                    "Open value".into()
                } else {
                    format!("Missing {}", missing.join(", "))
                };
                return Err(wrong(
                    p,
                    format!("{reason}. Add a fallback arm with _ => ..."),
                ));
            }
        }
        Ok(result.unwrap_or(Unit))
    }
    fn process(&self, p: usize, name: &str, args: &[Expr]) -> Result<Ty> {
        let mut positional = 0;
        let mut pipeline = false;
        let mut options = std::collections::HashSet::new();
        for arg in args {
            match &arg.1 {
                Named(key, x) => {
                    if !options.insert(key) {
                        return Err(wrong(arg.0, "Duplicate process option"));
                    }
                    let t = self.expr(x)?;
                    let ok = match key.as_str() {
                        "cwd" => t == Path,
                        "timeout" => t == Duration,
                        "accept" => t == List(Box::new(Int)),
                        "env" => {
                            matches!(t,Record(ref fields) if fields.iter().all(|(_,v)|v==&Str))
                        }
                        _ => false,
                    };
                    if !ok {
                        return Err(wrong(
                            arg.0,
                            format!("Invalid process option {key} with type {}", t.name()),
                        ));
                    }
                }
                Spread(x) => {
                    if !options.is_empty()
                        || positional == 0
                        || pipeline && positional == 1
                        || !matches!(self.expr(x)?,List(t) if matches!(*t,Path|Str))
                    {
                        return Err(wrong(
                            arg.0,
                            "Spread a List[String] or List[Path] after the program",
                        ));
                    }
                    positional += 1;
                }
                _ => {
                    if !options.is_empty() {
                        return Err(wrong(arg.0, "Put arguments before named options"));
                    }
                    let t = self.expr(arg)?;
                    if positional == 0 && t == Process {
                        pipeline = true
                    } else if !matches!(t, Str | Path) {
                        return Err(wrong(
                            arg.0,
                            format!("Expected String or Path, found {}", t.name()),
                        ));
                    }
                    positional += 1;
                }
            }
        }
        if positional == 0
            || pipeline && (name == "cmd" && positional == 1 || name != "cmd" && positional != 1)
        {
            return Err(wrong(
                p,
                "Expected a program with arguments or a process description",
            ));
        }
        if pipeline && name != "cmd" && options.iter().any(|k| k.as_str() != "timeout") {
            return Err(wrong(
                p,
                "Set stage options on cmd, or a pipeline timeout on capture or run",
            ));
        }
        Ok(if name == "cmd" {
            Process
        } else {
            process::output_type(name == "capture")
        })
    }
    fn call(&self, p: usize, name: &str, args: &[Expr], ty: &Option<Ty>) -> Result<Ty> {
        if ty.is_some() && !matches!(name, "json.decode" | "json.lines.decode" | "csv.decode") {
            return Err(wrong(p, "Only decoders accept as"));
        }
        if let Some((Function(params, ret), _)) = self.vars.get(name) {
            if args.len() != params.len() {
                return Err(wrong(
                    p,
                    format!("Expected {} arguments to {name}", params.len()),
                ));
            }
            for (arg, t) in args.iter().zip(params) {
                expect(arg.0, t, &self.expr(arg)?)?
            }
            return Ok(*ret.clone());
        }
        if matches!(name, "run" | "cmd" | "capture") {
            return self.process(p, name, args);
        }
        if name == "time.now" && args.is_empty() {
            return Ok(Int);
        }
        if name == "read_stdin" && args.is_empty() {
            return Ok(Str);
        }
        let Some(first) = args.first() else {
            return Err(wrong(p, format!("{name} needs an argument")));
        };
        let t = self.expr(first)?;
        let bad = || {
            wrong(
                p,
                format!(
                    "Invalid call to {name} with {} and {} extra arguments",
                    t.name(),
                    args.len() - 1
                ),
            )
        };
        Ok(match (name, &args[1..]) {
            ("parallel_map", options) => {
                let List(item) = &t else {
                    return Err(wrong(p, "parallel_map needs a List"));
                };
                let mut limit_seen = false;
                let mut output = None;
                let mut collect = false;
                for Expr(pos, opt) in options {
                    let Named(key, value) = opt else {
                        return Err(bad());
                    };
                    match key.as_str() {
                        "limit" if !limit_seen => {
                            expect(*pos, &Int, &self.expr(value)?)?;
                            if matches!(value.1,Number(n,_) if !(1..=32).contains(&n)) {
                                return Err(wrong(*pos, "Expected limit from 1 to 32"));
                            }
                            limit_seen = true;
                        }
                        "do" if output.is_none() => {
                            let Function(params, ret) = self.expr(value)? else {
                                return Err(bad());
                            };
                            if params.len() != 1 {
                                return Err(bad());
                            }
                            expect(*pos, &params[0], item)?;
                            if !materialized(&ret) || !materialized(item) {
                                return Err(wrong(
                                    *pos,
                                    "Parallel inputs and results must be materialized data",
                                ));
                            }
                            output = Some(ret);
                        }
                        "on_error" if !collect && matches!(&value.1,Text(s) if s=="collect") => {
                            collect = true
                        }
                        _ => return Err(wrong(*pos, "Unknown or repeated parallel_map option")),
                    }
                }
                let ret = output.ok_or_else(bad)?;
                if !limit_seen {
                    return Err(wrong(p, "Expected limit from 1 to 32"));
                }
                if collect {
                    List(Box::new(Record(vec![
                        ("ok".into(), Bool),
                        ("value".into(), Optional(ret)),
                        ("error".into(), Optional(Box::new(Fault))),
                    ])))
                } else {
                    List(ret)
                }
            }
            ("print" | "warn", []) if scalar(&t) => Unit,
            ("assert", []) if t == Bool => Unit,
            ("assert_eq", [other]) if comparable(&t) => {
                expect(other.0, &t, &self.expr(other)?)?;
                Unit
            }
            ("write_stdout", []) if t == Bytes => Unit,
            ("text.decode", []) if t == Bytes => Str,
            ("fs.plan_mkdir", []) if t == Path => DirectoryPlan,
            ("apply", []) if t == DirectoryPlan => Str,
            ("preview", _) | ("fs.preview", _) => {
                return Err(wrong(
                    p,
                    "Unsupported preview. Only fs.plan_mkdir(Path) can describe an exact change",
                ))
            }
            ("path", []) if t == Str => Path,
            ("join", [x]) if t == Path => {
                expect(x.0, &Str, &self.expr(x)?)?;
                Path
            }
            ("env.get", []) if t == Str => Optional(Box::new(Str)),
            ("read_text", []) if matches!(t, Path | Str) => Str,
            ("files", []) if matches!(t, Path | Str) => sequence(Record(vec![
                ("name".into(), Str),
                ("path".into(), Path),
                ("size".into(), Size),
            ])),
            ("time.parse", []) if t == Str => Int,
            ("time.format", []) if t == Int => Str,
            ("fs.name" | "fs.extension", []) if t == Path => Optional(Box::new(Str)),
            ("fs.parent", []) if t == Path => Optional(Box::new(Path)),
            ("http.get", [a, b]) if t == Str => {
                let mut seen = false;
                let mut bytes = false;
                for option in [a, b] {
                    match &option.1 {
                        Named(k, x) if k == "timeout" && !seen => {
                            expect(x.0, &Duration, &self.expr(x)?)?;
                            seen = true;
                        }
                        Named(k, x) if k == "max_bytes" && !bytes => {
                            expect(x.0, &Size, &self.expr(x)?)?;
                            bytes = true;
                        }
                        _ => return Err(wrong(p, "Supply timeout and max_bytes once each")),
                    }
                }
                Record(vec![("status".into(), Int), ("body".into(), Bytes)])
            }
            ("csv.decode", []) if t == Str => {
                let Some(Record(fields)) = ty else {
                    return Err(wrong(p, "CSV requires as: Row with a record type"));
                };
                if fields.is_empty() || fields.iter().any(|(_, t)| !data::csv_field(t)) {
                    return Err(bad());
                }
                sequence(Record(fields.clone()))
            }
            ("csv.write", []) => {
                let Record(fields) = t.element(p)? else {
                    return Err(bad());
                };
                if fields.is_empty() || fields.iter().any(|(_, t)| !data::csv_field(t)) {
                    return Err(bad());
                }
                Unit
            }
            ("json.decode" | "json.lines.decode", []) => {
                expect(first.0, &Str, &t)?;
                let t = ty.clone().unwrap_or(Json);
                if !decodable(&t) {
                    return Err(wrong(
                        p,
                        "Unsupported JSON type. Use Json to preserve exact numbers",
                    ));
                }
                if name == "json.lines.decode" {
                    sequence(t)
                } else {
                    t
                }
            }
            ("json.write", [])
                if !matches!(
                    t,
                    Stream(_)
                        | Unit
                        | Bytes
                        | Process
                        | DirectoryPlan
                        | Fault
                        | ErrorKind
                        | Function(..)
                ) =>
            {
                Unit
            }
            ("table" | "json.lines.write", []) => {
                t.element(p)?;
                Unit
            }
            ("stream", []) if matches!(t, List(_)) => sequence(t.element(p)?.clone()),
            ("collect", []) => List(Box::new(t.element(p)?.clone())),
            ("count", []) => {
                t.element(p)?;
                Int
            }
            ("take", [x]) => {
                expect(x.0, &Int, &self.expr(x)?)?;
                sequence(t.element(p)?.clone())
            }
            ("where" | "map" | "sort_by", [x]) => {
                let row = t.element(p)?.clone();
                let mut child = self.clone();
                child.row = Some(row.clone());
                let key = match child.expr(x)? {
                    Function(params, ret) if params.as_slice() == [row.clone()] => *ret,
                    Function(..) => return Err(wrong(x.0, "Row callback must take one row")),
                    t => t,
                };
                match name {
                    "where" => {
                        expect(x.0, &Bool, &key)?;
                        sequence(row)
                    }
                    "map" => sequence(key),
                    _ if matches!(key, Int | Size | Duration | Float | Str) => List(Box::new(row)),
                    _ => return Err(wrong(x.0, "Expected a sortable field")),
                }
            }
            ("select", keys) if !keys.is_empty() => {
                let row = t.element(p)?;
                let mut fields = vec![];
                for x in keys {
                    let Text(key) = &x.1 else {
                        return Err(wrong(x.0, "Expected a literal field name"));
                    };
                    if fields.iter().any(|(n, _)| n == key) {
                        return Err(wrong(x.0, "Duplicate selection"));
                    }
                    fields.push((key.clone(), row.field(x.0, key)?))
                }
                sequence(Record(fields))
            }
            _ => return Err(bad()),
        })
    }
}

fn materialized(t: &Ty) -> bool {
    match t {
        List(t) | Optional(t) => materialized(t),
        Record(fields) => fields.iter().all(|(_, t)| materialized(t)),
        Stream(_) | Function(..) | DirectoryPlan | Process => false,
        _ => true,
    }
}
