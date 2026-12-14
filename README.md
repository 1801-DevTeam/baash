# BAASH

**Bourne Again Again SHell** · 0.2.0 · GNU Bash 5.3.20

BAASH adds a searchable Tab menu, syntax highlighting and Unicode history
suggestions to Bash's interactive editor. This Linux preview installs as
`baash` alongside your usual shell. It keeps Bash's parser, execution engine,
startup files and history format.

## Try it

### Find a completion

Start `baash`, type `echo /usr/` and press **Tab**. Type `bin` to narrow
the list and choose `/usr/bin`. **Enter** inserts the path. Press **Enter**
again to run the command. A unique match completes immediately. If all matches
share more text, Tab expands that prefix first. Press Tab again for the menu.

| While the menu is open | Action |
| --- | --- |
| Type printable ASCII | Match characters in order, ignoring ASCII case. For example, `ckt` matches `checkout`. |
| Tab, Down or Ctrl-N | Next result |
| Shift-Tab, Up or Ctrl-P | Previous result |
| Backspace | Remove one filter character, or close an empty filter |
| Enter | Insert the selected match using Bash quoting rules |
| Esc or Ctrl-G | Close without inserting a match |
| Ctrl-C | Cancel the command |

The menu uses the completions Bash already provides, including functions
registered with `complete`. It shows up to five rows and preserves the
provider's order. It falls back to Readline on constrained terminals, for
sets over 4,096 entries or when a candidate cannot be displayed safely in
full. Use a terminal at least 32 columns wide and five rows high. A custom
Tab binding takes precedence. Vi mode keeps the original completion behavior.

### Recall a command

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

Set any of these variables at the prompt or in your existing Bash startup file.
Changes take effect on the next prompt. Unset the variable to restore its default.

```sh
BAASH_SUGGESTIONS=0
BAASH_HIGHLIGHT=0
BAASH_MENU=0
```

Use `baash --vanilla` to skip all enhancements and the BAASH key bindings.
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
History lookup stays in memory. Configured Bash completion functions can still
run external programs when you press Tab, as in stock Bash.

The editor searches the latest 2,000 entries for the most recent longer
prefix match that fits. Suggestions require at least two input bytes,
a printable single line and enough columns for the entire suffix. In a UTF-8
locale, the editor measures terminal cells for accents, wide characters and
standalone emoji. Malformed input, control characters, directional overrides
and complex sequences with invisible joiners are excluded. Terminal fonts
can differ in how they render emoji.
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

### 0.2.0 results on Ubuntu WSL, x86-64

On 2026-12-14 all 33 BAASH tests and the tmux screen checks passed.
Across 86 upstream test groups using the same executable name, the extra
fixture differences were the BAASH version banner and the new
`--vanilla` option. The stock and fork runs both differed from fixtures
in `execscript`, `glob-test`, `intl`, `printf`, `read` and `test`.
These include trap output ordering, locale availability, numeric formatting,
timeouts and file tests. This is a comparison on one host. It does not
establish compatibility on other platforms or terminal emulators.

### Performance snapshot

Measured on Ubuntu WSL, x86-64 on 2026-12-14. Lower times mean less waiting.

| Shell | First prompt, median | Key echo, median | Key echo, p95 |
| --- | ---: | ---: | ---: |
| GNU Bash 5.3.20 | 3.22 ms | 0.192 ms | 0.327 ms |
| BAASH 0.2.0 | 3.33 ms | 0.194 ms | 0.316 ms |
| BAASH with 2,000 history entries and no match | 3.50 ms | 0.217 ms | 0.434 ms |
| Fish 4.2.1 | 10.29 ms | 0.339 ms | 0.590 ms |

[The benchmark](interactive/bench.py) randomizes the case order and discards
two warm-ups per case. Each row covers 40 fresh launches and 960 keystrokes.
It uses temporary homes without user configuration and empty histories except
where indicated. Fish uses `--no-config` and a small prompt function. The Fish
binary and its PCRE library came from locally extracted Ubuntu packages.

Prompt timing includes PTY creation, process startup and waiting for the
prompt marker. Key timing measures the round trip from writing a letter to
seeing its first echo after `echo `. These measurements include OS scheduling.
They exclude terminal painting, subsequent asynchronous updates and the cost
of running completion providers. Small differences can vary between runs.

```sh
python3 interactive/bench.py --baash ../baash-build/baash --bash /bin/bash --fish /usr/bin/fish --runs 40
```

Omit `--fish` if unavailable. Use a stock build of the same upstream revision
for the closest comparison.

## Source and licence

Forked on 2026-12-14 from [GNU Bash on Savannah](https://git.savannah.gnu.org/cgit/bash.git/)
at `9c465866b7d849378369ef700cbe2965aa9691e3`. The branch `main` carries
BAASH changes. The upstream tags retain their original meaning.

- [baash.c](baash.c) handles prompt checks, history matching and key bindings.
- [interactive/lexer.h](interactive/lexer.h) classifies input without evaluating it.
- [Completion menu](lib/readline/baash-menu.h) filters the existing match list.
- [Bundled Readline](lib/readline/display.c) draws styles and suggestions in
  its display buffers. The editable line changes only on acceptance.

BAASH is distributed under [GPL-3.0-or-later](COPYING). The original
[GNU Bash README](README), notices, manuals and test suite remain in the tree.
