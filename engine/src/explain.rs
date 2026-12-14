// SPDX-License-Identifier: GPL-3.0-or-later
//! Small offline reference for known flags. Never invoke a tool for help.
pub fn flag(line: &str, point: usize) -> &'static str {
    let Some(left) = line.get(..point) else {
        return "Place the cursor on a flag";
    };
    let start = left
        .rfind(char::is_whitespace)
        .map_or(0, |p| p + line[p..].chars().next().unwrap().len_utf8());
    let token = line[start..].split_whitespace().next().unwrap_or("");
    let option = token.split('=').next().unwrap_or("");
    if !option.starts_with('-') {
        return "Place the cursor on a flag";
    }
    let cmd = line[..start].rsplit(" && ").next().unwrap_or("").trim();
    if cmd.contains(['|', ';', '\n', '&', '\u{60}', '$'])
        || cmd.split_whitespace().any(|w| w == "--")
    {
        return "No offline help for this context";
    }
    let mut parts = cmd.split_whitespace();
    let tool = (parts.next(), parts.next(), parts.next());
    match (tool, option) {
        ((Some("php"), Some("artisan"), Some("test")), "--filter") => {
            "--filter PATTERN   Run only tests matching the pattern"
        }
        ((Some("php"), Some("artisan"), Some("test")), "--parallel") => {
            "--parallel   Run the test suite in multiple processes"
        }
        ((Some("php"), Some("artisan"), Some("test")), "--stop-on-failure") => {
            "--stop-on-failure   Stop the suite at the first failure"
        }
        ((Some("php"), Some("artisan"), Some("test")), "--testsuite") => {
            "--testsuite NAME   Run the named PHPUnit suite"
        }
        ((Some("git"), Some("status"), _), "-sb" | "-bs") => {
            "-sb   Show short status and branch information"
        }
        ((Some("git"), Some("diff"), _), "--staged" | "--cached") => {
            "Compare staged changes with the selected commit (HEAD by default)"
        }
        ((Some("git"), Some("diff"), _), "--stat") => "--stat   Show a summary of changes by file",
        ((Some("git"), Some("log"), _), "--oneline") => {
            "--oneline   Show abbreviated commit IDs and subjects"
        }
        ((Some("cargo"), Some("test"), _), "--lib") => "--lib   Run only the library unit tests",
        ((Some("./vendor/bin/pint"), _, _), "--test") => {
            "--test   Report formatting problems without rewriting files"
        }
        _ => "No offline help for this flag",
    }
}

// Describe only literal, recognized forms. Never run a candidate for output.
pub fn preview(line: &str) -> Option<&'static str> {
    Some(match line {
        "git status -sb" | "git status -bs" => "Show branch and short status",
        "git diff" => "Show unstaged changes",
        "git diff --shortstat" => "Summarize files, insertions and deletions",
        "git diff --summary" => "Show creations, renames and mode changes",
        "git diff --submodule" => "Include submodule changes",
        "git diff --src-prefix" => "Set the source prefix with =PREFIX",
        "php artisan test" => "Run the Laravel test suite",
        "php artisan route:list" => "List registered application routes",
        "php artisan about" => "Show application and environment details",
        "cargo test" => "Run the Rust test suite",
        "git diff --staged" | "git diff --cached" => "Compare the index with HEAD",
        "git branch --show-current" => "Print the current branch name",
        "git log -10 --oneline" | "git log -10 --oneline --decorate" => {
            "Show the ten latest commits"
        }
        "du -sh ./* | sort -h" => "Sort disk usage from smallest to largest",
        "find . -type f -name '{}'" => "Find files by name under this directory",
        "grep -rnF -- '{}' ." => "Find literal text and print line numbers",
        r#"printf '%s\n' "$PATH" | tr ':' '\n'"# => "Show one search directory per line",
        _ => {
            let option = line.split_whitespace().next_back()?;
            if !option.starts_with('-') {
                return None;
            }
            let msg = flag(line, line.len());
            msg.split_once("   ")?.1
        }
    })
}

// These are labels from the outer syntax tree, not parsed history text.
pub fn stages(names: &str, codes: &str, pipefail: bool) -> Vec<String> {
    if !codes.contains('|') {
        return if !names.is_empty() {
            vec!["Stage mapping unknown".into()]
        } else {
            vec![]
        };
    }
    let mut out = vec![];
    if names.split('|').count() != codes.split('|').count() {
        return vec!["Stage mapping unknown".into()];
    }
    for (i, (name, code)) in names.split('|').zip(codes.split('|')).enumerate() {
        let detail = match (name, code.trim()) {
            (_, "0") => "ok",
            ("grep", "1") => "no matches",
            ("diff", "1") => "files differ",
            (_, "126") => "cannot execute",
            (_, "127") => "command not found",
            (_, "130") => "interrupted or exit 130",
            (_, "141") => "possible closed pipe",
            _ => "nonzero status",
        };
        out.push(format!(
            "{}. {name}   exit {}   {detail}",
            i + 1,
            code.trim()
        ))
    }
    out.push(
        if pipefail {
            "pipefail on   rightmost failure sets pipeline status"
        } else {
            "pipefail off   last stage sets pipeline status"
        }
        .to_owned(),
    );
    out
}

// Byte spans are useful only when the submitted text can be aligned
// one-to-one with the parsed outer commands. Decline substitutions,
// compound forms, redirections and history expansion rather than guessing.
pub fn spans(line: &str, names: &str, codes: &str) -> Vec<std::ops::Range<usize>> {
    let count = names.split('|').count();
    if count < 2 || count != codes.split('|').count() {
        return vec![];
    }
    let mut out = vec![];
    let mut quote = 0;
    let mut escape = false;
    let mut start = 0;
    for (i, c) in line.bytes().chain([b'|']).enumerate() {
        if escape {
            escape = false;
            continue;
        }
        if quote != b'\'' && c == b'\\' {
            escape = true;
            continue;
        }
        if quote != b'\'' && matches!(c, b'$' | 0x60 | b'!') {
            return vec![];
        }
        if quote != 0 {
            if c == quote {
                quote = 0
            }
            continue;
        }
        match c {
            b'\'' | b'"' => quote = c,
            b'&' | b';' | b'(' | b')' | b'{' | b'}' | b'<' | b'>' | b'#' | b'\n' => return vec![],
            b'|' => {
                let segment = &line[start..i];
                let text = segment.trim_matches([' ', '\t']);
                let word = text.split_ascii_whitespace().next().unwrap_or("");
                if word.is_empty()
                    || word.len() > 48
                    || !word
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
                    || matches!(word, "time" | "coproc")
                {
                    return vec![];
                }
                let pos = start + segment.len() - segment.trim_start_matches([' ', '\t']).len();
                out.push(pos..pos + text.len());
                start = i + 1;
            }
            _ => (),
        }
    }
    if out.len() == count && start == line.len() + 1 {
        out
    } else {
        vec![]
    }
}
