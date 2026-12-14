// SPDX-License-Identifier: GPL-3.0-or-later
use super::{eval::V, *};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};

pub fn lines(text: String, ty: Option<Ty>, p: usize) -> V {
    let (mut offset, mut line) = (0, 0);
    V::stream(std::iter::from_fn(move || {
        if offset == text.len() {
            return None;
        }
        let start = offset;
        offset += text[start..]
            .find('\n')
            .map_or(text.len() - start, |n| n + 1);
        line += 1;
        Some(
            json::decode(&text[start..offset], ty.as_ref(), p).map_err(|mut e| {
                e.message = format!("JSON Lines record {line}. {}", e.message);
                e
            }),
        )
    }))
}
pub fn csv_field(t: &Ty) -> bool {
    matches!(t, Str | Int | Bool | Size | Path)
        || matches!(t,Optional(inner) if matches!(**inner,Str|Int|Bool|Size|Path))
}
fn cell(text: &str, t: &Ty) -> Option<V> {
    match t {
        Str => Some(V::S(text.into())),
        Path if !text.contains('\0') => Some(V::P(text.into())),
        Int => text.parse().ok().map(V::N),
        Size => text.parse().ok().filter(|n| *n >= 0).map(V::Size),
        Bool => text.parse().ok().map(V::B),
        Optional(inner) => {
            if text.is_empty() {
                Some(V::Null)
            } else {
                cell(text, inner)
            }
        }
        _ => None,
    }
}
// The csv crate accepts bare and unclosed quotes. Reject them before
// conversion so that a broken record cannot silently consume later rows.
fn validate_csv(text: &str, p: usize) -> Result<()> {
    #[derive(PartialEq)]
    enum State {
        Start,
        Bare,
        Quoted,
        End,
    }
    use State::*;
    let mut state = Start;
    let mut fields = 1;
    let invalid = || error("B2101", p, "Malformed CSV quoting");
    for b in text.bytes() {
        state = match (state, b) {
            (Start | End, b'"') => Quoted,
            (Quoted, b'"') => End,
            (Quoted, _) => Quoted,
            (_, b',') => {
                fields += 1;
                if fields > 1024 {
                    return Err(limit(p));
                }
                Start
            }
            (_, b'\n' | b'\r') => {
                fields = 1;
                Start
            }
            (Bare, b'"') | (End, _) => return Err(invalid()),
            _ => Bare,
        };
    }
    if state == Quoted {
        return Err(invalid());
    }
    Ok(())
}
pub fn csv_rows(text: String, fields: &[(String, Ty)], p: usize) -> Result<V> {
    validate_csv(&text, p)?;
    let mut reader = csv::Reader::from_reader(io::Cursor::new(text));
    let headers = reader
        .headers()
        .map_err(|_| error("B2101", p, "Invalid CSV header"))?;
    let mut seen = std::collections::HashSet::new();
    if headers
        .iter()
        .any(|key| key.is_empty() || !seen.insert(key))
    {
        return Err(error("B2101", p, "Empty or duplicate CSV header"));
    }
    let columns = fields
        .iter()
        .map(|(key, ty)| {
            let index = headers
                .iter()
                .position(|k| k == key)
                .ok_or_else(|| error("B2104", p, format!("Missing CSV column {key}")))?;
            Ok((key.clone(), ty.clone(), index))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(V::stream(reader.into_records().enumerate().map(
        move |(i, row)| {
            let n = i + 2;
            let row =
                row.map_err(|_| error("B2101", p, format!("Wrong field count at CSV record {n}")))?;
            let mut values = Vec::new();
            for (key, t, index) in &columns {
                let value = cell(&row[*index], t).ok_or_else(|| {
                    let mut e = error(
                        "B2104",
                        p,
                        format!("Expected {} at CSV record {n}", t.name()),
                    );
                    e.field = Some(format!("$[{i}].{key}"));
                    e
                })?;
                values.push((key.clone(), value))
            }
            Ok(V::Object(values.into()))
        },
    )))
}
pub fn write_csv(rows: impl Iterator<Item = Result<V>>, p: usize) -> Result<()> {
    let mut writer = csv::Writer::from_writer(io::stdout());
    for (i, row) in rows.enumerate() {
        let V::Object(items) = row? else {
            return Err(error("B2401", p, "Expected CSV records"));
        };
        let bad = |_| error("B2201", p, "CSV output failed");
        if i == 0 {
            writer
                .write_record(items.iter().map(|(k, _)| k.as_str()))
                .map_err(bad)?;
        }
        let values = items
            .iter()
            .map(|(_, v)| {
                if matches!(v, V::Null) {
                    Ok(String::new())
                } else {
                    v.text(p)
                }
            })
            .collect::<Result<Vec<_>>>()?;
        writer.write_record(values).map_err(bad)?;
    }
    writer.flush().map_err(|e| ioerr(p, e))
}
pub fn now() -> V {
    V::N(OffsetDateTime::now_utc().unix_timestamp())
}
pub fn parse_time(s: &str, p: usize) -> Result<V> {
    let t = OffsetDateTime::parse(s, &Rfc3339)
        .map_err(|_| error("B2101", p, "Expected an RFC 3339 timestamp with offset"))?;
    if t.nanosecond() != 0 {
        return Err(error("B2104", p, "Expected a whole-second timestamp"));
    }
    Ok(V::N(t.unix_timestamp()))
}
pub fn format_time(n: i64, p: usize) -> Result<V> {
    let invalid = || error("B2401", p, "Timestamp outside RFC 3339 range");
    let t = OffsetDateTime::from_unix_timestamp(n).map_err(|_| invalid())?;
    Ok(V::S(t.format(&Rfc3339).map_err(|_| invalid())?))
}

pub fn get(url: String, timeout: i64, max: i64, p: usize) -> Result<V> {
    if timeout <= 0 || !(1..=8 * 1024 * 1024).contains(&max) {
        return Err(error(
            "B2401",
            p,
            "Expected positive timeout and response limit up to 8 MiB",
        ));
    }
    if !url.starts_with("https://") && !url.starts_with("http://")
        || url.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(error("B2401", p, "Expected an HTTP or HTTPS URL"));
    }
    // A fixed executable and argv keep this opt-in helper out of shell syntax.
    // The final three bytes carry the status even for a binary body.
    let stage = process::Stage {
        args: [
            "/usr/bin/curl",
            "--disable",
            "--silent",
            "--globoff",
            "--proto",
            "=http,https",
            "--disallow-username-in-url",
            "--write-out",
            "%{http_code}",
            "--url",
            &url,
        ]
        .into_iter()
        .map(Into::into)
        .collect(),
        timeout: Some(std::time::Duration::from_nanos(timeout as u64)),
        accept: vec![0],
        ..Default::default()
    };
    let result =
        process::execute_limited(&[stage], true, p, Some(max as usize + 3)).map_err(|e| {
            if e.kind == "Exit" {
                error("B2201", p, "HTTP transport failed")
            } else {
                e
            }
        })?;
    let V::Bytes(bytes) = result.field(p, "stdout")? else {
        unreachable!()
    };
    let failed = || error("B2201", p, "Invalid HTTP response");
    let (body, status) = bytes.split_at(bytes.len().checked_sub(3).ok_or_else(failed)?);
    let status = std::str::from_utf8(status)
        .ok()
        .and_then(|s| s.parse::<i64>().ok())
        .ok_or_else(failed)?;
    if !(200..300).contains(&status) {
        return Err(error("B2201", p, format!("HTTP status {status}")));
    }
    Ok(V::Object(
        vec![
            ("status".into(), V::N(status)),
            ("body".into(), V::Bytes(body.to_vec().into())),
        ]
        .into(),
    ))
}
