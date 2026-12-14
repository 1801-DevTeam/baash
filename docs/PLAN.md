# BAASH 1.0 release plan

Target a Linux x86-64 and Ubuntu WSL release candidate. Keep Bash 5.3.20 as
the interpreter, Readline as the editor and a local Rust library as the
engine. Ship one executable alongside Bash. No daemon, accounts or telemetry.

## Milestones and acceptance

1. **Foundation**. Build a locked Rust static library with the shell. Load
   per-user TOML once. Provide help, diagnostics, optional setup and a private
   session. Preserve custom key maps, unrelated prompts, scripts and vanilla mode.
2. **Recall**. Capture eligible single-line commands, session, start time,
   working directory, branch, status, duration and pipeline results. Keep
   SQLite persistence opt-in with private permissions and limited retention.
   Rank cached suggestions by context, including recent command pairs.
   Ctrl-R must search with the database off too.
3. **Project workflow**. Discover Git, Laravel, Composer, JS package scripts,
   Make, Cargo and Compose on demand. Provide project commands, snippets,
   argument editing, pipeline inspection and contextual help. Selecting a
   command inserts it for review. Cancel preserves the draft. Never evaluate
   a manifest or run project code for discovery.
4. **Extensions**. Expose a versioned declarative user plugin interface for
   commands and snippets, plus a bounded in-memory event stream for shell,
   prompt, directory, command and pipeline lifecycle. Ship an example.
5. **Release**. Exercise the binary under real PTYs, resizing, custom
   bindings, privacy filters, malformed data, persistence and lock contention.
   Compare the upstream suite with stock Bash. Measure cold process launch,
   editing latency, memory and large-history search. Publish results with
   limitations. Deliver a guide, demo, package, checksum, Windows launcher,
   private source and reversible local install.

## Performance goals

Aim for under 10 ms clean startup, under 0.5 ms typical editing, under 2 ms
p99, under 20 MiB resident and under 10 ms to search 100,000 commands.
Report the measurement boundaries and misses. Keep filesystem discovery,
database calls, network and process launches outside ordinary redisplay.

## After the candidate

Broader distro, terminal, locale and architecture testing precedes stable
release. WebAssembly extensions, other shell adapters, optional AI and new
language semantics require independent designs. Never replace /bin/bash or
change a user's login shell in the installer.
