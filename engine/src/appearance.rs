// SPDX-License-Identifier: GPL-3.0-or-later
//! Prompt decoration is applied after Bash has already expanded PS1. No
//! repository text goes back through the parser or a command substitution.
use crate::{history::clean, settings};
use serde::Deserialize;
use std::{
    env,
    io::{self, IsTerminal, Write},
    path::Path,
    process::Command,
};

#[derive(Deserialize, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct Appearance {
    pub theme: String,
    pub menu_background: String,
    pub preview: String,
    pub prompt: String,
    pub art: String,
    pub greeting: bool,
    pub branch: bool,
    pub exit_status: bool,
}
impl Default for Appearance {
    fn default() -> Self {
        Self {
            theme: "ridge".into(),
            menu_background: "opaque".into(),
            preview: "auto".into(),
            prompt: "auto".into(),
            art: "auto".into(),
            greeting: false,
            branch: true,
            exit_status: true,
        }
    }
}
fn columns(fd: i32) -> usize {
    let mut size = libc::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    if unsafe { libc::ioctl(fd, libc::TIOCGWINSZ, &mut size) } == 0 && size.ws_col != 0 {
        size.ws_col as usize
    } else {
        100
    }
}
fn terminal_color() -> bool {
    env::var_os("NO_COLOR").is_none_or(|v| v.is_empty())
        && env::var("TERM").as_deref() != Ok("dumb")
}
// Older Apple Terminal profiles interpret RGB escapes as unrelated
// attributes. Prefer the indexed palette unless true color is advertised.
pub fn indexed() -> bool {
    env::var("TERM_PROGRAM").as_deref() == Ok("Apple_Terminal")
        && !matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit"))
}

type Palette = [&'static str; 10]; // horn x4, wool x3, context, error, background
impl Appearance {
    pub fn preview_menu(&self) -> bool {
        matches!(self.theme.as_str(), "ridge" | "glacial")
    }
    pub fn resolve(&mut self, warnings: &mut Vec<String>) {
        for (key, value, allowed) in [
            (
                "BAASH_THEME",
                &mut self.theme,
                "ridge ember cobalt fern glacial mallow plain",
            ),
            (
                "BAASH_MENU_BG",
                &mut self.menu_background,
                "opaque terminal",
            ),
            ("BAASH_PREVIEW", &mut self.preview, "auto off"),
            (
                "BAASH_PROMPT",
                &mut self.prompt,
                "auto compact blocks classic",
            ),
            ("BAASH_ART", &mut self.art, "auto hook mini custom off"),
        ] {
            if let Ok(v) = env::var(key) {
                *value = v
            }
            if !allowed.split_whitespace().any(|s| s == value) {
                warnings.push(format!("{key} must be one of {allowed}"));
                *value = allowed.split_whitespace().next().unwrap().into();
            }
        }
        if let Ok(v) = env::var("BAASH_GREETING") {
            self.greeting = v == "1"
        }
    }
    fn colors(&self) -> Palette {
        match self.theme.as_str() {
            "ridge" => [
                "ff8755", "ffad70", "ffda96", "ff6938", "e3ecff", "b8cae8", "96aaca", "87e1cd",
                "ff9eae", "192235",
            ],
            "glacial" => [
                "82d9ff", "b6ebff", "e1f4ff", "91afff", "e3ecff", "b8cae8", "96aaca", "87e1cd",
                "ff9eae", "192235",
            ],
            "fern" => [
                "bffa78", "dcff9e", "edffc6", "84c96a", "eefade", "c5e3ba", "adcebc", "72ddc1",
                "ffbba3", "092d27",
            ],
            "cobalt" => [
                "bae6ff", "e4f4ff", "ffffff", "a3c6ff", "fcfcf7", "d8e6ff", "bad3ff", "edfd91",
                "ffe9b3", "1435be",
            ],
            "mallow" => [
                "af2a58", "c74563", "9b3361", "7a2048", "402138", "613450", "795665", "6e408f",
                "a32d14", "fff1e3",
            ],
            _ => [
                "ff7845", "ffad61", "ffda96", "d85535", "fff4db", "d9c6af", "a89999", "89d7b3",
                "ff8a91", "191821",
            ],
        }
    }
    pub fn prompt_line(&self, cwd: &str, branch: &str, stock: bool, status: i32) -> Option<String> {
        if self.theme == "plain"
            || self.prompt == "classic"
            || (self.prompt == "auto" && !stock)
            || !clean(cwd)
        {
            return None;
        }
        let width = columns(2);
        let path = Path::new(cwd);
        let home = env::var_os("HOME");
        let mut dir = home
            .as_deref()
            .and_then(|h| path.strip_prefix(h).ok())
            .map(|r| Path::new("~").join(r).display().to_string())
            .unwrap_or_else(|| cwd.to_string());
        if dir == "~/" {
            dir = "~".into()
        }
        if dir.len() > width / 2 {
            dir = path.file_name()?.to_str()?.into();
            if dir.len() > width / 2 {
                dir = "...".into()
            }
        }
        if !clean(&dir) {
            return None;
        }
        let colors = self.colors();
        let style = |idx: usize| format!("\x01\x1b[1;38;{}m\x02", color_code(colors[idx]));
        let reset = "\x01\x1b[0m\x02";
        let mut text = if self.prompt == "blocks" {
            format!(
                "\x01\x1b[1;48;{};38;{}m\x02 {dir} {reset}",
                color_code(colors[0]),
                color_code(colors[9])
            )
        } else {
            format!("{}{dir}{reset}", style(0))
        };
        if self.branch && width >= 72 {
            if clean(branch) {
                let short: String = branch.chars().take(20).collect();
                text.push_str(&format!(" {}({short}){reset}", style(7)));
            }
        }
        if self.exit_status && status != 0 {
            text.push_str(&format!(" {}exit {status}{reset}", style(8)))
        }
        let sign = if unsafe { libc::geteuid() } == 0 {
            '#'
        } else {
            '$'
        };
        Some(format!("{text} {}{sign}{reset} ", style(0)))
    }
    fn logo(&self, which: &str, width: usize) -> Result<(String, usize), String> {
        let kind = match which {
            "auto" if self.theme == "plain" || width <= 52 => "off",
            "auto" if width <= 62 => "mini",
            "auto" => "hook",
            x => x,
        };
        let source = match kind {
            "off" => return Ok((String::new(), 0)),
            "custom" => {
                let raw = settings::read(&settings::directory().join("art.txt"))
                    .map_err(|e| format!("cannot read art.txt ({e})"))?;
                if raw.lines().count() > 48
                    || raw
                        .lines()
                        .any(|l| l.len() > 96 || !l.bytes().all(|b| (32..=126).contains(&b)))
                {
                    return Err(
                        "art.txt needs printable ASCII within 96 columns and 48 lines".into(),
                    );
                }
                raw.lines()
                    .map(|l| l.replace('$', "$$"))
                    .collect::<Vec<_>>()
                    .join("\n")
            }
            "hook" | "mini" => {
                let embedded = if kind == "mini" {
                    include_str!("../../brand/mini.jsonc")
                } else {
                    include_str!("../../brand/hook.jsonc")
                };
                let preset: serde_json::Value =
                    serde_json::from_str(embedded).map_err(|e| e.to_string())?;
                preset["logo"]["source"]
                    .as_str()
                    .ok_or("missing logo")?
                    .to_owned()
            }
            _ => return Err("choose auto, hook, mini, custom or off".into()),
        };
        let span = source
            .lines()
            .map(|l| self.paint(l, false).len())
            .max()
            .unwrap_or(0);
        if span >= width {
            return Err(format!("use at least {} columns for {kind}", span + 1));
        }
        Ok((source, span))
    }
    fn paint(&self, line: &str, color: bool) -> String {
        let mut out = String::new();
        let colors = self.colors();
        let mut chars = line.chars();
        while let Some(c) = chars.next() {
            if c != '$' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('$') => out.push('$'),
                Some(n @ '1'..='7') if color => {
                    out.push_str(&format!("\x1b[1;38;{}m", color_code(colors[n as usize - 49])))
                }
                _ => (),
            }
        }
        if color {
            out.push_str("\x1b[0m")
        }
        out
    }
    pub fn show(&self, flag: &str, arg: Option<&str>) -> Result<(), String> {
        let tty = io::stdout().is_terminal();
        let width = if tty { columns(1) } else { usize::MAX };
        let color = tty && terminal_color() && self.theme != "plain";
        let system = flag == "--fetch" && arg == Some("system");
        let kind = if flag == "--art" {
            arg.unwrap_or(&self.art)
        } else {
            &self.art
        };
        let (source, span) = self.logo(kind, width)?;
        if system {
            let mut ff = Command::new("fastfetch");
            ff.args([
                "--config",
                "none",
                "--structure",
                "OS:Kernel:Uptime:Shell:Terminal:CPU:Memory:Break:Colors",
            ]);
            if !color || span == 0 {
                ff.args(["--logo-type", "none"]);
                if !color {
                    ff.args(["--pipe", "true"]);
                }
            } else {
                ff.args([
                    "--data",
                    &source,
                    "--logo-padding-right",
                    "5",
                    "--color-keys",
                    &format!("38;{}", color_code(self.colors()[0])),
                ]);
                for (i, c) in self.colors()[..7].iter().enumerate() {
                    ff.arg(format!("--logo-color-{}", i + 1))
                        .arg(format!("38;{}", color_code(c)));
                }
                if width < span + 64 {
                    ff.args(["--logo-position", "top", "--logo-padding-right", "0"]);
                }
            }
            let status = ff.status().map_err(|_| {
                "Fastfetch unavailable. Use baash --fetch for the built-in summary."
            })?;
            return if status.success() {
                Ok(())
            } else {
                Err("Fastfetch failed".into())
            };
        }
        let mut out = String::new();
        let head = if color {
            format!("\x1b[1;38;{}mBAASH\x1b[0m", color_code(self.colors()[0]))
        } else {
            "BAASH".into()
        };
        let info = [
            head,
            env!("CARGO_PKG_VERSION").into(),
            String::new(),
            "Bourne Again Again SHell".into(),
            "GNU Readline".into(),
            format!("Theme   {}", self.theme),
            format!("Prompt  {}", self.prompt),
            "Ctrl-X ?   Keys".into(),
        ];
        let summary = flag == "--fetch";
        let beside = summary && span > 0 && width >= span + 29;
        let mut next = 0;
        for l in source.lines() {
            out.push_str(&self.paint(l, color));
            if beside && next < info.len() {
                out.push_str(&" ".repeat(span + 4 - self.paint(l, false).len()));
                out.push_str(&info[next]);
                next += 1;
            }
            out.push('\n')
        }
        if summary {
            if !beside && span > 0 {
                out.push('\n')
            }
            for line in &info[next..] {
                out.push_str(line);
                out.push('\n')
            }
        }
        io::stdout()
            .write_all(out.as_bytes())
            .map_err(|e| e.to_string())
    }
}
fn color_code(hex: &str) -> String {
    let n = u32::from_str_radix(hex, 16).unwrap();
    let (r, g, b) = (n >> 16, (n >> 8) & 255, n & 255);
    if indexed() {
        let cube = |v: u32| if v < 48 { 0 } else { (v - 35) / 40 };
        format!("5;{}", 16 + 36 * cube(r) + 6 * cube(g) + cube(b))
    } else {
        format!("2;{r};{g};{b}")
    }
}
