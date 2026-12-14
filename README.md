# BAASH

**Bourne Again Again SHell** · 0.1.0 · GNU Bash 5.3.20

BAASH adds syntax highlighting and history suggestions to Bash's interactive
editor. It installs as `baash` alongside your usual shell. This first Linux
preview keeps Bash's parser, execution engine, startup files and history format.

## Try it

Run `baash`, enter `echo hello from BAASH`, then type `echo he` at the
next prompt. The rest of the line appears in dim italics if your terminal
supports them.

| Key | At the end of a line with a visible suggestion |
| --- | --- |
| Right or Ctrl-F | Insert the whole suggestion without running it |
| Alt-F (or Esc then F in lowercase) | Insert through the next space-delimited word |
| Ctrl-_ | Undo the last insertion |
| Enter | Run only the text you typed or accepted |

These shortcuts use Emacs editing mode. Inside a line they keep normal
Readline movement. Existing custom bindings take priority. Vi mode keeps
highlighting and its usual movement keys, with suggestions off.

## Build and install

Use Linux or WSL with a C compiler, GNU Make and terminal development
libraries. On Ubuntu the packages are `build-essential` and `libncurses-dev`.
Keep the bundled Readline enabled. From the repository root, build outside
the checkout.

```sh
mkdir -p ../baash-build
cd ../baash-build
../baash/configure --prefix="$HOME/.local" --without-bash-malloc
make -j4
./baash --version
./baash
```

Type `exit` to return to the original shell. From the build directory,
`make install` installs only `$HOME/.local/bin/baash` with that prefix.
`make uninstall` removes it. No change to your login shell is required.

## Control the editor

Set either variable at the prompt or in your existing Bash startup file.
Changes take effect on the next prompt. Unset the variable to restore its default.

```sh
BAASH_SUGGESTIONS=0
BAASH_HIGHLIGHT=0
```

Use `baash --vanilla` to skip both enhancements and the BAASH key bindings.
This still loads the usual Bash startup files. To try it without your profile,
Bash configuration, input bindings or saved history, run

```sh
HISTFILE=/dev/null INPUTRC=/dev/null baash --noprofile --norc
```

A nonempty `NO_COLOR`, `TERM=dumb`, POSIX mode, secondary prompts, and
`read -e` suppress decorations. Highlighting distinguishes command positions,
quotes, variables, operators and comments. It uses a small lexer, so
nested expressions and unusual redirects can be coloured imperfectly.
Colour does not indicate whether a program exists or is safe to run.

### History and privacy

BAASH uses the current Bash history list, including any commands loaded from
`~/.bash_history`. It can display previous commands while you type. Disable
suggestions before screen sharing if your history contains private information.
There is no second history database, network call or background service.

The editor searches the latest 2,000 entries for the most recent longer
prefix match that fits. Suggestions require at least two typed characters,
a single printable ASCII line and enough room for the entire suffix.
Leading spaces and `set +o history` suppress them. The 4,096-byte decoration
limit does not limit the commands Bash can execute. A rapid sequence of
terminal resizes can temporarily suppress a suggestion until the next prompt.

## Verification

Run the following from the source directory after building as above. The
first suite uses Python 3 and a temporary home. The second runs a private
tmux server to inspect screen cells and cursor positions after resizing.

```sh
python3 interactive/test.py ../baash-build/baash
python3 interactive/test_resize.py ../baash-build/baash
```

Run `make tests` from the build directory for Bash's upstream suite.
Inspect the printed diffs even when Make returns success. The fixtures
assume the name `bash` and GNU's original usage text. To compare behavior,
run the same suite against stock Bash in the same environment with both
test binaries named `bash` in separate directories. Preserve the originals.

### 0.1.0 results on Ubuntu WSL, x86-64

On 2026-12-14 all 18 BAASH tests and the tmux resize scenario passed.
Across 86 upstream test groups using the same executable name, the extra
fixture differences were the BAASH version banner and the new
`--vanilla` option. The stock and fork runs both differed from fixtures
in `execscript`, `glob-test`, `intl`, `printf`, `read` and `test`.
These include trap output ordering, locale availability, numeric formatting,
timeouts and file tests. This is a comparison on one host. It does not
establish compatibility on other platforms or terminal emulators.

## Source and licence

Forked on 2026-12-14 from [GNU Bash on Savannah](https://git.savannah.gnu.org/cgit/bash.git/)
at `9c465866b7d849378369ef700cbe2965aa9691e3`. The branch `main` carries
BAASH changes. The upstream tags retain their original meaning.

- [baash.c](baash.c) handles prompt checks, history matching and key bindings.
- [interactive/lexer.h](interactive/lexer.h) classifies input without evaluating it.
- [Bundled Readline](lib/readline/display.c) draws styles and suggestions in
  its display buffers. The editable line changes only on acceptance.

BAASH is distributed under [GPL-3.0-or-later](COPYING). The original
[GNU Bash README](README), notices, manuals and test suite remain in the tree.
