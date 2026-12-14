// SPDX-License-Identifier: GPL-3.0-or-later
pub mod evidence;
pub mod search;
use crate::settings::{data, Settings};
use rusqlite::{params, Connection, OpenFlags};
use std::{
    fs::{self, OpenOptions},
    io,
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    time::Duration,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Entry {
    pub command: String,
    pub cwd: String,
    pub branch: String,
    pub status: i32,
    pub elapsed: u64,
    pub time: u64,
    pub session: String,
    pub pipeline: String,
    #[serde(skip)]
    pub snapshot: Option<evidence::Snapshot>,
}
impl Entry {
    pub fn label(&self) -> String {
        let dir = self.cwd.rsplit('/').next().unwrap_or("");
        let state = if self.status == 0 {
            "ok".to_string()
        } else {
            format!("exit {}", self.status)
        };
        format!("{state} {}ms {dir} {}", self.elapsed, self.branch)
            .trim_end()
            .to_owned()
    }
}
pub fn clean(s: &str) -> bool {
    !s.is_empty() && s.len() <= 4096 && !s.chars().any(|c| {
        c.is_control()
            || matches!(c,'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}'|'\u{200b}'..='\u{200f}')
    })
}
pub fn allowed(cfg: &Settings, s: &str) -> bool {
    if !clean(s) || s.starts_with(' ') {
        return false;
    }
    let lower = s.to_ascii_lowercase();
    ![
        "password",
        "passwd",
        "token",
        "secret",
        "api_key",
        "api-key",
        "authorization:",
        "private key",
        "--pass ",
        "--password",
        "apikey",
        "bearer ",
    ]
    .iter()
    .any(|v| lower.contains(v))
        && !cfg
            .exclude
            .iter()
            .any(|v| lower.contains(&v.to_ascii_lowercase()))
}
fn open(write: bool) -> Result<Connection> {
    let dir = data();
    if write {
        fs::DirBuilder::new()
            .mode(0o700)
            .recursive(true)
            .create(&dir)?
    }
    // SQLite NOFOLLOW checks the entire pathname. Darwin aliases /var
    // and /tmp through /private. Resolve ancestors only, before checking
    // the BAASH directory and database themselves without following links.
    #[cfg(target_os = "macos")]
    let dir = dir.parent().ok_or_else(|| io::Error::other("missing data root"))?
        .canonicalize()?.join("baash");
    let meta = dir.symlink_metadata()?;
    if !meta.is_dir() || meta.mode() & 0o077 != 0 || meta.uid() != unsafe { libc::geteuid() } {
        return Err(io::Error::other("expected an owner-only BAASH data directory").into());
    }
    let path = dir.join("history.sqlite3");
    if write {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
        {
            // Windows can inherit group ACL entries even with mode 0600.
            // Tighten only a file we just created, before storing any data.
            #[cfg(target_os = "cygwin")]
            Ok(file) => {
                use std::os::unix::fs::PermissionsExt;
                file.set_permissions(fs::Permissions::from_mode(0o600))?;
            }
            Err(e) if e.kind() != io::ErrorKind::AlreadyExists => return Err(e.into()),
            _ => (),
        }
    }
    let meta = path.symlink_metadata()?;
    if !meta.is_file()
        || meta.mode() & 0o077 != 0
        || meta.nlink() != 1
        || meta.uid() != unsafe { libc::geteuid() }
    {
        return Err(io::Error::other("expected a private, regular history file").into());
    }
    let flags = if write {
        OpenFlags::SQLITE_OPEN_READ_WRITE
    } else {
        OpenFlags::SQLITE_OPEN_READ_ONLY
    };
    let conn = Connection::open_with_flags(path, flags | OpenFlags::SQLITE_OPEN_NOFOLLOW)?;
    conn.busy_timeout(Duration::from_millis(3))?;
    conn.execute_batch("PRAGMA trusted_schema=OFF;")?;
    if !write {
        conn.execute_batch("PRAGMA mmap_size=16777216;")?;
    }
    Ok(conn)
}
pub fn store(row: &Entry, limit: usize) -> Result<()> {
    // Collect before the write transaction. Never hold a SQLite
    // write lock across PATH lookups.
    let snapshot = evidence::capture(row);
    let mut conn = open(true)?;
    let tx = conn.transaction()?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS commands(
        id INTEGER PRIMARY KEY, command TEXT NOT NULL, cwd TEXT NOT NULL, branch TEXT NOT NULL,
        status INTEGER NOT NULL, elapsed_ms INTEGER NOT NULL, started INTEGER NOT NULL,
        session TEXT NOT NULL, pipeline TEXT NOT NULL);",
    )?;
    tx.execute("INSERT INTO commands(command,cwd,branch,status,elapsed_ms,started,session,pipeline) VALUES (?,?,?,?,?,?,?,?)",
        params![row.command,row.cwd,row.branch,row.status,row.elapsed,row.time,row.session,row.pipeline])?;
    if let Some(snapshot) = snapshot {
        let id = tx.last_insert_rowid();
        tx.execute_batch(
            "CREATE TABLE IF NOT EXISTS command_context(command_id INTEGER PRIMARY KEY, evidence TEXT NOT NULL);
             CREATE TRIGGER IF NOT EXISTS forget_command_context AFTER DELETE ON commands
             BEGIN DELETE FROM command_context WHERE command_id=old.id; END;"
        )?;
        tx.execute(
            "INSERT INTO command_context VALUES (?1,?2)",
            params![id, serde_json::to_string(&snapshot)?],
        )?;
    }
    tx.execute(
        "DELETE FROM commands WHERE id <= last_insert_rowid() - ?",
        [limit],
    )?;
    tx.commit()?;
    Ok(())
}
pub fn query(filter: &str, limit: usize) -> Result<Vec<Entry>> {
    select(filter, limit, "", false)
}
// A ranking reset is a watermark, not a deletion. Timeline and recall
// still see old entries. Newer successes immediately count again.
pub fn reset_ranking(package: &std::path::Path) -> Result<()> {
    if !data().join("history.sqlite3").try_exists()? {
        return Ok(());
    }
    let path = package
        .to_str()
        .ok_or_else(|| io::Error::other("non-UTF-8 path"))?;
    let mut db = open(true)?;
    let tx = db.transaction()?;
    tx.execute_batch("CREATE TABLE IF NOT EXISTS rank_resets(package TEXT PRIMARY KEY, through_id INTEGER NOT NULL);")?;
    tx.execute(
        "INSERT OR REPLACE INTO rank_resets SELECT ?1,coalesce(max(id),0) FROM commands",
        [path],
    )?;
    tx.commit()?;
    Ok(())
}
pub fn project(root: &std::path::Path, limit: usize, ranking: bool) -> Result<Vec<Entry>> {
    let path = root
        .to_str()
        .ok_or_else(|| io::Error::other("non-UTF-8 path"))?;
    if !root.is_absolute() {
        return Ok(vec![]);
    }
    select("", limit, path, ranking)
}
fn select(filter: &str, limit: usize, root: &str, ranking: bool) -> Result<Vec<Entry>> {
    if !data().join("history.sqlite3").try_exists()? {
        return Ok(vec![]);
    }
    let db = open(false)?;
    let after: i64 = if ranking && db.table_exists(None, "rank_resets")? {
        db.query_row(
            "SELECT coalesce(max(through_id),0) FROM rank_resets WHERE package=?1",
            [root],
            |r| r.get(0),
        )?
    } else {
        0
    };
    // Keep the full-history substring scan free of per-row tests
    // for package bounds. Only fixed SQL fragments enter the query.
    let fields = if !root.is_empty() && !ranking && db.table_exists(None, "command_context")? {
        "SELECT command,cwd,branch,status,elapsed_ms,started,session,pipeline,
         (SELECT evidence FROM command_context WHERE command_id=commands.id AND length(evidence)<=512) FROM commands"
    } else {
        "SELECT command,cwd,branch,status,elapsed_ms,started,session,pipeline,NULL FROM commands"
    };
    let (predicate, args): (&str, &[&dyn rusqlite::ToSql]) = if !root.is_empty() {
        (
            "WHERE id>?2 AND (cwd=?3 OR instr(cwd, rtrim(?3,'/') || '/')=1)",
            params![limit, after, root],
        )
    } else if filter.is_empty() {
        ("", params![limit])
    } else {
        ("WHERE instr(command,?2)>0", params![limit, filter])
    };
    let mut stmt = db.prepare(&format!("{fields} {predicate} ORDER BY id DESC LIMIT ?1"))?;
    let rows = stmt.query_map(args, |r| {
        Ok(Entry {
            command: r.get(0)?,
            cwd: r.get(1)?,
            branch: r.get(2)?,
            status: r.get(3)?,
            elapsed: r.get(4)?,
            time: r.get(5)?,
            session: r.get(6)?,
            pipeline: r.get(7)?,
            snapshot: r
                .get::<_, Option<String>>(8)?
                .and_then(|s| serde_json::from_str(&s).ok()),
        })
    })?;
    let mut out = vec![];
    let mut bytes = 0;
    for row in rows {
        let r = row?;
        bytes +=
            r.command.len() + r.cwd.len() + r.branch.len() + r.pipeline.len() + r.session.len();
        if bytes > 2 * 1024 * 1024 {
            break;
        }
        out.push(r)
    }
    Ok(out)
}
