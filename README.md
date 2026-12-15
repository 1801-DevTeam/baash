# BAASH

BAASH is a version of GNU Bash that helps you find the right command for a project and see what happened when it ran. You can keep using your existing Bash scripts and try BAASH in a terminal without changing your default shell.

[Get started](https://baashell.com/#install) · [First five minutes](https://baashell.com/#tour) · [Keyboard shortcuts](https://baashell.com/#keys) · [Documentation](https://baashell.com/#docs)

## What can I do with it?

| When you want to… | Press | What happens |
| --- | --- | --- |
| Find a test for a file you changed | **Ctrl-X p** | Browse commands BAASH found in your project. Enter puts your choice on the command line for review. |
| Find a command you ran yesterday | **Ctrl-R** | Search history by text, folder or result. [Saved history](https://baashell.com/#history) adds details across sessions. |
| See which command in a pipeline failed | **Ctrl-X i** | Inspect the last command and the result of each stage. |
| Look something up mid-command | **Ctrl-X [** | Set your draft aside. Press **Ctrl-X ]** at an empty prompt to bring it back. |

For **Ctrl-X p**, hold Ctrl and tap X, release both keys, then tap p. These shortcuts use the default Bash editing mode.

## Install or build

BAASH is in development. Build it from source to try the current version. There are no official binary releases yet.

- **[Linux and WSL](https://baashell.com/#linux)** covers the Ubuntu packages and the first build.
- **[macOS](https://baashell.com/#macos)** uses Apple’s command line tools and Rust.
- **[Windows](https://baashell.com/#windows)** starts with Ubuntu in WSL. There’s also an [experimental native x64 build](CONTRIBUTING.md#building-on-windows-x64).

### Linux quick start

You’ll need Git, GCC, GNU Make, ncurses development headers and a current stable [Rust toolchain](https://rust-lang.org/tools/install/) with Cargo. Start in a directory that doesn’t already contain `baash` or `baash-build`. The first build downloads dependencies.

```sh
git clone https://github.com/Fibonoir/baash.git &&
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

## How it works

BAASH keeps GNU Bash’s parser and execution engine. The bundled Readline editor works with a local Rust library to provide suggestions and menus. Project discovery reads files such as `package.json` without running their contents. There’s no background service or telemetry.

BAASH keeps extra history details in memory by default. If you [enable saved history](https://baashell.com/#history/save-across-sessions), the database stores eligible commands in plain text. Bash’s own history settings still apply.

[BAASH Script](https://baashell.com/#script) is an experimental language for processing structured data. It runs only when you explicitly select `baash --script`. The current development build still prints `1.0.0-rc.2` in the shell banner. Run `baash --script version` to check for Script support.

## Explore the project

- [Shell reference](docs/GUIDE.md) covers editing, project commands, themes and history.
- [Script examples](examples/script/) include a working inventory report.
- [Core API](docs/CORE.md) and [extensions](docs/EXTENSIONS.md) explain how to build integrations.
- [Contributing](CONTRIBUTING.md) explains how to report a problem and run the tests. See [platform test results](docs/RELEASE.md) for known limits.

## Name and license

Say **Bah-shell** and type `baash`. The name stands for Bourne Again Again SHell.

BAASH is a fork of [GNU Bash](https://git.savannah.gnu.org/cgit/bash.git/) 5.3.20 at [`9c465866`](https://github.com/Fibonoir/baash/commit/9c465866b7d849378369ef700cbe2965aa9691e3). The original [GNU Bash README](README), manuals, notices and tests are included. BAASH is distributed under [GPL-3.0-or-later](COPYING).
