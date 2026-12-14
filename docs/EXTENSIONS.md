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
