# Contributing to BAASH

## Report a problem

[Open an issue](https://github.com/1801-DevTeam/baash/issues) with your operating system, terminal, BAASH version and the shortest example that reproduces the problem. Include what you expected and what you saw. If you built from source, include the output of `git rev-parse --short HEAD` from your source folder.

Use made-up data. Leave out personal history, startup files, private paths and environment values. For a proposed change, explain the user problem and include a test that demonstrates it.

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

From the source folder, set `bin` to the absolute path of your build. The example uses the folder from the Linux quick start. Build once before using the offline check so Cargo has the dependencies.

```sh
bin="$PWD/../baash-build/baash"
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

For a first session on Windows, [use Ubuntu in WSL](https://baashell.com/docs/windows/). To build the standalone Windows application, use an x64 Windows machine, Python 3.14 with zstd tar support, system `curl.exe`, Git and Cargo. Choose a short, writable local path without spaces. Use a fresh checkout for packaging.

In **Git Bash**, prepare a source folder with LF line endings and local copies of the Rust dependencies.

```bash
git -c core.autocrlf=false clone https://github.com/1801-DevTeam/baash.git baash-win-src &&
cd baash-win-src &&
git rev-parse HEAD > REVISION &&
mkdir .cargo &&
cargo vendor --locked --versioned-dirs --manifest-path engine/Cargo.toml vendor > .cargo/config.toml
```

Open **PowerShell** in `baash-win-src`. Pick a fresh workspace outside the source tree. Replace `C:\Build\BAASH` if you use a different location.

```powershell
python --version
python windows/package.py C:\Build\BAASH
```

The script downloads pinned MSYS2 packages, checks their SHA-256 values against `windows/msys2.json`, builds both entry points and runs `windows/check.py`. If a pinned package is no longer available from the mirror, use a matching saved cache. To build offline, extract `BAASH-build-cache.zip` into the fresh workspace to populate `cache`, then add `--offline`.

After a successful build, run `C:\Build\BAASH\BAASH\baash.exe`. Read the [Windows notes](docs/WINDOWS.md) before moving the folder or sharing build results.

For the console test install pywinpty and pyte only in a test environment and run `python windows/terminal.py C:\Build\BAASH\BAASH`. For MSYS PTY suites copy packed.exe to the SDK's usr/bin/baash.exe. Set MSYS=winsymlinks:sys before launching SDK Bash, set TMPDIR to a POSIX drive path on private NTFS outside the SDK and run the test, test_engine, test_projects, test_script and test_process suites with MSYS Python. Use the Linux host for Linux-specific file leases, /proc task inspection and guest tests.

## Versions and upstream changes

The original development target is Linux x86-64 on Ubuntu 26.04 under
WSL2. The current binary needs glibc 2.39+, libgcc_s.so.1 and libtinfo.so.6.
Arch bootstrap libraries exercise loader compatibility. The guest tests
also boot Ubuntu and Arch kernels for selected terminal scenarios. See [platform results](docs/RELEASE.md) for Windows and macOS coverage. The installed RC2 and development revisions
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
