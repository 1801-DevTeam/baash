# BAASH master plan

**One backlog for BAASH Shell, Core, Script, extensions and distribution.**
Baseline · 14 December 2026 · Private Ubuntu WSL x86-64 candidate [1.0.0-rc.2](https://github.com/1801-DevTeam/baash/tree/467b427b) · [Verification](RELEASE.md) · [Script design](SCRIPT.md) · [Extension API](EXTENSIONS.md)

**Naming decision** — Write **BAASH**, say **Bah-shell**, and type `baash`. BAASH Script files use `.baax`. The original RC2 ran Bash only. Current source includes experimental BAASH Script, even where the banner still says rc.2.

> **Product test** — Can someone finish a real job with fewer steps, understand what will run and recover when it fails? If a feature makes an ordinary command harder to trust, keep it out of the default path.

## How to read this plan

A checked box describes a capability in the baseline or a verified development build. Its limits matter. Open boxes describe proposed work and its acceptance test. Only check a new box after recording the build, a reproducible example, a failure case and evidence in the release notes. Split partial work into separate rows. Keep this file as the sole progress tracker.

| Start with a job | What success looks like | Where to look |
|---|---|---|
| A developer edits a test in a monorepo | Find the right command from a nested directory, see why it ranked first, edit it and recall the result in another terminal. | [Projects](#projects-and-prediction) · [History](#history-and-recovery) |
| An operator has several sessions open | Identify the target, inspect a failed stage, preview a supported change and cancel without losing a draft. | [Context](#context-and-appearance) · [Pipelines](#pipelines-and-operations) |
| A script author replaces a fragile report | Filter real records, preserve spaces in paths, get JSON for CI and a useful error when an input field changes. | [Script](#baash-script) · [Language reference](SCRIPT.md) |
| A new user inherits a shell setup | Start with familiar keys, discover a shortcut and turn enhancements off without editing a profile. | [Editing](#editing-and-completion) · [Release](#quality-and-distribution) |
| A team uses different shells | Share project choices and tested runbooks without forcing everyone to change login shells. | [Core](#core-and-responsiveness) · [Extensions](#extensions-and-team-workflows) |

## Delivery order

**Current work** · A through F have working demonstrations. The development build also covers the follow-up batches through X06. The [Glacial menu update](RELEASE.md#glacial-menus) extends U01. [Windows x64](#standalone-windows) uses the same fork with an app-local MSYS2 runtime. [macOS](#native-macos) uses the same fork on Apple Silicon and Intel. The owner accepted the [12.56 ms warm history p95](RELEASE.md#interactive-performance) for now and deferred further optimization. G still requires [uncoached trials](TRIAL.md). Use those observations to decide whether either separate research idea is warranted. The source is public. See [preview downloads](https://baashell.com/download/) for current builds. See [Ridge and completion defaults](RELEASE.md#ridge-and-completion-defaults) for the current editing behavior.

| Checkpoint | Prerequisite | Demonstration and minimum scope |
|---|---|---|
| A · Trust the prompt | RC2 | E03, C02–03, Q02–03. Interrupt a slow search while resizing a terminal. The cursor, draft and next key survive on Ubuntu and Arch. |
| B · First useful script | RC2 | L01–06. Run the [file report](SCRIPT.md#one-report-three-ways) as a top-level `.baax` pipeline on files and decoded JSON. Check the output and a readable field error with external fixtures. The version with functions, CLI flags and native tests belongs to D. Run the Bash comparison unchanged. |
| C · Daily project use | A | P03–05, H03–04, E04, O02. Change one test in a worktree, recall the result from a second shell, rename the file, catch the stale path and inspect a failure. |
| D · Reliable automation | B | L07–12, O04. Pass filenames to real tools, detect a failed middle stage, preview a supported operation, test a module and run the same report in CI. |
| E · Shared engine | C | C04–06, X02–03. Feed identical project fixtures through native BAASH, stock Bash and Zsh. Compare ranked choices and preserve the caller's draft. |
| F · Reusable scripts | D | L13–16. Cancel a bounded batch, verify cleanup, reproduce a locked offline run and check an older script against the next runtime. |
| G · Wider distribution | Evidence for the features included | Q04–08. Install alongside Bash on clean machines, verify offline behavior and roll back. Publish only after explicit authorization. |

### Work beyond the minimum demonstrations

The following batches give every remaining item a place. A checkpoint above can close while these follow-ups remain visible. Favor a frequent task with a measurable improvement over an extra setting.

| Start after | Follow-up sequence | Evidence that justifies keeping it |
|---|---|---|
| A | E05–09, then U02–04 | Users can edit a long command without losing quoting and identify their active environment in monochrome. |
| C | P06–08, H05–07, O03 and O05 | Search and snippets save steps on repeated work. Empty histories, private sessions and stale targets remain predictable. Verify H07 before enabling any new persistent learning. |
| D | L17, after the file language stabilizes | A user always knows which grammar is active and can leave the mode without losing Bash state. |
| E | C07, X04–06 | Compare adapter behavior and test a broken plugin, an offline rollback and a failed runbook step. |
| Evidence of unmet need | R01–02 | Keep these experiments separate from core release requirements. |

**Defaults throughout** — Preserve Bash grammar, job control, existing dotfiles and custom bindings. Keep the primary path local, with no mandatory service, network or history upload. Treat repository contents as data during discovery. Suggestions insert for review. Respect private sessions and stay usable without colors, special fonts or a mouse.

## Editing and completion

- [x] **E01** Highlight commands and offer ghost text. Accept a line with Right or Ctrl-F, a word with Alt-F, or ignore it. Keep the actual input separate.
- [x] **E02** Use Bash completion on the first Tab and filter candidates on repeated Tab, undo an insertion, navigate or transpose words, preserve Vi bindings and custom shortcuts. Ctrl-X ? lists actions. Ctrl-X h explains a small set of flags offline.
- [x] **E03** Erase reflowed menu rows on cancellation and resize. [tmux regression](RELEASE.md#prompt-reflow) covers immediate and delayed cancellation, interruption, cursor cells and the next typed key.
- [x] **E04** Park a draft, run a separate lookup and restore the draft, cursor and selection. Support a session-local buffer stack and undo. Never persist parked drafts.
- [x] **E05** Select, move, duplicate or reorder a whole argument, jump across pipeline stages and cycle equivalent quoting. Preserve empty arguments and nested substitutions. Refuse ambiguous rewrites with a reason.
- [x] **E06** Expand long commands into a multiline editor. Match brackets, indent, support multiple selections and round-trip an external editor. Preserve heredoc delimiters and literal indentation. Cancel restores the original.
- [x] **E07** Group completions by flags, values, paths and subcommands. Rank within a group, show short descriptions, explain key bindings on demand and let each command override defaults. Preserve provider quoting.
- [x] **E08** Underline an invalid option or missing literal path, provide offline help and offer a correction for review. Leave dynamic expansions and paths on unavailable mounts unjudged.
- [x] **E09** Test wide and combining characters, pasted multiline text, narrow views, right prompts and optional mouse navigation. Keep an equivalent keyboard action and a readable monochrome fallback.

## Projects and prediction

- [x] **P01** Ctrl-X p discovers Git, Composer, Laravel, Pint, Sail, JS package scripts, Nuxt, Spring, Make, Cargo and Compose choices. Parent commands show their directory change.
- [x] **P02** Rank by recent outcomes and suggest recent Laravel tests using timestamps. Ctrl-X a shows successful follow-ups to the previous command. The non-Git fallback can mistake fresh copies for recent edits.
- [x] **P03** [Resolve worktrees](RELEASE.md#worktree-discovery) and the closest package in a monorepo. Show both repository and package roots. Keep sibling outcomes separate and fall back cleanly outside Git.
- [x] **P04** Recognize staged, unstaged, renamed and untracked Laravel tests with safe literal paths. Discover available runners and scripts from metadata. Invalidate choices when configuration changes. Never source project files to discover actions.
- [x] **P05** Show one plain-language ranking reason per suggestion. Compare a clean checkout, a recent edit and a failing command. Suppress stale choices and offer a reset for learned rankings.
- [x] **P06** Rank short sequences and argument suggestions by project, directory, branch, recency, frequency and outcome. Compare top-three results with simple recency on fixed histories. Exclude private and rejected inputs.
- [x] **P07** Repeat targeted test discovery for JS, Rust and JVM projects using real fixtures. Permit team overrides after explicit review. Fall back to the full test suite when target mapping is uncertain.
- [x] **P08** Offer directory back and forward, a searchable directory stack and project bookmarks. Skip missing paths visibly and preserve the current directory when navigation fails.

## History and recovery

- [x] **H01** Ctrl-R searches recent commands. Ctrl-X d scopes to a directory. Opt-in plaintext SQLite stores eligible commands with context, session, time, duration and outcomes. Retention and private mode are configurable.
- [x] **H02** Ctrl-X j and `--timeline` show project results. Reopening the view reads saved results from other sessions and flags missing simple Artisan test paths.
- [x] **H03** [Switch](RELEASE.md#history-scopes) between session, directory, package, project and global search without losing the query. Refresh across terminals without moving the selection. Handle concurrent writers and report skipped saves.
- [x] **H04a** Show last success, failures, median and mean duration, and branch. Mark missing directories, literal scripts and Artisan tests stale. Treat unverified targets as unknown.
- [x] **H04b** [Show runtime](RELEASE.md#timeline-evidence) and configuration changes with provenance. Warn on stale containers without starting a service. Mark unavailable facts unknown.
- [x] **H05** Add local search by command structure, flag, outcome, duration and date. Show the matched terms, support targeted removal and export, and explain which Bash and BAASH stores remain.
- [x] **H06** Offer recurring command patterns as snippets only after review. Let the user name an abbreviation, dismiss it permanently, fill named fields from the project and undo expansion in one step. Avoid learning sensitive values.
- [x] **H07** Verify exclusion and retention across search, events, snippets, suggestions, exports and caches. A private session leaves no new BAASH records. Explain the limits of filtering and third-party tools.

## Context and appearance

- [x] **U01** Compact Ridge prompt on recognized defaults, optional Ember, branch and exit status, approved Hook and Mini ram, custom art, optional Fastfetch, theme choices, classic prompt, `NO_COLOR` and `--plain`. Honor custom PS1. [Glacial](GUIDE.md#glacial-menus) adds optional solid panels and adaptive previews to the existing menus.
- [x] **U02** Offer clear text indicators for local, SSH, container, virtual environment, branch and linked worktree. Show provenance for each. Let users explicitly label staging or production. Never imply an unknown environment is safe.
- [x] **U03** Configure context-specific prompt sections, actions and suggestion sources. Resolve conflicts predictably, show the effective settings and avoid remote installation. Test colorless screens and nested sessions.
- [x] **U04** Add an optional first-run tour and a settings preview. Let a beginner undo one setting, disable styling or leave all enhancements without rewriting shell startup files.

## Pipelines and operations

- [x] **O01** Ctrl-X i reports the last command's duration and up to 64 pipeline statuses. Simple stages have names and hints. Complex commands retain numeric results.
- [x] **O02a** [Correlate parsed outer stages](RELEASE.md#parsed-pipelines) with actual statuses across groups, substitutions, aliases and functions. Show final status separately and explain `pipefail`, no matches and interrupted stages. Mark unknown mappings explicitly.
- [x] **O02b** Retain source spans for stage navigation and distinguish the typed alias from the expanded command where available.
- [x] **O03** Add explicit inspection for supplied JSON, CSV and log samples, with bounded row and byte counts. Offer optional stage timing and byte measurements. Never replay a previous command just to populate a preview.
- [x] **O04** Preview only actions whose adapter can describe exact targets and effects. Label unsupported commands, show the active environment and require an explicit apply choice. Recheck changed targets before applying.
- [x] **O05** Offer explainable, dismissible pre-submit warnings for likely mistakes and sensitive input. Explain common errors after execution. Keep the original draft and require review of suggested edits. Never silently rerun or elevate.

## Core and responsiveness

- [x] **C01** Embed Rust through a C interface, cache ordinary suggestions and share ranked project choices through `--project-json`, `--project0` and the insert-only stock Bash picker.
- [x] **C02** Isolate Git metadata and project reads on Linux x86-64. Each request uses a generation, snapshot and private channel. New input cancels a pending picker before editing or changing directory. [Blocked lookup tests](RELEASE.md#bounded-lookups).
- [x] **C03a** Bound BAASH history I/O, index scans and picker replies. Test timeouts, worker backpressure and refreshing changed manifests. Flag help uses an in-memory table. Bash providers stay on the shell thread.
- [x] **C03b** Bound additional completion work on large sets, including filter latency. Preserve Bash provider behavior. Test interrupted and failed providers.
- [x] **C04** Extract a [versioned Rust library](RELEASE.md#standalone-core) with explicit inputs for context, history, completion and ranking. Publish fixture schemas, cancellation rules and a compatibility policy. No caller should need to link Bash.
- [x] **C05** [Extend stock Bash and add Zsh](RELEASE.md#bash-and-zsh-conformance). Test identical choices, quoting, cancellation, input restoration and explicit capability discovery. Keep a reduced widget mode where native hooks are unavailable.
- [x] **C06** Publish a [conformance suite](CORE.md#insert-only-project-widgets) for adapters including missing fields, unknown API versions, unusual paths and private mode. Freeze the shared behavior before adding further adapters.
- [x] **C07** Add Fish and PowerShell adapters with native quoting and keyboard conventions. Never insert Bash-only syntax into a different shell. Document unsupported features per adapter.

## Extensions and team workflows

- [x] **X01** Local TOML commands and snippets support markers, one editable placeholder and lifecycle conditions. Ctrl-X v displays recent events. API 1 currently supplies choices only.
- [x] **X02** Specify [versioned subscriptions](RELEASE.md#subscription-discovery) for shell start and exit, buffer change, cursor movement, submit, command start and finish, directory change, pipeline and job finish, prompt render and completion request. Define ordering, cancellation, redaction and reentrancy.
- [x] **X03** Allow [local widgets](RELEASE.md#declarative-widgets) for shortcuts, documentation, highlighting, completion, project discovery, suggestions and prompt sections. Test conflict resolution, timeouts and disabling a faulty extension without losing the session.
- [x] **X04** Support package inspection, local install, pinning, update review, removal and offline restore. Start with Git and Laravel samples. Exercise Docker, Nuxt and PostgreSQL integrations without launching services during discovery.
- [x] **X05** Share typed, parameterized runbooks with explicit working directories, environment requirements and per-step outcomes. Show the planned arguments, stop on a failed prerequisite and expose a deliberate retry.
- [x] **X06** Evaluate capability-limited WebAssembly for third-party code and keep native extensions explicitly trusted. Document permissions, resource limits, failure isolation and what a shell callback can access.

## BAASH Script

**Current source includes the typed report, CLI generation and native tests.** [Read the language design](SCRIPT.md) for examples, semantics and the reasons behind each choice. This section owns all eleven original language capabilities and their supporting tools.

- [x] **L01** Select modern mode explicitly before parsing. Check the entire source and local type and literal imports without running top-level code. Prove ordinary Bash files, `let`, aliases, startup, byte pipes and `-c` keep their meaning.
- [x] **L02** Implement lexical bindings, typed variables, inference, records, lists, nullable fields, interpolation, control flow and unit literals. Reject implicit string arithmetic, shadowing mistakes and unit mismatches with source positions.
- [x] **L03** Round-trip native JSON including null and nested arrays. Decode to named records with row and field errors. Distinguish invalid JSON from invalid data and refuse silent precision loss.
- [x] **L04** Stream records through filtering, projection and bounded consumption. Sort stably with explicit memory limits. Match output for in-memory rows, JSON and a filesystem fixture with spaces and Unicode.
- [x] **L05** Deliver source diagnostics with codes, spans, expected and actual types, one useful repair and offline explanations. Verify terminal, plain text and machine-readable output against fixtures.
- [x] **L06** Ship the minimal file, path, input and rendering functions for the first report. Test empty input, an inaccessible path, a malformed row and large data. Keep diagnostics off stdout.
- [x] **L07** Pass argument vectors to external tools, stream bytes and capture bounded output. Preserve empty arguments, newlines and tool exit codes. Test a failed middle stage, stderr pressure, timeout and Ctrl-C.
- [x] **L08** Implement native error propagation, typed recovery, explicit accepted statuses and scoped cleanup. Handle a missing program, no match and a real I/O error differently.
- [x] **L09** Implement first-class functions and closures, explicit parameters, return types and documentation. Generate CLI flags, usage and completion from a single entry signature with no code execution for help.
- [x] **L10** Add exhaustive pattern matching with record destructuring and guards. Diagnose uncovered cases and support a fallback for open-ended external values.
- [x] **L11** Resolve modules relative to the importing file. Support explicit exports, cycle diagnostics and pure imports. Test identical behavior from another working directory.
- [x] **L12** Provide a native test runner, assertions, temporary fixtures, a formatter and check mode. Run without external services and verify failure locations, CI statuses and formatting idempotence.
- [x] **L13** [Bound parallel tasks](RELEASE.md#bounded-script-batches), preserve requested ordering and propagate interruption. Join children and verify cleanup, partial failures and maximum concurrency under load.
- [x] **L14** Implement [package manifests](RELEASE.md#locked-package-verification), exact lockfiles, integrity verification and offline execution. Reject unresolved packages without surprise downloads. Test reproducibility on a clean cache populated from an approved bundle.
- [x] **L15** Complete [typed CSV](RELEASE.md#script-data-helpers), line-delimited JSON, time, paths and opt-in HTTP helpers. Require explicit timeouts and response limits. Test against local fixtures, malformed records and unavailable services.
- [x] **L16** [Version the language](RELEASE.md#script-edition-and-editor) and standard library separately from the shell. Keep old examples as compatibility fixtures, document migration and ship editor diagnostics, hover help and format integration.
- [x] **L17** Explore a dedicated interactive Script prompt with an unmistakable mode indicator, independent history and a one-step exit. Require the same semantics as script files. Keep ordinary BAASH input in Bash mode.

## Quality and distribution

- [x] **Q01** Record Ubuntu WSL x86-64 results, 60 project tests, tmux checks and 86 upstream group comparisons with known shared differences. Preserve the private archive, checksum, demo, rollback and installation alongside Bash.
- [x] **Q02a** Exercise Ubuntu WSL and Arch libraries with tmux, Vi and Emacs, UTF-8 and C locales, 15 columns, long pasted lines and a stopped project worker. [Reproduction](RELEASE.md#bounded-lookups).
- [x] **Q02b** Exercise a [slow mounted directory](RELEASE.md#slow-mounted-directory), interrupt a pending lookup during resize and verify the full suite remains available.
- [x] **Q02c** Repeat on [Arch and Ubuntu kernels and over SSH](RELEASE.md#independent-linux-kernels-and-ssh). QEMU guests, direct and loopback SSH PTYs. Record remaining differences.
- [x] **Q03a** Measure clean and configured launch, key echo, repaint, warm Tab, a 10k-file fixture, 100k saved entries and ten idle sessions against stock. [Results](RELEASE.md#bounded-lookups).
- [x] **Q03b** [Measure](RELEASE.md#pending-input-and-cold-history) cold database page misses and key latency during pending project searches on WSL with Ubuntu and Arch libraries.
- [x] **Q03c** [Repeat on the wider platform matrix](RELEASE.md#history-scan-cost-and-platform-measurements). Investigate variance above the 10 ms warm history budget. The oldest-match p95 still exceeds the target on some runs.
- [x] **Q04a** Compare the initial Script-enabled build with matching upstream Bash, including signals and job control. [86-group comparison](RELEASE.md#compatibility-and-drafts).
- [x] **Q04b** Repeat on each candidate. Include real Laravel and JS projects.
- [x] **Q05** Test a clean install, upgrade, rollback and uninstall on supported distributions. State architecture and library requirements. Confirm existing profiles, history and system Bash survive. Validate source and binary archives include current documentation and licenses.
- [ ] **Q06** Give a developer, an operator and a newcomer the jobs at the top without coaching. Record completion, wrong-target attempts, time to recover and unexpected side effects against their existing shell. Revise any flow that makes errors harder to detect.
- [x] **Q07** [Compare equivalent](RELEASE.md#six-shell-editing-comparison) startup and editing workflows with Bash, Bash plus ble.sh, Zsh, Fish and Nushell. Include configuration, fixtures and raw results. Avoid speed claims across unequal workloads.
- [x] **Q08** Prepare complete open-source distribution, attribution, contribution guide, supported versions and upstream patch policy. Source publication was approved on 15 December 2026.

| Proposed performance budget | Measurement |
|---|---|
| Clean startup under 10 ms, configured under 30 ms | Median to first usable prompt on a named reference host. Separate user startup costs. |
| Key echo median under 0.5 ms, p99 under 2 ms | PTY echo plus a separate full repaint measurement. Include unmatched history and a pending search. |
| Cached completion p95 under 5 ms, 100k history lookup p95 under 10 ms | Begin with identical fixtures. Report cold misses separately. |
| Idle RSS under 20 MiB and under 10 MiB extra over stock | Compare matching binaries. Track idle CPU over 60 seconds and investigate periodic wakeups. |

## Standalone Windows

Start at private 3542c5555551. Windows x86-64 runs alongside the Linux build. Preserve the existing Glacial controls and opt-in history. Keep packaging and test evidence in RELEASE.md.

- [x] **W01** Build the fork with bundled Readline, the same Rust engine and an app-local MSYS2 runtime. Compare ordinary Bash commands with stock MSYS Bash, including a failed pipeline.
- [x] **W02** Exercise Script reports, failures, subprocesses, cancellation, path conversion, a project fixture and saved history in a disposable Windows home.
- [x] **W03** Verify Glacial previews, keyboard editing, interruption and recovery in a Windows terminal. Measure shell startup and interactive cost separately.
- [x] **W04** Rebuild and extract the private package in a new location with no development tools on PATH. Verify checksums, dependencies, examples, rollback and the Linux regression check.

## Native macOS

Branch `macos/native` from `windows/msys2` at `ff0c1089610a`. [Native evidence and limits](RELEASE.md#native-macos-private-development) for `c6aae7c3dd79`. Keep the shared GNU Bash, bundled Readline and locked Rust engine. Run only on private standard runners after checking compute and storage. Desktop validation is separate. The startup and history targets above remain goals.

- [x] **M01** Build and run arm64 and x86_64 Mach-O shells, verify architecture, deployment target and linked libraries. Exercise directory identity, private workers, cancellation, SIGCHLD isolation and unlinked Vim drafts.
- [x] **M02a** Compare ordinary shell workflows with matching upstream Bash. Run Script fixtures, real Git and developer tasks, operator failure and recovery, Glacial PTYs and Linux and Windows regression checks.
- [x] **M02b** Reproduce the first SQLite write timeout on Intel. Verify 200 ordered writes in ten fresh sessions, capture, first database initialization, history queries and the full engine suite on both hosts.
- [x] **M03** Measure launch, key echo, preview changes, 100k history and idle resources on each native host. Record limits and outliers.
- [ ] **M03b** Repeat hosted timings on physical Macs to assess Intel startup and 2,000-entry echo outliers. Check the 100k history p95 against the existing goal and keep the optimization deferral in effect.
- [x] **M04** Package both slices and a universal build. Verify checksums, offline notices, install, upgrade, rollback, removal, Homebrew and ad hoc signatures without changing the login shell.
- [x] **M05a** Supply optional Solid and Glass Glacial presets for all five hosts. Verify native profile decoding, open Terminal.app, iTerm2 and Ghostty, and exercise insertion, preview, interruption, PTY resize and colorless recovery on both architectures.
- [ ] **M05b** Open both styles in Kitty and WezTerm on a Mac with working OpenGL. Check physical Option shortcuts, actual window resizing, contrast over a busy desktop, reduced transparency and assistive feedback in all five applications. Hosted VMs verified the config parsers only for Kitty and WezTerm.

## Ideas to evaluate separately

- [ ] **R01** Compare an optional local natural-language command draft with plain search. Require explicit invocation, understandable edits and no automatic execution. Keep remote providers off unless separately configured. Reject the feature if ordinary offline use suffers.
- [ ] **R02** Prototype richer keyboard overlays for large result sets only if the existing menu fails the navigation task. Test accessibility and cancellation before making a default choice.

**Out of scope** — Universal filesystem undo, silent remote installs, automatic privilege escalation, automatic execution of suggestions, AI on every key, replacing Readline wholesale and building a terminal emulator. Restoring an edit cannot undo an operation on a machine.

## What other shells teach us

The links describe the existing tools. The application to BAASH is a design recommendation.

| Reference | Useful behavior | BAASH decision |
|---|---|---|
| [Fish suggestions](https://fishshell.com/docs/current/interactive) · [abbreviations](https://fishshell.com/docs/current/cmds/abbr.html) · [directory history](https://fishshell.com/docs/current/cmds/prevd.html) | Accept part of a suggestion, expand a visible abbreviation at a useful cursor position and revisit directories. | Keep E01. Bring the same reversible interaction to H06 and P08. |
| [Zsh completion](https://zsh.sourceforge.io/Doc/Release/Completion-System.html) · [line editor](https://zsh.sourceforge.io/Doc/Release/Zsh-Line-Editor.html) | Contextual groups make choices manageable. A buffer stack lets someone interrupt their own work. | E04 and E07 preserve the half-written command during a lookup. |
| [PowerShell PSReadLine](https://learn.microsoft.com/en-us/powershell/module/psreadline/about/about_psreadline_functions) · [ShouldProcess](https://learn.microsoft.com/en-us/powershell/scripting/learn/deep-dives/everything-about-shouldprocess) | Discover help at the cursor. Participating operations can describe proposed changes. | E07 and O04 make help and preview available at the decision point, with explicit limits. |
| [Nushell tables](https://www.nushell.sh/book/working_with_tables.html) · [pipelines](https://www.nushell.sh/book/pipelines.html) · [custom commands](https://www.nushell.sh/book/custom_commands.html) | Data stays structured through a pipeline. Command signatures can drive user help. | L04 and L09 remove column parsing and duplicate help text. Mark operations that consume a whole stream. |
| [Elvish language](https://elv.sh/ref/language.html) · [Bash pipelines](https://www.gnu.org/software/bash/manual/html_node/Pipelines.html) | Byte and value flows have distinct behavior. Bash status depends on the pipeline and options. | O02 and L07 keep Bash behavior intact and make conversion explicit in Script. |
