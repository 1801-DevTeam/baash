<p align="center">
  <a href="https://baashell.com/"><img src="https://raw.githubusercontent.com/1801-DevTeam/baash/main/website/media/ram.png" width="300" alt="BAASH’s ASCII ram with orange horns"></a>
</p>

# BAASH

BAASH is an enhanced GNU Bash shell and the home of **[BAASH Script](https://baashell.com/docs/script/)**, a new, experimental programming language for command-line tools.

At the prompt, you’re using Bash. Your aliases, functions and scripts still use Bash syntax. From inside a project, BAASH can suggest the test you just edited, bring back a command that worked on this branch or show where a pipeline failed.

When you want to work with typed records, switch to BAASH Script explicitly. You can turn a function into a CLI with generated flags and help, then write tests in the same `.baax` file.

[Get started](https://baashell.com/download/) · [Watch the demos](https://baashell.com/) · [First five minutes](https://baashell.com/docs/getting-started/) · [Documentation](https://baashell.com/docs/)

## Run the test you changed

Press **Ctrl-X p** in a project. BAASH shows the command and why it’s relevant. Enter inserts the command for editing. A second Enter runs it.

[![BAASH finds a modified Laravel unit test and runs it after confirmation](https://raw.githubusercontent.com/1801-DevTeam/baash/main/website/media/project.gif)](https://baashell.com/media/project.mp4)

[Watch the project demo](https://baashell.com/media/project.mp4) · [Still image](https://baashell.com/media/project.png) · [Supported projects](https://baashell.com/docs/projects/)

## What can I do with it?

| When you want to… | Press | What happens |
| --- | --- | --- |
| Complete a path | **Tab** | Bash inserts a unique match or extends the shared prefix. Press Tab again to browse remaining choices. |
| Find a command you ran yesterday | **Ctrl-R** | Search history by text, folder or result. [Saved history](https://baashell.com/docs/history/) adds details across sessions. |
| See which command in a pipeline failed | **Ctrl-X i** | Inspect the last command and the result of each stage. |
| Look something up mid-command | **Ctrl-X [** | Set your draft aside. Press **Ctrl-X ]** at an empty prompt to bring it back. |

For **Ctrl-X p**, hold Ctrl and tap X, release both keys, then tap p. These shortcuts use the default Bash editing mode.

[All shortcuts](https://baashell.com/docs/keyboard-shortcuts/) · [History screenshot](https://baashell.com/media/history.png) · [Pipeline screenshot](https://baashell.com/media/pipeline.png)

## Write a command in BAASH Script

The [inventory report](examples/script/report.baax) filters records by size. A filename such as `nightly backup.tar` stays in one field. Here’s the function behind the report.

```text
type Entry = { name: String, size: Size }

fn large(rows: Stream[Entry], min: Size) -> List[Entry] {
    return rows
        | where(.size > min)
        | sort_by(.size)
}
```

With a current build on your PATH, try these commands from the source directory.

```sh
cd examples/script &&
baash --script check report.baax &&
baash --script test report.baax &&
baash --script run report.baax --help &&
baash --script run report.baax --inventory inventory.json --min 100MB
```

[![The typed report keeps build.zip and nightly backup.tar above the 100 MB threshold](https://raw.githubusercontent.com/1801-DevTeam/baash/main/website/media/script.png)](https://baashell.com/media/script.mp4)

[Watch the Script demo](https://baashell.com/media/script.mp4) · [Walk through the report](https://baashell.com/docs/script/tutorial/) · [Language reference](docs/SCRIPT.md)

The extension alone doesn’t select a parser. Use `baash --script run file.baax` for Script, or `baash --script prompt` for an interactive session.

## Install or build

[Download a preview](https://baashell.com/download/) or browse [GitHub releases](https://github.com/1801-DevTeam/baash/releases). Pick your platform and compare the file with the same release’s `SHA256SUMS`. Keep the old folder until you’ve tried the update.

- **[Windows x64](https://baashell.com/docs/windows/)** · Extract the whole ZIP. Run the top-level `BAASH\baash.exe` from PowerShell. No WSL required. The executable is unsigned.
- **[macOS](https://baashell.com/docs/macos/)** · Choose Apple silicon or Intel. The binaries have ad hoc signatures and haven’t been notarized.
- **[Linux and WSL](https://baashell.com/docs/linux/)** · Extract the x86_64 archive on Ubuntu 24.04 or compatible and run `./baash` in the extracted folder.

Type `exit` to return to the shell you started from. If your system blocks a binary, keep its protections enabled and [build from source](https://baashell.com/docs/build/).

### Optional Linux source build

You’ll need Git, GCC, GNU Make, ncurses development headers and a current stable [Rust toolchain](https://rust-lang.org/tools/install/) with Cargo. Start in a directory that doesn’t already contain `baash` or `baash-build`. The first build downloads dependencies.

```sh
git clone https://github.com/1801-DevTeam/baash.git &&
mkdir baash-build &&
cd baash-build &&
../baash/configure --prefix="$HOME/.local" --without-bash-malloc &&
make -j4 baash &&
./baash --version
```

If the last command prints the version, start BAASH in this terminal.

```sh
export PATH="$PWD:$PATH"
baash
```

This puts the build folder on your command search path for this window. A normal session can read `~/.bashrc` and save Bash history. For a first look without startup files or automatic history, run `baash --private` instead.

## Try it

Run this in BAASH. Both commands are harmless.

```sh
false | true
```

The prompt comes back without printing anything. Press **Ctrl-X i** before you run another command. The first command deliberately failed with status `1`. The second succeeded with status `0`. Bash normally reports only the last status, so the failure is easy to miss.

Run `baash --keys` for more shortcuts. Type `exit` to return to your previous shell.

## Customize your terminal

The default **Ridge** theme uses orange commands, a mint branch name and cobalt selection. To preview the cooler Glacial palette in a fresh session, run `BAASH_THEME=glacial baash`. Type `exit` to return.

For a lasting change, edit the existing `[appearance]` section of `~/.config/baash/config.toml` or create it if missing. BAASH respects `XDG_CONFIG_HOME`. These settings don’t enable saved history.

```toml
[appearance]
theme = "glacial"
prompt = "compact"
menu_background = "opaque"
preview = "auto"
```

Use `BAASH_TAB=bash` at the prompt for Readline’s own completion list. `BAASH_TAB=menu` restores the earlier first-Tab picker. Run `unset BAASH_TAB` to go back to repeat Tab. Other menus keep working.

[Themes](https://baashell.com/docs/themes/) · [Terminal profiles](https://baashell.com/docs/profiles/) · [TOML reference](https://baashell.com/docs/options/) · [Tab behavior](https://baashell.com/docs/keyboard-shortcuts/#tab-completion)

## How it works

BAASH keeps GNU Bash’s parser and execution engine. The bundled Readline editor works with a local Rust library to provide suggestions and menus. Project discovery reads files such as `package.json` without running their contents. There’s no background service or telemetry.

BAASH keeps extra history details in memory by default. If you [enable saved history](https://baashell.com/docs/history/#save-across-sessions), the database stores eligible commands in plain text. Bash’s own history settings still apply.

The current development build still prints `1.0.0-rc.2` in the shell banner. Run `baash --script version` to check for Script support.

## Explore the project

- [Shell reference](docs/GUIDE.md) covers editing, project commands, themes and history.
- [Script examples](examples/script/) include a working inventory report.
- [Core API](docs/CORE.md) and [extensions](docs/EXTENSIONS.md) explain how to build integrations.
- [Contributing](CONTRIBUTING.md) explains how to report a problem and run the tests. See [platform test results](docs/RELEASE.md) for known limits.

## Name and license

Say **Bah-shell** and type `baash`. The name stands for Bourne Again Again SHell.

BAASH is a fork of [GNU Bash](https://git.savannah.gnu.org/cgit/bash.git/) 5.3.20 at [`9c465866`](https://github.com/1801-DevTeam/baash/commit/9c465866b7d849378369ef700cbe2965aa9691e3). The original [GNU Bash README](README), manuals, notices and tests are included. BAASH is distributed under [GPL-3.0-or-later](COPYING).
