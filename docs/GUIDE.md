# BAASH shell reference

[Get started](https://baashell.com/#install) · [Shortcuts](#shortcuts) · [Project workflow](#project-workflow) · [History](#history-and-privacy) · [BAASH Script](SCRIPT.md#try-the-development-build)

BAASH extends GNU Bash with project commands, scoped history, command editing and pipeline inspection. Use ordinary Bash syntax at the prompt. The same executable includes an experimental language for building typed command-line tools. Run `baash --script version` to check for it and [try the report](#write-and-test-a-command) when you’re ready.

This reference assumes you have already [built BAASH](../README.md#install-or-build). Run `baash --version` to check that your terminal can find the program. For examples that use project files, start in the source folder. The commands below assume the source is in `~/baash` with the build in `~/baash-build`.

```sh
cd "$HOME/baash" &&
export PATH="$HOME/baash-build:$PATH"
```

To try the interactive demo, run `sh interactive/demo.sh "$HOME/baash-build/baash"`. It uses a temporary project and home directory. The commands you enter are real. Type `exit` to finish.

## Appearance

Ridge is the default in current builds. It uses an orange directory and command, a mint Git branch and a cobalt selection on dark menus. The shell sets the prompt and menu colors. Your [terminal profile](#terminal-profiles) controls the rest of the window.

### Try a theme

From your regular shell, launch a session with an override. Type `exit` to leave before trying another.

```sh
BAASH_THEME=glacial BAASH_PROMPT=compact baash
```

| Theme | What changes |
|---|---|
| `ridge` | Orange path, mint branch and previews with a cobalt selection |
| `glacial` | Ice-blue path and previews with a mint selection |
| `ember` | Orange path, mint branch and a simple list |
| `fern` | Green highlights on a dark background |
| `cobalt` | Pale blue on a dark background |
| `mallow` | Berry colors for a light background |
| `plain` | Keep the Bash prompt and turn off auto art, editor colors, hints and menus |

### Save settings

Run `baash --doctor` to locate the file. The default is `~/.config/baash/config.toml`. An absolute `XDG_CONFIG_HOME` changes the parent of the `baash` directory. Create the directory and file if needed. Avoid `--init` for styling alone. It creates a new file with [saved history](#history-and-privacy) enabled.

These are the defaults without a config. Keep global keys above the first table header and edit an existing `[appearance]` section in place.

```toml
highlight = true
suggestions = true
suggest_from = "both"
menus = true
history = false
retention = 50000
exclude = []

[appearance]
theme = "ridge"
menu_background = "opaque"
preview = "auto"
prompt = "auto"
branch = true
exit_status = true
art = "auto"
greeting = false
```

`baash --settings` previews a new session. Check for warnings and restart BAASH after saving. A bad type, duplicate table or unknown key can cause the file to be ignored. [Context rules](#try-a-setting) apply in file order. Launch variables take priority over matching file options. For example, `BAASH_THEME=fern baash --settings` previews Fern even if the file names Ridge. Remove an override from your launcher if you want to use the file.

The `auto` prompt recognizes stock Bash and Ubuntu templates. It leaves custom prompts, SSH and chroot sessions alone. Use `classic` to keep `PS1` while using enhanced editing. Choose `compact` for a path or `blocks` for a solid background behind it. The BAASH prompt can show a Git branch at 72 columns or wider and the last exit status after a failure. The prompt is drawn after Bash expands `PS1`.

[All settings and environment overrides](https://baashell.com/#options) include `BAASH_PROMPT`, `BAASH_ART` and `BAASH_GREETING=1`. The last option prints the built-in summary once on startup. Private mode skips the greeting. Use `baash --plain` to skip the integration entirely.

### Glacial menus

Ridge and Glacial share keyboard navigation and a preview. From the source folder try either command in a disposable project. Type `exit` to leave.

```sh
BAASH_THEME=ridge sh interactive/demo.sh "$HOME/baash-build/baash"
BAASH_THEME=glacial sh interactive/demo.sh "$HOME/baash-build/baash"
```

Open **Ctrl-X n** for snippets or **Ctrl-X p** for project commands. Type to filter. **Tab** and **Shift-Tab** move through results. **Ctrl-O** toggles the preview for this menu when space permits. **Esc** restores the draft. **Enter** inserts the selection for editing. A second Enter runs it. Read-only panels such as keyboard help simply close on Enter.

At 80 columns or more, the side pane can show the selected text with syntax colors, available context and offline help for recognized commands. It never runs a candidate or reads file contents for a preview. Bash Tab matches appear before Readline's final quoting and suffix handling. Long commands can wrap or end in `...`. Inspect the editable line before running it. Narrow windows and long completion names favor the list.

Use `BAASH_PREVIEW=off` to start with the pane closed. The default `BAASH_MENU_BG=opaque` paints navy behind the menu. Choose `BAASH_MENU_BG=terminal` to inherit your terminal background.

### Terminal profiles

No profiles, fonts or terminal colors are installed by a source build. For an optional matching palette, choose [Ridge](../brand/palettes/ridge.json) or [Glacial](../brand/palettes/glacial.json). In a dark terminal, the Ridge background is `#171F30`, foreground `#E3ECFF`, cursor `#FF8755` and selection background `#4357F1`. The settings file takes theme names. Use your terminal’s own settings for custom window colors, opacity and font.

- [Windows Terminal and WSL](https://baashell.com/#profiles/windows-terminal) covers creating a profile and a desktop shortcut. See [native Windows](WINDOWS.md) for the packaged executable.
- [macOS profiles](MACOS.md#terminal-profiles) cover Terminal, iTerm2, Ghostty, Kitty and WezTerm.
- [Alacritty](https://baashell.com/#profiles/alacritty) has a standalone TOML example for trying Ridge in one window.

### Ram artwork

Run `baash --fetch` for a local shell summary or `baash --art` for just the ram. Try `baash --art mini` or `baash --fetch system` for system details with optional Fastfetch. No extra software is needed for the built-in artwork.

![BAASH Hook, the front-facing ram in Ember colors](../brand/hook.png)

Use `art = "auto"` for Hook above 62 columns, Mini at 53 through 62 and no art below that. Other choices are `hook`, `mini`, `custom` and `off`. For custom art save printable ASCII in `art.txt` beside the config, up to 96 columns by 48 lines. Use spaces for indentation. Try `baash --art custom` first. Redirected output is plain text.

## Write and test a command

[BAASH Script](SCRIPT.md#try-the-development-build) runs only with `--script`. From the source root, try the [inventory report](../examples/script/report.baax). The function `large` filters typed records. A test in the same file checks that exactly 100 MB is excluded and a filename with a space stays intact. The `main` signature and its comment supply command-line flags and help.

```sh
baash --script check examples/script/report.baax
baash --script test examples/script/report.baax
baash --script run examples/script/report.baax --help
baash --script run examples/script/report.baax --inventory examples/script/inventory.json --min 100MB --as-json
```

The result contains `build.zip` and `nightly backup.tar`. Try `--min 120MB` to keep just the latter. Omit `--as-json` to see a table. Run `baash --script prompt` to try an expression, then type `:quit` to return.

## Project workflow

Press Ctrl-X then **p** inside a Laravel project, including a subdirectory.
The first choices can include recently edited `*Test.php` files under `tests/`. Enter inserts an editable command. A second Enter runs it.
Use Ctrl-X then **h** on a flag like `--filter=Cart` or `git diff --stat`
for offline help. The reference covers a small set of Git, Laravel, Pint
and Cargo options. It never runs the selected tool.

Ctrl-X then **j** shows up to 100 recent outcomes in the project. With
SQLite enabled, reopening this view reads completed commands from other
sessions. `baash --timeline` prints stored results with Unix timestamps,
working directory, branch if known, elapsed time and exit status. STALE
marks missing or renamed paths in simple Artisan test commands. The view
is read-only. Without persistence the interactive view uses this session.

For recognized commands, opt-in history records file metadata for the
first executable candidate on PATH and a matching manifest in the
command directory, such as node and package.json. The timeline compares
device, inode, size and modification time at save and review. It does
not store the PATH string, config contents or versions. A function,
alias or wrapper may have run something else. Removing a history record
also removes its comparison data. Older records show unknown.

For simple Docker and Podman commands, STALE? means a later successful
literal removal was recorded for the same name, engine and directory.
Outside changes and different hosts can invalidate that inference.
Live state remains unknown. The timeline never calls a container client.

In Git, BAASH checks the package's tests directory through bundled libgit2.
It lists up to five staged, unstaged, renamed or untracked Laravel tests
from the first 1,024 status entries. A clean checkout gets no timestamp
boost. Outside a readable repository, the fallback checks up to 1,024
directory entries and five subdirectory levels for edits in the last day.
It keeps up to three recent paths.
Targets must be regular files with simple path components. Symlinks and
ambiguous names are skipped. Discovery runs no project scripts.

Each menu open refreshes discovery. Ranking uses up to 2,048 recent
outcomes under the nearest package. The project timeline still includes
siblings. Run `baash --reset-ranking` to ignore prior saved outcomes for the
current package without deleting any commands. This requires opt-in SQLite
history. Session-only rankings disappear when the session ends.

Ctrl-X then **i** shows Bash's pipeline codes, final status, duration and
the pipefail rule. Names come from the parsed outer pipeline after alias
expansion. Functions, subshells and groups are labelled without expanding
arguments. Complex command lists can leave the mapping unknown. Private
and excluded commands retain numeric results only. Exit interpretations
are hints. A program can also explicitly return 130.

### Other shells

`baash --project-json` exposes API 1 with root, repository, package, branch and ordered items
containing a command and reason. `baash --project0` emits alternating
NUL-terminated commands and reasons. Both share the native ranking logic.
Treat results as suggestions. Never automatically execute them.

To try the adapter in a stock Bash 4.4+ session from the source folder,
choose an unused key. This example assigns Ctrl-X then p in this session.

```bash
export BAASH_BIN="$HOME/baash-build/baash"
source interactive/project.bash
bind -x '"\C-xp":baash_project'
```

Change into a project and use the binding. Type a number and press Enter
to insert the command, or press Enter with no number to cancel. Stock Bash
does not contribute structured history via this adapter.

For Zsh with ZLE, choose an unused key in the active keymap.

```zsh
export BAASH_BIN="$HOME/baash-build/baash"
source interactive/project.zsh
bindkey '^Xp' baash_project
```

In either adapter set `BAASH_WIDGET_PRIVATE=1` to skip saved ranking.
Use Ctrl-G to keep the draft. The Zsh widget leaves out user-supplied
Bash fragments. Run `baash --capabilities` or read the [Core contract](CORE.md)
for compatibility and the Rust API.

### Fish and PowerShell on Linux

Pick an unused chord. In Fish, source the function and bind it in the
current session. Press Enter without a number to cancel.

```fish
set -gx BAASH_BIN "$HOME/baash-build/baash"
source interactive/project.fish
bind \cxp baash_project
```

With PowerShell 7 and PSReadLine on Linux, dot-source the adapter and
use a key handler. Enter without a choice or Ctrl-G cancels.

```powershell
$env:BAASH_BIN = "$HOME/baash-build/baash"
. ./interactive/project.ps1
Set-PSReadLineKeyHandler -Chord 'Ctrl+x,p' -ScriptBlock { Invoke-BaashProject }
```

Both insert literal arguments using GNU `/usr/bin/env` and its `-C`
option for nested directories. They omit shell fragments, user overrides,
aliases and functions. They do not provide BAASH history recording or
inline completions. Set `BAASH_WIDGET_PRIVATE=1` to skip saved outcomes.
Fish also observes its private mode. The Linux backend does not run
directly in Windows PowerShell.

## Try a setting

`baash --tour` prints a short practice session. Preview settings with
`BAASH_THEME=fern baash --settings`. Run `BAASH_THEME=fern baash` to try
the theme. Exit that shell to undo the change. Use `NO_COLOR=1 baash`
to skip prompt integration, or `baash --vanilla` for standard editing.
These commands leave profiles and config files alone.

A local config can set `suggest_from` to bash, baash, both (default)
or off. This controls inline suggestions. The master suggestions switch,
private mode and editor overrides still take priority. Add optional
context rules to your own config.toml after the top-level settings.

```toml
[[contexts]]
when = "ssh"
branch = false
suggest_from = "bash"

[[contexts]]
when = "production"
suggest_from = "off"
exit_status = true
actions = [{label = "Check session", command = "baash --context"}]
```

At startup rules run in file order. A later match replaces only the
fields it sets, including the complete actions list when present.
Actions appear under Ctrl-X p for review. Rules cannot opt you into
history. Match ssh with an SSH indicator, venv with VIRTUAL_ENV or
CONDA_PREFIX, container with the container environment variable, and
development, staging or production with BAASH_TARGET. Start a new
shell after changing which rules should apply. The label itself updates
on the next enhanced prompt. `--settings` shows the matched rules.

## Identify the current session

Run `baash --context` for text-only indicators and the source of each
observation. It reports the local hostname, effective uid, SSH hints,
container markers, virtual environment basename, Git HEAD and linked
worktree. Missing information is unknown. A connection or environment
variable is a hint, never a guarantee about the destination of a command.

Start a session with `BAASH_TARGET=staging baash` or
`BAASH_TARGET=production baash` to label an enhanced prompt. The third
accepted label is development. An exported label also appears in the
Script directory preview and --context. Custom and classic prompts keep
their existing text. Clear the variable with `unset BAASH_TARGET`.

## Targeted tests

Ctrl-X p can suggest changed Laravel tests, Node tests under test/
when the test script is exactly `node --test` without pretest or posttest,
standard Cargo integration tests in tests/ and conventional Maven Java
tests in src/test/java. It uses Git status and conservative filename
rules. Custom runners and layouts may only offer the full suite. Check
the selected command and its directory before executing it.

To override test suggestions, review the team command and add it to
your own BAASH config.toml. Use an absolute package directory. The first
matching entry replaces automatic test targeting for that directory and
retains full suite choices. Repository config files cannot enable it.

```toml
[[test_overrides]]
package = "/home/me/projects/shop"
command = "make team-test"
```

## The first five minutes

1. Run `echo hello from BAASH`. Type `echo he`. Right or Ctrl-F accepts
   the suggestion. Alt-F takes the next space-delimited word. Enter runs
   only the text you typed or accepted. Ctrl-_ undoes an insertion.
2. Type `echo /usr/` and press Tab twice. Type `bin` to filter. The first Enter
   inserts a choice. The second executes. A unique completion inserts
   directly. Tab expands a shared prefix before showing choices.
3. In a project press Ctrl-X, release, then press `p`. Try filtering by
   `test`. BAASH reads Git, npm, pnpm, Yarn, Bun, Laravel, Composer, Make,
   Cargo and Docker Compose markers. It never sources a project file to
   discover commands. Review the chosen line before running project code.
4. Run `false | true`. Press Ctrl-X then `i`. The first stage failed and
   the second succeeded. Bash normally reports the final stage's status.
   Inspecting this view preserves your draft.
5. Press Ctrl-R. Type part of a previous command, directory name, branch
   or status such as `exit 1`. Ctrl-X then `d` narrows recall to this
   directory. Press Esc to return to the line you were editing.

## Shortcuts

| Keys in Emacs mode | Action |
| --- | --- |
| Ctrl-X ? | Browse keys, also available via `baash --keys` |
| Ctrl-R | Search up to 4,096 recent choices from the engine and Bash |
| Ctrl-X [ | Park a draft. Keep up to 16 in this shell |
| Ctrl-X ] | Restore the newest draft on an empty line |
| Ctrl-X r | Original Bash reverse search |
| Ctrl-X j | Project timeline and stale test paths |
| Ctrl-X ; | Review local completion widgets |
| Ctrl-X x | Disable plugins for this session |
| Ctrl-X h | Explain the flag at the cursor |
| Ctrl-X w | Review a draft and inspect possible mistakes |
| Ctrl-X l | Browse grouped completions |
| Ctrl-X m, Ctrl-X u | Select or duplicate an argument |
| Ctrl-X <, Ctrl-X > | Move an argument left or right |
| Ctrl-X q | Cycle quoting on simple literals |
| Ctrl-X {, Ctrl-X } | Jump between simple pipeline stages in a draft |
| Ctrl-X o | Open a multiline draft in Vim |
| Ctrl-X k | Search directories and bookmarks |
| Ctrl-X -, Ctrl-X + | Choose an earlier or later directory |
| Ctrl-X d | Recent structured commands in this directory |
| Ctrl-X a | Review the next command or match the typed prefix |
| Ctrl-X p | Project commands |
| Ctrl-X n | Personal and built-in snippets or a named abbreviation |
| Ctrl-X i | Last command duration, exit code and up to 64 pipeline stages |
| Ctrl-X , or Ctrl-X . | Jump backward or forward to a stage start on the unchanged, recalled simple pipeline |
| Ctrl-X v | Session events without command text |
| Ctrl-X b, Ctrl-X f, Ctrl-X t | Move back, move forward or transpose shell arguments |
| Tab at the prompt | Complete with Bash |
| Tab twice at the prompt | Browse remaining matches once the prefix can’t grow |
| Ctrl-O in a menu | Toggle a wide Ridge or Glacial preview |
| Tab, Down, Ctrl-N | Next choice in a menu |
| Shift-Tab, Up, Ctrl-P | Previous choice |
| Backspace | Erase one filter character, then close when empty |
| Enter | Insert an editable selection or close a read-only view |
| Esc or Ctrl-G | Close and preserve the draft |
| Ctrl-C | Cancel the command |

To pause a command, press Ctrl-X then [. Run a lookup such as `pwd`.
At the empty prompt press Ctrl-X then ] to restore the command, cursor and
mark. Ctrl-_ undoes the insertion. Drafts stay in memory until restored
or the session ends. A full stack, an empty draft or a line over 64 KiB
leaves the line untouched. Normal history rules apply after submission.

Menus show up to five results. Filter by typing printable ASCII characters
in order, ignoring ASCII case. A `...` suffix marks a clipped preview.
History, project and snippet choices replace the whole draft on acceptance.

Press **Tab** once for normal Bash completion. Keep typing to narrow a path.
Press **Tab again** without editing to browse choices if several matches
remain and no more text can be inserted. There is no timer. In the picker,
Tab moves to the next item and Enter inserts it without running the command.

Set `BAASH_TAB=bash` to keep Readline's own completion list or `BAASH_TAB=menu`
to open the picker on the first ambiguous Tab when the prefix cannot grow.
`unset BAASH_TAB` restores the default. These settings leave Ctrl-R and
Ctrl-X menus alone. Readline settings that request immediate listings
still apply on the first Tab.

Tab uses existing Bash completion providers, preserving quoting and
provider order. Lists over 4,096 entries or 128 KiB use Readline's normal
display. Custom bindings take priority. Vi mode retains its movement
and completion keys. Use a terminal at least 32 columns wide and five rows high.

## Everyday editing

### Edit one argument

Type `echo first 'two words'`. Press Ctrl-X then `<` to move the quoted
argument left or `>` to move it back. Use Ctrl-X then `m` to select,
`u` to duplicate, or `q` to cycle single, double and backslash quoting
on simple literals. Empty arguments keep their quotes. Ctrl-_ undoes one
edit. Ctrl-X then `{` or `}` moves between starts of simple draft stages.

These enhanced Emacs keys leave nested command substitutions as typed.
Duplicating a substitution will run it twice **if you submit the result**.
Redirections, compound commands, complex parameter expansions and
incomplete quotes can make boundaries unclear. Check the message and
edit those lines by hand.

### Edit a long draft in Vim

On Linux with `/usr/bin/vim` and procfs, press Ctrl-X then `o` in an
enhanced Emacs session. The isolated editor opens a wrapped view of
the original text. Press Escape for normal mode. Use `%` on a bracket
to find its mate. F4 marks or unmarks lines, including a visual range.
F5 indents all marked lines by two spaces. These selections track line
numbers, so mark after adding or deleting lines. F6 toggles mouse support.
Use the arrow keys or Vim motions instead of clicking.

F2 returns the draft to the prompt for review. F3 cancels. The named
commands are `:BaashAccept`, `:BaashCancel`, `:BaashMark` and
`:BaashIndent`. No automatic indentation changes heredocs. Editor
profiles, modelines, swap and persistent undo are off. Use UTF-8 with
LF endings up to 64 KiB. Private and restricted sessions skip the editor.
Bash's Ctrl-X Ctrl-E keeps its usual edit-and-execute behavior.

### Check a draft before sending it

Type `git diff --stgaed` and press Ctrl-X then `w`. Check the underlined
flag and the offline suggestion. Ctrl-G cancels. Enter inserts a proposed
correction for review. A separate Enter submits it. Ctrl-X then `i` after
failure explains several common statuses, including 126, 127 and 130.

Review is explicit. It recognizes selected flag typos and checks simple
literal filenames for cat, less, head, tail, wc and ls. It stops after
512 directory entries or 100 ms. Ambiguous forms get no correction.
A warning about possibly sensitive input uses the history exclusions.
It cannot catch every value or prevent Bash from saving a submitted line.

### Browse grouped completions

Type `git `, `grep --color=` or `ls ` and use Ctrl-X then `l` at line end.
The offline catalog groups subcommands, flags, values and local paths.
Shorter matches come first within a group, with alphabetical ties.
Ctrl-X then `?` lists the bindings. Tab keeps Bash provider behavior.

For an exact command prefix, replace defaults in your user config.
Each item supplies a single literal argument. This example replaces
the choices following `git ` after you open a new shell.

```toml
[completions]
git = [{group="subcommand", text="help", help="Local Git help"}]
```

Groups are `subcommand`, `flag`, `value` and `path`. The catalog shows
up to 128 matches and examines at most 512 local directory entries.
Use Tab for quoted or dynamic input and deeper paths.

### Review arguments from a previous run

Type a prefix such as `npm test ` and press Ctrl-X then `a`. Review the
whole matching command before running it. On an empty draft the same key
shows what followed the previous command in a session. The last 2,048
eligible package records contribute successful runs, directory, branch and
recency. A latest failure removes a candidate. The menu uses the current
session unless you opt into structured history. Inline typing still uses
only the in-memory window.

### Return to a project

Press Ctrl-X then `-` for earlier directories, `+` for later ones or
`k` to search the stack and bookmarks. Enter inserts an absolute, quoted
directory change. Check it before submitting. Unavailable paths are skipped.
The stack keeps up to 64 distinct locations in this shell. Returning to one
moves the cursor. Visiting a new location drops the forward entries.
Private sessions skip this feature. Bash's directory stack stays separate.

Add up to 64 named paths to the user config and open a fresh shell.

```toml
[bookmarks]
api = "/srv/shop/api"
"weekly reports" = "/srv/weekly reports"
```

### Turn repeated commands into reviewed snippets

With structured history enabled, run `baash --review-snippets` inside
your package. It counts exact successful uses of a small catalog of Git,
npm and Cargo commands. After three matches it shows the proposed
template. Nothing is installed automatically. In the user config,
give a pattern an abbreviation or dismiss it across sessions.

```toml
[patterns]
npm_test = "nt"
git_status = "dismiss"
```

Open a new shell in a Node project, type `nt` and press Ctrl-X then
`n`. Enter inserts the reviewed template using the current package.
Ctrl-_ undoes it. Paths come from the current repository, package or
manifest and are single-quoted. History contributes counts only. The
other supported names are `git_log`, `git_diff` and `cargo_test`.
Remove a setting to make that pattern eligible for review again.

## History and privacy

While Ctrl-R is open, Ctrl-T cycles through session, exact directory,
nearest package, repository and global history. Ctrl-Y refreshes the
current scope. Both preserve the filter and keep the selected command if
it is still present. Scope changes use recent structured records, with
Bash history also available in the global view. Other shells' records
require saved history. Esc or Ctrl-G returns to your draft.


Ordinary Bash history continues to use its original file and rules.
Directory, duration, status and command sequence metadata work in memory
for eligible new commands. SQLite persistence starts **only if you opt in**.
Run `baash --init` once and open a fresh session to enable it. This creates
[config.toml](config.toml) without replacing an existing file.
If you already created a config for appearance, set `history = true` at the
top level before any section header to opt in. There is no automatic import of previous Bash history.

- `baash --private` skips normal startup files, loads no Bash history,
  disables automatic history recording and bypasses SQLite. Programs you
  launch can still save their own data.
- `baash --doctor` shows paths, feature settings and configuration problems.
  `baash --search TEXT` finds up to 100 newest case-sensitive substring
  matches in SQLite. Avoid putting sensitive text in search arguments.
- The default locations are `~/.config/baash/config.toml` and
  `~/.local/share/baash/history.sqlite3`. Absolute XDG config and data
  directories take precedence. Storage is **plaintext**, under an
  owner-only data directory with a mode 0600 file. Retention defaults to
  50,000 rows, configurable from 1 to 1,000,000.
- Set `history = false` to disable persistence on restart. To remove the
  store, close BAASH sessions and remove the dedicated SQLite file at the
  data path shown by `--doctor`. Bash's `history -c` clears Bash history
  and current recall cache only. It leaves the separate database intact.
- BAASH skips leading-space lines, multiline commands, lines rejected by
  Bash history controls, common sensitive patterns and configured exclusions.
  This filter is best effort. Bash, terminal scrollback and other tools
  have separate rules. Use private mode when needed.
- Contextual hints use at most 2,048 recent records, favoring successful
  sequences and the same working directory. Branch metadata is collected
  with persistence enabled. Ordinary Bash prefix matches are a fallback.
  Discovery runs on request. Typing requires no database or network calls.

### Find a saved result

Use one quoted argument. All terms must match. These commands read
a history database you have already enabled.

```sh
baash --find-history 'cmd=grep flag=--color status=failed min_ms=100'
baash --export-history 'since=2026-01-01 before=2026-02-01 status=ok'
```

Search prints up to 100 newest results with selection keys. Export
streams all eligible matches as JSON Lines on stdout, omitting session
identifiers. The reader releases its database lock between pages. An
export during concurrent changes is a live view. Treat output as private.

Plain words or `text=VALUE` match substrings. Use status=ok, failed or
a numeric exit code. Duration is inclusive in milliseconds. Date filters
use UTC midnight, inclusive since and exclusive before. Command and flag
matching handles simple literal pipelines. It skips ambiguous quoting,
expansions, shell lists and redirections. Flags after a literal -- are
ignored. Use a text search for more complex input.

After checking the displayed row, `baash --remove-history KEY` deletes
that one matching SQLite record. It rejects stale keys. This action does
not erase the Bash history file, terminal scrollback, open sessions,
backups, earlier exports or third-party logs. Close other sessions to
discard their in-memory copies. Search arguments themselves can enter
Bash history. Use non-sensitive terms. Configured snippets are explicit
local text independent of learned suggestions.

## Pipelines and automation

### Inspect a sample or measure a live pipe

```sh
baash --inspect json < examples/script/inventory.json
printf 'name,size\narchive,42\n' | baash --inspect csv
printf 'ready\n' | baash --measure intake | baash --inspect log
```

Supply at most 256 KiB of UTF-8. Preview up to 50 records including the
CSV header, with 1,024 display characters per row. JSON arrays display
one element per row. Control characters are escaped. Preview consumes
stdin and never fetches a command from history.

Place `baash --measure NAME` at a stage boundary. It forwards bytes and
prints the byte count and elapsed wall time to stderr at EOF. The time
includes waits for the producer and consumer. This adds a pipeline stage,
so allow for an extra entry in `PIPESTATUS`.

### Try a Script expression

Run `baash --script prompt`. At `script>`, enter `print(6 * 7)`.
Use `:begin` and `:end` around a multiline program. Each submission has
its own bindings, just like running a new script from stdin. Up recalls
an earlier submission in this process. Type `:quit` to return to Bash.

### Share a runbook

Preview the [sample runbook](EXTENSIONS.md#reviewed-runbooks) with
`baash --runbook plan examples/script/report.toml inventory=inventory.json`.
Review each working directory and argument. Running it requires the
matching plan digest. Steps stop at the first failure.

## Configuration and extensions

`baash --project` prints local choices. `baash --plugins` lists declarative
extensions. See the [extension guide](EXTENSIONS.md) and
[example](example-plugin.toml). The three feature variables
`BAASH_SUGGESTIONS=0`, `BAASH_HIGHLIGHT=0` and `BAASH_MENU=0` change the
editor on the next prompt. `BAASH_HISTORY=0` disables structured capture
and recall. Native Bash history is independent.

Use `baash --vanilla` for regular Bash editing with your normal startup files.
Enhancements require an interactive primary terminal prompt. A nonempty
`NO_COLOR`, `TERM=dumb` or POSIX mode skips that prompt integration.
Run `baash --help` for invocation options.

### Review a shared extension

Start with `baash --plugin inspect docs/project-tools.toml`. Read the
commands and copy the SHA-256 if you choose to install it. See
[local packages and rollback](EXTENSIONS.md#local-packages-and-rollback)
for offline updates and recovery. No project installs its own extension.
