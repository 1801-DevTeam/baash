// SPDX-License-Identifier: GPL-3.0-or-later
//! A reviewable sequence of argv calls, without shell interpolation.
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet},
    io::{self, IsTerminal, Write},
    path::Path,
    process::Command,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    api: u32,
    #[serde(default)]
    parameters: BTreeMap<String, Kind>,
    #[serde(default)]
    requires: Vec<String>,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    String,
    Int,
    Bool,
    Path,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    name: String,
    cwd: String,
    argv: Vec<String>,
}
fn invalid(reason: &str) -> io::Error {
    io::Error::other(reason.to_owned())
}
fn identifier(name: &str) -> bool {
    name.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
        && name.len() <= 64
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
fn parameters(book: &Book, args: &[&str]) -> io::Result<BTreeMap<String, String>> {
    let mut values = BTreeMap::new();
    for arg in args {
        let (key, value) = arg
            .split_once('=')
            .ok_or_else(|| invalid("Use name=value arguments"))?;
        let kind = book
            .parameters
            .get(key)
            .ok_or_else(|| invalid("Unknown parameter"))?;
        if !identifier(key) || !crate::history::clean(value) || values.contains_key(key) {
            return Err(invalid("Invalid or duplicate parameter"));
        }
        let text = match kind {
            Kind::Int => value
                .parse::<i64>()
                .map_err(|_| invalid("Expected an integer"))?
                .to_string(),
            Kind::Bool => value
                .parse::<bool>()
                .map_err(|_| invalid("Expected true or false"))?
                .to_string(),
            Kind::Path => {
                if Path::new(value).is_absolute()
                    || !Path::new(value).components().all(|c| {
                        matches!(
                            c,
                            std::path::Component::Normal(_) | std::path::Component::CurDir
                        )
                    })
                {
                    return Err(invalid("Expected a relative path without parent traversal"));
                }
                value.to_string()
            }
            Kind::String => value.to_string(),
        };
        values.insert(key.to_string(), text);
    }
    if values.len() != book.parameters.len() {
        return Err(invalid("Missing required parameter"));
    }
    Ok(values)
}

pub fn command(args: &[&str]) -> io::Result<i32> {
    let (path,expected,offer,inputs)=match args{
        ["plan",file,rest @ ..]=>(*file,None,false,rest),
        ["run",file,pin,"--ask-retry",rest @ ..]=>(*file,Some(*pin),true,rest),
        ["run",file,pin,rest @ ..]=>(*file,Some(*pin),false,rest),
        _=>return Err(invalid("Use --runbook plan FILE [name=value ...] or --runbook run FILE PIN [--ask-retry] [name=value ...]"))
    };
    let path = Path::new(path);
    let source = crate::settings::read(path)?;
    let book: Book = toml::from_str(&source).map_err(|_| invalid("Invalid runbook TOML"))?;
    if book.api != 1
        || book.steps.is_empty()
        || book.steps.len() > 64
        || book.parameters.len() > 64
        || book.requires.len() > 64
        || !book.requires.iter().all(|k| identifier(k))
    {
        return Err(invalid(
            "Unsupported API, invalid requirements or runbook exceeds 64 entries",
        ));
    }
    let inputs = parameters(&book, inputs)?;
    let root = path
        .canonicalize()?
        .parent()
        .ok_or_else(|| invalid("Missing runbook directory"))?
        .to_path_buf();
    let mut names = HashSet::new();
    let mut steps = vec![];
    let mut bytes = 0;
    for step in &book.steps {
        if !identifier(&step.name)
            || !names.insert(&step.name)
            || step.cwd.is_empty()
            || Path::new(&step.cwd).is_absolute()
            || step.argv.is_empty()
            || step.argv.len() > 128
        {
            return Err(invalid(
                "Expected unique step name, relative cwd and 1 to 128 arguments",
            ));
        }
        let cwd = root.join(&step.cwd).canonicalize()?;
        if !cwd.starts_with(&root)
            || !cwd.is_dir()
            || !cwd.to_str().is_some_and(crate::history::clean)
        {
            return Err(invalid("Working directory must be inside the runbook tree"));
        }
        let mut argv = vec![];
        for (i, s) in step.argv.iter().enumerate() {
            let value = if let Some(key) = s.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                if i == 0 {
                    return Err(invalid("Executable must be a fixed name"));
                }
                inputs.get(key).ok_or_else(|| invalid("Unknown field"))?
            } else {
                if !crate::history::clean(s) || s.contains(['{', '}']) {
                    return Err(invalid("Use one literal or a whole {field} per argument"));
                }
                s
            };
            bytes += value.len();
            if bytes > 256 * 1024 {
                return Err(invalid("Expanded argument limit exceeded"));
            }
            argv.push(value.as_str());
        }
        steps.push((&step.name, cwd, argv));
    }
    let missing: Vec<_> = book
        .requires
        .iter()
        .filter(|k| std::env::var_os(k).is_none_or(|v| v.is_empty()))
        .collect();
    let pin = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(&source, &steps, &inputs))?)
    );
    let plan = json!({"sha256":pin,"requires":book.requires,"missing":missing,
        "steps":steps.iter().map(|(name,cwd,argv)|json!({"name":name,"cwd":cwd,"argv":argv})).collect::<Vec<_>>()});
    let Some(expected) = expected else {
        println!("{plan}");
        return Ok(0);
    };
    if pin != expected {
        return Err(invalid("Plan changed. Review it again before running."));
    }
    if offer && !io::stdin().is_terminal() {
        return Err(invalid("Retry prompt requires a terminal"));
    }
    eprintln!("{plan}");
    if !missing.is_empty() {
        return Err(invalid("Missing environment requirements. No steps ran."));
    }
    for (name, cwd, argv) in steps {
        let mut attempt = 0;
        loop {
            attempt += 1;
            let (code, problem) = match Command::new(argv[0])
                .args(&argv[1..])
                .current_dir(&cwd)
                .status()
            {
                Ok(status) => {
                    use std::os::unix::process::ExitStatusExt;
                    (
                        status
                            .code()
                            .unwrap_or_else(|| 128 + status.signal().unwrap_or(1)),
                        None,
                    )
                }
                Err(e) => (
                    if e.kind() == io::ErrorKind::NotFound {
                        127
                    } else {
                        126
                    },
                    Some(e.kind().to_string()),
                ),
            };
            eprintln!(
                "{}",
                json!({"step":name,"attempt":attempt,"status":code,"problem":problem})
            );
            if code == 0 {
                break;
            }
            if !offer || code >= 128 {
                return Ok(code);
            }
            eprint!("Step {name} failed. Type retry to repeat this step or Enter to stop. ");
            io::stderr().flush()?;
            let mut answer = String::new();
            if io::stdin().read_line(&mut answer).is_err() || answer.trim() != "retry" {
                return Ok(code);
            }
        }
    }
    Ok(0)
}
