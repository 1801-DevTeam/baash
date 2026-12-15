%% |docs|BAASH Docs
BAASH is a version of GNU Bash. It runs the commands you type in a terminal and adds shortcuts for finding project tasks, recalling commands and checking what failed.

## Get started

Build BAASH on your computer, then open it in your usual terminal. Your default shell stays the same. If you already have BAASH open, start with the [first five minutes](#tour).

<div class="choices"><a href="#windows">@i:windows@Windows</a><a href="#macos">@i:macos@macOS</a><a href="#linux">@i:linux@Linux &amp; WSL</a><a href="#build">@i:code@Build from source</a></div>

## Try a pipeline

The `|` symbol sends the output of one command to the next. Together, the commands form a pipeline. Run this harmless example in BAASH.

```sh
false | true
```

You’ll see a new prompt with no output. Hold **Ctrl**, tap **X**, release both keys, then tap **i**. We write that as **Ctrl-X i**.

The first command failed on purpose (status `1`). The second succeeded (status `0`). Bash usually reports only the last status. BAASH shows both, so you can see where a problem started.

## Explore the docs

<div class="topics">
<a href="#projects">@i:folder@<strong>Project commands</strong><span>Find tests for the files you changed.</span><kbd>Ctrl-X p</kbd></a>
<a href="#history">@i:history@<strong>History and privacy</strong><span>Find a command by folder or by how it finished.</span><kbd>Ctrl-R</kbd></a>
<a href="#pipelines">@i:pipe@<strong>Pipelines</strong><span>Check the result of each command in a chain.</span><kbd>Ctrl-X i</kbd></a>
<a href="#keys">@i:keyboard@<strong>Keyboard shortcuts</strong><span>Search by key or action.</span><kbd>Ctrl-X ?</kbd></a>
</div>

To change the prompt, see [Themes](#themes). To write a program that reads and filters data, try [BAASH Script](#script).

## Help at the prompt

Run `baash --keys` for a shortcut list. If a command or shortcut doesn’t work, see [Troubleshooting](#help). Type `exit` and press Enter to leave BAASH.
%% |tour|First five minutes
[Build and start BAASH](#install) first. Use a normal session for this walkthrough. A private session skips the history you’ll use here.

## Check where you are

The prompt is where you type a command. Type this line, then press Enter.

```sh
echo "$BASH_VERSION"
```

A BAASH build from this guide prints a Bash version beginning with `5.3.20`. Press **Ctrl-X ?** to check that the BAASH shortcuts are available. Hold Ctrl and tap X, release both keys, then type the question mark. Press **Ctrl-G** to close the menu.

## Accept a suggestion

```sh
echo hello from BAASH
```

You should see `hello from BAASH`. Now type just `echo he`. Leave the cursor at the end. When the rest appears in dim text, press the **Right arrow** to accept it, then **Enter** to run it. **Alt-F** accepts one word. If you press Enter without accepting a suggestion, only the text you typed runs.

## Find a command

Press **Ctrl-R**, then type `hello`. **Ctrl-T** changes where BAASH looks, for example from this session to the current folder. **Ctrl-G** cancels the search and brings back your unfinished line. Learn [which commands are saved](#history).

## Find the failure

```sh
false | true
```

Nothing prints. Before you run anything else, press **Ctrl-X i**. Look for `1` and `0`. The first command deliberately fails. The second succeeds. The [pipeline guide](#pipelines) explains why that distinction matters.

## Try a project

If you followed the build guide, open the source folder and list the commands BAASH found there.

```sh
cd "$HOME/baash" && baash --project
```

Press **Ctrl-X p** to browse the same project in a menu. Enter puts a choice on the command line for you to review. Press **Ctrl-C** to clear the line. Type `exit` and press Enter to return to your original shell.
%% Install|install|Get started|Overview
BAASH is a shell, the program that reads and runs commands in your terminal window. You can try it alongside Bash, Zsh or PowerShell. No change to your default shell is required.

## Choose a platform

BAASH is in development. For now, you build it from [the source code on GitHub](https://github.com/Fibonoir/baash). Each guide takes you from the tools you need to your first command.

<div class="platform">
<a href="#windows">@i:windows@<strong>Windows</strong><span>Start with Ubuntu inside Windows, or see the native build notes.</span></a>
<a href="#macos">@i:macos@<strong>macOS</strong><span>Build for your Mac with Apple’s command line tools and Rust.</span></a>
<a href="#linux">@i:linux@<strong>Linux &amp; WSL</strong><span>Follow the Ubuntu guide in a terminal.</span></a>
<a href="#build">@i:code@<strong>Build from source</strong><span>Use an existing checkout, update a build or diagnose an error.</span></a>
</div>

## How to follow a guide

A terminal is an app where you type commands. Paste one block at a time and press Enter. Wait for the prompt to return before continuing. If you see an error, stop at that step and check [Troubleshooting](#help).

In the examples, `~` and `$HOME` mean your home folder. A command starting with `./` runs a program in the current folder. The guides keep two folders side by side, `~/baash` for the source and `~/baash-build` for the program you’ll run.

## Start a session

After the build succeeds, open a terminal and run these two lines. The first tells your shell where to find the program.

```sh
export PATH="$HOME/baash-build:$PATH"
baash
```

You’ll get another prompt in the same window. A normal session can read your Bash settings and save Bash history. To skip both for a session, add `--private` after `baash` on the second line. See [history and privacy](#history).

## Check the build

```sh
baash --version
baash --script version
```

The shell banner currently says `1.0.0-rc.2`. The second command should print `BAASH Script edition 1 (experimental)`. An older build can have the same banner without Script.

If `baash` is missing, see [how to run it by name](#build/run-baash-by-name). Continue to the [first five minutes](#tour), or use `exit` to leave.
%% Install|windows|Windows
On Windows, the simplest way to build BAASH is in Ubuntu using Windows Subsystem for Linux (WSL). This gives you a Linux terminal alongside PowerShell.

## Check for Ubuntu

Open PowerShell from the Start menu and run this command.

```powershell
wsl --list --verbose
```

If the list includes Ubuntu, open **Ubuntu** from Start. Otherwise, follow [Microsoft’s WSL setup guide](https://learn.microsoft.com/en-us/windows/wsl/install) to install Ubuntu. The first time it opens, choose a Linux username and password. When you type the password, the terminal shows no characters.

## Build in Ubuntu

Run the [Linux and WSL steps](#linux) inside Ubuntu. Keep the two build folders in your Linux home directory. A path like `C:\Users` belongs to Windows. Inside Ubuntu, the same folder is `/mnt/c/Users`.

## Open BAASH again

After the build, open Ubuntu and run the following.

```sh
export PATH="$HOME/baash-build:$PATH"
baash
```

If your distribution is named `Ubuntu`, you can also start the same program directly from PowerShell.

```powershell
wsl -d Ubuntu -- sh -c 'exec "$HOME/baash-build/baash"'
```

Type `exit` to leave BAASH. This returns you to whichever shell you started it from.

## Native Windows builds

The repository also includes an experimental Windows x64 build that uses MSYS2, a collection of Unix tools for Windows. It takes more setup and has no public installer yet. For that route, read the [native build instructions](https://github.com/Fibonoir/baash/blob/main/CONTRIBUTING.md#building-on-windows-x64) and [Windows runtime notes](https://github.com/Fibonoir/baash/blob/main/docs/WINDOWS.md).
%% Install|macos|macOS
Open Terminal from Applications, then Utilities. These steps build a copy for the Mac you’re using. BAASH has been tested on Apple Silicon and Intel Macs running macOS 15.

## Get the tools

Run this to check for Apple’s command line tools.

```sh
xcode-select -p
```

If you see a folder path, continue. If you see an error, run `xcode-select --install` and finish the installer. Next, follow the [Rust installation guide](https://rust-lang.org/tools/install/). Open a fresh Terminal window and check all three tools.

```sh
git --version
rustc --version
cargo --version
```

Each should print a version. Git downloads the source code. Rust and Cargo build the part that powers the interactive features.

## Download and build

Use a home folder path without spaces. If you already have a folder called `baash` or `baash-build` there, see [building again](#build/update-a-build) first.

```sh
cd "$HOME" &&
git clone https://github.com/Fibonoir/baash.git &&
cd baash &&
sh macos/build.sh "$HOME/baash-build"
```

The first build downloads libraries and may take a few minutes. The script prints information about your new executable, including its version and settings.

## Start BAASH

```sh
export PATH="$HOME/baash-build:$PATH"
baash
```

This adds the build folder to the places Terminal looks for commands in this window. Your Zsh settings stay unchanged. Try the [first five minutes](#tour), then type `exit`. In a new window, repeat the two lines above or [set up a personal copy](#build/run-baash-by-name).
%% Install|linux|Linux and WSL|Linux & WSL
These steps use Ubuntu, either on its own or inside Windows. Open Terminal on Ubuntu. If you’re in PowerShell, [open Ubuntu first](#windows). For another Linux distribution, use the equivalent packages from your package manager.

## Install the tools

Git downloads the source code. The compiler and Make turn it into a program. BAASH uses the ncurses library to draw menus in your terminal.

```sh
sudo apt update &&
sudo apt install git build-essential libncurses-dev pkg-config
```

Ubuntu may ask for your password and confirmation to install packages. Your password won’t appear as you type.

Install the current stable Rust toolchain from [rust-lang.org](https://rust-lang.org/tools/install/). Open a new terminal afterward. Check that the Rust compiler and its package manager, Cargo, are available.

```sh
rustc --version
cargo --version
```

Both commands should print a version. We tested the Linux build with Rust 1.93.1.

## Download the source

```sh
cd "$HOME" &&
git clone https://github.com/Fibonoir/baash.git
```

Git creates a folder called `baash`. If that folder or `baash-build` already exists, see [updating an existing build](#build/update-a-build). Keep your source files and compiled files separate.

## Build BAASH

```sh
mkdir "$HOME/baash-build" &&
cd "$HOME/baash-build" &&
../baash/configure --prefix="$HOME/.local" --without-bash-malloc &&
make -j4 baash &&
./baash --version
```

The first build needs an internet connection to download libraries. You’ll see a lot of output. When it finishes, look for a line starting with `BAASH`. If the build stops, see [build errors](#build/linux).

## Start BAASH

```sh
export PATH="$HOME/baash-build:$PATH"
baash
```

The first line tells this terminal where to find the program. The second opens a BAASH prompt in the same window. Try the [first five minutes](#tour). Type `exit` when you’re done.

In a new window, repeat the two lines above or [set up a personal copy](#build/run-baash-by-name).
%% Install|build|Build from source
For a first build, follow the steps for [Linux or WSL](#linux), [macOS](#macos) or [Windows](#windows). This page explains the directory layout, common errors and how to rebuild.

## Linux

Start with the source in `~/baash`. Run `configure` from an empty folder beside the source. It checks which libraries are available. Keep the bundled Readline editor, which handles keystrokes.

```sh
mkdir "$HOME/baash-build" &&
cd "$HOME/baash-build" &&
../baash/configure --prefix="$HOME/.local" --without-bash-malloc &&
make -j4 baash
```

If `configure` is missing, run `ls "$HOME/baash/configure"` and check where you cloned the repository. If Cargo can’t find a compiler, check `rustc --version` in a new terminal. If menus are missing, install the ncurses development headers and configure again in a fresh build directory.

## macOS

From the source folder, use the included script. It builds for your Mac’s processor. If it fails, look at the last lines of `configure.log` or `build.log` in the build folder.

```sh
cd "$HOME/baash" &&
sh macos/build.sh "$HOME/baash-build"
```

## Run BAASH by name

Your shell searches a list of folders called `PATH` whenever you type a command. To use the build in one terminal window, run this first.

```sh
export PATH="$HOME/baash-build:$PATH"
command -v baash
```

The output should end in `/baash-build/baash`. Type `baash` to start. For a personal copy, the following skips installation if the destination already exists.

```sh
mkdir -p "$HOME/.local/bin" &&
test ! -e "$HOME/.local/bin/baash" &&
test ! -L "$HOME/.local/bin/baash" &&
install -m 755 "$HOME/baash-build/baash" "$HOME/.local/bin/baash"
```

Run `"$HOME/.local/bin/baash" --version` to check it. If `~/.local/bin` is already on your PATH, you can now run `baash` in a new window. To undo this installation, remove only the copy you placed in that folder.

## Update a build

Close BAASH and return to your usual shell. If `~/baash` is your unmodified BAASH checkout, update it with Git. A checkout is the local copy Git downloaded.

```sh
cd "$HOME/baash" &&
git status --short &&
git remote get-url origin
```

Check that the first command after `cd` printed no changes and the address points to `Fibonoir/baash`. Then run `git pull --ff-only`. If Git reports a conflict or local changes, keep your work and use a separate checkout.

Keep your current build until you’ve tested the new one. Use the same build instructions with a fresh folder such as `baash-build-new` in place of `baash-build`. Change the path in the launch command too.
%% Configuration|config|Configuration|Overview
A setting changes how BAASH behaves. Try it in a second shell first. To keep it, save it in `config.toml`, a plain text file that pairs each setting with a value.

## Find your config

Start in a terminal where `baash --version` works. If it doesn’t, [tell your shell where BAASH is](#build/run-baash-by-name).

```sh
baash --doctor
baash --settings
```

The usual path is `~/.config/baash/config.toml`. If `XDG_CONFIG_HOME` is an absolute path, look under its `baash` directory. The first command shows paths and configuration problems. The second reports effective settings and matched context rules.

## Try a setting

```sh
BAASH_THEME=fern baash --settings
BAASH_THEME=fern baash
```

The first line prints the settings BAASH would use. The second opens a shell using Fern. Type `exit` to leave it.

To save the theme at the default location, create the folder if needed.

```sh
mkdir -p "$HOME/.config/baash"
```

Open `~/.config/baash/config.toml` in a plain text editor. If the file is missing, create it. Paste these lines into the file, save it and start BAASH again. If you already have an `[appearance]` section, edit it in place.

```toml
[appearance]
theme = "fern"
prompt = "auto"
greeting = false
```

> You can create this file yourself. Run `baash --init` only if you want to enable [saved history](#history) in a new config.

## Apply rules by context

A header in square brackets starts a section. Put settings that apply to the whole file before the first header. This example changes inline suggestions on SSH connections and turns them off for sessions labeled production.

```toml
suggest_from = "both"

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

BAASH applies matches in file order at startup. Later rules replace only fields they set. An actions list replaces the entire previous list. **Ctrl-X p** shows the actions for review.

Use `BAASH_TARGET=staging baash` to label a new shell. Other labels are `development` and `production`. Rules can also match `venv` or `container`. Check `baash --context` to see the indicators and their sources. A label alone can’t verify where a command will run.
%% Configuration|options|Option reference
Start with [your configuration file](#config). The first group belongs at the top of `config.toml`. Put appearance options under `[appearance]`. For a name such as `ember`, write `theme = "ember"`. Leave numbers and true or false unquoted. Restart BAASH after saving.

## Editor and history

| Option | Meaning |
|---|---|
| `highlight` | Set to `false` to turn off syntax colors. |
| `suggestions` | Enable or disable inline suggestions. |
| `suggest_from` | Choose `"bash"`, `"baash"`, `"both"` (default) or `"off"`. |
| `menus` | Set to `false` to keep standard completion. |
| `history` | Set to `true` to save eligible commands in plaintext SQLite. Off by default. |
| `retention` | Number of saved rows, from 1 to 1,000,000. Default 50,000. |
| `exclude` | Case-insensitive substrings to omit, for example `["private-task"]`. |

## Appearance

| Option | Accepted values |
|---|---|
| `theme` | ember, fern, cobalt, glacial, mallow, plain |
| `menu_background` | terminal or opaque in Glacial |
| `preview` | auto or off in Glacial |
| `prompt` | auto, compact, blocks, classic |
| `art` | auto, hook, mini, custom, off |
| `greeting` | true or false. Show a summary at startup. |

## Environment variables

Use `BAASH_THEME`, `BAASH_PROMPT`, `BAASH_MENU_BG`, `BAASH_PREVIEW` and `BAASH_ART` for one launch. Set `BAASH_GREETING=1` to see a summary. Private mode skips it.

```sh
BAASH_THEME=glacial BAASH_MENU_BG=opaque BAASH_PREVIEW=off baash
```

Set `BAASH_HIGHLIGHT`, `BAASH_SUGGESTIONS` or `BAASH_MENU` to `0` to disable that editor feature. `BAASH_HISTORY=0` disables structured capture and recall. Bash has its own history rules. `BAASH_PLUGINS=0` starts without plugins.

## More sections

See [context rules](#config/apply-rules-by-context), [project test overrides](#projects/test-overrides), [bookmarks and snippets](#snippets) and [custom completions](#editing/grouped-completions).
%% Configuration|themes|Themes and prompt|Themes
The prompt is the text before your cursor. These examples change it for one session. Type `exit` before trying the next one. Switching between light and dark on the website leaves your terminal unchanged.

## Ember

```sh
BAASH_THEME=ember BAASH_PROMPT=compact baash
```

Ember shows the directory in orange and the Git branch in mint. A failed command adds its exit code. The `auto` prompt recognizes stock Bash and Ubuntu prompts and leaves custom prompts, SSH and chroot sessions alone. Use `classic` to keep your Bash prompt, which Bash stores in `PS1`, while you use the BAASH editor.

## Glacial

```sh
BAASH_THEME=glacial BAASH_MENU_BG=opaque baash
```

Press **Ctrl-X n** to open snippets. At 80 columns or wider, **Ctrl-O** toggles the preview when there’s space. It shows the selection, available context and offline help. It doesn’t run the command or read the file you highlight.

Set `BAASH_MENU_BG=terminal` to inherit your terminal background. The terminal controls opacity and blur. For light backgrounds, try `BAASH_THEME=mallow baash`.

## Ram artwork

```sh
baash --fetch
baash --art
baash --art mini
```

The built-in designs are Hook and Mini. The animated ram on the homepage is separate website artwork. For a custom drawing, save printable ASCII as `art.txt` beside your config, up to 96 columns and 48 lines. Check it with `baash --art custom`. Set `art = "custom"` under `[appearance]` to keep it.

## Plain mode

Use `baash --plain` for ordinary Bash editing with your normal startup files. A nonempty `NO_COLOR` also skips the enhanced prompt.
%% Configuration|keys|Keyboard shortcuts
These shortcuts use the default Bash editing mode, called Emacs. You can try it for this session with `set -o emacs`. For **Ctrl-X p**, press Ctrl and X together, release both, then press p. Custom bindings take priority.

## Suggestions

**Right** or **Ctrl-F** accepts the rest of the suggestion at line end. **Alt-F** accepts one word. **Ctrl-_** undoes an insertion.

## Shortcut reference

<input type="search" class="keyfilter" aria-label="Filter keyboard shortcuts" placeholder="Filter by key or action…" autocomplete="off">

@KEYS@

<div id="nokeys" role="status" hidden>No matches. Try a key like Ctrl-R or an action like “history”.</div>

## Inside a menu

**Ctrl-O** toggles a wide Glacial preview. In history search, **Ctrl-T** changes scope and **Ctrl-Y** refreshes it. To see the key list without opening a menu, run `baash --keys`.
%% Using BAASH|projects|Project commands
Open BAASH in a project folder. Press **Ctrl-X p** to see tasks you can run there. If you followed the [setup guide](#install), try the BAASH repository itself.

```sh
cd "$HOME/baash"
```

Hold Ctrl and tap X, release both, then tap p. Type `status` and look for `git status -sb`. Press Enter to insert it, read the line and press Enter again to run it. Git shows the branch and any changed files.

## Where the list comes from

A marker is a file or folder that tells BAASH which tools a project uses, such as `package.json` for a Node project. BAASH looks for Git, npm, pnpm, Yarn, Bun, Laravel, Composer, Make, Cargo and Docker Compose. It reads these files without running their contents. Each time you open the menu, BAASH refreshes the list. To see your choices outside the editor, run the following.

```sh
baash --project
baash --project-json
```

The JSON response includes the package, repository, branch and a reason for each choice. A command in a parent folder can include a directory change. Review the whole line before you submit it.

## Run a focused test

If you work on a Laravel project, save an edit to a test under `tests/`. Open the picker and type part of its filename. In Git, BAASH checks the working tree for changed tests. Without a readable repository, it can use recent modification times.

BAASH also recognizes standard Cargo integration tests, Maven Java tests and Node tests under `test/` when the script is exactly `node --test` with no pretest or posttest. Custom runners may offer only the full suite.

## Test overrides

Put a command you’ve reviewed in your [user config](#config). Replace the example path with the physical, absolute package path from `pwd -P`.

```toml
[[test_overrides]]
package = "/home/me/projects/shop"
command = "make team-test"
```

The first matching entry replaces automatic test targeting. Full suite choices remain.

## Project timeline

Press **Ctrl-X j** to see up to 100 recent outcomes. A missing test path can appear as `STALE`. With [saved history](#history), `baash --timeline` prints stored results. Without it, the menu uses this session only.

Ranking uses up to 2,048 recent outcomes for the nearest package. With saved history enabled, `baash --reset-ranking` ignores earlier outcomes for this package and keeps the commands.
%% Using BAASH|history|History and privacy
Try `echo hello` and press Enter. Press **Ctrl-R** and type `hello` to find it again. BAASH remembers where you ran a command and whether it succeeded. By default that extra information lasts only for this session. Bash can still save the command text in `~/.bash_history`. For a session without automatic history, use [private mode](#history/private-sessions).

## Search recent commands

Press **Ctrl-R** and type a command fragment, directory, branch or `exit 1`. Use **Ctrl-T** to cycle through session, directory, package, repository and global history. **Ctrl-Y** refreshes results without clearing the filter. The global scope can include Bash history.

For the current directory press **Ctrl-X d**. To see commands that followed your last one, try **Ctrl-X a** at an empty prompt. With a prefix already typed, the same shortcut looks for matching commands.

## Save across sessions

> Saved commands and metadata are plaintext. Exclusions can miss sensitive input. Only enable persistence if you want a separate local record.

If you have no config yet, run `baash --init` and start a fresh session. It won’t overwrite an existing file. If you already have one, put these settings at the top, before any section header.

```toml
history = true
retention = 50000
exclude = ["my-private-command"]
```

The default store is `~/.local/share/baash/history.sqlite3`. Absolute XDG data paths take precedence. Check `baash --doctor` for the actual location. Old Bash history isn’t imported automatically.

## Find and export

Use one quoted argument. All filters must match. Search prints at most 100 results, newest first. Export writes JSON Lines to standard output. Keep the output private.

```sh
baash --find-history 'cmd=grep flag=--color status=failed min_ms=100'
baash --export-history 'since=2026-01-01 before=2026-02-01 status=ok'
```

Dates use UTC midnight. The start is inclusive and the end exclusive. Use `text=` for a substring when a shell expression is too complex for command and flag matching.

## Remove a record

Check the matching row, then replace `KEY` in `baash --remove-history KEY` with its selection key. This removes one SQLite row. Open sessions, previous exports, scrollback and Bash history may keep copies.

Set `history = false` and restart to stop saving. Bash’s `history -c` leaves the SQLite database intact.

## Private sessions

```sh
baash --private
```

This skips normal startup files, loading Bash history, automatic history recording and SQLite. Programs you launch can still keep their own records.
%% Using BAASH|pipelines|Pipelines
A pipeline connects commands with `|`. Each command is a stage. The output of one becomes the input to the next. A pipeline can report success even when an earlier stage failed. Inspect the stages while the result is still current.

## Inspect the last command

```sh
false | true
```

Press **Ctrl-X i** immediately. You’ll see `false` with status 1 and `true` with status 0. Bash normally reports the final stage’s status, so the result is 0. With `pipefail` enabled, this pipeline returns 1.

BAASH shows the duration, final result and up to 64 stage codes. Complex lists can obscure the names. Private and excluded commands retain numeric results only.

## Move between stages

Press the Up arrow to bring a simple pipeline back to the prompt without running it. Press **Ctrl-X ,** or **Ctrl-X .** to move to a neighboring stage. Once you edit the draft, use **Ctrl-X {** or **Ctrl-X }** instead.

## Preview a stream

```sh
printf 'name,size\narchive,42\n' | baash --inspect csv
printf '[{"name":"build.zip"}]\n' | baash --inspect json
```

The text on the left of `|` becomes the preview’s input. The preview reads up to 256 KiB of UTF-8. It displays up to 50 records including the CSV header. JSON arrays display one element per row.

## Measure bytes in transit

```sh
printf 'ready\n' | baash --measure intake | baash --inspect log
```

The measuring stage forwards the bytes and writes the count and elapsed time to standard error. This includes time waiting on both ends. The extra stage gets its own entry in `PIPESTATUS`.
%% Using BAASH|editing|Editing commands
Try these shortcuts at the BAASH prompt before you press Enter. An argument is one value you pass to a command. In `echo hello`, the command is `echo` and the argument is `hello`.

## Park a draft

Press **Ctrl-X [** while editing. Run a lookup such as `pwd`, then press **Ctrl-X ]** at an empty prompt. Your text and cursor return. The stack holds 16 drafts in memory for the current shell. Each draft can be up to 64 KiB.

## Edit an argument

Type `echo first 'two words'` and leave the cursor at the end. Use **Ctrl-X <** to move the quoted argument left. Move it back with **Ctrl-X >**. Press **Ctrl-X q** to cycle quoting on a simple literal. **Ctrl-_** undoes an edit.

Complex expressions can make the boundaries unclear. Check them by hand. Duplicating a command substitution can run it twice when you submit the result.

## Check a flag

Type `git diff --stgaed`. Press **Ctrl-X w** to review the spelling and Enter to insert the proposed correction. Submit it separately. For offline help with a recognized flag, place the cursor on it and press **Ctrl-X h**.

## Grouped completions

Type `git ` and press **Ctrl-X l**. BAASH groups subcommands, flags, values and local paths. Tab still uses your Bash completion providers. To replace the grouped choices for a prefix, add an entry to your config and restart.

```toml
[completions]
git = [{group="subcommand", text="help", help="Local Git help"}]
```

## Edit in Vim

On Linux with procfs and `/usr/bin/vim`, or in the native Mac build, press **Ctrl-X o**. Use **F2** to return the edited text for review or **F3** to cancel. The named commands are `:BaashAccept` and `:BaashCancel`. Private and restricted sessions skip this editor.
%% Using BAASH|snippets|Snippets and bookmarks
A snippet inserts text at the prompt. A bookmark takes you to a folder. Save either in [your configuration file](#config). Open a new BAASH session after saving.

## Add a snippet

```toml
[[snippets]]
label = "List recently changed files"
command = "find . -type f -mtime -1 -print"
```

Press **Ctrl-X n**, type `recent` and press Enter to insert the line. You can edit the time range before you run it.

## Review a repeated command

With [saved history](#history) enabled, run `baash --review-snippets` inside a package. After three successful matches, BAASH can suggest a template for a known Git, npm or Cargo command. You choose whether to give it an abbreviation.

```toml
[patterns]
npm_test = "nt"
git_status = "dismiss"
```

In a new shell in a Node project, type `nt` and press **Ctrl-X n**. Check the directory before you submit the choice. Removing a setting makes that pattern eligible again.

## Bookmark a directory

Replace these paths with directories on your machine.

```toml
[bookmarks]
api = "/srv/shop/api"
"weekly reports" = "/srv/weekly reports"
```

Press **Ctrl-X k** to search bookmarks and recent locations. Enter inserts a quoted directory change. **Ctrl-X -** goes back and **Ctrl-X +** goes forward through up to 64 distinct locations in this shell. Private sessions skip directory tracking.
%% BAASH Script|script|BAASH Script|Overview
BAASH Script is an experimental language for working with data in files ending in .baax. It can check that each row has the fields you expect before you filter or sort it. You only enter this mode with `baash --script`. Your everyday commands still use Bash.

## Check the runtime

```sh
baash --script version
```

The development build reports experimental edition 1 and standard library 0.1.0. The earlier RC2 binary doesn’t include Script, even though the shell version banner looks the same.

## Try an expression

```sh
baash --script prompt
```

At `script>`, type `print(6 * 7)`. You’ll get `42`. Use `:begin` and `:end` around a multiline program. Each submission has fresh bindings. Press Up to recall an earlier entry or type `:quit` to return to Bash.

## Run a file

Open a plain text editor and save the following two lines as `hello.baax` in your current folder. Run `pwd` in your terminal if you need to see the folder’s full name.

```baax
let name = "world"
print("Hello {name}")
```

The first command checks for errors. The second runs the program.

```sh
baash --script check hello.baax
baash --script run hello.baax
```

Expect `Hello world`. The extension alone doesn’t select a language. Running `baash hello.baax` would ask Bash to parse the file.

## Work with data

Try the [inventory report](#report) to read a JSON file, keep rows larger than a threshold and test the boundary case. The [command reference](#script-cli) covers formatting and diagnostics.
%% BAASH Script|report|A typed inventory report|Inventory report
The bundled example lists files larger than 100 MB. One filename contains a space. One file is exactly 100 MB and should stay out of the report.

## Read the data

The example files are in the [source repository](https://github.com/Fibonoir/baash/tree/main/examples/script). If you followed the setup guide, change to their folder and print the input file.

```sh
cd "$HOME/baash/examples/script" && cat inventory.json
```

You should see three records. Each has a name and a size in bytes.

```json
[
  {"name":"nightly backup.tar","size":240000000},
  {"name":"exact.tar","size":100000000},
  {"name":"build.zip","size":120000000}
]
```

## Filter and sort

Here’s the complete `inventory.baax` file.

```baax
type Entry = { name: String, size: Size }

stream(json.decode(read_text("inventory.json"), as: List[Entry]))
    | where(.size > 100MB)
    | sort_by(.size)
    | json.write()
```

The decoder checks each record against `Entry`. The pipeline keeps rows strictly above the size limit and sorts them smallest first. File data paths use your working directory. Imports resolve next to the file that imports them.

```sh
baash --script check inventory.baax
baash --script run inventory.baax
```

Checking validates the source without reading the inventory. Running prints two records.

```json
[{"name":"build.zip","size":120000000},{"name":"nightly backup.tar","size":240000000}]
```

## Test the boundary

The accompanying `report.baax` moves the rule into a function. Its test checks that the exact threshold stays out and the filename with a space survives. Run the test and inspect the generated CLI.

```sh
baash --script test report.baax
baash --script run report.baax --help
baash --script run report.baax --inventory inventory.json --min 100MB --as-json
```

Try `--min 120MB`. Only `nightly backup.tar` should remain.
%% BAASH Script|script-cli|Script command reference|Command reference
Use `baash --script` before the action. These examples use `report.baax` from the [inventory guide](#report). Start in the folder containing that file.

```sh
cd "$HOME/baash/examples/script"
```

## Check and format

```sh
baash --script check report.baax
baash --script fmt report.baax --check
baash --script test report.baax
```

The format check leaves the source alone. Tests execute Script code. Use trusted files. Pass `-` as the source to read a program from standard input.

## Help and diagnostics

```sh
baash --script complete report.baax
baash --script run report.baax --help
baash --script explain B2104
baash --script --json check report.baax
```

A typed `main` defines the command line. Its preceding `///` comment supplies help. Completion lists flags without evaluating the body. Put `--json` immediately after `--script` for structured errors on standard error.

## Language basics

Use `let` for a value that won’t change and `var` for a mutable binding. Give function arguments a type and declare functions before you use them. A closure can capture an earlier immutable value. The current subset rejects shadowing and recursive definitions.

```baax
fn twice(x: Int) -> Int {
    return x * 2
}

test "double" {
    assert_eq(twice(21), 42)
}
```

Relative imports can bring in exported types, functions and literal constants. A source file may be up to 1 MiB, with up to 4 MiB across imports and 24 levels of nesting.

## Pin an edition

Add these comments before the first statement to require an exact language and library pair.

```baax
# edition 1
# stdlib 0.1.0
```

Each imported file checks its own directives. If a pair is unsupported, loading stops before the program runs. Check and test your entry point before changing a pin.
%% Extensions|plugins|Local plugins|Plugins
A plugin is a plain text file that adds choices to your prompt using the same TOML format as [your configuration](#config). You decide when to run an inserted command.

## Add a project command

Create the folder with `mkdir -p "$HOME/.config/baash/plugins"`. Save the example as `cargo.toml` in that folder. If you moved your config, put `plugins` beside `config.toml` instead. Start a new session and check `baash --plugins`.

```toml
api = 1

[[commands]]
marker = "Cargo.toml"
label = "Run the test suite"
command = "cargo test"

[[snippets]]
on = "command.failure"
label = "Find a command"
command = "type -a '{}'"
```

Press **Ctrl-X p** inside a Cargo project. The marker search checks up to 16 directories and stops at the Git root. After a failed command, press **Ctrl-X n**. The snippet puts the cursor in place of `{}`.

## Events and widgets

Run `baash --events-json` for the event catalog. **Ctrl-X v** shows the last 64 session events without command text. A widget can supply highlighting, completion, help, a suggestion or a prompt label. Use **Ctrl-X ;** to review local completions.

## Review an update

From the BAASH source folder, inspect the sample and read the proposed commands. The inspection step leaves your settings alone.

```sh
cd "$HOME/baash" && baash --plugin inspect docs/project-tools.toml
```

To install it, replace `PIN` with the full SHA-256 printed by the inspection. This long string identifies the exact file you reviewed.

```sh
baash --plugin install tools docs/project-tools.toml PIN
```

Use `baash --plugin review tools revised.toml` to compare an update. A pin identifies the reviewed bytes. It can’t establish who wrote them.

## Disable plugins

**Ctrl-X x** disables plugins for this session. Start with `BAASH_PLUGINS=0 baash` to diagnose startup issues. To disable one manual file across launches, give it a suffix other than `.toml`.
%% Extensions|runbooks|Runbooks
A runbook describes a sequence of commands and their working directories. Preview the actual arguments before deciding whether to run it.

## Review the plan

This example uses the [inventory files](#report) in the source folder. The plan lists what would run. You can stop here after reading it.

```sh
cd "$HOME/baash" &&
baash --runbook plan examples/script/report.toml inventory=inventory.json
```

Read both steps. The first checks `report.baax`. The second runs the report with a relative path to the inventory. The plan includes required environment names and shows which ones are missing. Keep private values out of the arguments.

## Run the reviewed steps

Replace `PIN` with the full SHA-256 from the plan. Use the same input values.

```sh
baash --runbook run examples/script/report.toml PIN inventory=inventory.json
```

The digest covers the runbook, typed inputs, resolved directories and argument lists. Check which executables your PATH selects. The digest doesn’t cover their contents.

## After a failure

The run stops at the first failed step. To request an interactive retry, add `--ask-retry` immediately after the pin. Check for partial changes before typing `retry`. Press Enter to stop. Retrying a step won’t undo earlier work.
%% Extensions|adapters|Other shells
An adapter lets you browse project commands from a different shell. Use only the block for your own shell. The examples assume the [Linux build](#linux) and source folders are in your home directory. Check that the shortcut is free first. The change lasts until you close this session.

## Bash

For stock Bash 4.4 or newer, load the adapter and bind **Ctrl-X p**.

```bash
export BAASH_BIN="$HOME/baash-build/baash"
source "$HOME/baash"/interactive/project.bash
bind -x '"\C-xp":baash_project'
```

## Zsh

```zsh
export BAASH_BIN="$HOME/baash-build/baash"
source "$HOME/baash"/interactive/project.zsh
bindkey '^Xp' baash_project
```

## Fish

```fish
set -gx BAASH_BIN "$HOME/baash-build/baash"
source "$HOME/baash"/interactive/project.fish
bind \cxp baash_project
```

## PowerShell on Linux

This adapter uses PowerShell 7 and PSReadLine on Linux. For Windows itself, see the [Windows build](#windows).

```powershell
$env:BAASH_BIN = "$HOME/baash-build/baash"
. "$HOME/baash/interactive/project.ps1"
Set-PSReadLineKeyHandler -Chord 'Ctrl+x,p' -ScriptBlock { Invoke-BaashProject }
```

## Use the picker

Change into a project and use the binding. Pick a number and press Enter to insert a command. An empty answer cancels. Review the line before running it. The adapters don’t record structured history or replace your prompt. Set `BAASH_WIDGET_PRIVATE=1` to skip saved ranking.
%% Extensions|core|Core API
If you’re building an editor or another shell, BAASH Core can list project commands or find choices that start with the letters a user has typed. API 1 is available through the command line and the Rust interface `baash_engine::api`.

## Send one request

```sh
baash --capabilities
printf '%s\n' '{"api":1,"private":true,"cwd":"/tmp","prefix":"on","candidates":["one item","two"]}' | baash --core
```

Here `printf` sends one JSON request to BAASH. The prefix `on` selects `one item` and skips `two`. In your own program, send one UTF-8 JSON object and close standard input. Supply a physical absolute working directory, the API number and a Boolean private flag. Prefix matching is literal and case-sensitive.

A caller can supply up to 2,048 recent outcomes for ranking. Private requests ignore them. The lookup doesn’t read BAASH config or its history database.

## Handle the response

Check the API number and ignore extra reply fields. Invalid input or an unsupported version returns status 2. An unavailable lookup returns 1. Both leave standard output empty. Discard delayed results if the directory, buffer or revision changed.

## Integrate a widget

Use `baash --widget SHELL` with `bash`, `zsh`, `fish` or `powershell`. The NUL-separated response starts with `baash-widget-1-SHELL`, followed by pairs of commands and reasons, then `end`. Treat missing fields or a wrong shell as cancellation. Require a separate action to submit the inserted line.
%% Help|help|Troubleshooting
Start in the same terminal where you saw the problem. These checks show where the program is, which version you’re running and which settings it loaded.

```sh
type -a baash
baash --version
baash --doctor
baash --settings
```

## Command not found

If you followed [Get started](#install), check the program directly.

```sh
"$HOME/baash-build/baash" --version
```

If that works, [add the build folder to PATH](#build/run-baash-by-name). If the file is missing, check the last few lines from your build. A failed build can leave a folder without an executable.

## The prompt prints internal commands

`baash -v` enables Bash verbose input. Use `set +v` to turn it off or `exit` to leave the nested shell. Use `--version` for a version check.

## Tab or Ctrl-X does nothing

Start a normal interactive session. Check for `NO_COLOR`, `TERM=dumb`, POSIX mode, custom bindings and `BAASH_MENU=0`. Vi mode keeps its movement and completion keys. Try a terminal at least 32 columns wide and five rows high. A unique Tab match inserts directly.

If you compiled BAASH yourself, check [the terminal library](#build/linux). On macOS with missing terminfo, try `TERM=xterm-256color ~/.local/bin/baash` for one launch.

## Glacial has no preview

Widen the terminal to at least 80 columns. Press **Ctrl-O** inside a menu. Long entries may still need the full width. On Windows the console can defer a resize until you press a key. Press Tab, then check which row is selected. **Ctrl-G** cancels and **Ctrl-L** redraws the display.

## Commands disappear after exit

The default structured history lives in memory. Private sessions also skip Bash history. To keep metadata across sessions, review [saved history](#history/save-across-sessions).

## Script is missing

Run `"$HOME/baash-build/baash" --script version`. If this works but `baash --script version` fails, your shell is finding another copy first. Check `type -a baash` and [update your path](#build/run-baash-by-name).

## Report a problem

[Open an issue on GitHub](https://github.com/Fibonoir/baash/issues). Include your operating system, terminal, version and a small example with made-up data. Remove private paths, command history and personal details before posting.
%% Help|about|About BAASH
BAASH stands for Bourne Again Again SHell. Say “Bah-shell” and type `baash`.

## How it fits together

Your terminal draws the window. Your shell reads and runs the commands inside it. BAASH builds on GNU Bash 5.3.20. It keeps Bash syntax and adds interactive features through the Readline editor and a local Rust library. It has no background service or telemetry.

[BAASH Script](#script) is a separate experimental language. You can use BAASH without learning it.

## Builds and source

This guide follows the [main branch on GitHub](https://github.com/Fibonoir/baash). For build instructions, see [Get started](#install). Read the [test notes](https://github.com/Fibonoir/baash/blob/main/docs/RELEASE.md) for what has been tested on each platform.

## License

BAASH uses [GPL-3.0-or-later](https://github.com/Fibonoir/baash/blob/main/COPYING). This site embeds Manrope, Space Grotesk and JetBrains Mono under the SIL Open Font License 1.1.
