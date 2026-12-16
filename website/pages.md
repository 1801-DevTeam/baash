%% |docs|BAASH Docs
BAASH is a fork of GNU Bash. Keep using Bash commands and your existing scripts. BAASH can find a test you just edited, bring back a command from this project or show which stage of a pipeline failed.

The same executable includes **[BAASH Script](#script)**, an experimental programming language. Use it to read typed records, build a command with its own flags and test the result. You choose when to switch languages.

## Get started

[Download BAASH](#install) for your computer and open it in your usual terminal. Your default shell stays the same. If you already have BAASH open, start with the [first five minutes](#tour).

<div class="choices"><a href="#windows">@i:windows@Windows</a><a href="#macos">@i:macos@macOS</a><a href="#linux">@i:linux@Linux &amp; WSL</a><a href="#build">@i:code@Build from source</a></div>

## Try both modes

Run the following in a terminal where `baash` is on your [PATH](#install/run-baash-by-name).

```sh
baash -c 'echo "Bash $BASH_VERSION"'
echo 'print(6 * 7)' | baash --script run -
```

The first line prints the Bash version. The second sends a one-line program to BAASH Script, which prints `42`. You can also try a [report with a built-in test](#report) or open the [Script prompt](#script/try-an-expression).

## Try a pipeline

The `|` symbol sends the output of one command to the next. Together, the commands form a pipeline. Start an interactive session with `baash` and run this example.

```sh
false | true
```

You’ll see a new prompt with no output. Hold **Ctrl**, tap **X**, release both keys, then tap **i**. We write that as **Ctrl-X i**.

The first command failed on purpose (status `1`). The second succeeded (status `0`). With `pipefail` off, the pipeline returns the last status. BAASH names the stages and shows each status side by side with the command that produced it.

## Explore the docs

<div class="topics">
<a href="#projects">@i:folder@<strong>Project commands</strong><span>Find tests for the files you changed.</span><kbd>Ctrl-X p</kbd></a>
<a href="#history">@i:history@<strong>History and privacy</strong><span>Find a command by folder or by how it finished.</span><kbd>Ctrl-R</kbd></a>
<a href="#pipelines">@i:pipe@<strong>Pipelines</strong><span>Check the result of each command in a chain.</span><kbd>Ctrl-X i</kbd></a>
<a href="#keys">@i:keyboard@<strong>Keyboard shortcuts</strong><span>Search by key or action.</span><kbd>Ctrl-X ?</kbd></a>
</div>

Choose a [shell theme](#themes), set up a [terminal profile](#profiles) or browse [all configuration options](#options).

[Compare BAASH with Bash, Zsh and Fish](#compare), [try BAASH alongside Bash](#migrate) or [practice path completion](#completion).

## Help at the prompt

Run `baash --keys` for a shortcut list. If a command or shortcut doesn’t work, see [Troubleshooting](#help). Type `exit` and press Enter to leave BAASH.
%% |tour|First five minutes
[Download and start BAASH](#install) first. Use a normal session for this walkthrough. A private session skips the history you’ll use here.

## Check where you are

The prompt is where you type a command. Type this line, then press Enter.

```sh
echo "$BASH_VERSION"
```

The Bash version begins with `5.3.20`. Press **Ctrl-X ?** to check that the BAASH shortcuts are available. Hold Ctrl and tap X, release both keys, then type the question mark. Press **Ctrl-G** to close the menu.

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

Open a Git repository or a project with a `package.json` or `Makefile`. In that folder, list the tasks BAASH found.

```sh
baash --project
```

Press **Ctrl-X p** to browse the same project in a menu. Enter puts a choice on the command line for you to review. Press **Ctrl-C** to clear the line.

## Try BAASH Script

Paste this into BAASH. Bash sends a one-line program to the Script interpreter.

```sh
echo 'print(6 * 7)' | baash --script run -
```

Look for `42`. Next, [test a report on JSON](#report) or type `exit` to return to your original shell.
%% |compare|BAASH, Bash, Zsh and Fish|Compare shells
Which shell should run a project’s scripts? Start with the interpreter the project already uses. You can try another interactive shell without rewriting the scripts or changing the team’s setup.

## Which shell fits your work?

| Shell | A good fit when you want to… | Try first |
| --- | --- | --- |
| GNU Bash | Use Bash arrays, functions and scripts with GNU Readline | [Bash startup files](https://www.gnu.org/software/bash/manual/html_node/Bash-Startup-Files.html) |
| BAASH | Keep Bash syntax and add a project picker, per-stage exit codes and a typed language | [Five-minute tour](#tour) |
| Zsh | Customize how the shell groups and displays completions | [Zsh completion system](https://zsh.sourceforge.io/Doc/Release/Completion-System.html) |
| Fish | Use Fish’s interactive suggestions and its own scripting syntax | [Fish for Bash users](https://fishshell.com/docs/current/fish_for_bash_users.html) |

BAASH is a fork of GNU Bash. Its interactive features change how you find and edit commands. At the regular prompt, Bash still parses what you type. You start [BAASH Script](#script) explicitly.

## Try the same pipeline

From BAASH, run this pipeline.

```sh
printf '%s\n' red blue | grep green | wc -l
```

The count is zero. Did the input vanish, or did the filter match nothing? In Bash, run the next line immediately to see the three exit codes.

```bash
printf '%s\n' "${PIPESTATUS[@]}"
```

You should see `0`, `1`, `0`. In BAASH you can also rerun the pipeline and press **Ctrl-X i** before the next command. The [pipeline inspector](#pipelines) puts each result beside its command. Here `grep` returned 1 because it found no green lines.

## Keep your existing shell

A Bash script can still run through `bash script.sh` from another prompt. Changing the interactive shell doesn’t rewrite its contents. Avoid loading Fish or Zsh startup files directly into Bash.

If all you need is a list of the current project’s commands, use the [project picker adapters](#adapters) in Bash, Zsh, Fish or PowerShell on Linux. For a full BAASH session, [download the preview](#install) and [try the switch](#migrate).

%% |migrate|Switch from Bash to BAASH|Switch from Bash
You can use BAASH for one project while keeping your usual shell everywhere else. [Install the preview](#install) and open a project in your current terminal. Leave that terminal open throughout the trial.

## Start with a clean prompt

```sh
baash --private
```

This skips automatic startup files and history. Check the home directory, the Bash version and the command your project depends on. Replace `git` with another tool if needed.

```bash
printf '%s\n' "$HOME" "$BASH_VERSION"
type -a git
```

Type `exit` to return to the original prompt. This is also how you leave BAASH when you start it from PowerShell.

## Bring back your aliases

Start a normal interactive session with `baash`. It can read your Bash startup files. If you have an alias called `ll`, check it with `type ll`. If it was available in your login shell alone, review where it was defined before copying any configuration.

If you already maintain a prompt, follow [Keep your prompt](#themes/keep-your-prompt). If completion feels different, try [the Bash Tab setting](#completion).

## Compare a script before switching

Run this small array example under both interpreters on a system where both are on your PATH.

```bash
bash -c 'items=("nightly backup" report); printf "<%s>\n" "${items[@]}"'
baash -c 'items=("nightly backup" report); printf "<%s>\n" "${items[@]}"'
```

Both should print `<nightly backup>` and `<report>` on separate lines. For an existing project, run its tests in a disposable checkout before changing the interpreter used by automation. Leave script shebangs and system Bash in place.

## Choose where to use BAASH

A [separate terminal profile](#profiles) lets you choose BAASH each time you open a tab. To go back, select your old profile. The [configuration guide](#config) explains which settings apply to BAASH alone.

%% Install|install|Download BAASH|Downloads
One download includes the enhanced Bash shell and BAASH Script. Run it in your usual terminal. Your login shell stays the same.

## Choose a platform

Preview <a data-preview="@PREVIEW@" href="https://github.com/1801-DevTeam/baash/releases/tag/@PREVIEW@">@REVISION@</a> · [SHA256SUMS](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/SHA256SUMS)

<div class="downloadList">
<div class="downloadRow"><div>@i:windows@<strong>Windows x64</strong><a href="#windows">PowerShell setup</a></div><a class="btn" aria-label="Download ZIP for Windows x64" href="https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-windows-x64.zip">@i:download@ Download ZIP</a></div>
<div class="downloadRow"><div>@i:macos@<strong>Mac · Apple silicon</strong><a href="#macos">ARM64 setup</a></div><a class="btn" aria-label="Download .tar.gz for Mac · Apple silicon" href="https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-macos-arm64.tar.gz">@i:download@ Download .tar.gz</a></div>
<div class="downloadRow"><div>@i:macos@<strong>Mac · Intel</strong><a href="#macos">x86_64 setup</a></div><a class="btn" aria-label="Download .tar.gz for Mac · Intel" href="https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-macos-x86_64.tar.gz">@i:download@ Download .tar.gz</a></div>
<div class="downloadRow"><div>@i:linux@<strong>Linux &amp; WSL · x86_64</strong><a href="#linux">Ubuntu 24.04 or compatible</a></div><a class="btn" aria-label="Download .tar.gz for Linux and WSL x86_64" href="https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-linux-x86_64.tar.gz">@i:download@ Download .tar.gz</a></div>
</div>

The native Windows ZIP runs without WSL and is unsigned. Mac builds use ad hoc signatures and haven’t been notarized. If your system blocks a download, keep its protections enabled and [build from source](#build).

[Source with dependencies](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-source.tar.gz) · [MSYS2 runtime sources](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-windows-msys2-sources.zip) · [All releases](https://github.com/1801-DevTeam/baash/releases)

## Verify the download

Download `SHA256SUMS` from the same release. The platform guides show how to calculate your file’s SHA-256 checksum. Compare the entire value against the line for your filename. If it differs, stop. A matching checksum confirms the bytes match the listed file. It doesn’t establish the publisher’s identity.

## Start a session

After following the platform instructions, type `baash` at your usual prompt. Your terminal stays open while BAASH runs inside it. Type `exit` to return to the shell that started BAASH.

A normal session can read Bash startup files and save Bash history. To skip both for a session, start with `baash --private`. See [history and privacy](#history).

## Check the build

```sh
baash --version
baash --script version
baash --doctor
```

Check for `BAASH Script edition 1 (experimental)`. Some older binaries share a shell version but lack Script. The last command shows your platform and settings paths. Continue to the [first five minutes](#tour).

## Run BAASH by name

On Windows, [add the package folder to your user PATH](#windows/run-baash-by-name). For the Linux and Mac downloads, put this line in your usual shell’s startup file, such as `~/.bashrc` for interactive Bash or `~/.zshrc` for Zsh. Add it once and adjust the folder if you extracted elsewhere.

```sh
export PATH="$HOME/baash-app:$PATH"
```

Open a new terminal and run `command -v baash`. The path should point to the folder you chose. Leave the `baash` command itself out of your startup file so it won’t launch a nested shell every time.

## Check for updates

BAASH doesn’t update itself. Check [GitHub Releases](https://github.com/1801-DevTeam/baash/releases) for a newer release. Compare the revision in your extracted folder’s `REVISION` file with the release commit if the shell banner hasn’t changed.

Download the new archive and its checksums. Extract into a fresh folder beside the current one. Test the new executable by full path with `--version` and `--script version` before switching your PATH or profile. On Windows, keep each package’s files together and close its running sessions before moving folders. Open a fresh terminal to check the switch.

Keep the old folder until you’re happy with the new one. To roll back, point the profile or PATH entry at the old folder. To uninstall, remove the entry and the extracted files. Your personal [settings](#config) and [history](#history) live separately.

%% Install|windows|Windows
[Download BAASH for Windows x64](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-windows-x64.zip) · [SHA256SUMS](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/SHA256SUMS)

Choose the native ZIP to use BAASH from PowerShell or Command Prompt with Windows files. It includes the MSYS2 runtime and works without WSL. For projects in Ubuntu, [use the Linux package inside WSL](#windows/use-wsl).

## Native Windows builds

The Windows package is unsigned. Download the ZIP and checksums from the same [release](https://github.com/1801-DevTeam/baash/releases/tag/@PREVIEW@). Open PowerShell in your Downloads folder.

```powershell
(Get-FileHash .\baash-windows-x64.zip -Algorithm SHA256).Hash
Select-String -Path .\SHA256SUMS -SimpleMatch 'baash-windows-x64.zip'
```

Compare both hashes, ignoring capitalization. If they match, extract the package. This example leaves an existing installation alone.

```powershell
$programs = Join-Path $env:LOCALAPPDATA 'Programs'
$folder = Join-Path $programs 'BAASH'
if (Test-Path -LiteralPath $folder) {
    throw 'BAASH folder exists. Follow the update instructions.'
} else {
    Expand-Archive -LiteralPath .\baash-windows-x64.zip -DestinationPath $programs -ErrorAction Stop
    & "$folder\baash.exe" --script version
    & "$folder\baash.exe"
}
```

Type `exit` to return to PowerShell. To start another session in the same window, use the top-level executable again.

```powershell
& "$env:LOCALAPPDATA\Programs\BAASH\baash.exe"
```

Keep the whole BAASH folder together. If Windows blocks the executable, see [building on Windows](#build/windows).

## Run BAASH by name

Open **Edit environment variables for your account** from Windows Search. In **User variables**, edit **Path** and add one new entry. To get the exact folder path, run this in PowerShell.

```powershell
Join-Path $env:LOCALAPPDATA 'Programs\BAASH'
```

Add only the folder containing the top-level `baash.exe`. Keep the existing entries. Adding BAASH’s internal `usr\bin` can replace other programs on your PATH.

Close and reopen the terminal app so it picks up the change. Open a fresh PowerShell session in Windows Terminal, your editor or another terminal and run these commands.

```powershell
(Get-Command baash).Source
baash
```

The path should end in `Programs\BAASH\baash.exe`. You can now enter BAASH with `baash` and return to PowerShell with `exit`. In Command Prompt, `where baash` shows which copy will run. To open directly into BAASH, [add a terminal profile](#profiles/windows-terminal).

## Windows paths in Bash

After you type `baash`, use a forward slash for a file in the current folder. Bash reads a bare backslash as an escape. For example, `.\example.pem` becomes `.example.pem`, which is a different filename.

```sh
ls -l ./example.pem
ssh -i ./example.pem user@example.com
```

Replace the example with your own filename and host. Quote paths that contain spaces. To convert a full Windows path, run `cygpath -u 'C:\Users\Sam\Desktop'`.

The bundled SSH client uses the same home folder as BAASH. Run `echo "$HOME"` to see it and `type -a ssh` to see which client runs first. A normal installation uses your Windows user profile. The [Linux package](#linux) uses your Linux home.

## Use WSL

PowerShell runs the native Windows copy when you type `baash`. To use Linux programs and paths, open a WSL distribution separately. List your distributions in PowerShell.

```powershell
wsl --list --verbose
```

If Ubuntu is available, start it with `wsl -d Ubuntu`. Substitute your distribution name if needed. Follow the [Linux instructions](#linux) inside that shell. When you launch `baash` from Ubuntu, `exit` returns to Ubuntu. A second `exit` returns to PowerShell. If WSL isn’t installed, use the native ZIP or follow [Microsoft’s WSL setup guide](https://learn.microsoft.com/en-us/windows/wsl/install).

The Windows and Linux packages have separate executables, home folders and settings. Use `baash --doctor` to check which one you’re running. See [Windows runtime notes](https://github.com/1801-DevTeam/baash/blob/main/docs/WINDOWS.md) for path conversion and bundled tools.

%% Install|macos|macOS
[Download for Apple silicon](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-macos-arm64.tar.gz) · [Download for Intel](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-macos-x86_64.tar.gz) · [SHA256SUMS](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/SHA256SUMS)

Check **About This Mac** in the Apple menu. Choose arm64 for an Apple chip or x86_64 for an Intel processor. The binaries are ad hoc signed and unnotarized. If macOS blocks launch, keep Gatekeeper enabled and [build locally](#build/macos).

## Verify the archive

Keep the archive compressed in Downloads. If a browser expands it automatically, download the original `.tar.gz` again with automatic opening turned off. In Terminal, set the filename for your chip. Choose just one of these two lines.

**Apple silicon**

```sh
archive=baash-macos-arm64.tar.gz
```

**Intel**

```sh
archive=baash-macos-x86_64.tar.gz
```

In the same window, check the hash against the matching line in `SHA256SUMS`.

```sh
cd "$HOME/Downloads" &&
shasum -a 256 "$archive" &&
grep -F "$archive" SHA256SUMS
```

## Start BAASH

If the hashes match, extract into a new folder. If `~/baash-app` already exists, [update side by side](#install/check-for-updates).

```sh
mkdir "$HOME/baash-app" &&
tar -xzf "$archive" -C "$HOME/baash-app" --strip-components=1 &&
export PATH="$HOME/baash-app:$PATH" &&
baash --script version &&
baash
```

Type `exit` to return to your previous shell. The PATH change lasts for this window. [Keep BAASH on PATH](#install/run-baash-by-name) for future windows or [import a terminal profile](#profiles/macos).

%% Install|linux|Linux and WSL|Linux & WSL
[Download Linux x86_64](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-linux-x86_64.tar.gz) · [SHA256SUMS](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/SHA256SUMS)

Use this archive for Ubuntu 24.04 or a compatible x86_64 Linux system. On Windows, [open Ubuntu in WSL](#windows/use-wsl) first. Run the steps below in Linux. Use `uname -m` to check your architecture. For other architectures or incompatible libraries, [build locally](#build/linux).

## Download and verify

Save both files in the same folder and open a terminal there. In WSL, you can download directly into a new folder in your Linux home with `curl`.

```sh
mkdir "$HOME/baash-download" &&
cd "$HOME/baash-download" &&
curl -fLO https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-linux-x86_64.tar.gz &&
curl -fLO https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/SHA256SUMS
```

Compare the two hashes. If they differ, stop and check the [release files](https://github.com/1801-DevTeam/baash/releases/tag/@PREVIEW@).

```sh
sha256sum baash-linux-x86_64.tar.gz &&
grep -F baash-linux-x86_64.tar.gz SHA256SUMS
```

## Start BAASH

Extract into a new folder. If `~/baash-app` already exists, [update side by side](#install/check-for-updates).

```sh
mkdir "$HOME/baash-app" &&
tar -xzf baash-linux-x86_64.tar.gz -C "$HOME/baash-app" --strip-components=1 &&
export PATH="$HOME/baash-app:$PATH" &&
baash --script version &&
baash
```

Type `exit` to return to your previous shell. The PATH change lasts for this window. To keep it, [set up future sessions](#install/run-baash-by-name). For a [WSL profile](#profiles/windows-terminal), use the same Linux path.

%% Install|build|Build from source
[Download the release source](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/baash-source.tar.gz) · [SHA256SUMS](https://github.com/1801-DevTeam/baash/releases/download/@PREVIEW@/SHA256SUMS)

For a ready-to-run copy, use the [platform downloads](#install). Build locally to change the code, use a different architecture or run on a system that blocks unsigned binaries.

## Get the source

[Verify the archive](#install/verify-the-download) and extract it to a new folder. The steps below assume the source files, including `configure`, are in `~/baash`. Keep the build folder separate. Use paths without spaces. If you already have a source tree, [check it before updating](#build/update-a-build).

For the latest development code instead of the release archive, use Git.

```sh
cd "$HOME" &&
git clone https://github.com/1801-DevTeam/baash.git
```

## Linux

Install the tools in Ubuntu or WSL. Other distributions use different package names.

```sh
sudo apt update &&
sudo apt install git build-essential libncurses-dev pkg-config
```

Install the [stable Rust toolchain](https://rust-lang.org/tools/install/) with Cargo. Open a fresh terminal and check `rustc --version` and `cargo --version`. Build from a new directory beside the source.

```sh
mkdir "$HOME/baash-build" &&
cd "$HOME/baash-build" &&
../baash/configure --prefix="$HOME/.local" --without-bash-malloc &&
make -j4 baash &&
./baash --version
```

Keep the bundled Readline editor. If menus are missing, install the ncurses development headers and configure again in a fresh build directory. The first build can download dependencies.

## macOS

Install Apple’s command line tools with `xcode-select --install` if needed. Install [Rust and Cargo](https://rust-lang.org/tools/install/), then open a fresh terminal. The included script builds for your Mac’s processor.

```sh
cd "$HOME/baash" &&
sh macos/build.sh "$HOME/baash-build"
```

If it fails, check `configure.log` or `build.log` in the build folder.

## Windows

For native Windows x64, follow the [MSYS2 packaging instructions](https://github.com/1801-DevTeam/baash/blob/main/CONTRIBUTING.md#building-on-windows-x64). To compile in Ubuntu on WSL, follow the [Linux steps](#build/linux).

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

Check that the first command after `cd` printed no changes and the address points to `1801-DevTeam/baash`. Then run `git pull --ff-only`. If Git reports a conflict or local changes, keep your work and use a separate checkout.

Keep your current build until you’ve tested the new one. Use the same build instructions with a fresh folder such as `baash-build-new` in place of `baash-build`. Change the path in the launch command too.
%% Configuration|config|Configuration|Overview
Change the [prompt and menus](#themes) in `config.toml`. Change the font, background or window transparency in your [terminal profile](#profiles). Both are optional.

## Find your config

In a terminal where [baash is on your PATH](#install/run-baash-by-name), run these commands.

```sh
baash --doctor
baash --settings
```

`--doctor` prints the config path, warnings and history status. `--settings` previews a new session using the current environment. It lists the theme, prompt and matching context rules. An already open BAASH session keeps the settings it loaded.

The usual file is `~/.config/baash/config.toml`. An absolute `XDG_CONFIG_HOME` moves it to `$XDG_CONFIG_HOME/baash/config.toml`. On WSL, use the Linux path inside the distribution where you run BAASH.

## Try a setting

```sh
BAASH_THEME=glacial BAASH_PROMPT=compact baash --settings
BAASH_THEME=glacial BAASH_PROMPT=compact baash
```

The second command opens a shell with an ice-blue path. Press **Ctrl-X n** to see a menu, **Esc** to close it and type `exit` to leave this shell. The next launch uses your usual settings.

## Save a theme

For the default location, create the folder if needed.

```sh
mkdir -p "$HOME/.config/baash"
```

Open `~/.config/baash/config.toml` in a plain text editor. If the file is missing, create it. Paste the following into the file. If you already have an `[appearance]` section, edit its values in place.

```toml
[appearance]
theme = "glacial"
prompt = "compact"
menu_background = "opaque"
preview = "auto"
```

Save the file. Run `baash --settings`, then open a fresh session with `baash`. To go back to Ridge, remove the `theme` line or set it to `"ridge"`. Remove the `prompt` line too if you want to restore your custom Bash prompt. See the [complete option reference](#options).

> Choosing a theme does not require `baash --init`. That command creates a new file with [saved history](#history/save-across-sessions) enabled.

## Which setting wins

BAASH starts with its defaults and reads the file at startup. Matching context rules can override selected fields. A launch variable such as `BAASH_THEME=fern` takes precedence over your file. Check your profile or startup command for overrides if the colors won’t change.

An unknown field, wrong type or duplicate table can cause BAASH to ignore the whole file. Run `baash --doctor` to check for a warning. Fix the file before relying on settings such as history exclusions. Use one regular file of up to 256 KiB. BAASH doesn’t follow a symlink at the final filename.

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
See [Configuration](#config) to find or create `config.toml`. Quote strings and leave numbers and booleans unquoted. A section header such as `[appearance]` applies to every line until the next header.

## Editor and history

Put these options before the first header. This is the default configuration for a new session without a config file.

```toml
highlight = true
suggestions = true
suggest_from = "both"
menus = true
history = false
retention = 50000
exclude = []
```

| Option | Effect |
|---|---|
| `highlight` | Color the command, quoted text and options while you type. |
| `suggestions` | Show a possible continuation at the end of the line. |
| `suggest_from` | Choose `"bash"`, `"baash"`, `"both"` or `"off"` for inline suggestions. |
| `menus` | Enable interactive pickers. To change only completion, use [BAASH_TAB](#keys/tab-completion). |
| `history` | Set to `true` to save eligible commands and metadata in plaintext SQLite. [Bash history](#history) has separate settings. |
| `retention` | Keep 1 to 1,000,000 saved rows. Values outside this range use the nearest limit. |
| `exclude` | Omit commands containing any listed text, ignoring case. For example, `["private-task"]`. |

## Appearance

```toml
[appearance]
theme = "ridge"
prompt = "auto"
branch = true
exit_status = true
menu_background = "opaque"
preview = "auto"
art = "auto"
greeting = false
```

| Option | Accepted values and effect |
|---|---|
| `theme` | `ridge`, `glacial`, `ember`, `fern`, `cobalt`, `mallow` or `plain`. [Compare themes](#themes). |
| `prompt` | `auto` respects custom prompts. `compact` shows a path. `blocks` gives the path a solid background. `classic` keeps Bash’s `PS1`. |
| `branch` | Show the Git branch when available on a BAASH prompt at least 72 columns wide. |
| `exit_status` | Show the last nonzero status on a BAASH prompt. |
| `menu_background` | `opaque` paints a navy panel. `terminal` uses the terminal background. Ridge and Glacial only. |
| `preview` | `auto` opens a preview when space permits. `off` starts closed. Ridge and Glacial only. |
| `art` | `auto`, `hook`, `mini`, `custom` or `off` for the [ram](#themes/ram-artwork). |
| `greeting` | Set to `true` to show a summary on interactive startup. Private mode skips it. |

## Environment variables

Prefix a launch command with one or more overrides. These examples use shell syntax in Bash, BAASH or Zsh.

```sh
BAASH_THEME=glacial BAASH_MENU_BG=terminal BAASH_PREVIEW=off baash
```

| Variable | Value |
|---|---|
| `BAASH_THEME` | A `theme` name |
| `BAASH_PROMPT` | A `prompt` style |
| `BAASH_MENU_BG` | A `menu_background` value |
| `BAASH_PREVIEW` | `auto` or `off` |
| `BAASH_ART` | An `art` choice |
| `BAASH_GREETING` | `1` to enable the startup summary, `0` to skip it |
| `BAASH_TAB` | `bash` for Readline’s list, `menu` for the first ambiguous Tab. Leave unset for repeat Tab. |
| `BAASH_TARGET` | `development`, `staging` or `production` for [context rules](#config/apply-rules-by-context) |
| `BAASH_HIGHLIGHT` | `0` to disable syntax colors |
| `BAASH_SUGGESTIONS` | `0` to hide inline suggestions |
| `BAASH_MENU` | `0` to disable pickers |
| `BAASH_HISTORY` | `0` to disable BAASH history for this launch |
| `BAASH_PLUGINS` | `0` to start without plugins |

`BAASH_TAB` is a shell variable. There’s no `tab` key in the TOML file. To keep Bash’s own completion list in a separate profile, use `BAASH_TAB=bash baash` as its shell command in a Bash launcher.

## More sections

See [context rules](#config/apply-rules-by-context), [project test overrides](#projects/test-overrides), [bookmarks and snippets](#snippets) and [custom completions](#editing/grouped-completions). Add [plugin files](#plugins) separately under the config directory.

%% Configuration|themes|Themes and prompt|Themes
The prompt is the text before your cursor. BAASH can draw it and color your commands. Your [terminal profile](#profiles) sets the rest of the window. Try one command at a time and type `exit` before trying another.

## Compare themes

Choose a preview to update the example below. Add the settings to your [config file](#config/save-a-theme). If you already have an `[appearance]` section, update its values in place. Each sample shows the compact prompt with its matching [terminal profile](#profiles). Your terminal app sets the background and transparency.

<div id="theme-gallery"></div>

## Ridge

Ridge is the default on Linux, WSL, macOS and Windows. On a dark background, the orange path marks where each command starts. Mint identifies the Git branch. A cobalt row and an asterisk mark your selection in a menu.

```sh
BAASH_THEME=ridge BAASH_PROMPT=compact baash
```

Press **Ctrl-X n** to open snippets. At 80 columns or wider, **Ctrl-O** toggles the preview when there’s space. It shows the selection, available context and offline help. It doesn’t run the command or read the file you highlight. **Esc** returns you to the original line.

## Glacial

```sh
BAASH_THEME=glacial BAASH_MENU_BG=opaque baash
```

Glacial keeps the same preview and uses an ice-blue path and a mint selection. In either theme, set `BAASH_MENU_BG=terminal` to inherit the terminal background or `BAASH_PREVIEW=off` to start with previews closed.

## Ember

```sh
BAASH_THEME=ember BAASH_PROMPT=compact baash
```

Ember pairs an orange directory with a mint branch and a simple list of matches. The following themes also use the simple list.

| Theme | Try for one session |
|---|---|
| Fern, green on dark | `BAASH_THEME=fern baash` |
| Cobalt, pale blue on dark | `BAASH_THEME=cobalt baash` |
| Mallow, berry on light | `BAASH_THEME=mallow baash` |

[Save your choice](#config/save-a-theme) to reuse it. Choose a named theme for shell colors. Individual hex values belong in the terminal’s own palette, which controls its background and ANSI colors. BAASH’s truecolor highlights use the colors defined by the theme.

## Keep your prompt

The default `auto` mode recognizes common Bash and Ubuntu prompts. It leaves custom prompts, SSH and chroot sessions alone. To keep Bash’s own prompt in every session while using the enhanced editor, set `prompt = "classic"` under `[appearance]`. For a solid block behind the directory, try `BAASH_PROMPT=blocks baash`.

## Ram artwork

```sh
baash --fetch
baash --art
baash --art mini
```

`--fetch` shows a shell summary. `--art` prints just the ram. Both terminal sizes use a still version of the homepage portrait. Automatic sizing uses Hook above 62 columns, Mini at 53 through 62 and no art below that. If you see the older drawing, [check which copy you’re running](#profiles/check-the-active-profile).

For a custom drawing, save printable ASCII as `art.txt` beside your config, up to 96 columns and 48 lines. Check it with `baash --art custom`. Set `art = "custom"` under `[appearance]` to keep it. Add `greeting = true` to see your summary on startup.

## Plain mode

Use `baash --plain` for ordinary Bash editing with your normal startup files. A nonempty `NO_COLOR` also skips the enhanced prompt. To turn off only syntax highlighting while keeping menus, use `BAASH_HIGHLIGHT=0 baash`.

%% Configuration|profiles|Terminal profiles|Profiles
A profile lets you open a separate window with its own command, colors and font. You can keep your usual terminal and login shell. First [install BAASH](#install). The examples assume the downloads are in `~/baash-app` on Linux and macOS or `%LOCALAPPDATA%\Programs\BAASH` on Windows. Substitute the folder you chose.

## Match the colors

Ridge uses a dark surface. For a close match, choose these colors in your terminal app. A solid background is easier to read over a busy desktop. For transparency, change the window opacity there and keep `menu_background = "opaque"` in [BAASH settings](#options/appearance).

| Terminal setting | Ridge |
|---|---|
| Background | `#171F30` |
| Foreground | `#E3ECFF` |
| Cursor | `#FF8755` |
| Selection background | `#4357F1` |

The [palette files](https://github.com/1801-DevTeam/baash/tree/main/brand/palettes) include the 16 ANSI colors for each theme. Choosing a palette changes the terminal’s colors. Choose the [BAASH theme](#themes) separately to match the prompt and menu.

The shell draws its own selection with white text on `#4559F5`. The slightly darker profile selection above is for text you highlight with the mouse.

## Windows Terminal

Open Windows Terminal settings and add a profile called `BAASH`. For the [native Windows app](#windows/native-windows-builds), use the full Windows path to the top-level executable as its [Command line](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/profile-general#command-line). Print that path in PowerShell.

```powershell
Join-Path $env:LOCALAPPDATA 'Programs\BAASH\baash.exe'
```

For [Ubuntu in WSL](#windows/use-wsl), create a separate profile named `BAASH WSL` and use this command line. Replace `Ubuntu` if your distribution has another name.

```text
wsl.exe -d Ubuntu --cd ~ --exec sh -c "PATH=$HOME/baash-app:$PATH exec baash"
```

Save the profile, open a tab with it and run `baash --doctor` to check which platform is active.

To add the matching colors, back up your Windows Terminal `settings.json`. Copy the object from [ridge.json](https://github.com/1801-DevTeam/baash/blob/main/brand/palettes/ridge.json) into the top-level [schemes array](https://learn.microsoft.com/en-us/windows/terminal/customize-settings/color-schemes). Keep the existing schemes and separate objects with commas. Select **BAASH Ridge** under your profile’s Appearance settings and save.

For a translucent window, try **82%** background opacity with acrylic enabled. For a solid window, use **100%** opacity. Both work with Ridge.

For a desktop shortcut, create a Windows shortcut with this [target](https://learn.microsoft.com/en-us/windows/terminal/command-line-arguments#open-a-new-profile-instance).

```text
wt.exe -p "BAASH"
```

To keep a solid version, duplicate the profile as `BAASH Solid`, set its opacity to 100% and use `wt.exe -p "BAASH Solid"`. Remove the shortcuts and the profiles you created to undo this setup. Keep any scheme that other profiles use.

## macOS

Look in `~/baash-app/presets` for terminal profiles. If you built from source, [generate the presets with Python](https://github.com/1801-DevTeam/baash/blob/main/docs/MACOS.md#terminal-profiles).

In Terminal, open **Settings**, then **Profiles**. [Import](https://support.apple.com/guide/terminal/import-and-export-terminal-profiles-trml4299c696/mac) `BAASH Ridge Solid.terminal` from the `Solid` folder, or choose `BAASH Ridge Glass.terminal` in `Glass` for 88% opacity. Open that profile and start BAASH.

```sh
export PATH="$HOME/baash-app:$PATH"
baash
```

The presets set colors and keyboard options. They leave the shell choice to you. See the [macOS guide](https://github.com/1801-DevTeam/baash/blob/main/docs/MACOS.md#terminal-profiles) for iTerm2, Ghostty, Kitty and WezTerm.

## Check the active profile

Run `type -a baash` to see which copy will run by name. Check `baash --settings` for the shell theme and prompt. If the theme stays the same after editing your file, look for `BAASH_THEME` in your profile’s launch command. A profile that sets it will override the file each time you open a window.

%% Configuration|keys|Keyboard shortcuts
These shortcuts use the default Bash editing mode, called Emacs. You can try it for this session with `set -o emacs`. For **Ctrl-X p**, press Ctrl and X together, release both, then press p. Custom bindings take priority.

## Suggestions

**Right** or **Ctrl-F** accepts the rest of the suggestion at line end. **Alt-F** accepts one word. **Ctrl-_** undoes an insertion.

## Tab completion

Type a partial path and press **Tab** once. Bash inserts a unique match or extends the shared prefix. If the next character is ambiguous, keep typing on the line. Press **Tab again** without editing to open the picker when the prefix can’t grow. There’s no timer.

To try it in the source folder, type `echo examples/script/` and press Tab twice. Type `report.b` to filter. **Tab** and **Shift-Tab** move between results. **Enter** inserts the selection. Check the line before pressing Enter again to run it. **Esc** cancels the picker.

Type `BAASH_TAB=bash` at the prompt and press Enter to use Readline’s own list. Use `BAASH_TAB=menu` for the picker on the first Tab when several matches remain and the prefix can’t grow. Run `unset BAASH_TAB` to restore the default. These choices leave **Ctrl-R** and project menus available. Readline settings that request immediate listings still apply.

[Practice Tab completion with a real directory](#completion).

## Shortcut reference

<input type="search" class="keyfilter" aria-label="Filter keyboard shortcuts" placeholder="Filter by key or action…" autocomplete="off">

@KEYS@

<div id="nokeys" role="status" hidden>No matches. Try a key like Ctrl-R or an action like “history”.</div>

## Inside a menu

**Ctrl-O** toggles a wide Ridge or Glacial preview. In history search, **Ctrl-T** changes scope and **Ctrl-Y** refreshes it. To see the key list without opening a menu, run `baash --keys`.
%% Using BAASH|completion|Bash Tab completion in BAASH|Tab completion
The first Tab completes a name at the prompt. When several names match, another Tab lets you choose. To see the difference, start in the [BAASH source folder](#build/get-the-source) using the default Emacs editing mode.

## Complete a path one folder at a time

Type `echo examples/scr` and press **Tab**. Bash should complete the folder to `examples/script/`. Type `report.b` and press **Tab** again. The matching file is `report.baax`. Press **Ctrl-C** to discard the line.

On Windows, use forward slashes inside Bash. In an unquoted path, a backslash escapes the next character. See [Windows paths in Bash](#windows/windows-paths-in-bash) for the PowerShell difference.

## Choose among several matches

Type `echo examples/script/`. Press **Tab** twice without editing. Once Bash has inserted the longest shared prefix, a repeated Tab opens the picker. There’s no need to press quickly.

Type `report.b` to filter, then press **Enter** to insert the selection. You can still edit the command. **Esc** dismisses the picker, and **Shift-Tab** moves to the previous choice inside it.

## Accept a suggestion instead

Run `echo hello from BAASH` and type `echo he` at the next prompt. If the rest appears in dim text, **Alt-F** accepts one word and **Right** accepts the rest. These suggestions use previous commands. Tab asks Bash for completions at the cursor.

## Use the original Bash list

At the BAASH prompt, run one of these commands to choose how Tab behaves in this session.

| Command | Behavior |
| --- | --- |
| `BAASH_TAB=bash` | Use Bash’s completion list |
| `BAASH_TAB=menu` | Open the picker on the first Tab when the prefix can’t grow |
| `unset BAASH_TAB` | Restore the default repeat-Tab behavior |

Readline customizations can affect when matches appear. Check [keyboard shortcuts](#keys) for other ways to edit the line.

%% Using BAASH|projects|Project commands
Open BAASH in a Git repository and press **Ctrl-X p**. If you have the BAASH source checkout, try `cd "$HOME/baash"` first. The extracted download works from any project folder.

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
BAASH Script is an experimental programming language for writing command-line tools. Save a program in a `.baax` file, declare the shape of your data and filter records by name. A typed `main` function gives your tool command-line flags and help. Keep tests beside the code they check.

Use `baash --script prompt` to [write a script without a file](#script/write-a-script-without-a-file) or `baash --script run hello.baax` to run a file. Your everyday commands, startup files and existing shell scripts keep using Bash syntax.

## Check the runtime

```sh
baash --script version
```

Current builds report experimental edition 1 and standard library 0.1.0. Some older binaries show the same shell version but lack Script. If the command fails, [check which copy you’re running](#help/script-is-missing).

## Try an expression

```sh
baash --script prompt
```

At `script>`, type `print(6 * 7)` and press **Enter**. You’ll get `42`.

## Write a script without a file

At the `script>` prompt, type these lines one at a time. Press **Enter** after each one.

```text
:begin
let n = 6
print(n * 7)
:end
```

After `:begin`, the prompt changes to `script ...`. **Enter** starts a new line. Type `:end` on its own line to run the whole block and print `42`, or `:cancel` to discard it. Each submission starts with fresh variables. Press **Up** to recall an entry or type `:quit` to return to Bash.

At a regular Bash prompt you can also send a whole program to BAASH Script. Press **Enter** after the last `BAAX` to run it.

```sh
baash --script run - <<'BAAX'
let n = 6
print(n * 7)
BAAX
```

For ordinary Bash commands, **Enter** continues an unfinished loop or open quote. In the default Emacs editing mode, press **Ctrl-V** then **Ctrl-J** to insert a newline without running a complete command. If your terminal uses **Ctrl-V** for paste, you can start a Bash block with `{` on a line by itself. Enter your commands, then type `}` on its own line to run them.

## Run a file

Open a plain text editor and save the following two lines as `hello.baax` in your current folder. Run `pwd` in your terminal if you need to see the folder’s full name.

```baax
let name = "world"
print("Hello {name}")
```

The first command checks the file without running it. The second runs the program.

```sh
baash --script check hello.baax
baash --script run hello.baax
```

Expect `Hello world`. The extension alone doesn’t select a language. Running `baash hello.baax` would ask Bash to parse the file.

## Work with data

Try the [inventory report](#report) to read a JSON file, keep rows larger than a threshold and test the boundary case. For a smaller example, copy these lines into a new file named `builds.baax`.

```baax
type Build = { name: String, passed: Bool }
let rows = csv.decode("name,passed\napi,true\nweb,false\n", as: Build)
rows | where(.passed) | json.lines.write()
```

Run `baash --script run builds.baax`. The decoder reads a column named `passed` as a Boolean. Only the API build passes, so the program prints one JSON record, `{"name":"api","passed":true}`. The [command reference](#script-cli) covers formatting and diagnostics.

## Run external tools

You can also pass bytes between existing programs. Save this example as `search.baax`. It uses the external `printf` and `grep` programs on your PATH.

```baax
let source = cmd("printf", "%s\n", "nightly backup.tar")
let result = capture(source | cmd("grep", "-F", "debug", accept: [0, 1]), timeout: 2s)
json.write(result.stages)
```

Run `baash --script run search.baax`. The filename travels as one argument. `printf` succeeds and `grep` finds no match, so you see `[0,1]`. This script explicitly accepts both outcomes for `grep`. Change `"debug"` to `"backup"` and try again. Both stages now return zero.

See the [process reference](https://github.com/1801-DevTeam/baash/blob/main/docs/SCRIPT.md#running-programs) for timeouts and capture limits, [typed errors](https://github.com/1801-DevTeam/baash/blob/main/docs/SCRIPT.md#errors-and-cleanup) for recovery, and [parallel tasks](https://github.com/1801-DevTeam/baash/blob/main/docs/SCRIPT.md#run-independent-checks-with-a-ceiling) for running independent checks with a concurrency limit.
%% BAASH Script|report|A typed inventory report|Inventory report
The bundled example lists files larger than 100 MB. One filename contains a space. One file is exactly 100 MB and should stay out of the report.

## Read the data

Find [the example files](https://github.com/1801-DevTeam/baash/tree/main/examples/script) under `examples/script` in the package or source tree. Use the command for your installation inside BAASH.

**Linux, WSL or macOS download**

```sh
cd "$HOME/baash-app/examples/script" && cat inventory.json
```

**Native Windows download** at the [suggested location](#windows)

```sh
cd "$(cygpath -u "$LOCALAPPDATA")/Programs/BAASH/examples/script" && cat inventory.json
```

**Source checkout**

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

Change `--min 100MB` to `--min 120MB` and run the report again. Only `nightly backup.tar` should remain. Omit `--as-json` to get a table instead. List the flags generated from `main` with `baash --script complete report.baax`.

## Diagnose a bad row

On Linux or WSL, try a string where the report expects an integer byte count. This example passes the data through standard input and leaves the inventory file untouched.

```sh
printf '%s\n' '[{"name":"build.zip","size":"120MB"}]' | baash --script run report.baax --inventory /dev/stdin
```

Look for `B2104` and `$[0].size`. The decoder found a string in the first record’s `size` field. Use the number `120000000` there. Run `baash --script explain B2104` for the full explanation.
%% BAASH Script|script-cli|Script command reference|Command reference
Use `baash --script` before the action. These examples use `report.baax`. Start in the [folder containing that file](#report/read-the-data).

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

## Packages and runbooks

For local dependencies, declare paths in `baash.toml`, generate `baash.lock` with `baash --script pkg lock` and review it. Prepare the local snapshot with `baash --script pkg sync --locked --offline`. See the [package example](https://github.com/1801-DevTeam/baash/blob/main/docs/SCRIPT.md#locked-local-packages) for the manifest and import syntax.

To share a sequence of reviewed commands, try the [inventory runbook](#runbooks). It shows the working directory and arguments for each step before you run anything.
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
An adapter lets you browse project commands from a different shell. Use only the block for your own shell. The examples below assume the [source checkout and local build](#build) are in `~/baash` and `~/baash-build`. For the Linux download, replace both directory names with `baash-app`. Check that the shortcut is free first. The change lasts until you close this session.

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

For a native Windows download, open PowerShell and check the full path.

```powershell
& "$env:LOCALAPPDATA\Programs\BAASH\baash.exe" --version
```

For a Linux or macOS download, run this in the terminal.

```sh
"$HOME/baash-app/baash" --version
```

If that works, [add the package folder to PATH](#install/run-baash-by-name). For a [local build](#build/run-baash-by-name), use `~/baash-build` in place of `~/baash-app`. If the file is missing, check the extraction location or build output.

## The prompt prints internal commands

`baash -v` enables Bash verbose input. Use `set +v` to turn it off or `exit` to leave the nested shell. Use `--version` for a version check.

## Tab or Ctrl-X does nothing

Start a normal interactive session. Check for `NO_COLOR`, `TERM=dumb`, POSIX mode, custom bindings and `BAASH_MENU=0`. Vi mode keeps its movement and completion keys. Try a terminal at least 32 columns wide and five rows high. A unique Tab match inserts directly. For several matches, [press Tab again](#keys/tab-completion).

If you compiled BAASH yourself, check [the terminal library](#build/linux). On macOS with missing terminfo, try `TERM=xterm-256color ~/.local/bin/baash` for one launch.

## Glacial has no preview

Ridge and Glacial support previews. Check your theme in `baash --settings`. Widen the terminal to at least 80 columns and press **Ctrl-O** inside a menu. Long entries may still need the full width. On Windows the console can defer a resize until you press a key. Press Tab, then check which row is selected. **Ctrl-G** cancels and **Ctrl-L** redraws the display.

## Commands disappear after exit

By default, BAASH keeps its extra history details in memory. Private sessions also skip Bash history. To keep metadata across sessions, review [saved history](#history/save-across-sessions).

## Script is missing

Run the [full-path check](#help/command-not-found) with `--script version` in place of `--version`. If this works but `baash --script version` fails, your shell is finding another copy first. Check `type -a baash` inside Bash or BAASH and [update your path](#install/run-baash-by-name).

## Report a problem

[Open an issue on GitHub](https://github.com/1801-DevTeam/baash/issues). Include your operating system, terminal, version and a small example with made-up data. Remove private paths, command history and personal details before posting.
%% Help|about|About BAASH
BAASH stands for Bourne Again Again SHell. Say “Bah-shell” and type `baash`.

## How it fits together

Your terminal draws the window. Your shell reads and runs the commands inside it. BAASH builds on GNU Bash 5.3.20. It keeps Bash syntax and adds interactive features through the Readline editor and a local Rust library. It has no background service or telemetry.

[BAASH Script](#script) is a separate experimental language. You can use BAASH without learning it.

## Builds and source

This guide follows the [main branch on GitHub](https://github.com/1801-DevTeam/baash). See [downloads](#install) or [build from source](#build). Read the [test notes](https://github.com/1801-DevTeam/baash/blob/main/docs/RELEASE.md) for what has been tested on each platform.

## License

BAASH uses [GPL-3.0-or-later](https://github.com/1801-DevTeam/baash/blob/main/COPYING). This site embeds Manrope, Space Grotesk and JetBrains Mono under the SIL Open Font License 1.1.
