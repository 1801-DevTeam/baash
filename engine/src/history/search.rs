// SPDX-License-Identifier: GPL-3.0-or-later
//! Explicit CLI searches. No parser invocation, subprocess or history import.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::Write;

const COLUMNS: &str = "id,command,cwd,branch,status,elapsed_ms,started,session,pipeline";

enum Term<'a> {
    Text(&'a str),
    Command(&'a str),
    Flag(&'a str),
    Success(bool),
    Exit(i32),
    Longer(u64),
    Since(u64),
    Before(u64),
}
fn invalid() -> io::Error {
    io::Error::other("Use a quoted query with text, cmd=NAME, flag=--name, status=ok|failed|CODE, min_ms=N, since=YYYY-MM-DD or before=YYYY-MM-DD")
}

fn date(db: &Connection, s: &str) -> Result<u64> {
    if s.len() != 10
        || !s.bytes().enumerate().all(|(i, c)| {
            if i == 4 || i == 7 {
                c == b'-'
            } else {
                c.is_ascii_digit()
            }
        })
    {
        return Err(invalid().into());
    }
    let epoch: Option<u64> = db.query_row(
        "SELECT CASE WHEN date(?1,'+0 days')=?1 THEN unixepoch(?1) END",
        [s],
        |r| r.get(0),
    )?;
    Ok(epoch.ok_or_else(invalid)?)
}
fn parse<'a>(db: &Connection, s: &'a str) -> Result<Vec<Term<'a>>> {
    if !clean(s) || s.trim().is_empty() {
        return Err(invalid().into());
    }
    let mut terms = vec![];
    for word in s.split_whitespace() {
        let (key, value) = word.split_once('=').unwrap_or(("text", word));
        if value.is_empty() || terms.len() >= 16 {
            return Err(invalid().into());
        }
        terms.push(match (key, value) {
            ("text", _) => Term::Text(value),
            ("cmd", _) => Term::Command(value),
            ("flag", _) if value.starts_with('-') => Term::Flag(value),
            ("status", "ok") => Term::Success(true),
            ("status", "failed") => Term::Success(false),
            ("status", _) => Term::Exit(value.parse::<u8>().map_err(|_| invalid())? as i32),
            ("min_ms", _) => Term::Longer(value.parse().map_err(|_| invalid())?),
            ("since", _) => Term::Since(date(db, value)?),
            ("before", _) => Term::Before(date(db, value)?),
            _ => return Err(invalid().into()),
        });
    }
    Ok(terms)
}

// Conservative literal pipelines only. Quoted and dynamic text is still
// searchable with text= but never treated as a command name or flag.
fn literal(line: &str, needle: &str, is_flag: bool) -> bool {
    if line.contains([
        '\'', '"', '\\', '$', '\u{60}', ';', '&', '#', '<', '>', '(', ')',
    ]) || line.contains("||")
    {
        return false;
    }
    line.split('|').any(|stage| {
        let mut words = stage.split_ascii_whitespace();
        let Some(command) = words.next() else {
            return false;
        };
        if is_flag {
            words
                .take_while(|w| *w != "--")
                .any(|w| w == needle || w.split_once('=').is_some_and(|(k, _)| k == needle))
        } else {
            command == needle
        }
    })
}
fn matches_term(term: &Term, r: &Entry) -> bool {
    match term {
        Term::Text(x) => r.command.contains(*x),
        Term::Command(x) => literal(&r.command, x, false),
        Term::Flag(x) => literal(&r.command, x, true),
        Term::Exit(x) => r.status == *x,
        Term::Success(ok) => (r.status == 0) == *ok,
        Term::Longer(ms) => r.elapsed >= *ms,
        Term::Since(t) => r.time >= *t,
        Term::Before(t) => r.time < *t,
    }
}

fn row(r: &rusqlite::Row) -> rusqlite::Result<(i64, Entry)> {
    Ok((
        r.get(0)?,
        Entry {
            snapshot: None,
            command: r.get(1)?,
            cwd: r.get(2)?,
            branch: r.get(3)?,
            status: r.get(4)?,
            elapsed: r.get(5)?,
            time: r.get(6)?,
            session: r.get(7)?,
            pipeline: r.get(8)?,
        },
    ))
}
// Guard against stale selections and row-id reuse. This is a local
// change detector, never proof of identity or authorization.
fn key(id: i64, r: &Entry) -> String {
    let mut hash = DefaultHasher::new();
    (
        id,
        &r.command,
        &r.cwd,
        &r.branch,
        r.status,
        r.elapsed,
        r.time,
        &r.session,
        &r.pipeline,
    )
        .hash(&mut hash);
    format!("{id}-{:016x}", hash.finish())
}
fn visible(cfg: &Settings, r: &Entry) -> bool {
    allowed(cfg, &r.command)
        && clean(&r.cwd)
        && clean(&r.label())
        && (r.pipeline.is_empty() || clean(&r.pipeline))
}
pub fn find(cfg: &Settings, query: &str, json: bool) -> Result<()> {
    let path = data().join("history.sqlite3");
    let db = if path.try_exists()? {
        open(false)?
    } else {
        Connection::open_in_memory()?
    };
    let terms = parse(&db, query)?;
    let mut output = io::stdout().lock();
    if !json {
        writeln!(output, "Matching all terms  {query:?}   Dates UTC")?
    }
    if !db.table_exists(None, "commands")? {
        return Ok(());
    }
    // Release the read lock between pages and before writing to stdout.
    // A slow consumer should not stall another terminal's history writes.
    let mut sql = db.prepare(&format!(
        "SELECT {COLUMNS} FROM commands WHERE id<?1 ORDER BY id DESC LIMIT ?2"
    ))?;
    let mut before = i64::MAX;
    let mut remaining = cfg.retention;
    let mut count = 0;
    while remaining > 0 {
        let page = sql
            .query_map(params![before, remaining.min(128)], row)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let Some((last, _)) = page.last() else { break };
        before = *last;
        remaining -= page.len();
        for (id, r) in page {
            if !terms.iter().all(|term| matches_term(term, &r)) || !visible(cfg, &r) {
                continue;
            }
            let key = key(id, &r);
            if json {
                writeln!(
                    output,
                    "{}",
                    serde_json::json!({"key":key,"command":r.command,"cwd":r.cwd,"branch":r.branch,
                "status":r.status,"elapsed_ms":r.elapsed,"started":r.time,"pipeline":r.pipeline})
                )?;
            } else {
                writeln!(
                    output,
                    "{key}  {}  {}  {}  {}",
                    r.time,
                    r.label(),
                    r.cwd,
                    r.command
                )?;
                count += 1;
                if count == 100 {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}
pub fn remove(cfg: &Settings, selection: &str) -> Result<()> {
    let stale = || {
        io::Error::other("No matching saved record. Repeat --find-history to check the selection")
    };
    let id = selection
        .split_once('-')
        .and_then(|(id, _)| id.parse::<i64>().ok())
        .filter(|n| *n > 0)
        .ok_or_else(stale)?;
    if !data().join("history.sqlite3").try_exists()? {
        return Err(stale().into());
    }
    let mut db = open(true)?;
    let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let (_, r) = tx
        .query_row(
            &format!("SELECT {COLUMNS} FROM commands WHERE id=?1"),
            [id],
            row,
        )
        .map_err(|_| stale())?;
    if key(id, &r) != selection || !visible(cfg, &r) {
        return Err(stale().into());
    }
    if tx.execute("DELETE FROM commands WHERE id=?1", [id])? != 1 {
        return Err(stale().into());
    }
    if tx.table_exists(None, "rank_resets")? {
        tx.execute("UPDATE rank_resets SET through_id=min(through_id,(SELECT coalesce(max(id),0) FROM commands))",[])?;
    }
    tx.commit()?;
    println!("Removed one BAASH SQLite row. Bash history files, open sessions, backups and exports are unchanged.");
    Ok(())
}
