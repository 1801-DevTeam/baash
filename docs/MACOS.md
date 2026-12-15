# BAASH on macOS

To build BAASH on your Mac, start with the [macOS guide](https://baashell.com/#macos). The archive instructions below describe development packages. See [preview downloads](https://baashell.com/#install) for current builds. See [native test results](RELEASE.md) for platform coverage. The compiler targets macOS 13 or later. A deployment target alone cannot establish compatibility. Script plans require readable directories on macOS to identify working directories.

## Run alongside your current shell

Choose universal for a shared copy, arm64 for Apple Silicon or x86_64 for Intel. Keep the matching .sha256 file beside the archive. From the download directory substitute the actual name below.

~~~sh
archive=baash-REVISION-macos-universal.tar.gz
shasum -a 256 -c "$archive.sha256" &&
tar -xzf "$archive" &&
cd "${archive%.tar.gz}" &&
./baash --private
~~~

Type `exit` to leave. Try the report from the extracted directory.

~~~sh
./baash --script test examples/script/report.baax
./baash --script run examples/script/report.baax --inventory examples/script/inventory.json --as-json
~~~

Use `./install.sh` for `~/.local/bin/baash` and `./uninstall.sh` to remove that managed binary. Set `BAASH_PREFIX` to the same absolute prefix for both commands if you prefer another location. Neither script uses sudo, edits profiles, replaces Bash or enrolls a login shell. A receipt beside the binary protects unrelated or modified installs. To upgrade, keep the old archive and run the new installer. To roll back, run the old installer again. Keep config and history backups separately.

Run `~/.local/bin/baash` normally to read your Bash startup files. Zsh settings do not automatically carry over. An interactive Bash shell can save `~/.bash_history`. SQLite history is separate and off by default. To enable it, set `history = true` at the top of your config, or run `baash --init` if no config exists. Use `baash --private` to skip startup files and automatic history. This also suppresses history suggestions. Config and data follow XDG_CONFIG_HOME and XDG_DATA_HOME, defaulting to ~/.config/baash and ~/.local/share/baash. Use physical paths from `pwd -P` in reviewed project overrides.

## Terminal profiles

Ridge is the default shell theme. It uses an orange path and a cobalt selection. Set `theme = "glacial"` under `[appearance]` to restore the ice-blue prompt and mint selection. See [save settings](GUIDE.md#save-settings) for all theme and preview options.

The optional Solid and Glass presets set terminal colors, geometry or padding, and Option handling. Start BAASH explicitly in that profile. Glass requests 88% window opacity. Both shell themes use opaque menus by default. Try `BAASH_MENU_BG=terminal baash` to inherit the terminal surface. Choose Solid for busy desktops or reduced transparency.

Development archives include a `presets` directory. For a source build, run this from the source root using Python 3 and a fresh output directory. In the table below, use that directory in place of `presets`.

```sh
mkdir "$HOME/baash-presets" &&
python3 macos/presets.py "$HOME/baash-presets"
```

For the older palette, use `python3 macos/presets.py "$HOME/baash-glacial-presets" glacial` with a separate output directory.

| Terminal | Opt-in setup |
|---|---|
| Terminal.app | Import the .terminal file from presets/Solid or presets/Glass in Settings, Profiles. Open that profile separately. On a multilingual layout, leave Option as Meta off if you need it for typing. Use Esc then f for word acceptance. |
| iTerm2 | Copy presets/BAASH-iTerm2.json to ~/Library/Application Support/iTerm2/DynamicProfiles/ under a fresh filename. Choose either BAASH profile. Remove that copy to undo. |
| Ghostty | Load the selected ghostty.conf using config-file in a dedicated config. Retain the terminal's own TERM and terminfo. |
| Kitty | Use kitty --config /absolute/path/to/kitty.conf for one window. |
| WezTerm | Use wezterm --config-file /absolute/path/to/wezterm.lua start for a separate session. |

Keep the terminal's terminfo available to system ncurses, including across SSH. If a custom TERM has no entry, try `TERM=xterm-256color ~/.local/bin/baash` for that invocation. Apple Terminal uses indexed colors unless `COLORTERM` advertises `truecolor` or `24bit`. `NO_COLOR` and `--plain` remain available.

Tab completes with Bash. A second Tab opens the picker for ambiguous matches when the prefix can’t grow. Set `BAASH_TAB=bash` to keep Readline’s own completion list, or run `unset BAASH_TAB` to reset.

At 108 columns, type `echo draft` and press Ctrl-X then n. Move with Tab, toggle preview with Ctrl-O, narrow to 40 columns and widen again. Ctrl-G should keep the draft. Enter inserts a menu item for review. A second Enter executes. Right or Ctrl-F accepts a suggestion. Ctrl-X then o opens the system Vim with an unlinked scratch file. F2 accepts and F3 cancels. Use Fn with the function keys on keyboards that reserve the media row, or use :BaashAccept and :BaashCancel. Interrupt `sleep 20` with Ctrl-C and check `echo $?` for 130. Repeat with `NO_COLOR=1` to check plain input.

## Private Homebrew tap

Keep `baash.rb` and its matching archive in `~/Downloads`. Homebrew runs the formula in a clean environment. A private local tap avoids a public download URL. Run from a fresh tap path, with no other BAASH on PATH.

~~~sh
(
  set -eu
  cd "$HOME/Downloads"
  archive=$(sed -n 's|.*~/Downloads/\([^"]*\.tar\.gz\)".*|\1|p' baash.rb)
  test -n "$archive"
  shasum -a 256 -c "$archive.sha256"
  tap="$(brew --repository)/Library/Taps/fibonoir/homebrew-private"
  test ! -e "$tap" || { echo "Existing tap. Stop and inspect $tap."; exit 1; }
  mkdir -p "$tap/Formula"
  cp baash.rb "$tap/Formula/"
  git init -q "$tap"
  git -C "$tap" add Formula
  git -C "$tap" -c user.name=BAASH -c user.email=local@example.invalid commit -qm "Local BAASH formula"
  HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1 brew install fibonoir/private/baash
  HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ANALYTICS=1 brew test fibonoir/private/baash
)
~~~

Find presets and examples under `$(brew --prefix baash)/share/baash`. Remove the formula with `brew uninstall fibonoir/private/baash`. If this local tap contains only BAASH, `brew untap fibonoir/private` removes it. No network remote is set for the tap.

## Rebuild and distribution

Use Xcode command line tools, a native Rust toolchain with Cargo, Python 3.11+ for packaging and tmux for screen checks. From the repository root run `sh macos/build.sh "$PWD/../baash-build"` with a clean build directory. Use a short path without spaces for building. The build directory must be outside the source tree. From a vendored source archive set `CARGO_HOME` to its absolute `.cargo` directory and `CARGO_NET_OFFLINE=true`, and run from the source root. The build uses the system SDK libraries, bundled Readline, libgit2 and SQLite. No Homebrew runtime is intended.

The preview binaries have ad hoc signatures for integrity testing. They have no verified publisher identity or notarization ticket. Gatekeeper can block downloaded copies. Use the reviewed source build if blocked. Leave system protections enabled. For future distribution, sign the final Mach-O with a Developer ID Application certificate, hardened runtime and secure timestamp, verify every slice and submit a supported ZIP using notarytool. Inspect the result and test a quarantined download on a separate Mac. For an installer, use Developer ID Installer and staple the ticket to the supported outer container. A raw executable cannot carry a stapled ticket. No certificate, enrollment purchase or submission is part of this private build.

See Apple's [signing guidance](https://developer.apple.com/documentation/security/resolving-common-notarization-issues) and [notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).
