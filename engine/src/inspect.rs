// SPDX-License-Identifier: GPL-3.0-or-later
//! Explicit stdin tools. No history access, shell parsing or child process.
use serde_json::value::RawValue;
use std::io::{self, Read, Write};
use std::time::Instant;

const MAX_BYTES: u64 = 256 * 1024;
const MAX_ROWS: usize = 50;
const WIDTH: usize = 1024;

fn preview(format: &str, text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut count = 0;
    let mut show = |row: &str| {
        count += 1;
        if count <= MAX_ROWS {
            let safe=row.chars().take(WIDTH+1).fold(String::new(),|mut s,c|{
                if c.is_control() || matches!(c,'\u{200b}'..='\u{200f}'|'\u{2028}'..='\u{202e}'|'\u{2066}'..='\u{2069}') {s.extend(c.escape_debug());}
                else {s.push(c);}
                s
            });
            let mut chars = safe.chars();
            let short: String = chars.by_ref().take(WIDTH).collect();
            let suffix = if chars.next().is_some() {
                " [truncated]"
            } else {
                ""
            };
            out.push_str(&format!("{count:>3}  {short}{suffix}\n"));
        }
    };
    match format {
        "json" => {
            // Keep the original spelling, including wide integers and duplicate keys.
            let error = |e: serde_json::Error| {
                format!("Invalid JSON at line {}, column {}", e.line(), e.column())
            };
            if text.trim_start().starts_with('[') {
                let rows: Vec<&RawValue> = serde_json::from_str(text).map_err(error)?;
                for row in rows.into_iter().take(MAX_ROWS + 1) {
                    show(row.get());
                }
            } else {
                let item: &RawValue = serde_json::from_str(text).map_err(error)?;
                show(item.get());
            }
        }
        "csv" => {
            // Include the header as row one. Enforce a consistent field count.
            let mut reader = csv::ReaderBuilder::new()
                .has_headers(false)
                .from_reader(text.as_bytes());
            for (i, row) in reader.records().take(MAX_ROWS + 1).enumerate() {
                let row = row.map_err(|_| format!("Invalid CSV at record {}", i + 1))?;
                let fields = row.iter().collect::<Vec<_>>();
                let line = serde_json::to_string(&fields).map_err(|e| e.to_string())?;
                show(&line);
            }
        }
        "log" => {
            for row in text.lines().take(MAX_ROWS + 1) {
                show(row);
            }
        }
        _ => return Err("Use baash --inspect json|csv|log".into()),
    }
    if count > MAX_ROWS {
        out.push_str("[showing first 50 rows]\n");
    }
    Ok(out)
}

fn inspect(format: &str) -> Result<(), String> {
    if !matches!(format, "json" | "csv" | "log") {
        return Err("Use baash --inspect json|csv|log".into());
    }
    let mut data = vec![];
    io::stdin()
        .lock()
        .take(MAX_BYTES + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > MAX_BYTES {
        return Err("Sample exceeds 256 KiB. Supply a smaller sample.".into());
    }
    let text = std::str::from_utf8(&data).map_err(|_| "Expected UTF-8 input")?;
    let out = preview(format, text)?;
    io::stdout()
        .lock()
        .write_all(out.as_bytes())
        .map_err(|e| e.to_string())
}

fn measure(label: &str) -> Result<(), String> {
    if label.is_empty()
        || label.len() > 64
        || !label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(
            "Supply a short stage name using letters, digits, dot, underscore or dash".into(),
        );
    }
    let start = Instant::now();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut buffer = [0; 65536];
    let mut total = 0u64;
    loop {
        let n = match input.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        };
        output
            .write_all(&buffer[..n])
            .and_then(|_| output.flush())
            .map_err(|e| e.to_string())?;
        total += n as u64;
    }
    eprintln!(
        "{label}  {total} bytes  {:.3} ms elapsed",
        start.elapsed().as_secs_f64() * 1000.
    );
    Ok(())
}

pub fn cli(flag: &str, arg: Option<&str>) -> i32 {
    let result = if flag == "--inspect" {
        inspect(arg.unwrap_or(""))
    } else {
        measure(arg.unwrap_or("stage"))
    };
    match result {
        Ok(()) => 0,
        Err(reason) => {
            eprintln!("baash: {reason}");
            2
        }
    }
}
