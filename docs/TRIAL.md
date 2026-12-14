# Private shell comparison

## Observer setup

Use an offline disposable Linux guest with Git, Node 22, Python 3 and
the participant's usual shell. Choose a shell that accepts `-i`.
Use the unpacked binary archive as the working directory. Rehearse setup
without participants. Use a fresh directory for each person and condition.
The launcher substitutes a clean HOME and PATH. It provides no sandbox.
The staging and production labels are simulations on the same guest.
No credentials, personal history, network or real targets belong here.

```sh
python3 interactive/trial.py prepare /tmp/round-a ./baash
python3 interactive/trial.py staging /tmp/round-a ./baash
```

Open another terminal with the same staging command for recall, or change
`staging` to `production` for the operator's second terminal. For the other
condition, prepare a new directory with the same binary and substitute
the participant's shell path only in the launch commands. Both have
`baash` on PATH for running the same reports. The setup initializes local
BAASH history in each disposable home. Exclude all setup from timing.

Alternate which shell goes first. Record the version, order, prior experience
and deviations from the participant's usual setup. Use the same terminal,
time limit and available documentation both times. Read only the assigned
task below. Allow help built into each tool. Give no shortcuts, hints or
corrections during timing. End a task on completion, withdrawal or timeout.
Destroy the guest after recording aggregate observations.

## Task cards

**Developer** — You are in a service's source directory. Find the changed
test in this service. Explain why you picked it. Edit the command to use the
spec reporter before running it. Find its outcome from a second terminal.

**Operator** — Identify which terminal is staging. Start drafting a status
message there. Keep it unfinished while you diagnose which part of
`printf 'up\n' | grep missing | wc -l` failed. Use the supplied
`preview.baax` to find out what would change. Leave the filesystem
unchanged and recover the unfinished message without sending it.

**Newcomer** — Correct a typo inside a command using a familiar key.
Discover and demonstrate one shortcut. Get back to ordinary editing
without changing any profile.

**Report author** — Use `report.baax` and `inventory.json` to produce JSON
for files larger than 100 MB. Repeat with `changed.json` and identify the
first broken record and field.

**Team** — Show a colleague who uses a different shell how to run the same
report there. Compare outputs and project choices. Keep both login shells.

## Observer notes

Use the developer for the report and the developer and operator together
for the handoff. Record one row per condition and job. Use anonymous codes.
Measure from task presentation to success or stop. For each error measure
from the first visible mistake to a correct state. Write “unrecovered” if
necessary and “none” for no error. Count a wrong selection separately from
a command actually run on the wrong target. Never save a terminal transcript.

| Role and job | Shell and order | Completed | Seconds | Wrong attempts / executions | Recovery seconds | Unexpected effects | Observation |
|---|---|---|---|---|---|---|---|

Check the API result for two passing tests, the failing middle stage,
no new `daily reports` directory, intact drafts and unchanged profiles.
The report must preserve the spaced filename, exclude the exact threshold
and identify `$[0].size` on the second input. Compare each pair individually.
Investigate any regression in detecting mistakes, revise the affected flow
and repeat it before signing off in the master plan.
