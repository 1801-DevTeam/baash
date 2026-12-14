// SPDX-License-Identifier: GPL-3.0-or-later
//! Data-only CLI generation. No script evaluation for usage or completion.
use super::*;
use std::sync::Arc;

pub fn entry(block: &Block) -> Option<&Arc<Routine>> {
    block
        .iter()
        .find_map(|s| if let Main(f) = s { Some(f) } else { None })
}
fn inner(ty: &Ty) -> &Ty {
    if let Optional(t) = ty {
        t
    } else {
        ty
    }
}
fn switch(a: &Param) -> bool {
    a.flag && a.ty == Bool && matches!(a.default, Some(Expr(_, BoolLit(false))))
}
fn flag(a: &Param) -> String {
    format!("--{}", a.name.replace('_', "-"))
}
pub fn validate(f: &Routine) -> Result<()> {
    if !matches!(f.result, Unit | Int) {
        return Err(wrong(f.pos, "main returns Unit or Int"));
    }
    let mut optional = false;
    for arg in &f.params {
        if !matches!(
            inner(&arg.ty),
            Str | Path | Bool | Size | Duration | Int | Float
        ) {
            return Err(wrong(arg.pos, "Expected a scalar CLI parameter"));
        }
        if arg.flag && (arg.name == "help" || arg.name.starts_with('_')) {
            return Err(wrong(arg.pos, "Reserved CLI flag name"));
        }
        if !arg.flag && optional && arg.default.is_none() {
            return Err(wrong(
                arg.pos,
                "Required positional argument after a default",
            ));
        }
        optional |= arg.default.is_some();
    }
    Ok(())
}
fn usage(file: &str, f: &Routine) -> String {
    let mut out = format!("Usage  baash --script run {file:?}");
    for a in &f.params {
        let mut item = if a.flag { flag(a) } else { a.name.clone() };
        if !switch(a) {
            item.push_str(&format!(" <{}>", a.ty.name()));
        }
        out.push(' ');
        if a.default.is_some() {
            out.push_str(&format!("[{item}]"))
        } else {
            out.push_str(&item)
        }
    }
    if !f.doc.is_empty() {
        out.push('\n');
        out.extend(f.doc.chars().filter(|c| !c.is_control()));
    }
    out
}
fn parse_value(a: &Param, s: &str) -> Option<Expr> {
    let k = match inner(&a.ty) {
        Str => Text(s.into()),
        Path => Call("path".into(), vec![Expr(a.pos, Text(s.into()))], None),
        Bool => BoolLit(s.parse().ok()?),
        Int => Number(s.parse().ok()?, Int),
        Float => Real(s.parse::<f64>().ok().filter(|n| n.is_finite())?),
        ty @ (Size | Duration) => match parse::number(a.pos, s).ok()? {
            Number(n, t) if &t == ty => Number(n, t),
            _ => return None,
        },
        _ => return None,
    };
    Some(Expr(a.pos, k))
}
pub fn arguments(
    block: &Block,
    file: &str,
    args: &[&str],
    complete: bool,
) -> Result<Option<Vec<Expr>>> {
    let Some(f) = entry(block) else {
        if args.is_empty() && !complete {
            return Ok(Some(vec![]));
        }
        return Err(error(
            "B1201",
            0,
            "Arguments and completion require fn main",
        ));
    };
    if complete {
        println!("--help");
        for a in f.params.iter().filter(|a| a.flag) {
            println!("{}", flag(a))
        }
        return Ok(None);
    }
    if args
        .iter()
        .take_while(|v| **v != "--")
        .any(|v| *v == "--help")
    {
        println!("{}", usage(file, f));
        return Ok(None);
    }
    let bad = |msg: String| error("B1201", f.pos, format!("{msg}\n{}", usage(file, f)));
    let mut values = vec![None; f.params.len()];
    let mut it = args.iter().copied();
    let mut index = 0;
    let mut flags = true;
    while let Some(word) = it.next() {
        if flags && word == "--" {
            flags = false;
            continue;
        }
        let (i, value) = if flags && word.starts_with("--") {
            let (opt, inline) = word
                .split_once('=')
                .map_or((word, None), |(k, v)| (k, Some(v)));
            let i = f
                .params
                .iter()
                .position(|a| a.flag && opt == flag(a))
                .ok_or_else(|| bad("Unknown flag".into()))?;
            if values[i].is_some() {
                return Err(bad(format!("Duplicate {opt}")));
            }
            let val = if switch(&f.params[i]) {
                if inline.is_some() {
                    return Err(bad(format!("{opt} is a switch")));
                }
                "true"
            } else {
                inline
                    .or_else(|| it.next().filter(|v| !v.starts_with("--")))
                    .ok_or_else(|| bad(format!("Missing value for {opt}")))?
            };
            (i, val)
        } else {
            let i = index;
            index += 1;
            if f.params.get(i).is_none_or(|a| a.flag) {
                return Err(bad("Unexpected positional argument".into()));
            }
            (i, word)
        };
        let a = &f.params[i];
        values[i] = Some(
            parse_value(a, value)
                .ok_or_else(|| bad(format!("Expected {} for {}", a.ty.name(), a.name)))?,
        );
    }
    let mut ready = Vec::new();
    for (a, value) in f.params.iter().zip(values) {
        ready.push(
            value
                .or_else(|| a.default.clone())
                .ok_or_else(|| bad(format!("Missing {}", a.name)))?,
        )
    }
    Ok(Some(ready))
}
