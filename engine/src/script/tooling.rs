// SPDX-License-Identifier: GPL-3.0-or-later
//! Native, fail-fast tests and syntax-preserving formatting.
use super::*;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path as FsPath;

pub fn declarations(block: &Block) -> Block {
    block.iter().filter(|s|matches!(s,Bind(_,_,false,_,expr) if matches!(expr.1,Lambda(_) | Module(..)) || parse::literal(expr))).cloned().collect()
}
struct Fixture {
    cwd: PathBuf,
    path: PathBuf,
    id: (u64, u64),
}
impl Fixture {
    fn new(pos: usize) -> Result<Self> {
        let cwd = std::env::current_dir().map_err(|e| ioerr(pos, e))?;
        let root = cwd.join(std::env::temp_dir());
        for i in 0..128 {
            let path = root.join(format!("baash-test-{}-{i}", std::process::id()));
            match fs::DirBuilder::new().mode(0o700).create(&path) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(ioerr(pos, e)),
            }
            let meta = path.symlink_metadata().map_err(|e| ioerr(pos, e))?;
            let dir = Self {
                cwd,
                path,
                id: (meta.dev(), meta.ino()),
            };
            std::env::set_current_dir(&dir.path).map_err(|e| ioerr(pos, e))?;
            return Ok(dir);
        }
        Err(error(
            "B2201",
            pos,
            "Cannot reserve a temporary test directory",
        ))
    }
    fn finish(&mut self) -> io::Result<()> {
        std::env::set_current_dir(&self.cwd)?;
        if self.path.as_os_str().is_empty() {
            return Ok(());
        }
        let meta = self.path.symlink_metadata()?;
        if self.id != (meta.dev(), meta.ino()) || !meta.is_dir() {
            return Err(io::Error::other("Test directory replaced"));
        }
        fs::remove_dir_all(&self.path)?;
        self.path.clear();
        Ok(())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        if !self.path.as_os_str().is_empty() {
            let _ = self.finish();
        }
    }
}
pub fn tests(block: &Block, stdin: bool) -> Result<i32> {
    let mut program = declarations(block);
    let mut count = 0;
    for stmt in block {
        let Test(pos, name, body) = stmt else {
            continue;
        };
        let mut fixture = Fixture::new(*pos)?;
        let mark = program.len();
        program.extend_from_slice(body);
        let result = eval::program(&program, stdin, vec![]);
        let cleanup = fixture.finish();
        result.map_err(|mut e| {
            e.message = format!("Test {name:?} failed. {}", e.message);
            e
        })?;
        cleanup.map_err(|e| ioerr(*pos, e))?;
        program.truncate(mark);
        println!("ok  {name}");
        count += 1;
    }
    if count == 0 {
        return Err(error("B2701", 0, "No tests declared"));
    }
    println!("{count} passed");
    Ok(0)
}

fn separate(previous: &str, next: &str, unary: bool) -> bool {
    if previous.is_empty() || next.is_empty() || unary {
        return false;
    }
    if matches!(next, "," | ":" | "?" | ")" | "]" | "." | "?.")
        || matches!(previous, "(" | "[" | "." | "?." | "!")
    {
        return false;
    }
    if next == "(" || next == "[" {
        return matches!(
            previous,
            "return"
                | "if"
                | "in"
                | "match"
                | "while"
                | "throw"
                | ","
                | ":"
                | "="
                | "=>"
                | "=="
                | "!="
                | "+"
                | "-"
                | "*"
                | "/"
                | "%"
                | "??"
                | "&&"
                | "||"
                | ">"
                | "<"
                | ">="
                | "<="
        );
    }
    !(previous == "{" && next == "}")
}
fn render(src: &str) -> Result<String> {
    let tokens = parse::tokenize(src)?;
    let mut out = String::new();
    let mut last = "";
    let mut end = 0;
    let mut depth = 0usize;
    let mut unary = false;
    for &(pos, token, _) in &tokens {
        let gap = &src[end..pos];
        for line in gap.split_inclusive('\n') {
            let comment = line.trim();
            if !comment.is_empty() {
                if out.is_empty() || out.ends_with('\n') {
                    out.push_str(&"    ".repeat(depth))
                } else {
                    out.push(' ')
                }
                out.push_str(comment);
            }
            if line.ends_with('\n') && !out.is_empty() && !out.ends_with("\n\n") {
                out.push('\n')
            }
        }
        if token.is_empty() {
            break;
        }
        if matches!(token, "}" | ")" | "]") {
            depth = depth.saturating_sub(1)
        }
        let newline = out.is_empty() || out.ends_with('\n');
        if newline {
            out.push_str(&"    ".repeat(depth + usize::from(token == "|")))
        } else if separate(last, token, unary) {
            out.push(' ')
        }
        unary = token == "-"
            && (newline
                || matches!(
                    last,
                    "(" | "["
                        | ","
                        | ":"
                        | "="
                        | "return"
                        | "=>"
                        | "+"
                        | "-"
                        | "*"
                        | "/"
                        | "%"
                        | "=="
                        | "!="
                        | ">"
                        | "<"
                        | ">="
                        | "<="
                ));
        out.push_str(token);
        if matches!(token, "{" | "(" | "[") {
            depth += 1
        }
        last = token;
        end = pos + token.len();
        if out.len() > 1024 * 1024 {
            return Err(limit(pos));
        }
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    // Keep every token and every significant line boundary unchanged.
    let after = parse::tokenize(&out)?;
    if !tokens
        .iter()
        .filter(|t| !t.1.is_empty())
        .map(|t| (t.1, t.2))
        .eq(after.iter().filter(|t| !t.1.is_empty()).map(|t| (t.1, t.2)))
    {
        return Err(error("B2702", 0, "Cannot safely format this layout"));
    }
    Ok(out)
}

fn replace(path: &FsPath, original: &str, formatted: &str) -> io::Result<()> {
    let meta = path.symlink_metadata()?;
    if !meta.is_file() || meta.nlink() != 1 || meta.uid() != unsafe { libc::geteuid() } {
        return Err(io::Error::other(
            "Expected an owned, unlinked regular source file",
        ));
    }
    let tmp = path.with_file_name(format!(".baash-format-{}", std::process::id()));
    let mut out = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&tmp)?;
    let result = (|| {
        out.write_all(formatted.as_bytes())?;
        out.set_permissions(fs::Permissions::from_mode(meta.mode() & 0o777))?;
        out.sync_all()?;
        let current = path.symlink_metadata()?;
        if (meta.dev(), meta.ino()) != (current.dev(), current.ino())
            || fs::read(path)? != original.as_bytes()
        {
            return Err(io::Error::other("Source changed during formatting"));
        }
        fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}

pub fn format(src: &str, file: &str, args: &[&str]) -> Result<i32> {
    let formatted = render(src)?;
    if render(&formatted)? != formatted {
        return Err(error("B2702", 0, "Unstable formatting. File unchanged"));
    }
    match args {
        ["--check"] if src != formatted => return Err(error("B2702", 0, "Formatting differs")),
        ["--write"] if file == "-" => return Err(error("B1201", 0, "Use a file with --write")),
        ["--write"] if src != formatted => {
            replace(FsPath::new(file), src, &formatted).map_err(|e| ioerr(0, e))?
        }
        [] => io::stdout()
            .write_all(formatted.as_bytes())
            .map_err(|e| ioerr(0, e))?,
        _ => (),
    }
    Ok(0)
}
