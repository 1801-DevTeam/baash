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

// Be conservative. For compound shell constructs the status vector alone
// cannot identify a pipeline reliably. Keep Bash's actual numbers in all cases.
pub fn stages(line: &str, codes: &str) -> Vec<String> {
    if !codes.contains('|')
        || line.contains([
            ';', '&', '(', ')', '\u{60}', '$', '\\', '\'', '"', '#', '\n', '<', '>',
        ])
    {
        return vec![];
    }
    let mut out = vec![];
    if line.split('|').count() != codes.split('|').count() {
        return out;
    }
    for (i, (cmd, code)) in line.split('|').zip(codes.split('|')).enumerate() {
        let name = cmd.split_whitespace().next().unwrap_or("");
        if name.is_empty()
            || name.len() > 48
            || !name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"_-.".contains(&c))
        {
            return vec![];
        }
        let detail = match (name, code.trim()) {
            (_, "0") => "ok",
            ("grep", "1") => "no matches",
            ("diff", "1") => "files differ",
            (_, "126") => "cannot execute",
            (_, "127") => "command not found",
            (_, "141") => "possible closed pipe",
            _ => "nonzero status",
        };
        out.push(format!(
            "{}. {name}   exit {}   {detail}",
            i + 1,
            code.trim()
        ))
    }
    out
}
