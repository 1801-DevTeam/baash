# BAASH development plan

The first target is a private Linux x86-64 build for Ubuntu and WSL.
Keep Bash syntax and startup compatibility. Use the existing parser,
Readline and a Rust engine in one executable. Keep saved history opt-in.

## Delivered through RC1

- Local Rust engine, TOML configuration, diagnostics and private sessions.
- Editing, contextual hints, completion, search and opt-in SQLite history.
- Project commands, snippets, argument navigation and pipeline codes.
- Declarative user extensions, events, a disposable demo and private packaging.

## RC2 · Brand and project workflow

- Ship the approved Ember Hook and Mini artwork in the executable. Support
  custom art, palette selection, opt-in greetings, classic and plain modes.
- Discover recent Laravel test targets from nested folders, rank using
  project outcomes and identify additional framework tools.
- Insert for review, explain supported flags, show simple pipeline stages,
  refresh cross-session project results and identify stale test paths.
- Share discovery and ranking through API 1 and a stock Bash adapter.
- Verify with isolated PTYs, a PHP fixture, tmux and stock Bash comparisons.

## Next milestones

1. **Compatibility and responsiveness.** Reproduce the resize cancellation
   race. Cover Arch Linux, SSH, locales, long lines and mounted repositories.
   Benchmark project timing, cold startup with config and history, and
   measure idle load. Keep ordinary redisplay free of filesystem scans.
2. **Project intelligence.** Add change awareness beyond file timestamps,
   linked worktrees, project isolation inside monorepos, live history
   refresh outside the project views and stale-command handling beyond
   Laravel tests. Bound and cancel slow scans outside the input loop.
3. **Editor and universal engine.** Add structural argument and pipeline
   editing, more offline flag documentation and project-aware snippet
   fields. Separate a reusable core and test adapters against shared
   fixtures before adding Zsh, Fish and PowerShell integrations.
4. **Extension and language design.** Define versioned event subscriptions,
   richer widgets and a compatibility specification for optional structured
   scripting. Preserve normal Bash semantics. Language changes and optional
   AI remain separate decisions.

## Performance targets and release policy

Target clean startup below 10 ms, typical key echo below 0.5 ms, p99 below
2 ms, memory below 20 MiB and a 100,000-entry lookup below 10 ms.
Measure against stock Bash from the same upstream revision. Preserve a
verified rollback binary. Keep the repository private until authorized.
Never replace system Bash or change the login shell in the installer.
