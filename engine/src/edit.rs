// SPDX-License-Identifier: GPL-3.0-or-later
//! Explicit edits on byte spans of a conservative shell subset. Never
//! ask the execution parser to read more input or expand a word.
use std::ops::Range;
type Result<T> = std::result::Result<T, &'static str>;
const UNSURE: &str = "Ambiguous shell syntax. Edit this command by hand.";
const LITERAL: &str = "Quote cycling needs a simple literal argument.";
const WORD: &str = "Place the cursor on an argument.";
pub enum Edit {
    Select(Range<usize>),
    Move(usize),
    Replace(Range<usize>, String, usize),
}

// Stop at an unquoted separator. A nested command owns its own quotes.
// Reject comments and case patterns instead of guessing which ')' closes.
fn scan(s: &[u8], mut i: usize, depth: usize) -> Result<usize> {
    if depth > 24 {
        return Err(UNSURE);
    }
    let mut quote = 0;
    while i < s.len() {
        let c = s[i];
        if quote != 0 && c == quote {
            quote = 0;
        } else if quote != b'\'' {
            match c {
                b'\\' => {
                    i += 1;
                    if i == s.len() {
                        return Err("Finish the escape first.");
                    }
                }
                b'\'' | b'"' if quote == 0 => quote = c,
                b'$' if s.get(i + 1) == Some(&b'(') => {
                    i = scan(s, i + 2, depth + 1)?;
                }
                b'$' if matches!(s.get(i + 1), Some(b'{' | b'\'' | b'"' | b'[')) => {
                    return Err(UNSURE)
                }
                96 => return Err(UNSURE),
                _ if quote != 0 => (),
                b')' if depth > 0 => return Ok(i),
                b' ' | b'\t' | b'|' if depth == 0 => break,
                b'(' | b')' | b'<' | b'>' | b';' | b'&' | b'#' | b'{' | b'}' => return Err(UNSURE),
                b'c' if depth > 0 && s[i..].starts_with(b"case") => return Err(UNSURE),
                _ => (),
            }
        }
        i += 1;
    }
    if quote != 0 || depth != 0 {
        Err("Finish the quote or substitution first.")
    } else {
        Ok(i)
    }
}

fn cycle(raw: &str) -> Result<String> {
    // Restrict both conversions to words with no expansion or history syntax.
    let quoted = raw.starts_with('\'') || raw.starts_with('"');
    let body = if quoted {
        raw.get(1..raw.len() - 1).ok_or(LITERAL)?
    } else {
        raw
    };
    let mut text = String::new();
    let mut chars = body.chars();
    while let Some(c) = chars.next() {
        if c == '\\' && !quoted && chars.next() == Some(' ') {
            text.push(' ');
        } else if c.is_alphanumeric() || " _-+.,/:@%".contains(c) {
            text.push(c);
        } else {
            return Err(LITERAL);
        }
    }
    if raw.starts_with('\'') {
        Ok(format!("\"{text}\""))
    } else if raw.starts_with('"') && !text.is_empty() {
        Ok(text.replace(' ', "\\ "))
    } else {
        Ok(format!("'{text}'"))
    }
}

pub fn edit(line: &str, point: usize, key: u8) -> Result<Edit> {
    if line.len() > 65536
        || !line.is_char_boundary(point)
        || line.chars().any(|c| c.is_control() && c != '\t')
    {
        return Err(UNSURE);
    }
    let s = line.as_bytes();
    let mut stages: Vec<Vec<Range<usize>>> = vec![vec![]];
    let mut i = 0;
    while i < s.len() {
        match s[i] {
            b' ' | b'\t' => i += 1,
            b'|' => {
                if stages.last().unwrap().is_empty() {
                    return Err(UNSURE);
                }
                stages.push(vec![]);
                i += 1;
            }
            _ => {
                let end = scan(s, i, 0)?;
                let words = stages.last_mut().unwrap();
                if words.is_empty() {
                    let cmd = &line[i..end];
                    if !cmd
                        .chars()
                        .all(|c| c.is_alphanumeric() || "_-/.".contains(c))
                        || matches!(
                            cmd,
                            "case"
                                | "time"
                                | "if"
                                | "elif"
                                | "then"
                                | "else"
                                | "fi"
                                | "do"
                                | "done"
                                | "while"
                                | "until"
                                | "for"
                                | "in"
                                | "esac"
                                | "select"
                                | "function"
                                | "coproc"
                                | "declare"
                                | "export"
                                | "local"
                                | "readonly"
                                | "typeset"
                                | "let"
                        )
                    {
                        return Err(UNSURE);
                    }
                }
                words.push(i..end);
                i = end;
            }
        }
    }
    if stages.last().unwrap().is_empty() {
        return Err(WORD);
    }
    let mut starts = stages.iter().map(|words| words[0].start);
    if key == b'{' || key == b'}' {
        return if key == b'{' {
            starts.rev().find(|p| *p < point)
        } else {
            starts.find(|p| *p > point)
        }
        .map(Edit::Move)
        .ok_or("No further pipeline stage.");
    }
    for words in stages {
        let Some(n) = words
            .iter()
            .position(|w| w.contains(&point) || w.end == point)
        else {
            continue;
        };
        if n == 0 {
            return Err(WORD);
        }
        let w = words[n].clone();
        let raw = &line[w.clone()];
        return Ok(match key {
            b'm' => Edit::Select(w),
            b'u' => Edit::Replace(w.end..w.end, format!(" {raw}"), w.end + 1 + raw.len()),
            b'q' => {
                let text = cycle(raw)?;
                let end = w.start + text.len();
                Edit::Replace(w, text, end)
            }
            b'<' | b'>' => {
                let left = if key == b'<' { n - 1 } else { n };
                if left == 0 || left + 1 == words.len() {
                    return Err("No adjacent argument in this stage.");
                }
                let a = &words[left];
                let b = &words[left + 1];
                let text = format!(
                    "{}{}{}",
                    &line[b.clone()],
                    &line[a.end..b.start],
                    &line[a.clone()]
                );
                let end = if key == b'<' {
                    a.start + b.len()
                } else {
                    b.end
                };
                Edit::Replace(a.start..b.end, text, end)
            }
            _ => return Err(UNSURE),
        });
    }
    Err(WORD)
}
