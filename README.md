# BAASH

**Bourne Again Again SHell** · 1.0.0-rc.1 · GNU Bash 5.3.20

BAASH adds project commands, contextual history, snippets and pipeline
inspection to Bash. It uses Bash's parser, execution engine, startup files
and bundled Readline. The Rust engine runs locally. No daemon or telemetry.

## Start here

In Ubuntu or WSL run `baash`. To check the version use `baash --version`.
Bash uses `-v` for verbose input, which prints internal commands too.
Use `set +v` to turn that off. Type `exit` to leave the shell.

From PowerShell with a user installation on Ubuntu, run

```powershell
wsl -d Ubuntu -- sh -c 'exec "$HOME/.local/bin/baash"'
```

For a guided demo in an extracted package, run
`sh interactive/demo.sh ./baash`. From the source checkout, use the
path to your built binary instead. The demo creates a temporary project,
home and history, then removes them when you exit. It runs real commands.

## The first five minutes

1. Run `echo hello from BAASH`. Type `echo he`. Right or Ctrl-F accepts
   the suggestion. Alt-F takes the next space-delimited word. Enter runs
   only the text you typed or accepted. Ctrl-_ undoes an insertion.
2. Type `echo /usr/` and press Tab. Type `bin` to filter. The first Enter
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
| Ctrl-X r | Original Bash reverse search |
| Ctrl-X d | Recent structured commands in this directory |
| Ctrl-X a | Commands that previously succeeded after the last command |
| Ctrl-X p | Project commands |
| Ctrl-X n | Personal and built-in snippets |
| Ctrl-X i | Last command duration, exit code and up to 64 pipeline stages |
| Ctrl-X v | Session events without command text |
| Ctrl-X b, Ctrl-X f, Ctrl-X t | Move back, move forward or transpose shell arguments |
| Tab, Down, Ctrl-N | Next choice |
| Shift-Tab, Up, Ctrl-P | Previous choice |
| Backspace | Erase one filter character, then close when empty |
| Enter | Insert an editable selection or close a read-only view |
| Esc or Ctrl-G | Close and preserve the draft |
| Ctrl-C | Cancel the command |

Menus show up to five results. Filter by typing printable ASCII characters
in order, ignoring ASCII case. A `...` suffix marks a clipped preview.
History, project and snippet choices replace the whole draft on acceptance.
Tab uses existing Bash completion providers, preserving quoting and
provider order. Custom bindings take priority. Vi mode retains its movement
and completion keys. Use a terminal at least 32 columns wide and five rows high.

## History and privacy

Ordinary Bash history continues to use its original file and rules.
Directory, duration, status and command sequence metadata work in memory
for eligible new commands. SQLite persistence starts **only if you opt in**.
Run `baash --init` once and open a fresh session to enable it. This creates
[config.toml](docs/config.toml) without replacing an existing file.
There is no automatic import of previous Bash history.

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

## Configuration and extensions

`baash --project` prints local choices. `baash --plugins` lists declarative
extensions. See the [extension guide](docs/EXTENSIONS.md) and
[example](docs/example-plugin.toml). The three feature variables
`BAASH_SUGGESTIONS=0`, `BAASH_HIGHLIGHT=0` and `BAASH_MENU=0` change the
editor on the next prompt. `BAASH_HISTORY=0` disables structured capture
and recall. Native Bash history is independent.

Use `baash --vanilla` for regular Bash editing with your normal startup files.
Enhancements require an interactive primary terminal prompt. A nonempty
`NO_COLOR`, `TERM=dumb` or POSIX mode skips that prompt integration.
Run `baash --help` for invocation options.

## Install or build

The private Linux x86-64 archive was built on Ubuntu WSL and requires
glibc 2.39 or later, libgcc and libtinfo.so.6. From the extracted directory
verify `sha256sum -c SHA256SUMS`, then run `./baash`. To install alongside
Bash, copy the binary to `~/.local/bin/baash` after saving any prior copy.
The default login shell and Bash configuration stay unchanged.

For source builds use GCC, GNU Make, libncurses development headers, Rust
and Cargo (tested with Rust 1.93.1). Cargo fetches locked dependencies on
the first build. Keep bundled Readline and the system allocator.
From the private checkout use an out-of-tree build.

```sh
mkdir -p ../baash-build
cd ../baash-build
../baash/configure --prefix="$HOME/.local" --without-bash-malloc
make -j4
./baash --version
./baash
```

`make install` installs only `baash` with the configured prefix.
`make uninstall` removes that binary. From the repository root,
`sh interactive/package.sh ../baash-build/baash ../dist` creates the
x86-64 archive and checksum using the local Cargo cache and Python 3.11+.

## Release evidence and source

See the [plan](docs/PLAN.md) and [test results and limitations](docs/RELEASE.md).
The [native editor](baash.c), [Readline menu](lib/readline/baash-menu.h)
and [Rust engine](engine/src/lib.rs) work together through a small C interface.

Forked on 2026-12-14 from [GNU Bash on Savannah](https://git.savannah.gnu.org/cgit/bash.git/)
at `9c465866b7d849378369ef700cbe2965aa9691e3`. The original
[GNU Bash README](README), notices, manuals and tests remain in the tree.
BAASH is distributed under [GPL-3.0-or-later](COPYING).
