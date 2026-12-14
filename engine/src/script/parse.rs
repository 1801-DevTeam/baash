// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;

#[derive(Clone, Default)]
struct Packages {
    graph: std::rc::Rc<std::cell::OnceCell<package::Graph>>,
    current: Option<String>,
}

struct Parser<'s> {
    src: &'s str,
    origin: Origin,
    tokens: Vec<(usize, &'s str, bool)>,
    i: usize,
    depth: usize,
    types: HashMap<String, Ty>,
    exports: HashMap<String, Export>,
    chain: Vec<PathBuf>,
    packages: Packages,
    remaining: std::rc::Rc<std::cell::Cell<usize>>,
}
#[derive(Clone)]
enum Export {
    Type(Ty),
    Constant(Stmt),
}
type Exports = HashMap<String, Export>;

pub(super) fn literal(e: &Expr) -> bool {
    match &e.1 {
        Nil | BoolLit(_) | Number(..) | Real(_) | Text(_) => true,
        Object(fields) => fields.iter().all(|(_, v)| literal(v)),
        Array(items) => items.iter().all(literal),
        _ => false,
    }
}
pub fn program(src: &str, file: &str) -> Result<Block> {
    let chain = if file == "-" {
        vec![]
    } else {
        vec![std::fs::canonicalize(file).map_err(|e| ioerr(0, e))?]
    };
    parse(
        src,
        chain,
        Packages::default(),
        std::rc::Rc::new(std::cell::Cell::new(4 * 1024 * 1024)),
    )
    .map(|(b, _)| b)
}
fn parse(
    src: &str,
    chain: Vec<PathBuf>,
    packages: Packages,
    remaining: std::rc::Rc<std::cell::Cell<usize>>,
) -> Result<(Block, Exports)> {
    remaining.set(
        remaining
            .get()
            .checked_sub(src.len() + 64)
            .ok_or_else(|| limit(0))?,
    );
    check_edition(src)?;
    let tokens = tokenize(src)?;
    let origin = chain
        .last()
        .map(|file| std::sync::Arc::new((file.to_string_lossy().into_owned(), src.to_owned())));
    let mut parser = Parser {
        origin,
        src,
        tokens,
        chain,
        packages,
        remaining,
        exports: HashMap::new(),
        i: 0,
        depth: 0,
        types: HashMap::new(),
    };
    let block = parser.block(false)?;
    Ok((block, parser.exports))
}

// Only leading comment directives are metadata. A string or comment in
// the body never changes the language in which the file is parsed.
fn check_edition(src: &str) -> Result<()> {
    let (mut edition, mut stdlib) = (false, false);
    let mut at = 0;
    for line in src.split_inclusive('\n') {
        let text = line.trim();
        if let Some(comment) = text.strip_prefix('#') {
            let mut fields = comment.split_whitespace();
            let valid = match fields.next() {
                Some("edition") => {
                    let first = !std::mem::replace(&mut edition, true);
                    first
                        && fields.next() == Some(EDITION.to_string().as_str())
                        && fields.next().is_none()
                }
                Some("stdlib") => {
                    let first = !std::mem::replace(&mut stdlib, true);
                    first && fields.next() == Some(STDLIB) && fields.next().is_none()
                }
                _ => true,
            };
            if !valid {
                return Err(error(
                    "B1302", at,
                    format!("Unsupported or repeated Script directive. Expected edition {EDITION} and stdlib {STDLIB}"),
                ));
            }
        } else if !text.is_empty() && !text.starts_with("///") {
            break;
        }
        at += line.len();
    }
    Ok(())
}

pub(super) fn tokenize(src: &str) -> Result<Vec<(usize, &str, bool)>> {
    let mut tokens = vec![];
    let mut nl = true;
    let mut i = 0;
    let b = src.as_bytes();
    while i < b.len() {
        let start = i;
        let ch = b[i];
        i += 1;
        match ch {
            b'\n' => {
                nl = true;
                continue;
            }
            b' ' | b'\t' | b'\r' => continue,
            b'/' if src[start..].starts_with("///") => {
                i += src[i..].find('\n').unwrap_or(src.len() - i);
                continue;
            }
            b'#' => {
                i += src[i..].find('\n').unwrap_or(src.len() - i);
                continue;
            }
            b'"' | b'\'' => loop {
                if i >= b.len() {
                    return Err(syntax(start, "Unclosed string"));
                }
                if b[i] == ch {
                    i += 1;
                    break;
                }
                if b[i] == b'\\' && ch == b'"' {
                    i += 1
                }
                i += 1;
            },
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                    i += 1
                }
            }
            b'0'..=b'9' => {
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1
                }
                if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1
                    }
                }
                while i < b.len() && b[i].is_ascii_alphabetic() {
                    i += 1
                }
            }
            _ if !ch.is_ascii() => {
                return Err(syntax(start, "Expected ASCII identifier or quoted text"))
            }
            _ => {
                if matches!(
                    src.get(start..=i),
                    Some(
                        "==" | "!="
                            | "<="
                            | ">="
                            | "&&"
                            | "||"
                            | "??"
                            | "?."
                            | "+="
                            | "-="
                            | "=>"
                            | "->"
                    )
                ) {
                    i += 1
                }
            }
        }
        if tokens.len() >= 65536 {
            return Err(limit(start));
        }
        tokens.push((start, &src[start..i], nl));
        nl = false;
    }
    tokens.push((i, "", true));
    Ok(tokens)
}

impl<'s> Parser<'s> {
    fn pos(&self) -> usize {
        self.tokens[self.i].0
    }
    fn peek(&self) -> &'s str {
        self.tokens[self.i].1
    }
    fn pop(&mut self) -> Result<&'s str> {
        let s = self.peek();
        if s.is_empty() {
            return Err(syntax(self.pos(), "Unexpected end of source"));
        }
        self.i += 1;
        Ok(s)
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(syntax(self.pos(), format!("Expected {s}")))
        }
    }
    fn name(&mut self) -> Result<String> {
        let p = self.pos();
        let s = self.pop()?;
        if !ident(s)
            || matches!(
                s,
                "true"
                    | "false"
                    | "null"
                    | "if"
                    | "else"
                    | "while"
                    | "for"
                    | "let"
                    | "var"
                    | "type"
                    | "try"
                    | "match"
                    | "fn"
                    | "return"
                    | "catch"
                    | "defer"
                    | "throw"
                    | "ErrorKind"
            )
        {
            return Err(syntax(p, "Expected a name"));
        }
        Ok(s.into())
    }
    fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > 48 {
            Err(syntax(self.pos(), "Nesting exceeds 48 levels"))
        } else {
            Ok(())
        }
    }
    fn end(&mut self, s: &str) -> Result<bool> {
        if self.eat(s) {
            return Ok(true);
        }
        self.need(",")?;
        Ok(self.eat(s))
    }
    fn ty(&mut self) -> Result<Ty> {
        self.enter()?;
        let p = self.pos();
        let mut t = match self.pop()? {
            "Bool" => Bool,
            "Int" => Int,
            "Float" => Float,
            "Size" => Size,
            "Duration" => Duration,
            "String" => Str,
            "Json" => Json,
            "Path" => Path,
            "Bytes" => Bytes,
            "Unit" => Unit,
            "fn" => {
                self.need("(")?;
                let mut args = vec![];
                while !self.eat(")") {
                    args.push(self.ty()?);
                    if self.end(")")? {
                        break;
                    }
                }
                self.need("->")?;
                Function(args, Box::new(self.ty()?))
            }
            "Stream" | "List" => {
                let stream = self.tokens[self.i - 1].1 == "Stream";
                self.need("[")?;
                let t = self.ty()?;
                self.need("]")?;
                if stream {
                    Stream(Box::new(t))
                } else {
                    List(Box::new(t))
                }
            }
            "{" => {
                let mut fields = vec![];
                while !self.eat("}") {
                    let k = self.name()?;
                    self.need(":")?;
                    if fields.iter().any(|(n, _)| n == &k) {
                        return Err(wrong(p, "Duplicate field"));
                    }
                    fields.push((k, self.ty()?));
                    if self.end("}")? {
                        break;
                    }
                }
                Record(fields)
            }
            n => self
                .types
                .get(n)
                .ok_or_else(|| wrong(p, "Unknown type"))?
                .clone(),
        };
        if self.eat("?") {
            t = Optional(Box::new(t))
        }
        self.depth -= 1;
        t.validate(p)?;
        Ok(t)
    }
    fn import(&mut self, p: usize, out: &mut Block) -> Result<()> {
        self.need("use")?;
        let path = self.pop()?;
        if !path.starts_with(['"', '\'']) {
            return Err(syntax(p, "Expected a quoted relative file"));
        }
        let Text(rel) = string(p, path)? else {
            return Err(syntax(p, "Import paths must be literal"));
        };
        let Some(file) = self.chain.last() else {
            return Err(wrong(p, "Relative imports need a source file"));
        };
        if self.chain.len() >= 24 {
            return Err(wrong(p, "Import chain too deep"));
        }
        let mut packages = self.packages.clone();
        let (path, source) = if rel.starts_with("./") || rel.starts_with("../") {
            if packages.current.is_some() {
                return Err(wrong(p, "Locked modules may import only declared packages"));
            }
            let path = std::fs::canonicalize(file.parent().unwrap().join(&rel))
                .map_err(|_| wrong(p, format!("Cannot resolve import {rel:?}")))?;
            if !path.is_file() {
                return Err(wrong(p, "Expected a regular module file"));
            }
            let source = read(
                std::fs::File::open(&path).map_err(|_| wrong(p, "Cannot open imported file"))?,
                1024 * 1024,
                p,
            )?;
            (path, source)
        } else {
            let base = self.chain[0].parent().unwrap();
            let at_import = |mut e: Error| {
                e.at = p;
                e
            };
            if packages.graph.get().is_none() {
                let graph = package::Graph::open(base).map_err(at_import)?;
                let _ = packages.graph.set(graph);
            }
            let (key, source) = packages
                .graph
                .get()
                .unwrap()
                .resolve(packages.current.as_deref().unwrap_or("."), &rel)
                .map_err(at_import)?;
            let path = base.join(&key).join("lib.baax");
            packages.current = Some(key);
            (path, source)
        };
        if self.chain.contains(&path) {
            return Err(wrong(
                p,
                format!("Import cycle {:?} includes {path:?}", self.chain),
            ));
        }
        let mut chain = self.chain.clone();
        chain.push(path);
        let exports = parse(&source, chain, packages, self.remaining.clone())
            .and_then(|(block, exports)| {
                check::program(&block)?;
                Ok(exports)
            })
            .map_err(|e| {
                let line = source
                    .get(..e.at)
                    .unwrap_or("")
                    .bytes()
                    .filter(|b| *b == b'\n')
                    .count()
                    + 1;
                wrong(p, format!("In {rel:?} line {line}, {}", e.message))
            })?;
        self.need("{")?;
        loop {
            let n = self.name()?;
            match exports
                .get(&n)
                .ok_or_else(|| wrong(p, format!("Missing export {n}")))?
            {
                Export::Type(ty) => {
                    if self.types.insert(n, ty.clone()).is_some() {
                        return Err(wrong(p, "Duplicate type import"));
                    }
                }
                Export::Constant(stmt) => out.push(stmt.clone()),
            }
            if self.end("}")? {
                break;
            }
        }
        Ok(())
    }
    fn routine(&mut self, pos: usize, main: bool) -> Result<std::sync::Arc<Routine>> {
        let mut lines = self.src[..pos]
            .lines()
            .rev()
            .skip_while(|s| s.trim().is_empty())
            .map_while(|s| s.trim().strip_prefix("///").map(str::trim))
            .collect::<Vec<_>>();
        lines.reverse();
        let doc = lines.join(" ");
        self.need("(")?;
        let mut params = vec![];
        let mut flag = false;
        while !self.eat(")") {
            if main && !flag && self.eat("*") {
                self.need(",")?;
                flag = true;
                continue;
            }
            let at = self.pos();
            let name = self.name()?;
            self.need(":")?;
            let ty = self.ty()?;
            let default = if main && self.eat("=") {
                let x = self.expr(0)?;
                if !literal(&x)
                    && !matches!(&x.1,Call(n,args,None) if n=="path" && matches!(args.as_slice(),[Expr(_,Text(_))]))
                {
                    return Err(wrong(
                        x.0,
                        "CLI defaults must be literal values or path literals",
                    ));
                }
                Some(x)
            } else {
                None
            };
            params.push(Param {
                pos: at,
                name,
                ty,
                flag,
                default,
            });
            if params.len() > 64 {
                return Err(limit(at));
            }
            if self.end(")")? {
                break;
            }
        }
        let result = if self.eat("->") { self.ty()? } else { Unit };
        let body = self.block(true)?;
        Ok(std::sync::Arc::new(Routine {
            origin: self.origin.clone(),
            pos,
            params,
            result,
            body,
            doc,
        }))
    }
    fn block(&mut self, nested: bool) -> Result<Block> {
        self.enter()?;
        if nested {
            self.need("{")?
        }
        let mut out = vec![];
        while !self.peek().is_empty() && !(nested && self.peek() == "}") {
            let p = self.pos();
            let export = !nested && self.eat("export");
            let module = !nested && self.chain.len() > 1;
            if export && !matches!(self.peek(), "type" | "let" | "fn") {
                return Err(wrong(p, "Export a type, function or immutable literal"));
            }
            if module && !matches!(self.peek(), "type" | "let" | "use" | "fn" | "test") {
                return Err(wrong(p, "Imported modules cannot run top-level actions"));
            }
            match self.peek() {
                "use" if !nested => self.import(p, &mut out)?,
                "type" if !nested => {
                    self.pop()?;
                    let n = self.name()?;
                    self.need("=")?;
                    let t = self.ty()?;
                    if export
                        && self
                            .exports
                            .insert(n.clone(), Export::Type(t.clone()))
                            .is_some()
                    {
                        return Err(wrong(p, "Duplicate export"));
                    }
                    if self.types.insert(n, t).is_some() {
                        return Err(wrong(p, "Duplicate type"));
                    }
                }
                "let" | "var" => {
                    let mutable = self.pop()? == "var";
                    let n = self.name()?;
                    let t = if self.eat(":") {
                        Some(self.ty()?)
                    } else {
                        None
                    };
                    self.need("=")?;
                    let e = self.expr(0)?;
                    if (module || export) && !literal(&e) {
                        return Err(wrong(p, "Module constants must be literal"));
                    }
                    let stmt = Bind(p, n.clone(), mutable, t, e);
                    if export
                        && self
                            .exports
                            .insert(n, Export::Constant(stmt.clone()))
                            .is_some()
                    {
                        return Err(wrong(p, "Duplicate export"));
                    }
                    out.push(stmt)
                }
                "for" => {
                    self.pop()?;
                    let n = self.name()?;
                    self.need("in")?;
                    out.push(For(p, n, self.expr(0)?, self.block(true)?))
                }
                "test"
                    if !nested
                        && self
                            .tokens
                            .get(self.i + 1)
                            .is_some_and(|t| t.1.starts_with(['\'', '"'])) =>
                {
                    self.pop()?;
                    let Text(name) = string(p, self.pop()?)? else {
                        return Err(syntax(p, "Use a literal test name"));
                    };
                    if !crate::history::clean(&name) || name.len() > 160 {
                        return Err(wrong(p, "Use a short printable test name"));
                    }
                    out.push(Test(p, name, self.block(true)?))
                }
                "fn" => {
                    self.pop()?;
                    if !nested && self.eat("main") {
                        if export || module {
                            return Err(wrong(p, "An imported module cannot have a main entry"));
                        }
                        out.push(Main(self.routine(p, true)?));
                    } else {
                        let name = self.name()?;
                        let f = self.routine(p, false)?;
                        let expr = Expr(p, Lambda(f.clone()));
                        if export {
                            if self.exports.len() >= 128 {
                                return Err(limit(p));
                            }
                            let mut bindings = tooling::declarations(&out);
                            bindings.push(Do(expr.clone()));
                            let ty = Function(
                                f.params.iter().map(|arg| arg.ty.clone()).collect(),
                                Box::new(f.result.clone()),
                            );
                            let stmt = Bind(
                                p,
                                name.clone(),
                                false,
                                None,
                                Expr(p, Module(std::sync::Arc::new(bindings), ty)),
                            );
                            if self
                                .exports
                                .insert(name.clone(), Export::Constant(stmt))
                                .is_some()
                            {
                                return Err(wrong(p, "Duplicate export"));
                            }
                        }
                        out.push(Bind(p, name, false, None, expr));
                    }
                }
                "return" => {
                    self.pop()?;
                    let value = if self.tokens[self.i].2 || self.peek() == "}" {
                        None
                    } else {
                        Some(self.expr(0)?)
                    };
                    out.push(Return(p, value))
                }
                "try" => {
                    self.pop()?;
                    let body = self.block(true)?;
                    self.need("catch")?;
                    let name = self.name()?;
                    out.push(Try(p, body, name, self.block(true)?))
                }
                "throw" => {
                    self.pop()?;
                    out.push(Throw(self.expr(0)?))
                }
                "defer" => {
                    self.pop()?;
                    out.push(Defer(self.expr(0)?))
                }
                "while" => {
                    self.pop()?;
                    out.push(While(self.expr(0)?, self.block(true)?))
                }
                "break" | "continue" => out.push(Jump(p, self.pop()? == "break")),
                _ if matches!(self.tokens[self.i + 1].1, "=" | "+=" | "-=") => {
                    let n = self.name()?;
                    let op = self.pop()?;
                    let mut e = self.expr(0)?;
                    if op != "=" {
                        e = Expr(
                            p,
                            Bin(
                                op[..1].into(),
                                Box::new(Expr(p, Var(n.clone()))),
                                Box::new(e),
                            ),
                        )
                    }
                    out.push(Set(p, n, e))
                }
                _ if module => return Err(wrong(p, "Expected a module declaration")),
                _ => out.push(Do(self.expr(0)?)),
            }
            if !self.tokens[self.i].2 && self.peek() != "}" {
                return Err(syntax(self.pos(), "Expected a newline between statements"));
            }
        }
        if nested {
            self.need("}")?
        }
        self.depth -= 1;
        Ok(out)
    }

    fn expr(&mut self, min: u8) -> Result<Expr> {
        self.enter()?;
        let p = self.pos();
        let tok = self.pop()?;
        let mut e = Expr(
            p,
            match tok {
                "true" | "false" => BoolLit(tok == "true"),
                "null" => Nil,
                "!" | "-" => Unary(tok.into(), Box::new(self.expr(10)?)),
                "(" => {
                    let e = self.expr(0)?;
                    self.need(")")?;
                    e.1
                }
                "[" => {
                    let mut v = vec![];
                    while !self.eat("]") {
                        v.push(self.expr(0)?);
                        if self.end("]")? {
                            break;
                        }
                    }
                    Array(v)
                }
                "{" => {
                    let mut fields = vec![];
                    while !self.eat("}") {
                        let key = self.name()?;
                        self.need(":")?;
                        if fields.iter().any(|(n, _)| n == &key) {
                            return Err(wrong(p, "Duplicate field"));
                        }
                        fields.push((key, self.expr(0)?));
                        if self.end("}")? {
                            break;
                        }
                    }
                    Object(fields)
                }
                "fn" => Lambda(self.routine(p, false)?),
                "match" => {
                    let subject = self.expr(0)?;
                    self.need("{")?;
                    let mut arms = vec![];
                    while !self.eat("}") {
                        let pos = self.pos();
                        let token = self.peek();
                        let pattern = if self.eat("{") {
                            let mut fields = vec![];
                            let mut seen = std::collections::HashSet::new();
                            while !self.eat("}") {
                                let key = self.name()?;
                                if !seen.insert(key.clone()) {
                                    return Err(wrong(pos, "Duplicate pattern field"));
                                }
                                let name = if self.eat(":") {
                                    self.name()?
                                } else {
                                    key.clone()
                                };
                                fields.push((key, name));
                                if self.end("}")? {
                                    break;
                                }
                            }
                            Pattern::Fields(fields)
                        } else if ident(token)
                            && !matches!(token, "true" | "false" | "null" | "ErrorKind")
                        {
                            Pattern::Any(self.name()?)
                        } else {
                            let x = self.expr(11)?;
                            if !matches!(
                                x.1,
                                Text(_) | Number(..) | Real(_) | Nil | BoolLit(_) | Category(_)
                            ) {
                                return Err(wrong(pos, "Expected a literal pattern or binding"));
                            }
                            Pattern::Exact(x)
                        };
                        let guard = if self.eat("if") {
                            Some(self.expr(0)?)
                        } else {
                            None
                        };
                        self.need("=>")?;
                        let rethrow = self.eat("throw");
                        arms.push(Arm {
                            pos,
                            pattern,
                            guard,
                            rethrow,
                            value: self.expr(0)?,
                        });
                        if self.end("}")? {
                            break;
                        }
                    }
                    Match(Box::new(subject), arms)
                }
                "if" => {
                    let c = self.expr(0)?;
                    let yes = self.block(true)?;
                    let no = if self.eat("else") {
                        self.block(true)?
                    } else {
                        vec![]
                    };
                    If(Box::new(c), yes, no)
                }
                "." => Field(Box::new(Expr(p, Row)), self.name()?, false),
                s if s.starts_with(['"', '\'']) => string(p, s)?,
                s if s.as_bytes()[0].is_ascii_digit() => number(p, s)?,
                "ErrorKind" => {
                    self.need(".")?;
                    let name = self.name()?;
                    if !ERROR_KINDS.contains(&name.as_str()) {
                        return Err(wrong(p, "Unknown error kind"));
                    }
                    Category(name)
                }
                s if ident(s) => {
                    let mut name = s.to_string();
                    if matches!(s, "json" | "env" | "text" | "fs" | "csv" | "time" | "http") {
                        let before = self.i;
                        while self.eat(".") {
                            name.push('.');
                            name += &self.name()?
                        }
                        if self.peek() != "(" {
                            self.i = before;
                            name.truncate(s.len());
                        }
                    }
                    if self.peek() == "(" {
                        self.call(name, None)?
                    } else {
                        Var(name)
                    }
                }
                _ => return Err(syntax(p, "Expected an expression")),
            },
        );
        for chain in 0..=96 {
            let op = self.peek();
            if self.tokens[self.i].2 && op != "|" {
                break;
            }
            let prec = match op {
                "|" => 1,
                "??" => 2,
                "||" => 3,
                "&&" => 4,
                "==" | "!=" => 5,
                "<" | ">" | ">=" | "<=" => 6,
                "+" | "-" => 7,
                "*" | "/" | "%" => 8,
                "." | "?." | "[" => 11,
                _ => break,
            };
            if prec < min {
                break;
            }
            if chain == 96 {
                return Err(syntax(p, "Expression is too long"));
            }
            let at = self.pos();
            self.pop()?;
            e = Expr(
                at,
                match op {
                    "|" => {
                        let mut name = self.name()?;
                        while self.eat(".") {
                            name.push('.');
                            name += &self.name()?
                        }
                        self.call(name, Some(e))?
                    }
                    "." | "?." => {
                        let name = self.name()?;
                        if self.peek() == "(" {
                            self.call(name, Some(e))?
                        } else {
                            Field(Box::new(e), name, op == "?.")
                        }
                    }
                    "[" => {
                        let i = self.expr(0)?;
                        self.need("]")?;
                        Index(Box::new(e), Box::new(i))
                    }
                    _ => Bin(op.into(), Box::new(e), Box::new(self.expr(prec + 1)?)),
                },
            );
        }
        self.depth -= 1;
        Ok(e)
    }
    fn call(&mut self, name: String, input: Option<Expr>) -> Result<Kind> {
        let mut args: Vec<_> = input.into_iter().collect();
        let mut ty = None;
        if self.eat("(") {
            while !self.eat(")") {
                if self.eat("as") {
                    self.need(":")?;
                    ty = Some(self.ty()?);
                    self.eat(",");
                    self.need(")")?;
                    break;
                }
                let p = self.pos();
                if self.peek() == "." && self.tokens.get(self.i + 1).is_some_and(|x| x.1 == ".") {
                    self.need(".")?;
                    self.need(".")?;
                    self.need(".")?;
                    args.push(Expr(p, Spread(Box::new(self.expr(0)?))));
                } else if ident(self.peek()) && self.tokens[self.i + 1].1 == ":" {
                    let key = self.name()?;
                    self.need(":")?;
                    args.push(Expr(p, Named(key, Box::new(self.expr(0)?))));
                } else {
                    args.push(self.expr(0)?);
                }
                if self.end(")")? {
                    break;
                }
            }
        }
        Ok(Call(name, args, ty))
    }
}
fn ident(s: &str) -> bool {
    !s.is_empty()
        && !s.as_bytes()[0].is_ascii_digit()
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn string(p: usize, s: &str) -> Result<Kind> {
    let body = &s[1..s.len() - 1];
    if s.starts_with('\'') {
        return Ok(Text(body.into()));
    }
    let mut it = body.char_indices().peekable();
    let mut text = String::new();
    let mut parts = vec![];
    while let Some((i, ch)) = it.next() {
        let at = p + i + 1;
        match ch {
            '\\' => text.push(match it.next().map(|x| x.1) {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('"') => '"',
                Some('\\') => '\\',
                _ => return Err(syntax(at, "Invalid string escape")),
            }),
            '{' | '}' if it.peek().is_some_and(|x| x.1 == ch) => {
                it.next();
                text.push(ch)
            }
            '{' => {
                parts.push(Expr(at, Text(std::mem::take(&mut text))));
                let mut end = None;
                for (j, c) in it.by_ref() {
                    if c == '}' {
                        end = Some(j);
                        break;
                    }
                }
                let key = &body[i + 1..end.ok_or_else(|| syntax(at, "Unclosed interpolation"))?];
                if !key.split('.').all(ident) || key.split('.').count() > 32 || parts.len() > 64 {
                    return Err(syntax(at, "Expected a simple interpolation path"));
                }
                let mut names = key.split('.');
                let mut e = Expr(at, Var(names.next().unwrap().into()));
                for k in names {
                    e = Expr(at, Field(Box::new(e), k.into(), false))
                }
                parts.push(Expr(at, Show(Box::new(e))))
            }
            '}' => return Err(syntax(at, "Use }} for a literal closing brace")),
            _ => text.push(ch),
        }
    }
    let mut e = Expr(p, Text(text));
    for x in parts.into_iter().rev() {
        e = Expr(x.0, Bin("+".into(), Box::new(x), Box::new(e)))
    }
    Ok(e.1)
}
pub(super) fn number(p: usize, s: &str) -> Result<Kind> {
    if s.contains('.') {
        return s
            .parse::<f64>()
            .ok()
            .filter(|v| v.is_finite())
            .map(Real)
            .ok_or_else(|| syntax(p, "Expected a finite float"));
    }
    let (digits, unit) = s.split_at(s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()));
    let (factor, t) = match unit {
        "" => (1, Int),
        "B" => (1, Size),
        "KB" => (1000, Size),
        "MB" => (1000000, Size),
        "GB" => (1000000000, Size),
        "KiB" => (1024, Size),
        "MiB" => (1048576, Size),
        "GiB" => (1073741824, Size),
        "ms" => (1000000, Duration),
        "s" => (1000000000, Duration),
        "m" => (60000000000, Duration),
        "h" => (3600000000000, Duration),
        _ => return Err(syntax(p, "Unknown unit")),
    };
    Ok(Number(
        digits
            .parse::<i64>()
            .ok()
            .and_then(|n| n.checked_mul(factor))
            .ok_or_else(|| wrong(p, "Integer literal out of range"))?,
        t,
    ))
}
