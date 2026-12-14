# Contributing to BAASH

This checkout and its development archives are private. Publication
requires the owner's explicit approval. Keep fixtures synthetic and omit
personal history, startup files, local paths and captured environment
values from reports.

## What to preserve

Normal input, unflagged files, job control, traps and exit status belong
to GNU Bash. Keep Script behind the leading `--script` option. Make
enhancements easy to disable. Treat repository contents as data during
discovery. Never run a project command just to offer a suggestion.
Cover cancellation, terminal restoration and failure as well as success.
Measure the cost of new work on the prompt and key paths.

## Development and review

Use the out-of-tree [build instructions](README.md#install-or-build).
Keep changes focused. Explain the job, how to reproduce it, the affected
platform and what can fail. Add the smallest test that demonstrates the
problem. Use the existing [master checklist](docs/PLAN.md) and put build
details and observed results in [release notes](docs/RELEASE.md).

Run from the checkout with an absolute path to the development binary.

```sh
cargo check --release --locked --offline --manifest-path engine/Cargo.toml
for suite in test test_engine test_projects test_workers test_rc2 test_script test_process test_adapters test_resize
do
    python3 -B "interactive/$suite.py" "$bin" || exit 1
done
```

The tests use disposable homes. The full set needs Git, PHP, Python 3,
tmux, a UTF-8 locale, bash-completion and zoxide. Include Vim, Fish,
PowerShell with PSReadLine and Zsh for complete editor coverage.
Run the [Core fixtures](docs/CORE.md) and check for skipped tests. Compare
against the same stock Bash release with `interactive/compare_bash.sh`
using separate build directories and a new results directory. Review the
log diff even when the runner exits successfully. Record regressions and
shared fixture failures separately.

## Building on Windows x64

Use Windows Python 3.14 with zstd tar support and the system curl.exe. Extract the vendored BAASH source tarball to a short path. From its root run `python windows/package.py C:\Build\BAASH` with a fresh workspace outside the source. It creates a private SDK in m, verifies SHA-256 against windows/msys2.json, compiles both entry points, stages BAASH, runs windows/check.py and writes BAASH.zip. No machine installation is needed. For an offline build, extract BAASH-build-cache.zip into that fresh workspace to populate its cache subdirectory, then add --offline to the command. Keep the pinned MSYS2 packages available privately as older mirror versions can expire. From a Git checkout prepare vendor and .cargo/config.toml with cargo vendor --locked --versioned-dirs as in interactive/package.sh and write the full commit to REVISION. Use an LF-preserving source export.

For the console test install pywinpty and pyte only in a test environment and run `python windows/terminal.py C:\Build\BAASH\BAASH`. For MSYS PTY suites copy packed.exe to the SDK's usr/bin/baash.exe. Set MSYS=winsymlinks:sys before launching SDK Bash, set TMPDIR to a POSIX drive path on private NTFS outside the SDK and run the test, test_engine, test_projects, test_script and test_process suites with MSYS Python. Use the Linux host for Linux-specific file leases, /proc task inspection and guest tests.

## Versions and upstream changes

The original private development target is Linux x86-64 on Ubuntu 26.04 under
WSL2. The current binary needs glibc 2.39+, libgcc_s.so.1 and libtinfo.so.6.
Arch bootstrap libraries exercise loader compatibility. The guest tests
also boot Ubuntu and Arch kernels for selected terminal scenarios. Other
platforms are unverified. The installed RC2 and development revisions
have different features. Identify development builds by the commit in
REVISION. Script syntax and machine diagnostics remain experimental.

The fork point is GNU Bash 5.3.20 at
`9c465866b7d849378369ef700cbe2965aa9691e3`. Preserve the upstream
README, COPYING, authorship, notices, build tools and manuals. Keep BAASH
changes identifiable and separate from imported patches. For each
upstream fix, record its origin and patch level, review any local overlap
in the parser, execution or Readline, rebuild both versions and compare
the upstream tests, interactive tests and performance before adoption.
Keep a working previous binary available for rollback.

BAASH uses GPL-3.0-or-later. See [COPYING](COPYING). New project files
should state their license. Keep each dependency's own license and notice.
Cargo.lock records exact Rust dependencies. The source bundle contains
their code, including SQLite and libgit2. The binary archive carries
dependency notices under `licenses/`, including libgit2's COPYING and
linking exception. Keep matching source and binary archives together.
