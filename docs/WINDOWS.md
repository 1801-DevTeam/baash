# BAASH for Windows x64

These notes describe the experimental native Windows package. For a first build, see [Windows setup](https://baashell.com/docs/windows/) or the [x64 packaging instructions](../CONTRIBUTING.md#building-on-windows-x64). If you built a ZIP, extract the entire folder to a short path on local NTFS such as `C:\Tools\BAASH`. Run `baash.exe` from that folder. Keep the adjacent folders together. The native package runs without WSL.

## Try it

In PowerShell, from the extracted BAASH folder, run

```powershell
.\baash.exe --version
.\baash.exe --script test .\examples\script\report.baax
.\baash.exe --script run .\examples\script\report.baax --inventory .\examples\script\inventory.json --as-json
.\baash.exe
```

Inside BAASH use `ls -la`, `git status`, `baash --fetch` or `baash --tour`. Press **Ctrl-X**, release, then **n** for snippets, **p** for project commands, **i** for pipeline statuses or **?** for help. Ctrl-R searches recent commands. At the prompt, Tab completes with Bash. Press it again without editing to browse ambiguous matches when the prefix can’t grow. In a menu, Tab and Shift-Tab move through matches. Enter inserts a suggestion for review. A second Enter runs the edited command. Esc or Ctrl-G cancels. Type `exit` to leave.

## Paths in the Windows shell

After you type `baash` in PowerShell, Bash reads your commands. Write `./file.txt` for a file in the current folder. A bare backslash escapes the next character, so `.\file.txt` becomes `.file.txt`. Quote names with spaces, as in `cat "./project notes.txt"`.

The bundled OpenSSH client uses the Windows profile as its home by default. The portable package sets `db_home: env windows` in its own `etc/nsswitch.conf` so clients that look up the account directory agree with Bash’s `$HOME`. A custom HOME takes precedence. The Windows and WSL installations have separate homes.

Use forward slashes for relative paths in BAASH. For example, `./example.pem` names a file in the current folder. Bash reads an unquoted `.\example.pem` as `.example.pem`.

On the first launch, the MSYS2 account lookup can misread accented characters in a profile path. If SSH reports an unexpected home directory, compare the two paths.

```sh
printf 'Shell home   %s\n' "$HOME"
perl -e 'print "Account home ", (getpwuid($<))[7], "\n"'
```

If the paths disagree, use the Windows OpenSSH client from PowerShell or run `/c/Windows/System32/OpenSSH/ssh.exe` from BAASH if installed there. Verify the server’s fingerprint through a trusted channel before accepting a new host key.

## Terminal profiles

Ridge is the default shell theme. It uses an orange path and cobalt selection. To restore the ice-blue Glacial theme, run `BAASH_THEME=glacial baash` inside BAASH. Use `baash --doctor` to find your config, then edit `[appearance]` as shown in the [settings guide](GUIDE.md#save-settings). Run `baash --settings` and open a fresh session. To keep Bash’s own completion list while retaining other menus, set `BAASH_TAB=bash`. Run `unset BAASH_TAB` to reset.

For a new Windows Terminal profile, point the command line at the package’s top-level `baash.exe`. Choose the [Ridge scheme](../brand/palettes/ridge.json) or [Glacial scheme](../brand/palettes/glacial.json) to match the shell. See [Windows Terminal setup](https://baashell.com/docs/profiles/#windows-terminal) for scheme import, WSL and desktop shortcuts. Existing profiles are untouched. Your terminal controls opacity, fonts and blur.

Ridge and Glacial use solid menus and adaptive previews. Widen the window to at least 80 columns and use Ctrl-O inside a menu to toggle its preview. For a terminal background launch with `BAASH_MENU_BG=terminal baash`. Plain and vanilla modes are available with `baash --plain` and `baash --vanilla`.

Some consoles deliver a resize on the next key. If the menu still shows the old width, press Tab and check the highlighted row before inserting. The console can consume that key while redrawing. Ctrl-G cancels and Ctrl-L clears the display.

## Working across shells

Use `cd '/c/Program Files'` or `cd "$(cygpath -u 'C:\Program Files')"`. Use `cygpath -aw .` to copy a Windows path. To open the current directory in Explorer, run `explorer.exe "$(cygpath -aw .)"` if Explorer is on PATH. Use `MSYS2_ARG_CONV_EXCL='*' cmd.exe /d /c ver` for native switches that look like paths. MSYS2 can translate POSIX-looking arguments to native paths. [Path conversion](https://www.msys2.org/docs/filesystem-paths/) describes selective exclusions.

The app adds its own Unix tools to this process's PATH. It includes stock Bash and sh for existing scripts, Git, make, patch, SSH clients, rsync, curl, jq, find, grep, sed, awk, coreutils, archives, less, nano and Vim. Project commands still require the tools your project uses. Run `type -a git` to see which version wins. Do not add the internal usr/bin directory to the system PATH, mix runtime DLLs, or copy just the executable.

Bash syntax stays active for `-c`, normal input and unflagged files. Use LF for Bash files. To convert a copy, run `dos2unix -n input.sh converted.sh`. Use `baash --script run file.baax` for BAASH Script and `baash --script prompt` for its separate prompt. See docs/SCRIPT.md for the implemented subset. Reports read data relative to the invocation directory. Imports resolve next to the importing file.

## Your files

The launcher preserves an existing HOME or uses USERPROFILE. Default interactive Bash reads ~/.bashrc and can save ~/.bash_history. Use `baash.exe --private` to skip automatic startup files and history, or `--norc` to skip the interactive rc file only. Structured SQLite history is off by default. To enable it, set `history = true` at the top of your config, or run `baash --init` if no config exists. It stores eligible commands in plaintext. Check `baash --doctor` and `baash --settings`. Keep your home on private local NTFS storage. History opens and saves synchronously on Windows. A slow or offline drive can delay the prompt. Standard config and data live under ~/.config/baash and ~/.local/share/baash unless XDG paths override them.

For upgrades, extract into a fresh sibling folder. Verify the new executable, then switch any shortcut. Return to the earlier folder for rollback. To uninstall, close all sessions and remove the extracted directory. User history and settings outside it remain.

## Compatibility

This build uses the MSYS2 POSIX environment and its bundled runtime. Windows file locking, permissions, case sensitivity, process startup costs and console signals can differ from Linux. A pinned parent directory may resist renaming during Script preview. MSYS emulated symlinks are understood by the bundled tools. Native Windows applications can see a different representation. Development packages are unsigned. See REVISION, docs/RELEASE.md, COPYING, licenses and usr/share/licenses.
