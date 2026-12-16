# BAASH development verification

## Ridge and completion defaults

**15 December 2026, source revisions `a55ec1ba` and `2a3e5bd9`.** New builds use Ridge with opaque menus. An explicit theme or a custom prompt still takes precedence. The first Tab uses Bash completion. Press Tab again without editing to browse unresolved choices. [Theme settings](GUIDE.md#try-a-theme) and [completion preferences](https://baashell.com/docs/keyboard-shortcuts/#tab-completion) describe the alternatives.

Ubuntu WSL and the Arch library set under WSL each passed 180 automated tests and five tmux screen scenarios. The Rust Core consumer passed. Comparison across 86 GNU groups showed differences in paths, version, banner and usage text. The WSL profile also passed a nested path test and a Glacial configuration override. Both macOS preset styles were generated and checked for five terminals. The native macOS results below cover the earlier build.

## Native macOS private development

**Build c6aae7c3dd79, 14 December 2026.** This is a private development build based on the Windows branch at `ff0c1089610a`. Use the archive's REVISION to identify the checkout. The rc.2 banner is unchanged. Read [Mac usage](MACOS.md). The [native run](https://github.com/1801-DevTeam/baash/actions/runs/49405090797) includes both architectures. Read the individual steps together with the separate package checks below.

**M01 · Runtime.** Compiled natively on standard macOS 15 Apple Silicon and Intel runners. Compile with `sh macos/build.sh "$PWD/../baash-build"`. Inspect `lipo -archs`, `otool -l`, `otool -L` and `codesign --verify --all-architectures --strict`. Both Mach-O slices target 13.0 and link only system libraries and frameworks. The deployment target does not demonstrate behavior on macOS 13 or 14. GNU Bash 5.3.20 retains bundled Readline, the locked Rust engine and embedded SQLite and libgit2.

Script pins readable directory descriptors and rechecks identity before changes. A swapped directory must fail. Resolving Darwin's `/var` and `/tmp` aliases in SQLite ancestors fixed a missing history database. The data directory and database still reject symlinks. The unlinked Vim draft uses `/dev/fd` and the system Vim. Test accept, cancel, changes to multiple lines and character boundaries with `interactive/test_engine.py`. Private forked lookups mask SIGCHLD. Late cancellation initially fired a user's child trap. The shell now filters only its own marked worker. The stopped child, pending input, resize, timeout, retry and real user job cases exercise the boundary. Darwin permits 40 ms for optional history reads and 300 ms for writes after lost entries on a loaded Intel VM. SQLite's lock wait stays at 3 ms. Slow storage can still produce a skipped write warning.

**M02 · Compatibility.** Run `python3 -B macos/compare.py /path/to/baash /bin/bash` and repeat with the reference from `sh macos/stock.sh "$PWD/../reference"`. Each compares exit status, stdout and stderr in 17 workflows with Apple's shell and upstream Bash 5.3.20 from `9c465866`. These cover traps, a background wait, failed pipelines, binary output, arrays, heredocs and log aggregation. They are a sample of Bash behavior.

On each architecture 150 Python tests passed, with four exclusions for Linux leases, procfs and Ubuntu integrations. The Rust Core consumer, four tmux scenarios and the 200-command history stress test also passed. The Python total covers 31 Script, 13 process, 57 engine, 37 editor, eight project, three worker and one Node test. Real Git changes selected a Node test, deletion withdrew it, and an untrusted pretest stayed inert. The operator scenarios cover plan review, failed stages, cancellation and explicit retry. The native jobs ran macOS 15.8.3 with Rust 1.100.1.

**Earlier failure cases.** On build b52f851fcd7c an Intel worker timed out before creating the first history table. [The stress test](https://github.com/1801-DevTeam/baash/actions/runs/49403788393) recorded a skipped write at 77.2 ms. The revised path budgets 300 ms for a commit and gives the previous worker up to four milliseconds inside the existing deadline to retire before another background request. A stalled volume can still cause a skipped write. Optional shell history is unsuitable as an audit log. Back-to-back tests now verify 200 commands in order across ten disposable homes. The 60-worker load fixture uses the running Python interpreter without site initialization, preserving its two-second per-child deadline. An Intel Homebrew dependency tried to compile OpenSSL and timed out. The corrected test uses checksum-pinned tmux, libevent core and utf8proc. None is needed by BAASH at runtime.

The same candidate passed 176 cases and five tmux screen scenarios on each of Ubuntu WSL and the Arch bootstrap libraries under WSL. These included the Laravel, Maven, Cargo and Node examples and Bash, Zsh, Fish and PowerShell adapters. The vendored source passed the Rust Core consumer offline. On Windows x64 an isolated incremental MSYS2 rebuild passed the import check on 533 binaries, 12 paired Bash cases, Script and project checks, and ConPTY preview, resize, draft, interrupt and opt-in history tests. A stale copy of the pre-fix ConPTY harness initially failed a deferred resize. The current Windows harness passed. No clean-machine Windows certification is implied.

**M03 · Performance.** Raw [ARM64](measurements/macos/c6aae7c3dd79/arm64) and [Intel](measurements/macos/c6aae7c3dd79/x86_64) results. Same VM and matched reference within each column. Each pair is median / p95. Timing includes PTY transport and host scheduling.

| Metric | Apple Silicon | Intel |
|---|---:|---:|
| Bash startup, ms | 5.94 / 16.24 | 26.24 / 43.15 |
| BAASH startup, ms | 9.00 / 19.81 | 45.43 / 60.84 |
| Bash key echo, µs | 65.06 / 157.12 | 190.87 / 678.84 |
| BAASH key echo, µs | 75.67 / 157.54 | 199.01 / 588.78 |
| Echo with 2,000-entry miss, µs | 86.27 / 206.71 | 256.28 / 1,201.07 |
| Opaque preview change, µs | 153.19 / 413.62 | 395.48 / 644.01 |
| Inherited background preview change, µs | 158.50 / 275.71 | 433.06 / 1,862.96 |
| 100k history, ms | 10.38 / 11.08 | 49.68 / 101.58 |
| Median idle RSS, BAASH / Bash in KiB | 5,080 / 2,880 | 3,018 / 1,638 |
| Combined idle CPU delta, BAASH / Bash in seconds | 0.00 / 0.00 | 0.00 / 0.00 |

Use `interactive/bench.py` for 30 clean launches to a fixed prompt and 720 key echoes per case. The 2,000-entry miss uses Bash history. `interactive/bench_menu.py` measures 100 navigation events per background. `interactive/bench_history.py` times 30 fresh processes finding the oldest match in a warm 100,000-row SQLite fixture. The command includes process startup. No controlled cold-cache measurement was made on macOS. `macos/idle.py` samples ten PTYs per shell for 60 seconds with BSD ps. RSS includes shared pages. A zero CPU delta means below the sample's resolution.

The 10 ms startup median target was met on ARM alone. Clean echo p99 was 0.222 ms on ARM and 1.535 ms on Intel. The 2,000-entry Intel case reached 7.194 ms p99, over the 2 ms target. Both missed the 10 ms history p95 goal. The slowest searches took 11.20 ms and 103.26 ms. Previous [b52f851fcd7c measurements](measurements/macos/b52f851fcd7c) had 19.99 ms Bash startup and 27.74 ms BAASH startup on Intel with a 54.71 ms search p95. Compare each set with its own local Bash reference. VM performance varied considerably. These runs cannot establish the cause of the variance or measure physical keystrokes, configured logins or compositor latency.

To separate scan cost from output volume, alternate newest and oldest prefixes with 100 results each. The oldest prefix scans about 99,000 extra rows. On ARM median child CPU rose from 5.74 to 9.54 ms. On Intel it rose from 23.90 to 62.52 ms, while wall time rose from 34.45 to 73.65 ms. The oldest lookup adds measurable CPU work even with equal output. The recent match already exceeds the 10 ms budget on this Intel VM. Further work needs separate timings for process startup and scanning. The earlier history optimization deferral remains in effect.

**M04 · Private packaging.** [Universal assembly and ARM Homebrew](https://github.com/1801-DevTeam/baash/actions/runs/49405090797) and [Intel universal test](https://github.com/1801-DevTeam/baash/actions/runs/49408149659). The universal job checked the embedded Git revisions, combined the two slices with lipo and ad hoc signed the result. A separate local check verified all 319 manifest entries per archive, executable modes, the two CPU headers, minimum system and individual archive hashes. Both slices matched the original bytes outside the signature regions. Run `sh macos/lifecycle.sh path/to/package.tar.gz` in the matching checkout with its sidecar to test installation in a disposable home. The symlink replacement attempt failed as intended. A second install and uninstall preserved system Bash, startup files and history. ARM → universal → ARM restored the original binary. Homebrew ignored an environment variable in the first test. The local tap now uses a matching file directly in Downloads. In both native environments Homebrew installed the universal build, exercised arithmetic and the report fixture, then uninstalled it. On Intel the universal archive also passed a Terminal.app launch, both output channels and exit codes against the Apple shell, all 31 Script tests and 13 process tests. The developer build has no Developer ID signature, notarization or quarantined-download verification.

**M05 · Terminal integration.** An initial Intel probe sometimes read the draft echo before the menu frame. The revised probe waits for preview text before checking the frame. The Intel desktop run is marked failed because a separate 300,000-byte pipe-pressure fixture exceeded its four-second deadline. Its six window checks passed. The same pressure test had passed in the matrix and the universal test. The [fresh Intel rerun](https://github.com/1801-DevTeam/baash/actions/runs/49409863570) used the suite's Python interpreter for that workload, keeping the byte counts and four-second deadline. All 150 cases and another 200 ordered writes passed. The [ARM desktop check](https://github.com/1801-DevTeam/baash/actions/runs/49405751772) and [Intel desktop check](https://github.com/1801-DevTeam/baash/actions/runs/49408383163) each opened Terminal.app, iTerm2 and Ghostty in both Solid and Glass. An interactive command verified a real tty and a failing pipeline. A nested PTY used that app's terminal capabilities, wrote output to its window and exercised Glacial selection, 108 → 40 → 108 columns, preview toggle, insertion, cancellation, draft restoration, interrupt status 130 and NO_COLOR. Ctrl-C and the next line need separate prompt synchronization. Real tmux 3.5a with utf8proc checked screen cells separately. Terminal.app uses indexed colors without a truecolor advertisement. AppKit decoded all 21 colors for each profile and checked background alpha.

Kitty loaded both configs and verified the background and opacity with its own parser. WezTerm loaded both with show-keys. Both applications failed to create an OpenGL pixel format on both hosted architectures, including WezTerm's software fallback. Neither window is verified. Physical Option layout, window resizing by hand, compositor appearance, screen readers and reduced transparency still require desktop observation. See the [walkthrough](MACOS.md#glacial).

To reproduce, first confirm remaining included compute and storage, repository privacy and the runner prices. Push the chosen revision to `macos/verify-both` only when authorized. After both private archives upload, `macos/verify-terminals` and `macos/verify-intel` run desktop and tmux checks on those same slices. `macos/verify-universal` repeats assembly from that build if necessary. Those branches are explicit CI triggers. Push `macos/verify-installed` to test the resulting universal archive on Intel and `macos/verify-fixtures` to repeat the Intel suites on an unloaded runner. The checks compare the source revision and binary inputs. Download artifacts promptly as retention is one day. Keep the matching source offline. No releases or public tap were created.

## Windows x64 private development

The first Windows build at 025ddcd6 and the compatibility fixes at 703f0a2a derive from 3542c5555551. Windows 11 x64 build 26300, MSYS2 runtime 3.6.12, GCC 16.2, MSYS Rust 1.100.1, bundled Readline and ncursesw. The development banner retains rc.2. Identify the package with REVISION. This earlier Windows build defaulted to Glacial with opaque menus. See [Windows usage](WINDOWS.md).

**W01.** The MSYS compiler and Rust toolchain target the same Cygwin ABI. This allowed the existing fork, parser, job control, Readline hooks, Script, SQLite and libgit2 to stay together. The native entry uses kernel32 and forwards the original Unicode command tail. MSYS globbing alone expanded a literal star or lost embedded quotes. The shell now reads the Windows vector for launcher invocations. Nested POSIX invocations retain POSIX argv. The application adds its tools to PATH only for this process tree.

MinGW or MSVC alone would require implementing Bash's POSIX process and terminal layer separately. Git Bash alone cannot supply this fork's custom Readline hooks. Cygwin is a plausible alternative if automatic native path conversion becomes a liability. The [MSYS environment](https://www.msys2.org/docs/environments/) and [path rules](https://www.msys2.org/docs/filesystem-paths/) fit the current mix of Unix and Windows programs. Do not mix DLLs from different roots.

**W02.** Run `python windows/check.py PATH_TO_EXTRACTED_BAASH` from Windows. The 12 paired cases compare stdout, stderr and status with the packaged stock Bash 5.3.20. They include arrays, aliases, a failing middle stage, wait, traps, heredocs and NUL bytes. The smoke test also uses Windows paths, empty and quoted values, Unicode, a Git project, a native command, a report, a deadline, B1101 and [0,17,0]. A separate Git for Windows linked checkout with spaces returned the branch and picked the modified Node test. Script check, test, format, inventory and imported rows ran with system-only PATH. Use the existing test_script.py and test_process.py under MSYS Python for broader coverage. With ACL-enabled NTFS and winsymlinks:sys, all 31 Script and 13 process groups passed. Windows can prevent renaming a pinned directory before apply. Tests check refusal and retained contents in that case.

**W03.** `python windows/terminal.py PATH_TO_EXTRACTED_BAASH` uses pywinpty and pyte on the test host. ConPTY showed the default Glacial menu at 111 columns. Ctrl-O toggled the preview, resize to 52 and back restored it, Ctrl-G preserved an edited draft, and the project picker displayed the npm action. Interrupting sleep returned 130. In a disposable home the database appeared only after --init, saved the command and excluded a private invocation. Inherited terminal backgrounds and actual compositor blur depend on the terminal. An astral character in a history suggestion exposed a split UTF-16 surrogate pair. The Windows width path now counts the pair together.

Warm Windows process creation through `-c true` on the first staged package measured 23.16 ms median for direct stock Bash and 37.54 ms for BAASH including its launcher, 12 measured samples each. A busy run also reached 455 and 873 ms respectively. ConPTY via pywinpty recorded about 15 ms median for 24 character echoes including transport. These figures are distinct from the Linux PTY tests. The Linux performance budgets are not demonstrated on Windows. The branch walk and opt-in history reads and writes are synchronous on Windows. Busy or remote storage can delay the prompt. Private picker workers block SIGCHLD during their request, use a pipe and start a minimum 180 ms reply budget after fork. Windows process creation can still delay cancellation. Script defers reaping until capture pipes close because waitid with WNOWAIT is unavailable.

**Windows follow-up.** In d0ba877c Readline rechecks the size before handling menu keys. In ConPTY four switches from 111 to 52 columns and back showed the full border and correct preview visibility. The test verifies Tab selection after each redraw. A resize event can be deferred until input, which can consume the first Tab. Check the selection before inserting. On this host the MSYS PTY benchmark measured 30.18 ms median key echo for both Bash and BAASH across 288 samples each, with 30.20 ms for BAASH with 2,000 history entries. Opaque Glacial preview navigation measured 30.67 ms median and 31.62 ms p95 over 100 Tab presses. These include the PTY and scheduler. On a busy host a forked writer occasionally skipped an entry. The local synchronous path passed the disposable ConPTY history and privacy check.

**W04.** The private x64 package uses the d0ba877c shell. The build runs Windows Python, the pinned MSYS2 packages and offline vendored Rust crates. It checks imports of 533 PE files, including optional Perl modules. The initial scan caught missing GDBM DLLs. The offline source copy now retains cc's src/target module. After correcting that exclusion, the independent SDK build resumed from configuration. Its stripped shell matched the first SDK build apart from PE timestamp and checksum bytes. Test a new extraction in a path containing spaces and a non-ASCII character. Run windows/check.py and windows/terminal.py against that directory. Only System32 is on the inherited test PATH. Use the example from [the Windows guide](WINDOWS.md). From a fresh package root run `.\baash.exe --private -c "sha256sum --quiet -c SHA256SUMS"` to check the extracted files. The earlier portable folder, this build and the earlier folder again ran the inventory example under one disposable profile with an unchanged config. Copying just the top-level executable must fail with status 126 and an extraction hint.

Windows MSYS tests passed 37 editor, 55 engine, 8 project, 31 Script, 13 process and 6 adapter cases. Three platform-specific engine cases and four external-shell adapter cases are excluded from that count. Some Windows runs needed retries under load, including an initial prompt exceeding the PTY test's four-second deadline. Linux checks passed 174 tests and five tmux scenarios each on Ubuntu and with Arch bootstrap libraries, plus the Rust Core consumer. These checks cover one Windows machine. No clean-machine Windows matrix, Windows ARM64, assistive technology or signing verification is claimed.

## Glacial menus

Private development revision `77af3921c22d`, 14 December 2026. Ember and
existing user prompts keep their defaults. The installed RC2 is unchanged.

Run `BAASH_THEME=glacial BAASH_MENU_BG=opaque sh interactive/demo.sh ./baash`
from the package in a truecolor terminal at least 80 columns wide.
Press Ctrl-X n, select Find files and check that the side pane shows the
command and insertion point. Ctrl-O hides the pane. Narrow the terminal to
32 columns, widen it again and press Esc. The draft stays editable.
A filter with no results displays 0/0 and offers Backspace to recover.
Tab matches too wide for the frame use the old list or Readline pager.
Read-only panels keep the full width. Actual window transparency remains
under terminal and compositor control.

The full regression run passed 174 cases and five tmux checks on each
of Ubuntu WSL and the Arch bootstrap libraries. The Rust Core consumer
also passed. The guest and paired Bash results below concern the previous
candidate.

The new PTY cases check both backgrounds, CLI and TOML settings,
ASCII fallback, an inert command substitution, undo, disabled colors and
the preview toggle. The tmux case checks screen cells through resizing,
selection, empty results, UTF-8 history, insertion and interruption.
The solid panel has a calculated 13.4:1 text contrast ratio, 7.3:1 for
muted text and 10.5:1 for the selection. Inherited colors depend on the
terminal backdrop.

From source, run `python3 -B interactive/bench_menu.py "$bin"`.
On Ubuntu WSL, 100 warm moves between two Git flags took 0.41 ms median
and 0.64 ms p95 with an inherited background, 0.36 ms and 0.61 ms with
a solid panel. This measures Tab to changed help bytes at the PTY,
excluding menu discovery and terminal painting. The previous 12.56 ms
history p95 was accepted for now. This update leaves that work deferred.

## Private candidate on 14 December 2026

Executable from adb447f28baa on Ubuntu 26.04 WSL2 x86-64. The version
banner still contains 1.0.0-rc.2. Use the archive's REVISION to identify
the packaging commit. The installed RC2 and its measurements are separate.

The final regression run passed 171 cases per library set, first on
Ubuntu and then with the Arch bootstrap loader. This includes 37 editor,
55 engine, nine RC2, four worker, eight project, 31 Script, 13 process,
ten adapter and four application tests. All four tmux checks passed on
each set. The Rust Core consumer also passed. See [Contributing](../CONTRIBUTING.md)
for test commands and [real applications](#real-project-runners) for
runner fixtures. Each QEMU guest booted its own kernel and passed all
four screen checks and the narrow paste test directly and over local
SSH. These are isolated guests without an external network.

The paired comparison ran all 86 groups in both executables. The complete
log diff contained test paths, build numbers, banner lines and the three
BAASH usage flags. Stock fixture differences described below remain.
The vendored source rebuilt offline. Disposable installation, upgrade,
rollback and uninstall passed. No user setup was changed. The packaging
test also checks local documentation targets after finding missing
source and fixture links in an early binary archive.

### Interactive performance

[Candidate measurements](measurements/candidate-adb447f2.json) use
`bench.py` with 30 warm starts per case, `bench_pending.py` with 100 keys
and `bench_history.py` with a disposable 100,000-entry database on the
Linux filesystem. Echo time excludes later repaint work.

| Measurement | Median | Tail |
|---|---:|---:|
| Clean BAASH prompt | 4.50 ms | 6.28 ms p95 |
| Clean stock Bash prompt | 4.00 ms | 5.38 ms p95 |
| BAASH key echo | 0.21 ms | 0.53 ms p99 |
| Key echo during blocked project lookup | 0.33 ms | 0.82 ms p99 |
| Warm oldest saved match, including process startup | 9.50 ms | 12.56 ms p95 |

The last row exceeds the proposed 10 ms p95. Cold median was 18.01 ms.
Idle resident memory for the history fixture was 9,556 KiB. These
observations are host-specific. The [uncoached comparison](TRIAL.md)
still requires real participants. Keep this development build private.

## Installed 1.0.0-rc.2 baseline

Ubuntu 26.04 on WSL, x86-64, 14 December 2026. Private candidate.
GNU Bash 5.3.20, bundled Readline, Rust 1.93.1 and bundled SQLite.
The stripped executable is 5,240,040 bytes.

## Results

- 33 editor tests, 18 engine tests and 9 RC2 tests passed. The separate
  tmux resize, menu, interruption and draft checks passed.
- A temporary Laravel-shaped project used real PHP with a small Artisan
  stand-in. From a nested directory, the test file ranked first. Accepting
  inserted the command, and a separate Enter ran it. A second running
  shell saw the result and marked the renamed target stale. The stock
  Bash adapter inserted the same choice. A full Laravel application,
  containers and production workloads were outside this test.
- The shipped ASCII matches the approved ram. Checked the default Ubuntu
  prompt, custom PS1, classic, blocks, plain, private, narrow terminals,
  NO_COLOR, greeting, demo, and Fastfetch 2.57.1 in a local test directory.
- Compared 86 upstream groups with the saved stock Bash 5.3.20 baseline.
  New output differences were test paths, build numbers, the BAASH version
  banner and the --plain, --private and --vanilla usage entries. Both
  versions have fixture differences in execscript, glob-test, intl, printf,
  read and test. A zero runner status alone is not proof of parity.

## Measurements

| Case | First prompt median | Key echo median | Key echo p95 | Key echo p99 |
| --- | ---: | ---: | ---: | ---: |
| Stock Bash | 3.66 ms | 0.217 ms | 0.365 ms | 0.451 ms |
| BAASH | 4.20 ms | 0.219 ms | 0.379 ms | 0.474 ms |
| BAASH with 2,000 history entries and no match | 4.17 ms | 0.237 ms | 0.405 ms | 0.583 ms |

Each row covers 40 fresh launches and 960 keystrokes with warm filesystem
caches, a fixed prompt, no startup scripts and no saved structured history.
Timings include PTY setup or first echo. They exclude repaint, user prompt
commands, project menus, external completions and the optional greeting.

A separate 100,000-entry SQLite benchmark took 7.47 ms median and 9.62 ms
p95 across 30 processes searching for the oldest matching command. The idle
shell with that database used 9,164 KiB RSS. These are local observations.

## Reproduce

From the checkout use these commands with an out-of-tree build.

```sh
python3 -B interactive/test.py ../baash-build/baash
python3 -B interactive/test_engine.py ../baash-build/baash
python3 -B interactive/test_rc2.py ../baash-build/baash
python3 -B interactive/test_resize.py ../baash-build/baash
python3 -B interactive/bench_history.py ../baash-build/baash
python3 -B interactive/bench.py --baash ../baash-build/baash --bash /bin/bash --runs 40
```

Use a matching stock build for comparison and test copies both named
`bash` for the upstream suite. Tests use Python 3, tmux and a UTF-8 locale.
The project flow requires CLI PHP. The Ubuntu integration test uses
bash-completion and zoxide.

## Remaining limits

- Wider distributions including Arch, SSH sessions, locales and other
  architectures still need testing. The initial package needs glibc 2.39+
  and libtinfo.so.6.
- Cancelling a menu between terminal reflow and SIGWINCH can leave a stale
  line. Ctrl-L redraws it. The resize test waits for the new layout.
- Git metadata reads a regular .git/HEAD. Linked worktrees may lack a
  branch label. Recent test ranking uses file modification times rather
  than Git state. The project timeline includes nested project folders.
- Prompt branch lookup, on-demand project scans and optional SQLite reads
  and writes are synchronous. Busy writes can be skipped. Cross-session
  updates occur when the project palette or timeline is opened.
- Flag help and stage naming cover a conservative subset of syntax.
  Command names and exit interpretations are hints. Bash supplies the codes.
  Optional structured scripting and a standalone multi-shell library remain
  on the roadmap. Normal Bash syntax is unchanged.

## Prompt reflow

Private development build from 9e725d21 plus the Readline changes, same
Ubuntu toolchain as RC2. Build out of tree per README. Run
`python3 -B interactive/test_resize.py /absolute/path/to/baash`.
On RC2, shrinking the snippet picker and queuing Ctrl-G and Z together left
`earch path` below the draft. The new build preserves `echo draftZ` once,
at column 18, at six widths. Delayed cancellation, Ctrl-C during completion,
wide characters and history insertion passed too. The fix clears from the
first menu row to the end of the display on ANSI terminals.

Repeated under the Arch 2026.12.01 x86-64 bootstrap loader with its libc,
libm, libgcc and libtinfo (verified with the loader's `--list`). Point
TERMINFO at the extracted usr/share/terminfo and wrap the binary with
`$usr/lib/ld-linux-x86-64.so.2 --library-path "$usr/lib" /path/to/baash "$@"`.
This tests Arch libraries with Ubuntu tmux and the WSL kernel. A native
Arch installation remains unverified. The limits above describe RC2.

## Bounded lookups

Linux x86-64 development build on 73c283a9, built as above. Run the
original suites plus `python3 -B interactive/test_workers.py "$bin"`.
The four worker tests and the new 8 KiB bracketed paste test passed with
both Ubuntu and Arch libraries. Existing 60 tests and tmux passed on Ubuntu.
The test stops an isolated worker mid-discovery, types into the draft,
resizes, cancels and retries after a manifest edit. Enter during a pending
lookup leaves the draft unexecuted. A timed-out worker shows an unavailable
message. A file lease exercises a contended HEAD. A CHLD trap and a
background job returning 17 check Bash job isolation.

The single-threaded Linux shell uses one short-lived copy-on-write process
at a time, with a private socket and generation per request. A pending
picker polls the terminal without reading keys. The first key interrupts
discovery. Completed menus retain normal filtering. Each open rechecks
project metadata. Wait budgets are 300 ms for pickers, 5 ms for a branch
and 20/25 ms for SQLite read/write. Missing results omit the branch or
warn on history failure. A stalled child prevents further requests until
reaped. These bounds exclude process setup, OS scheduling, config loading,
Bash completion providers and user prompt hooks. No persistent worker.

On this WSL host, run the two benchmark commands above and
`python3 -B interactive/bench_sessions.py "$bin" "$stock"`. The latter
uses Ubuntu bash-completion and zoxide. Warm clean launch median 3.85 ms,
key median/p99 0.203/0.406 ms, 2k misses 0.219/0.502 ms. Configured first
launch 17.67 ms, subsequent median 17.76 ms. Ctrl-L through the repainted
draft median 0.122 ms. Warm fixed-list Tab p95 0.175 ms. First project
header in a directory of 10k test files took 3.48 ms with the bounded
scan. Separate 100k SQLite lookup median/p95 7.47/8.66 ms. Ten idle shells
per build over 60 seconds had median RSS 7,638 KiB versus 5,502 KiB stock,
zero additional CPU ticks and zero workers at sampling. These first uses
do not establish cold filesystem latency.

## First Script report

Private Ubuntu Linux x86-64 build from d02404d9 plus the Script front end.
Same build commands as RC2 with Cargo's locked dependency versions. No
changes to the installed RC2. Run `python3 -B interactive/test_script.py "$bin"`
and the [development examples](SCRIPT.md#try-the-development-build).
Ten black-box tests passed with Ubuntu and Arch libraries.

The sparse-file fixture includes a hidden Unicode name, a directory,
a symlink, spaces and an exact 100 MB boundary. The projected JSON matches
in-memory rows and decoded data. Equal sort keys retain order. Taking one
row avoids division by zero in a later row. Oversized input and a sort
over the materialization budget fail with B2301. The fixture also tests
a missing directory, duplicate keys, optional fields, nested arrays, raw
numbers beyond binary64 precision, negative sizes and arithmetic overflow.

To reproduce a field failure, copy the example inventory into a temporary
working directory. Change the second size to the string "large" and run
the original inventory.baax by absolute path. Expect status 1, empty stdout
and B2104 with `$[1].size`. Plain, PTY and JSON stderr were tested. A typo
after a print statement prevents the print and exits 2. Module cycles,
unexported names and top-level actions in imported files fail during
checking. Bash startup, aliases, let, byte pipes, ordinary .baax files and
`-c` still use Bash. No Script file is interpreted without explicit opt-in.

## Compatibility and drafts

Ran `sh interactive/compare_bash.sh "$stock_build" "$build" "$new_results"`
with LOCPATH set to the same local locales on both sides. Use a fresh
results directory and inspect the diff. The expected differences make
diff return 1. Both GNU Bash 5.3.20 and the Script-enabled 49bc3558 build
ran 86 groups. Differences between runs were paths, build number, version
banner and BAASH usage flags. The six baseline fixture differences described
under RC2 were shared, including the read timeout cases. The harness
isolates HOME, TMPDIR and stdin and preserves each build's generated files.

With draft and completion changes on 49bc3558, 80 tests (37 editor, 20
engine, 9 RC2, 4 worker, 10 Script) and tmux passed with Ubuntu and Arch
libraries. Use the reproduction commands above. In Emacs mode park
`echo ac` with the cursor before c, run `pwd`, restore and type b.
The submitted result is abc. Ctrl-X ] refuses to overwrite a busy line.
The tests also check mark restoration, nested drafts, undo, absence from
both histories and a fresh session. The completion fixture forces a
3,000-item, over-128-KiB list through Bash's normal query prompt, dismisses
it and checks the next input. Separate providers fail and are interrupted.
The limit applies to BAASH's extra menu work. A custom Bash function
itself can still block until interrupted.

## Worktree discovery

Build e23da8d0 with the worktree changes and updated Cargo.lock. Bundled
git2 0.20.4 and libgit2 1.9.7 with default features off add no runtime Git
executable or shared library dependency. Stripped size 7,893,000 bytes.
Run `python3 -B interactive/test_projects.py "$bin"` with Git installed.
All 83 tests and the tmux screen test passed on Ubuntu and with Arch
libraries. The three new tests use a real linked worktree with a space in
its path, two sibling packages, fresh and modified manifests and two PTYs.

From the nested source directory `--project-json` reports both roots.
An unchanged test gets no change label. Editing, staging, moving or adding
a test updates the reason. Deleting a target removes the choice. A failed
command in one package leaves its sibling unaffected. Resetting that
package ignores prior outcomes while preserving its timeline. A later
success counts again. Renaming the target marks the prior result stale
in the second shell. The fixture uses a shell function to control outcomes,
not a complete Laravel application. Git status can inspect more files
internally than the entry limit. Interactive discovery retains its worker
deadline. The CLI runs synchronously.

## History scopes

Private build on 506e4323. All 22 `interactive/test_engine.py` cases
passed on both library sets. In two shells with a temporary opt-in store,
submit `echo needle-local` and `echo needle-remote`. In the first shell
press Ctrl-R, type `needle` and use Ctrl-T to cycle scopes. Session omits
the remote record. Add a third match in the second shell and press Ctrl-Y
in the first. Enter inserts the original selection. A separate concurrent
writer test checks both sessions remain usable. A deliberately locked
database warns about a skipped save and recovers after release.

After adding bundled Git, clean median startup measured 4.28 ms and key
echo p99 0.496 ms, with 0.659 ms p99 on 2k misses. The 100k history
benchmark initially measured 11.36 ms p95. Separating project queries
from the global scan produced 8.86, 11.02 and 9.27 ms p95 in three
30-query runs. The 10 ms budget remains inconsistent.

## Parsed pipelines

Development build on bc0963f1. Run `interactive/test_engine.py` with
`-k parsed` after the binary path and `interactive/test_rc2.py` with
`-k inspect`. Both passed on Ubuntu and with Arch libraries. With
`set -o pipefail`, inspect `{ false; } | (exit 4) | cat` using Ctrl-X i.
The stages report 1, 4 and 0 with final status 4. A quoted pipe or inner
command substitution no longer changes the outer stage count. A function
returning 7 and an alias expanding to false are labelled. Interrupting
`sleep 15 | cat` shows 130. A command list without a reliable outer mapping
reports unknown. No stages are rerun.

### Script process pipelines

Private x86-64 build from a75daf52 plus L07, same Ubuntu WSL build
and Arch library harness. Run `python3 -B interactive/test_process.py
/path/to/baash`. Six groups pass. In a .baax file run
`let p = cmd("printf", "data") | cmd("grep", "absent") | cmd("cat")`
then `capture(p)`. With `--script --json run` expect B2501 at stage 2,
statuses [0,1,0] and exit 1. Put `accept: [0, 1]` on grep to proceed.
Tests cover exact argv including empty strings and embedded newlines,
binary data, invalid UTF-8, concurrent stdout and stderr, 8 MiB overflow,
a missing stage, exit 17, timeout and SIGINT with direct child reaping.
Check mode never starts the programs. See the [limits](SCRIPT.md#running-programs).

### Recovery and cleanup

Private build from 35dd7e7e plus L08, Ubuntu WSL and Arch libraries.
All eight groups in `interactive/test_process.py` passed. Run the
[catch example](SCRIPT.md#errors-and-cleanup) in an empty directory,
then create a directory named report.txt. The first run warns and
succeeds. The second reports B2201 at read_text and exits 1. Tests also
verify cleanup after SIGINT, loop control and rethrow. A cleanup exit 4
is attached to the original exit 7. A normal tool exit 130 is catchable.

### Local modules

Private build 96657f73, Ubuntu WSL and Arch libraries. Eleven groups
passed in `interactive/test_script.py`. Run the absolute path to
`examples/script/rows.baax` from outside the checkout. The module resolves
from its importer. The nested fixture runs the same data from three
directories. A symlink back to the entry file diagnoses an import cycle.
A private or duplicate export fails check. An unused effectful binding
in a dependency fails before creating a marker. Exports currently cover
types and literal constants. Function exports depend on L09.

### Directory preview and Bash comparison

Private build from 52547a11 plus O04, Ubuntu WSL and Arch libraries.
All 13 Script groups passed. Run the [two-line preview](SCRIPT.md#preview-a-supported-action)
in a temporary directory, verify absence, then add the explicit apply
call. A second run reports Unchanged. Tests replace a target, switch a
parent and add an entry between inspection and apply. Each produces
B2601. An unsupported program preview fails check without invoking it.

The paired Bash run for 35dd7e7e completed 86 groups per build. In
addition to paths, build, banner and usage, printf3.sub crossed a wall
clock second between reads. Rerunning run-printf on both in the same
isolated environment produced identical diffs, including the shared
printf7.sub line 88 fixture difference.

### Project timeline statistics

Private build b9277ed9 plus H04a. Run `python3 -B interactive/test_projects.py
/path/to/baash` on Ubuntu WSL or the Arch library harness. Four groups
passed. After opt-in in a scratch HOME, run the same command several
times and open Ctrl-X j or `--timeline`. The latter reports the most
recent success in Unix seconds, counts and timings over the retained
project sample (up to 2,048 rows and 2 MiB). Each summary appears on
the newest matching command and working directory. Five, ten and
45 milliseconds yield a median of 10 and mean of 20. A missing literal
script is stale, a dynamic path is unknown and a filtered record never
appears. No script is launched to inspect a file.

### Recalled pipeline navigation

Private build from 67d4eea1 plus O02b, Ubuntu WSL and Arch libraries.
In an isolated interactive session with history enabled, define
`alias nope=false`, submit `nope | true` and press Ctrl-X i. Stage 1
reports false, the typed name nope and exit 1. Close, recall with Ctrl-P
and press Ctrl-X comma twice to reach the start of the first command.
Ctrl-X period advances. These keys move only the cursor. Byte spans
require the exact last submitted line and a one-to-one mapping to the
outer syntax tree. Quoted pipes and wide arguments are covered.
Edits, compound forms, expansion and redirection disable movement.

On each library set all 99 tests passed across test, test_engine,
test_rc2, test_workers, test_projects, test_script and test_process,
plus both tmux resize checks. The Arch loader still runs on WSL.

### Private archive and install checks

For cc2e59821a03 on Ubuntu 26.04 WSL2 x86-64, the source and binary
archives were 26,607,566 and 4,080,417 bytes. Both outer SHA-256 files
and the extracted binary manifest passed. The executable needs glibc
2.39+, libgcc_s.so.1 and libtinfo.so.6. No libgit2 or SQLite shared
library was required. The binary contains the RC2 version banner.
Use REVISION for the development commit. Distribution remains private.

Follow [the build instructions](../README.md#install-or-build), then
extract both archives into a new directory. Use the extracted source's
.cargo directory as CARGO_HOME and set CARGO_NET_OFFLINE=true. With
no registry cache there, configure out of tree for /usr/local, build
and run the rows example. From the checkout run

```sh
python3 -B interactive/test_install.py "$build" "$previous" "$source" "$binary_dir"
```

The previous executable was the saved RC2 build. The test compares
documentation, examples, branding, lockfiles, all 72 dependency notices
and libgit2's license and linking exception. Staged install, uninstall,
upgrade, binary archive execution and rollback passed with the original
build and the clean offline rebuild. The previous binary was restored
byte for byte. Test home profiles, Bash and BAASH history and /bin/bash
retained their hashes. The user installation was left alone. This is
a disposable install root on the development target. Additional host
coverage remains in Q02c. [Contribution policy](../CONTRIBUTING.md).

### Pending input and cold history

Private development build from e12d0b1f with expanded project detection,
WSL2 x86-64. `python3 -B interactive/bench_pending.py "$bin"` holds a
write lease on the synthetic Git index. Each of 100 timed keys starts
after notification of a pending open. The submitted draft must retain
every key. A nonblocking package manifest open can finish before the key
arrives and is unsuitable for this measurement.

Set TMPDIR to a disposable directory on the WSL ext4 volume and run
`python3 -B interactive/bench_history.py "$bin"`. The cold set keeps
only runs for which mincore found zero of 1,253 database pages resident
after per-file fadvise. A tmpfs directory can yield zero cold samples.
This measures Linux page cache misses. The host can still cache the disk.
Each search starts a fresh process for the oldest of 100,000 records.

| Libraries | Pending echo median / p99 | Cold history median / p95 (20) | Warm median / p95 (30) |
|---|---|---|---|
| Ubuntu | 0.339 / 0.659 ms | 14.26 / 15.89 ms | 7.62 / 9.86 ms |
| Arch bootstrap | 0.298 / 0.678 ms | 15.90 / 18.78 ms | 7.74 / 11.06 ms |

The Arch launcher adds a shell and dynamic loader invocation. Host
activity varies. The 10 ms warm p95 target remains inconsistent.

### Checked match expressions

Private build c56eaf32 plus L10 and pending project detection changes.
All 14 Script test groups passed with Ubuntu and Arch libraries.
Run [the record example](SCRIPT.md#errors-and-cleanup) to print large.tgz.
Remove its fallback and check reports B1101. Tests also cover all Boolean
cases, uncovered values, shadowing between arms, bad field names, invalid
guards, incompatible results and rethrow with the original error location.
An invalid match following a marker command prevents the marker from
being created.

### Real project runners

Private build be99b1b8 with P07, Ubuntu WSL and Arch libraries.
Four application groups passed on each. With Composer, PHP, Node,
Cargo, a JDK and Maven available, use a fresh disposable application.

```sh
composer create-project --no-interaction --no-plugins --no-scripts --prefer-dist laravel/laravel "$scratch/laravel" '^12.0'
python3 -B interactive/test_apps.py "$bin" "$scratch/laravel"
python3 -B interactive/test_projects.py "$bin"
```

The test copies this skeleton, creates a Git repository, edits a unit
test and picks it from app/. Inserting the command left it unexecuted.
A second Enter ran Laravel 12.77.0 and PHPUnit 11.5.58. Another terminal
saw the result and marked it stale after a rename. Node 22.22.1, Cargo
1.93.1 and Maven 3.9.16 with JDK 21 and JUnit 4.13.2 each ran the exact
changed test from the JSON choices. Their full suite remained available
after deleting the target. Maven and Composer may fetch dependencies on
first setup. Discovery never runs these tools. Five project groups include
a user-only absolute-path override and an ignored repository config.

The paired upstream comparison with the P07 changes ran all 86 groups
on each side. The entire log diff contained only paths, version, build
number, banner and usage. Shared baseline fixture differences remain.
Repeat this comparison before promoting another candidate.

### Functions and the report CLI

Private build 3d0017a9 with L09, Ubuntu WSL and Arch libraries. All
17 Script groups passed. Run [report.baax](SCRIPT.md#try-the-development-build)
with --inventory and --as-json. The JSON fixture and directory mode
both preserve embedded spaces. An invalid unit or duplicate switch
produces usage and exit 2 before a marker can be created. Help, check
and flag completion also leave it absent. Tests cover returned closures,
callbacks, a missing return path, mutable capture rejection, cleanup
during early return and main statuses 9 and 126 (the latter rejected).

### Native tests and formatting

Private build from 924ff1a0 plus L12 and function exports. Twenty
Script groups passed on Ubuntu WSL and Arch libraries. This completes
the D report demonstration with the process and preview checks above.
From examples/script, using an absolute binary path, run

```sh
set -e
"$bin" --script check report.baax
"$bin" --script fmt report.baax --check
"$bin" --script test report.baax
"$bin" --script run report.baax --inventory inventory.json --min 100MB --as-json
```

The test passes and the JSON contains build.zip and nightly backup.tar.
Change the comparison to >= in a disposable copy. The equality assertion
identifies the first differing index with B2701 and status 1. Independent
tests cannot see the previous test's files. Imported functions resolve
private constants in the module, imported tests stay dormant, and an
error in an imported function names its defining file and line. A second
format pass produces the same bytes. Invalid source and symlinks remain
untouched by write mode. See [limits](SCRIPT.md#modules-tests-and-packages).

### Development bundle and session indicators

Revision 523cd2d769a8 passed 111 tests on each library set, including
the four app runners, plus both tmux checks. Both private archive hashes
and the extracted binary manifest passed verification. The source bundle
rebuilt offline in an empty build directory. The clean install, upgrade,
rollback and removal test passed again. Both the extracted executable
and the rebuilt one passed report check, formatting, native test and
the inventory CLI run.

For 523cd2d7 plus U02, run `BAASH_TARGET=staging baash --context` from
a linked worktree. Expect STAGING and the branch. An unknown label,
nonprintable virtual environment or absence of SSH markers produces
unknown. The SSH value itself never prints. No remote lookup occurs.
Ubuntu WSL and Arch libraries passed the six project groups, nine
appearance and workflow groups and 20 Script groups. Production labels
were visible at 40, 54 and 100 columns. A custom PS1 remains in control.

### Context rules and tour

Private build cb5fdf26 plus U03 and U04, Ubuntu WSL and Arch libraries.
Run test_engine.py with `-k test_context_profiles -k test_settings_preview`.
Both groups passed on both library sets. A production rule overrode
only the fields it set after an SSH rule. A nested shell dropped the
production match and the parent retained its own choices. The four
suggestion modes were exercised with seeded Bash history. NO_COLOR
disabled integration. The tour and a one-command theme preview left
the temporary home without configuration or history writes.
The separate 523cd2d7 paired comparison completed 86 groups per build.
The entire diff was paths, build, banner and usage.

### History search and privacy

Private build 2579e165 plus H05 and H07, Ubuntu WSL and Arch libraries.
Run test_engine.py with -k history_queries, -k private_artifacts,
-k retention_across_views and -k slow_export_consumer. All four groups passed. The [history
example](GUIDE.md#find-a-saved-result) combines a specific pipeline
stage, flag, duration and outcome. Tests cover exclusive date boundaries,
an invalid date, a flag after --, quoted text and stale removal keys.
One targeted deletion leaves the native history fixture unchanged.

A private session left every existing BAASH data file unchanged, with
no command content appearing in events, snippets or export. With two
records retained, excluded and expired commands were absent from the
structured views and suggestions after restart. A separate Bash history
file can still supply earlier commands through native recall. Static
user-provided snippets and third-party logs remain independent.


A slow 500-row JSONL export released its read lock before writing
to stdout. Another SQLite connection could update a row during that
pause. All 500 keys remained distinct. The incremental build dependency
rule now includes Rust modules one directory below engine/src. The
previous rule missed edits to history/search.rs. After regenerating
Makefile, Cargo rebuilt the engine and all four targeted groups passed.

Revision 2579e165 passed 114 automated tests and both tmux checks with
each library set. The offline archive build, report CI commands and staged
install lifecycle passed. The paired 86-group comparison differed only
in build paths, version, banner and usage.

### Slow mounted directory

Private revision 3bb80f7a plus a 25 ms budget for optional modification
time sampling. Run `python3 -B interactive/bench_mount.py "$bin" "$scratch"`
on a slow volume with a writable scratch directory. The test creates a
temporary non-Git project with 1,024 files. It requires a pending lookup,
changes terminal width, cancels and inserts Z inside echo draft. The
submitted output must be draZft. It also checks for an actual test
command in the menu before the timed trials.

On the Windows volume mounted under /mnt/c (v9fs), 3bb80f7a returned
Lookup unavailable at 301.25 ms. Discarding incomplete mtime samples
kept the full suite reachable at 49.62 ms with Ubuntu libraries and
44.92 ms with Arch libraries. At six widths over 24 trials each, median
cancel to visible Z was 0.593 and 0.616 ms, p99 0.884 and 0.767 ms.
No native Arch, separate Linux kernel or remote SSH claim follows from
these local WSL measurements.

### Bounded Script batches

Private bbd33360 plus L13. Run
`python3 -B interactive/test_process.py "$bin" -k batch` and the
[ordered cwd example](SCRIPT.md#run-independent-checks-with-a-ceiling).
All 12 process and 20 language tests passed with Ubuntu and Arch
libraries on WSL. The 60-command fixture recorded 120 locked start and
finish events. Peak concurrency was four at limit four, final count zero.
Results matched the input sequence despite unequal completion times.

A failed task returned status 17, stopped its sleeping sibling and left
the third task unstarted. Sending SIGINT to BAASH with two tasks active
returned 130. In both tests all started defers ran and all recorded child
PIDs had disappeared by return. A separate batch collected an I/O failure
between two successes. Zero, excessive and repeated limits, nested batches,
shared stdin and a named pipe produced diagnostics.

### Locked package verification

Private 3d645083 plus L14. Run
`python3 -B interactive/test_script.py "$bin" -k package` on Ubuntu
and Arch libraries under WSL. All three groups passed. The root, labels
and prefix fixture resolved two levels and produced the same lock twice.
An independent Python SHA-256 matched the leaf source. A clean project
without the dependency directories reproduced the original cache and
output from the [approved bundle](SCRIPT.md#locked-local-packages).

Changing a transitive source or bundle caused sync to fail without
replacing the last verified snapshot. Changing the cache or lock blocked
execution before a marker command. Missing files, links, version ranges,
remote paths, undeclared imports and attempts to import relative files
from locked libraries were rejected. A separate 86-group comparison
of bbd33360 against stock differed only in paths, build, banner and usage.

### Script data helpers

Private 062672da plus L15. Run interactive/test_script.py and
interactive/test_process.py with the candidate. All 27 language and
13 process cases passed under Ubuntu and Arch libraries on WSL.
See [record conversion](SCRIPT.md#convert-records-and-timestamps).
Tests cover reordered CSV headers, embedded quotes and newlines, bad
sizes and quoting, missing fields, exact JSON integers beyond 2^53,
blank lines, duplicate fields, short reads, a leap day across time zones,
paths with spaces and missing components.

A loopback service returned a four-byte body containing NUL, an oversized
body without Content-Length, 302 and 503, and a delayed response. Checks
made zero requests, redirects stayed unfollowed, the timeout returned
124 and the closed port produced a transport diagnostic. The first run
lost the four-byte body. Explicit flushing in write_stdout preserves
unterminated bytes through C exit and before a child writes to stdout.

### Script edition and editor

Private b7c76910 plus L16. Run interactive/test_script.py with the
development binary. All 30 cases passed under Ubuntu and Arch libraries
on WSL. The [edition 1 fixtures](../interactive/fixtures/edition1) are
unchanged copies from 49bc3558. Their original file and JSON reports
still check and run. The two data reports match byte for byte. An unknown
edition in an imported file, a repeated directive and a different
standard library pin all stopped before creating the marker file.

The headless Vim 9.1 test opens a filename with a space and apostrophe,
offers built-in help, formats in memory, rejects stale input and puts a
diagnostic after a multibyte character at byte column 14. The example
command inside the buffer did not run. See [migration](SCRIPT.md#versions-and-migration)
and [Vim setup](SCRIPT.md#vim-integration). This completes the F demo
together with the bounded batch and locked bundle tests above.

### Six shell editing comparison

Private d95408bd on x86-64 Ubuntu WSL. Run from the checkout with paths
to the built binaries and the ble.sh entry script. Use --zsh-modules and
--fish-library for dependencies unpacked outside system paths.

```sh
python3 -B interactive/bench_shells.py --runs 20 \
  --baash "$bin" --bash "$stock" --ble "$ble" \
  --zsh "$zsh" --fish "$fish" --nu "$nu"
```

[Raw nanoseconds](measurements/shells-d95408bd.json) in measurement
order per shell. The [fixture](../interactive/bench_shells.py) shuffles
each round with seed 42, discards two rounds, and uses an empty temporary
home per launch. PTY is 100 by 24, xterm-256color, C.UTF-8. Startup
includes fork and PTY setup through detection of the common prompt.
Editing measures sending Q through seeing Q in terminal output after
moving one position left in the argument bx9. The submitted printf
command must produce OK:bxQ9. All 120 measured commands did.

| Configuration | Prompt median / p95 ms | Insert median / p95 ms |
|---|---:|---:|
| Bash 5.3.20 without profiles | 4.266 / 5.942 | 0.313 / 0.414 |
| BAASH d95408bd without profiles | 4.443 / 6.081 | 0.299 / 0.457 |
| Bash 5.3.20 with ble.sh 8060b7a | 178.223 / 225.720 | 23.554 / 55.956 |
| Zsh 5.9 with system rc files disabled | 4.749 / 6.454 | 0.314 / 0.630 |
| Fish 4.2.1 without configuration | 11.968 / 16.068 | 0.538 / 0.833 |
| Nushell 0.111.0 without configuration | 14.598 / 20.979 | 0.794 / 1.115 |

This exercise covers first-use homes with no personalized caches.
ble.sh is explicitly attached before the prompt. Fish and Nushell
install a test prompt through startup commands. Shells do different
work on startup and support different terminal queries. PTY observation
includes scheduler noise and excludes terminal rendering. The sample
size and workload cannot establish a general speed ranking.

The same BAASH revision passed 133 automated cases plus the original
two tmux checks with each WSL library set. This includes the four app
fixtures. Both archives verified, vendored source rebuilt offline, and
the isolated install, upgrade, rollback and uninstall passed. The paired
86-group Bash logs differed only in paths, build, banner and usage.

### Independent Linux kernels and SSH

The d95408bd archive binary ran in two isolated x86-64 QEMU guests with
stock distribution kernels. Each guest booted a small RAM filesystem
with its distribution's dynamic loader, libraries, Bash, Python, tmux
and OpenSSH, plus a static BusyBox init. The BAASH process ran as an
ordinary user. TCG emulated the CPU. There was no virtual network card,
shared host directory or host SSH listener. Each guest used its own
loopback OpenSSH server with a fresh account and temporary keys.

| Guest | Terminal stack | Direct PTY | SSH PTY |
|---|---|---|---|
| Ubuntu 7.0.0-48-generic | tmux 3.6, OpenSSH 10.2p1 | pass | pass |
| Arch 7.3.8-arch1-1 | tmux 3.8a, OpenSSH 10.6p2 | pass | pass |

Run `python3 -B interactive/test_resize.py "$bin"` and
`python3 -B interactive/test.py "$bin" -k tiny_paste` in each guest.
Repeat with a launcher in place of the binary that requests an SSH PTY
on loopback and execs BAASH with --norc --noprofile -i. Preserve the
fixture paths for HOME, HISTFILE and INPUTRC plus its TERM, PS1 and
LC_ALL. The test process and the remote shell must see the same files.

All four combinations passed UTF-8 cursor cells, completion paging,
six snippet cancellation races, history insertion, and a pending project
lookup. The latter holds a write lease until the worker requests a real
manifest, then resizes, cancels and inserts Z inside the draft. Cursor
column 16 and the submitted output draZft are both required. In a
15-column terminal the 8,192-byte bracketed paste passed Vi and Emacs
with C and C.UTF-8. Both guests ran the original file report too.

The initial narrow paste assertion stopped on a redraw of PS1 before
the command completed. Waiting for the computed length fixed that test
on both slower terminals. These measurements cover the native kernels
and user libraries in minimal guests. They do not measure bare hardware,
a full desktop configuration, or packet delay on a remote network.

### History scan cost and platform measurements

Use interactive/bench_history.py on d95408bd. Each run now also launches
30 alternating pairs of CLI queries on identical data. Both return 100
rows. One fills the limit from the newest entries and one skips about
99,000 entries. The benchmark reports elapsed time, child CPU time and
involuntary switches. [Raw results](measurements/history-d95408bd.json)
include three WSL runs per library set and two independent Linux guests.

| WSL library set | Oldest single match p95 ms, three runs | Recent 100 median ms | Older 100 median ms | Older 100 over 10 ms |
|---|---|---:|---:|---:|
| Ubuntu | 8.81, 10.30, 9.66 | 2.73 | 7.65 | 9/90 |
| Arch loader | 11.33, 11.28, 10.85 | 3.31 | 8.11 | 13/90 |

No recent 100 query exceeded 10 ms. For older results, child CPU alone
exceeded 10 ms in 8 and 12 trials respectively. The full substring scan
accounts for most of the extra time. An involuntary switch occurred in
only 2 and 5 slow queries. Variation in CPU throughput remains possible.
All six WSL runs started each of 20 cold samples with zero resident pages.
The warm target remains inconsistent. No history schema or retention
change was made to improve this benchmark.

Run bench.py --runs 8, bench_history.py and bench_sessions.py with
the same binaries in the [two guests](#independent-linux-kernels-and-ssh).
The configured fixture uses bash-completion and zoxide. Guest times
include software CPU emulation and are useful for reproducing failures
on a slow system. Avoid comparing them to the host latency targets.

| Guest | Clean / configured median ms | Key p95 ms | Tab p95 ms | 10k project ms | History p95 ms | Idle median KiB |
|---|---:|---:|---:|---:|---:|---:|
| Ubuntu | 34.59 / 153.93 | 2.11 | 2.16 | 43.30 | 114.93 | 7918 |
| Arch | 34.12 / 172.00 | 2.01 | 1.80 | 42.81 | 110.70 | 7828 |

Ten BAASH and ten Bash processes per guest accumulated no CPU ticks
and had no children after the one-minute idle interval. The RAM filesystems
did not evict database pages, so the guest cold sample sets are empty.

### Timeline evidence

Private 5fb9bdb5 plus H04b. All eight groups in test_projects.py
passed on both WSL library sets. In a disposable home with structured
history enabled, run node demo.js beside package.json. Compare
`baash --timeline` before and after replacing the executable candidate
and editing the manifest. The test observes both changes, then a missing
file, then an unknown symlink. Neither config contents nor PATH values
appear in the comparison data. The history deletion trigger removes the
associated metadata. Older tables still load without migration on read.

Synthetic Docker and Podman logs included a successful removal, a failed
removal, an expansion, a compound command and a sibling directory. Only
the matching earlier literal target received a warning. A fake runtime
and two fake container clients that create markers were never invoked
during display. This completes C's timeline example alongside worktree,
scope, draft and pipeline tests.

### Standalone Core

Private cedbcef7 plus C04. The [standalone Rust consumer](../engine/tests/core.rs)
linked the engine rlib independently and found cargo test in the engine
directory. It rejected a future API version and a pre-cancelled query.
Run the [Core example](CORE.md) and test_adapters.py with a candidate.
A nested directory with a space, apostrophe, Unicode and literal shell
metacharacters returned the same choices as --project-json. Supplying
a local success changed the order. The same outcome in private mode
or another directory did not. Invalid input left stdout empty.

### Bash and Zsh conformance

Private d5cbd879 plus C05 and C06. All seven test_adapters.py groups
passed with both library sets, Bash and Zsh 5.9. The [v1 protocol](CORE.md#insert-only-project-widgets)
matched --project-json for the unusual-path project. Ordinary mode
ranked the saved success first, private mode preserved the initial order.
Both editors preserved echo draft at cursor 8 across cancellation and
an immediately queued key. Selection inserted the expected literal
parent command without execution. A stub backend returning partial,
empty and wrong-version fields left the input untouched. The initial
Zsh prototype invalidated the display too early, switching terminal
mode before Ctrl-G. Invalidating on widget exit fixed this.

### Subscription discovery

Private 331e2fa4 plus X02. Run `baash --events-json` and
test_engine.py -k subscription. Both WSL library sets passed.
The [contract](EXTENSIONS.md#subscription-contract-v1) names all 12
lifecycle points and the fields allowed at each. Only six are currently
available as conditions. Prompt render matched both before and after a
command. Shell start disappeared after the first command, command finish
appeared and the unavailable job finish condition never fired. Session
events omitted the fixture argument. This is specification and discovery
coverage. It does not claim delivery for future event sources.

### Declarative widgets

Private bba28ebd plus X03. All 34 test_engine.py groups and the
test_rc2.py startup fixture passed on both WSL library sets. Follow
the [demo](EXTENSIONS.md#local-widgets) for command highlighting,
help, literal completion, a suggestion and a prompt section.
The demo key does not replace Bash Tab. Ctrl-X then x leaves the
session usable and removes plugin contributions. Ctrl-X then !
retains Bash command completion.

Tests include duplicate help, invalid prompt text, a leased file,
a worker stopped during startup, disabling widgets mid-draft and
an explicit production label alongside the plugin section. With
the child stopped the loader returned a timeout and zero plugins.
The original help key worked again after disabling plugins.
Together with the adapter conformance checks this demonstrates E.

### Argument editing

Development build after 4861a7e3 on Ubuntu WSL with the Ubuntu and Arch
library sets. All 36 engine PTY tests passed in both environments. Run
`python3 -B interactive/test_engine.py ./baash -k test_argument` to try
nested command substitutions, quoted empty values, stage jumps, a marked
region, a custom shortcut and one-step undo. The redirection and unfinished
quote cases kept the original draft and showed a reason. No substitution ran
during a refused quote change. The new scanner runs only on explicit edits,
accepts UTF-8 lines up to 64 KiB and bounds substitution depth at 24.

### Next commands and arguments

Development build after 2f582851. Both library sets passed 37 engine
PTY tests. Run `interactive/test_engine.py` with the binary and
`-k test_prediction`. In the seeded history, recency returned three, two,
one for the previous command and the typed prefix. The new order was
target, branch, other. Target succeeded three times in the same directory
on the current branch. Branch beat the newer entry from a different branch.
This deliberately tests context, without claiming a general prediction
accuracy. The failed, excluded and sibling entries were absent. Reset
cleared the package results and private mode did not offer predictions.

### Directory navigation

Development build after 1d4bcbb8. All 39 engine PTY tests passed with
both library sets. Run `interactive/test_engine.py` with the binary and
`-k test_bookmarks -k test_directory_failure`. They cover a literal dollar
sign, apostrophe and spaces, searching by label, private mode, back and
forward, cancellation, a deleted directory and deletion after insertion.
Bash reported the last error and pwd still returned the starting directory.

### Inspect supplied streams

Development build after 0d48c5fe. Run the engine suite with
`-k test_explicit_inspection -k test_stage_measurement`. A 512 KiB binary
stream passed unchanged. A supplied terminal escape was rendered visibly,
a malformed second CSV row failed, and a 256 KiB plus one byte sample was
rejected. All 41 engine tests passed on both library sets on repeat.
One initial Arch loader run omitted the Git branch under the 5 ms lookup
budget. Ten focused reruns passed. A delayed lookup can still return unknown.

### Fish and PowerShell

Development build after 5e75478c. All ten tests in
`interactive/test_adapters.py` ran with each library set, including
Fish 4.2.1 and PowerShell 7.7.1 with PSReadLine 2.4.5 on Linux. Both
editors kept the shifted cursor on cancellation and malformed frames.
A stub npm received run and check in the correct parent directory.
The directory name contained quotes, Unicode and literal shell syntax.
No package script ran during discovery, insertion or the stub test.

### Experimental Script prompt

Development build after 1b2b8d75. Both library sets passed 42 engine,
31 Script and 13 process tests each. The PTY case `test_script_prompt`
recalled an expression, evaluated a block, caught an out-of-scope name,
cancelled another block and returned to an unchanged Bash variable.
Script commands did not enter Bash history. `test_prompt_pipe` verifies
that redirected input requires an explicit script run.

### Review repeated command patterns

Development build after 54751afa. Both library sets passed all 43
engine PTY tests. The `test_reviewed_patterns` fixture seeds repeated
successful, excluded and failed inputs. Review printed only the approved
npm template and the match count. Arbitrary trailing text stayed out.
A saved dismissal survived restart. An opt-in name resolved an apostrophe
in the parent package path and Ctrl-_ restored the original abbreviation.

### Draft review and outcome help

Development build after c4b9f65f. Both library sets passed all 45
engine tests and three tmux checks. Try `test_draft_review` and
`test_literal_path_review`. A likely option transposition and a missing
local filename received underlines. Ctrl-G kept the draft. Enter inserted
a correction, Ctrl-_ restored the original. Dynamic words, wildcard
arguments and paths outside the current directory remained unjudged.
A missing executable produced a PATH hint. The existing exclusion filter
warned about a synthetic token without copying it into the menu.

### Grouped command completions

Development build after 8b4c5fea. Both library sets passed all 46
engine tests and seven focused Bash completion tests. The grouped
fixture covers flags, subcommands, values, a command override, dynamic
input and a filename with an apostrophe and space. Native Tab continues
to call providers with their own ordering, quoting and suffix handling.

### Multiline drafts and terminal input

Development build after 1c4c8c8b. Each library set passed 50 engine
tests and four tmux checks. In `test_external_draft`, Vim 9.1 returned
a multiline heredoc with unchanged delimiter, spaces, tab and literal
dollar expression. Cancellation restored a shifted cursor. Ctrl-_
undid acceptance. `test_multiple_line_marks` indented two nonadjacent
lines while leaving the middle one alone. In `test_mouse_and_keyboard`,
the optional SGR click and keyboard motion changed the same character.
A 15-column monochrome paste retained wide and combining characters.
The tmux test verifies the cursor and a custom right-aligned PS1 label.
Draft transfer now uses anonymous Linux memory files. An earlier
scratch-file prototype could leave a file after abrupt termination.

### Local plugin snapshots

Development build after c1716ae2. Both library sets passed all 52
engine tests. `test_local_plugin_lifecycle` covers a reviewed update,
offline rollback after removing the source, tampering, an outdated
pin and an unmanaged file. `test_plugin_discovery_no_services` placed
fixture runners on PATH. The project menu offered all five integrations
and none of the runners wrote its invocation marker. The fixture checks
discovery only. Real service operations were outside this test.

### Reviewed runbook execution

Development build after c83d6102. Both library sets passed all 55
engine tests. Run `interactive/test_engine.py` with the binary and
`-k test_runbook`. A changed input invalidated the plan. A missing
environment name and an invalid integer prevented execution. An input
containing spaces and dollar syntax reached printf as one literal argument.
The first failed prerequisite stopped the next step. A separate PTY test
provided the missing file, explicitly retried the failed step and completed
the job. The included report processed the inventory on both library sets.

### WebAssembly extension evaluation

Development checkout after 6a6e7588. On Ubuntu WSL with Node 22.22.1,
run `python3 -B interactive/bench_extension.py`. In [20 runs](measurements/extension-host.json)
the fresh host plus 100,000 calls took a median 105.867 ms. The batch
inside the host took 2.404 ms. Both normal results and recovery after a
trap were checked each time. This measures the particular host and
fixture. It does not measure a general WebAssembly startup cost.
[Keep the declarative API](EXTENSIONS.md#webassembly-evaluation)
for the current release. No new runtime dependency was added.
