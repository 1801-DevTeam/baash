# BAASH 1.0.0-rc.1 verification

Tested on Ubuntu WSL, x86-64 on 2026-12-14. This is a private release
candidate for daily use and feedback. The interpreter is GNU Bash 5.3.20.

## Release checklist

| Deliverable | Evidence |
| --- | --- |
| Native shell with Rust engine | Clean out-of-tree build with GCC, Rust 1.93.1, Cargo.lock, bundled SQLite and Readline. The stripped binary is 5,104,872 bytes. |
| Interactive editing | 33 original PTY tests passed, including ANSI filtering, UTF-8, interruption, cancellation and Bash completion. |
| History and tools | 18 engine tests passed, including private mode, restrictive permissions, lock contention, corrupted data, custom keys, zoxide and bash-completion. |
| Terminal rendering | Three consecutive tmux runs passed after waiting for the resized menu to appear before cancelling. |
| Compatibility | All 86 upstream groups compared with the same revision of GNU Bash. The additional output differences were the version banner and the two new long options in usage text. |
| Hands-on demo | Verified suggestion acceptance, project selection, Make execution, snippet insertion and pipeline inspection in a disposable PTY. |

Stock and fork both differed from fixtures for `execscript`, `glob-test`,
`intl`, `printf`, `read` and `test`. These include trap output ordering,
locale availability, numeric formatting, timeouts and file tests. Comparing
the actual logs matters because a zero runner exit code can include diffs.

## Measurements

| Case | First prompt median | Key echo median | Key echo p95 | Key echo p99 |
| --- | ---: | ---: | ---: | ---: |
| GNU Bash 5.3.20 | 3.37 ms | 0.198 ms | 0.334 ms | 0.410 ms |
| BAASH | 3.98 ms | 0.209 ms | 0.339 ms | 0.439 ms |
| BAASH with 2,000 Bash history entries, no match | 4.05 ms | 0.224 ms | 0.409 ms | 0.535 ms |
| Fish 4.2.1 | 10.54 ms | 0.359 ms | 0.604 ms | 0.732 ms |

Each row covers 40 fresh launches and 960 keystrokes, randomized with two
warm-ups. Timing includes PTY creation, process startup and waiting for
the first prompt. Key timings cover one letter to its first echo. They
exclude terminal painting, interactive search and third-party completions.
User startup files and SQLite were disabled in this table.

In a separate test, searching for the oldest single matching row among
100,000 synthetic commands took **7.41 ms median and 10.81 ms p95** over
30 fresh processes with warm filesystem caches. This includes CLI startup
and printing the match. The tail exceeds the 10 ms goal. A separate idle
interactive process with that database and its recent window loaded used
8,984 KiB RSS. Different command lengths, storage and terminals change results.

## Reproduce from the source directory

```sh
python3 -B interactive/test.py ../baash-build/baash
python3 -B interactive/test_engine.py ../baash-build/baash
python3 interactive/test_resize.py ../baash-build/baash
python3 interactive/bench_history.py ../baash-build/baash
python3 interactive/bench.py --baash ../baash-build/baash --bash /bin/bash --runs 40
```

Pass `--fish /usr/bin/fish` for the optional comparison. Use the same
revision of stock Bash for parity. For upstream testing, run `make tests`
in the build directory. Compare outputs with test copies both named `bash`.
The interactive tests need Python 3, tmux and a UTF-8 locale. The Ubuntu
integration test skips itself if bash-completion or zoxide is absent.

## Limits before stable release

- One WSL distribution has been exercised. Other Linux distributions,
  SSH terminals, alternative locales and architectures need testing.
- If a terminal reflows before it tells Readline about the resize, cancelling
  immediately can leave a stale line. Ctrl-L redraws it. The screen test
  waits for the resized menu before asserting cleanup.
- Git branch metadata reads a regular `.git/HEAD`. Linked worktrees and
  unusual repository layouts may have no branch label. Project detection
  is heuristic. The snippets and project commands remain editable.
- Recording is synchronous around a completed command when enabled.
  Busy SQLite locks have a 3 ms wait limit. Disk and mounted filesystem
  delays can exceed that. No background worker retries missed writes.
- Ctrl-R searches recent commands. The separate `--search` CLI scans stored
  history. The SQLite database is local plaintext. See the privacy section.
