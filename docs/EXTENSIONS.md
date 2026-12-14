# User extensions · API 1

Place a TOML file in `~/.config/baash/plugins/`, or the corresponding
`XDG_CONFIG_HOME` directory. Restart BAASH and run `baash --plugins`.
See [example-plugin.toml](example-plugin.toml).

```toml
api = 1

[[commands]]
marker = "Cargo.toml"
label = "Run a focused test"
command = "cargo test"

[[snippets]]
on = "command.failure"
label = "Find a command"
command = "type -a '{}'"
```

Commands appear under Ctrl-X p. A marker is a single file or directory name.
BAASH checks up to 16 directories starting at the working directory and stops
at a Git root. For a parent project it wraps commands in a subshell with a
relative directory change. Markers on snippets check the current directory.
Ctrl-X n inserts snippets and places the cursor at the first literal `{}`,
removing those two characters.

The optional `on` selects a condition at the current prompt. Available
conditions are `shell.start` at the first prompt, `prompt` on each prompt,
`directory.change` on arrival, `command.start` and `command.finish` after
a command, `command.success` or `command.failure` according to the final
status, and `pipeline.finish` after multiple stages. Ctrl-X v shows the
last 64 lifecycle events, newest first. Success and failure are conditions
derived from the finish event. No command bodies are in the event list.

This declarative API exposes choices. It never loads executable callbacks.
Configuration is read once per session, including up to 32 regular plugin
files of at most 256 KiB each. Parse errors are reported without echoing
configuration contents. Check the inserted command before executing it.

## Subscription contract v1

The [machine-readable catalog](events-v1.json) distinguishes supported
prompt conditions from proposed event sources. Discover it with
`baash --events-json`. API 1 subscriptions are read-only. For declarative
items, use `on = "command.finish"` or another available name.
The original prompt spelling remains an alias for prompt.render.
An unavailable hook cannot match. A CLI lookup has only shell.start
and prompt.render. No event starts a program or rewrites a command.

The logical envelope contains api, name, sequence and fields. Sequence
increases within one session. Delivery order is registration order
within an extension and filename order across extensions. Consumers
must ignore extra fields, refuse a different API version and treat a
missing required field as an unavailable event. Event fields are
restricted to nonnegative edit revision numbers, shell exit statuses
from 0 to 255 and ordered vectors of stage statuses. No buffer text,
environment, path, arguments, terminal output or history may appear.
Private sessions never supply record contents to an extension.

| Phase | Delivery order |
|---|---|
| Start | shell.start once, then prompt.render before the first editable line |
| Editing | buffer.change increments revision, then cursor.move if needed. Pure movement retains revision. A Tab request follows any pending movement. |
| Completion | completion.request records the requesting revision. Apply only a result for the same revision, cursor and directory. Applying an edit starts another buffer.change. |
| Submission | submit after a deliberate acceptance, then command.start only for parsed input that executes |
| Foreground return | command.finish, pipeline.finish for a completed multi-stage pipeline, directory.change if needed, then prompt.render |
| Background return | job.finish at the next safe dispatch point after reaping, before the next prompt.render, in observed completion order |
| Exit | shell.exit once after normal shutdown begins. Abnormal process death can omit it. No delivery after exit. |

A partial edit, dismissal or cancelled request never emits submit.
Cancellation invalidates pending results. A listener cannot veto Bash
execution or consume a keystroke. Dispatch never recurses. Events caused
by an applied change queue behind the current dispatch. On overflow
drop obsolete movement and edit notifications first, invalidate pending
completions and resume at the next prompt. Unsubscribing cancels future
delivery and discards pending responses. No listener can call back into
the editor from a signal handler. A failed listener must leave the draft
and the rest of the session usable.

The API specifies the order of future hooks too. Version 1 of the local
TOML loader exposes conditions at the next prompt. It does not expose a
stream of callback payloads or install hooks marked unavailable.

## Local widgets

Use the same api = 1 plugin files for literal widgets. The example
uses an imaginary command. Type demo followed by a space and press
Ctrl-X then ; to review a completion. Enter inserts the line. Ctrl-X
then h explains demo --plan. The shortcut and project picker above
still accept snippets and commands with markers.

```toml
api = 1

[[widgets]]
kind = "highlight"
key = "demo"

[[widgets]]
kind = "help"
key = "demo --plan"
text = "Show the planned changes"

[[widgets]]
kind = "complete"
key = "demo "
text = "demo --plan"

[[widgets]]
kind = "suggest"
key = "demo a"
text = "demo action"

[[widgets]]
kind = "prompt"
text = "ops"
```

Highlight styles the first literal command using the operator color.
Help matches a command prefix ending at the token under the cursor.
Suggestions and completions require the typed prefix and must extend
the key literally. They use the normal BAASH exclusion filter. Local
suggestions precede saved outcomes when BAASH suggestions are enabled.
The independent completion picker leaves Tab and Bash providers alone.
A prompt label is limited to 24 ASCII letters, digits, spaces, dots,
hyphens or underscores. It appears on an enhanced non-private prompt
after any explicit target label. It cannot change a custom PS1.

Files are sorted by name. First definition wins for duplicate keys
of the same kind, duplicate completion text and prompt sections.
The loader accepts up to 32 TOML files, 64 widgets per file and
128 active widgets in total. Invalid files are skipped. More than
32 files disables loading to avoid choosing a filesystem-dependent
subset. Plugin parsing has a shared 40 ms deadline. No widget calls an
external process or accesses files while typing.

Use Ctrl-X then x to disable all plugin contributions for the rest
of the current session. A prompt section disappears on the next prompt.
The draft stays editable. To start without plugins for diagnosis use
`BAASH_PLUGINS=0 baash`. A separate CLI process reads its own settings.
To disable one file across launches, give it a suffix other than .toml.

## Local packages and rollback

A package is one API 1 TOML source file. Start with the
[project tools sample](project-tools.toml). Read the command strings
before installing. The CLI works offline. Run these commands from the
unpacked build or put its executable on PATH. Replace PIN with the full
SHA-256 printed by inspect.

```sh
baash --plugin inspect docs/project-tools.toml
baash --plugin install tools docs/project-tools.toml PIN
baash --plugins
baash --plugin review tools revised.toml
baash --plugin update tools PIN revised.toml NEW_PIN
baash --plugin remove tools NEW_PIN
baash --plugin restore tools PIN
```

Review prints both normalized declarations and digests. Update checks
the old and proposed pins together. Removal drops only the matching
managed plugin. Restore requires a free name and a matching snapshot
in the user configuration directory under `plugin-snapshots/`.
Snapshots stay there after removal. Keep those files for offline rollback.
Manual files are outside the manager. Do not edit the managed pin header.
A pin detects changes relative to the reviewed bytes. It does not identify
the author. Launch a new session to pick up changes.

Source files may be up to 250 KiB with at most 128 commands and snippets
combined. The existing session limits still apply. The sample checks
Git, Laravel, Docker Compose, Nuxt and PostgreSQL project markers.
Discovery reads local metadata. Only running the inserted command can
invoke a project tool or contact a service.

## Reviewed runbooks

Use a trusted runbook for repeated team jobs. The
[report example](../examples/script/report.toml) checks the Script program
before producing JSON. Put this development build on PATH for both steps.
Run the plan first and read every executable, argument and directory.
Use the full sha256 value as PIN with exactly the reviewed arguments.

```sh
baash --runbook plan examples/script/report.toml inventory=inventory.json
baash --runbook run examples/script/report.toml PIN inventory=inventory.json
```

API 1 accepts up to 64 named steps, parameters and required environment
names each. Every step supplies a fixed executable as argv[0], up to 127
additional arguments and a directory relative to the runbook. All working
directories must resolve inside its tree. Each `{field}` fills one argument.
Values are nonempty strings, signed 64-bit integers, true or false, or
relative paths without parent components. Pass each as one `name=value`.
Use the receiving tool's end-of-options marker where appropriate.

The plan includes required environment names and any that are missing.
Environment values are inherited by the programs. Arguments are visible
in the plan and process list, so keep private values out of them.
The digest binds the runbook, typed inputs, resolved directories and
argument vectors. It cannot attest to executable contents, PATH or the
behavior of a project script. Programs run with your usual permissions.

Run prints the plan and JSON outcome records to stderr. Child output
remains on its original streams. Failure stops subsequent steps and
returns the failed step's status. To allow an interactive retry, add
`--ask-retry` immediately after PIN. Check any partial effects before
typing `retry` to repeat just that step. Enter stops. Interrupts and
statuses of 128 or higher stop unconditionally. No rollback is implied.

## WebAssembly evaluation

Keep the current loader declarative. The [fixed experiment](../interactive/bench_extension.py)
ran an integer condition in a separate Node process. The module received
one status, returned one decision, declared no memory and imported nothing.
A second fixture trapped. The host caught the failure and ran the first
condition again. The test accepts no third-party input.

A fresh process plus the batch of calls exceeded the current 40 ms plugin
loading budget on the reference host. Keeping a runtime alive would add
idle resources and lifecycle handling for a condition that a TOML rule
already expresses. A different embedded runtime could have different
costs. Revisit only when a specific workflow needs executable code.

Any future prototype should start in a disposable process with no host
imports, WASI, filesystem, network, terminal, process creation or ambient
environment. Pass only an explicit event code and status. Exclude command
text, paths, history and drafts. Require a module size limit, memory
ceiling, instruction budget, output cap and wall-clock deadline before
testing untrusted modules. Reject failures and stale replies without
changing the editor. The experiment's two-second test timeout is its only
external deadline. It does not implement these proposed controls.

BAASH currently loads no WebAssembly modules or native plugin libraries.
A native in-process callback would share the shell's memory, environment,
files, terminal and permissions. A fault could terminate the whole shell.
Keep such code limited to explicitly trusted, reviewed builds. An ordinary
Bash function or profile runs with the user's permissions too. A plugin
pin alone does not grant callback access.
