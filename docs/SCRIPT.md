# BAASH Script

**Experimental edition 1 · Standard library 0.1.0**

BAASH Script is a programming language for building command-line tools. A typed function can read JSON records, filter them by field and expose its inputs as flags. Write the test in the same file. Everyday commands and unflagged files continue to use GNU Bash syntax.

Start with the [runnable examples](#try-the-development-build) or the [interactive walkthrough](https://baashell.com/docs/script/tutorial/). Later sections include design proposals. Use the examples in the repository to check syntax against the current implementation.

[BAASH master plan](PLAN.md#baash-script) · [First example](#one-report-three-ways) · [Running tools](#running-programs) · [Errors](#errors-and-cleanup) · [Syntax](#syntax-reference) · [Design evidence](#why-these-choices)

BAASH is pronounced **Bah-shell**. Save BAASH Script files with the **`.baax`** extension.

## Try the development build

The current source builds one executable for both languages. Some older binaries share the same shell banner and lack Script. Check `baash --script version` before running these examples.

With `baash` on PATH, start at the repository root and change into [examples/script](../examples/script).

```sh
bin="$(command -v baash)" &&
cd examples/script &&
"$bin" --script check inventory.baax
"$bin" --script run inventory.baax
"$bin" --script run rows.baax
"$bin" --script run large.baax
"$bin" --script explain B2104
```

The `check` command validates source without opening `inventory.json`. The
next two print the same JSON report. The last report reads regular files
in the current directory and prints tab-separated columns, escaping
control characters. No matches produce an empty table. Pass `-` as the
source to read a script from stdin. With a file, `read_stdin()` reads
UTF-8 data. Put `--json` immediately after `--script` for JSON errors on
stderr. Script input never falls back to Bash. A plain `baash file.baax`
still selects Bash regardless of the filename.

This subset includes top-level let and var, if, for, while, break and
continue, named records, lists, nullable fields, units and interpolation.
Shadowing is rejected. A local `use` declaration, such as `use "./schema.baax" { minimum }`, can
import `export type`, `export fn` and literal `export let` declarations. Imported files
are checked in full. Relative imports require a source file. File data
paths use the invocation directory. For a command with its own inputs, see the
[report with flags](../examples/script/report.baax). From examples/script
try these commands.

```sh
"$bin" --script check report.baax
"$bin" --script fmt report.baax --check
"$bin" --script test report.baax
"$bin" --script run report.baax --help
"$bin" --script complete report.baax
"$bin" --script run report.baax --inventory inventory.json --min 100MB --as-json
```

Declare functions before use. They take typed positional arguments.
A closure such as `fn(y: Int) -> Int { return x + y }` can capture an
earlier immutable x. Use this explicit form in place of arrow lambdas
in the design below. Function values can be returned, bound and passed
to row operators. Calls are limited to 48 nested invocations. Recursive
definitions and general named arguments for user
functions are outside this subset. A file with main allows declarations
and literal constants at top level. Only main takes CLI defaults and
flags. Its preceding /// comment supplies help. Completion prints flag
names one per line. Neither option evaluates the body.

Use `files`, `path`, `join`, `read_text`, `env.get`, `stream`, `where`,
`map`, `take`, `select`, `count`, `sort_by`, `collect`, `table`, `print`,
`warn`, `json.decode`, `json.write` and `json.lines.write`. Use a list for
one JSON array. Use lines for streaming output. Raw Json retains numeric
spellings. Typed decoding supports Int, Size, String, Bool, Json, lists,
records and optional fields. Use Json for decimals. The source limit is
1 MiB per file, 4 MiB across imports, 24 files deep. Inputs and individual
materializations use a 64 MiB limit with estimated row costs. This is
neither a process memory cap nor a sandbox. Only run trusted programs.

### Versions and migration

`baash --script version` reports experimental language edition 1 and
standard library 0.1.0 independently of `baash --version`. For automation
use `baash --script --json version`. Existing checkpoint B scripts need
no changes. Files without a directive use edition 1 and the bundled
standard library. To require an exact pair, put these comments before
the first statement, after any shebang.

```text
# edition 1
# stdlib 0.1.0
```

Check the root file and run the project's tests with the new binary
before changing pins. Each imported file checks its own directives.
An unsupported or repeated directive stops loading before effects.
A future edition must keep the original examples in
interactive/fixtures/edition1 working under edition 1 or report a
migration requirement. Use a matching runtime for an unsupported pin.
Review a new standard library version before changing the directive.

### Vim integration

Add the absolute path to editors/vim in the checkout or binary archive
to Vim's runtimepath before enabling filetype plugins. Try it for one
session from the archive directory with a saved file.

```sh
BAASH_ROOT="$PWD" vim -Nu NONE -i NONE \
  --cmd 'let g:baash_executable = $BAASH_ROOT . "/baash"' \
  --cmd 'execute "set runtimepath^=" . fnameescape($BAASH_ROOT . "/editors/vim")' \
  --cmd 'filetype plugin on' examples/script/report.baax
```

Use `:BaashCheck` and `:lopen` for the first diagnostic.
`:BaashHover` shows help for common built-ins under the cursor.
`:BaashFormat` changes the buffer for review. Save explicitly to keep
the changes. Check and format require the buffer to match the saved
file. This integration supplies no default mappings and never runs
your script. Vim 9.1 is the tested editor.

## The promise

Type familiar commands at the prompt. When a command grows into a program, give its author a way to name inputs, pass arguments intact, work with records and explain a failure to the next person on call. A one-off report should fit in a few lines. Turning it into a tested team tool should preserve those lines.

| If you know… | Keep doing this | Use Script when… |
|---|---|---|
| Bash | `git status`, `*.log`, `$HOME`, pipes, redirections and familiar scripts in Bash | Quoting, parsing columns or remembering which stage failed starts to dominate the task. |
| Python | Small functions, readable loops and named arguments | The job mostly coordinates local programs, files and a CLI. |
| SQL or spreadsheets | Think in rows, filters, projections and ordering | Data comes from mixed sources and needs to flow into a terminal or CI. |
| Operations | Check the target, inspect the plan, apply deliberately and record the result | A repeated manual procedure needs the same checks every time. |

### First minute

```text
let name = "Valentin"

if name != "" {
    print("Hello {name}")
}
```

`let` binds a value once. Names have no dollar prefix. Interpolation accepts a name or field path. A misspelling is an error at the use site. `print` writes one line. The program needs no project, manifest, daemon or network.

## One report three ways

**Job** — List regular files larger than 100 decimal megabytes, smallest first. Keep filenames intact. Make the same rule work with a fixture, an inventory export and a real directory.

### 1 · At the terminal

The [directory report](../examples/script/large.baax) reads regular files in the current working directory.

```text
files(".")
    | where(.size > 100MB)
    | sort_by(.size)
    | select("name", "size")
    | table()
```

`files` returns a stream of records with `name: String`, `path: Path` and `size: Size` for direct regular files, including dotfiles. The display name escapes invalid UTF-8 bytes. Use the original `path` when invoking tools. It skips directories and symlinks, never follows them implicitly and fails on unreadable metadata. `.size` belongs to the current row. A table is the last operation because rendered columns lose type information.

### 2 · As a rule with a test

```text
type Entry = {name: String, size: Size}

fn large(rows: Stream[Entry], min: Size) -> List[Entry] {
    return rows
        | where(.size > min)
        | sort_by(.size)
}

test "strict threshold and spaces in filenames" {
    let rows = [
        {name: "small.log", size: 12B},
        {name: "exact.tar", size: 100MB},
        {name: "nightly backup.tar", size: 240MB},
        {name: "build.zip", size: 120MB}
    ]
    let result = large(stream(rows), 100MB)
    assert_eq(result | map(.name) | collect(), ["build.zip", "nightly backup.tar"])
}
```

`stream` iterates a list once. `sort_by` consumes the stream and returns a stable, replayable list. Changing `>` to `>=` would fail the test and show the extra entry.

### 3 · As a tool shared with CI

Append this entry point to the rule and test above. A single signature supplies CLI parsing, usage, completion and input validation.

```text
/// Report large files from a directory or a JSON inventory.
fn main(root: Path = path("."), *, min: Size = 100MB, inventory: Path? = null, as_json: Bool = false) {
    let rows = if inventory != null {
        stream(json.decode(read_text(inventory), as: List[Entry]))
    } else {
        files(root) | select("name", "size")
    }

    let report = large(rows, min)
    if as_json {
        json.write(report)
    } else {
        table(report)
    }
}
```

The complete example is [report.baax](../examples/script/report.baax). From `examples/script` run the following command.

```sh
baash --script run report.baax --inventory inventory.json --min 100MB --as-json
```

Input in `inventory.json` uses exact byte counts.

```json
[
  {"name":"nightly backup.tar","size":240000000},
  {"name":"exact.tar","size":100000000},
  {"name":"build.zip","size":120000000}
]
```

Expected stdout is one JSON array followed by a newline.

```json
[{"name":"build.zip","size":120000000},{"name":"nightly backup.tar","size":240000000}]
```

`--inventory` selects the JSON source. Without it, `root` defaults to the current directory. Passing a directory along with `--inventory` is redundant in this example and the inventory wins. Both paths use the same testable rule. A zero-row result is `[]` and exits successfully.

## Mode and command line

The executable selects the parser using an explicit option before reading source. A `.baax` suffix helps humans and editors. It never silently switches languages. Existing Bash `let`, `source`, aliases, startup files, job control, byte pipes, `baash -c` and `baash file.sh` keep Bash behavior. Never retry a failed parse in the other language.

| Invocation | Behavior |
|---|---|
| `baash --script run job.baax [arguments]` | Parse and check the whole module graph, then run top-level statements or `main`. Skip interactive startup files. |
| `baash --script prompt` | Experimental terminal with a separate in-memory history. Each submission is an independent stdin program. |
| `baash --script run -` | Read source from stdin. Data on stdin is then unavailable. Require a real source path for relative imports. |
| `baash --script check job.baax` | Resolve local and locked modules and validate types. No script execution, command completion, downloads or profile evaluation. |
| `baash --script fmt job.baax` | Print canonical source. `--check` reports differences. `--write` explicitly replaces the file after successful parsing. |
| `baash --script test job.baax` | Run named tests in declaration order. Skip top-level actions and `main`. |
| `baash --script run job.baax --help` | Derive usage from declarations and `///` documentation without executing script code. |
| `baash --script explain B2104` | Show an offline explanation and a suggested fix. |
| `baash --script complete job.baax` | List generated flags without running the body. |
| `baash --script version` | Print the language edition and standard library version. |
| `baash --script pkg lock` | Regenerate the lockfile for local path dependencies. |
| `baash --script pkg sync --locked` | Verify [local packages](#locked-local-packages) and prepare their snapshot. |

A possible shebang on systems with `env -S` is `#!/usr/bin/env -S baash --script run`. Use the explicit invocation in portable documentation. At `script>`, try `print(21 * 2)`. Enter `:begin`, then a declaration and its uses on separate lines. Enter `:end` to check and run that submission or `:cancel` to discard it. A later submission cannot see earlier bindings and does not replay earlier effects. Readline retains up to 100 submissions in this process only, omitting lines over 4 KiB and submissions starting with a space. Use `:quit` or Ctrl-D to return to the parent shell. Each submission has the same 1 MiB source cap as a file. Exceeding it closes the experimental prompt to prevent execution of an incomplete block.

**Command-line rules.** Before `*`, parameters are positional. After it, names become long flags with underscores translated to hyphens. A default makes an argument optional. Missing required inputs, duplicate flags, unknown flags and invalid units produce usage on stderr before any action runs. A false-default Boolean is enabled by its flag. `--` ends flag parsing so a literal path beginning with a dash can be passed. Entry points without a return annotation return `Unit`. An explicit `main(...) -> Int` may select a process status from 0 to 125.

## Everyday language

### Bindings and data

```text
let project = "api"
let timeout: Duration = 30s
var attempts = 0
attempts += 1

let settings = {name: project, timeout: timeout, owner: null}
let region = env.get("REGION") ?? "local"
print("{project} runs in {region}")
```

| Kind | Examples and rules |
|---|---|
| Scalars | `Bool`, signed checked 64-bit `Int`, finite binary64 `Float`, UTF-8 `String`, raw `Bytes` and `Unit`. Conversion is explicit. No truthiness. |
| Practical values | `Size` is nonnegative bytes. `100MB` is 100,000,000 bytes. `100MiB` is 104,857,600. `Duration` uses checked nanoseconds and accepts `ms`, `s`, `m` and `h`. Compare like units only. |
| Paths | `Path` has platform-native components. `path("log").join("api.log")` constructs a path without accessing it. Paths passed to programs preserve native bytes. Invalid UTF-8 requires explicit conversion for JSON. |
| Containers | `List[T]` is homogeneous and replayable. `Stream[T]` is single-pass. `Map[String, T]` has dynamic keys. Records have named fields and structural types. `type` gives a shape a reusable name. |
| Optional values | `T?` permits `null`. `a?.owner` safely reads a nullable receiver. `a ?? b` uses `b` only for null. A guard like `if p != null` narrows an immutable binding. Empty text and zero are valid values. |
| JSON | Untyped `Json` preserves the JSON tree and exact number tokens. Typed decoding checks every field, including integer range. `Size` decodes from a nonnegative integer byte count. Preserve explicit null in raw JSON. Missing optional fields become null when typed. Reject duplicate object keys. A named record decoder keeps only declared fields, allowing unrelated upstream additions. |
| Functions | A function can be passed, returned or stored. Closures capture immutable values by value. Freeze a mutable binding into a `let` before capture. No implicit access to the caller's local variables. |

Bindings are lexical. `var` permits reassignment to the same type. Collections have value semantics. Duplicate declarations in one scope are errors. A nested binding that hides an outer local earns a warning. A nonempty list infers a common type. Empty lists and null alone need a contextual type or annotation. A null record field can be inferred as the literal null type. Indexing starts at zero. Out-of-range indexing raises `IndexError`. `items.get(i)` returns an optional value.

### Expressions and control flow

```text
fn label(code: Int) -> String {
    return match code {
        0 => "ok",
        1 => "no matches",
        n if n > 128 => "interrupted or tool-specific",
        _ => "check stderr"
    }
}

fn transform(xs: List[Int], f: fn(Int) -> Int) -> List[Int] {
    return xs | map(f) | collect()
}

let doubled = transform([1, 2, 3], n => n * 2)
for n in doubled {
    if n > 4 { break }
    print(n)
}
```

`label` is a policy for a particular search tool. Exit 1 has no universal interpretation. `match` checks arms in order. Closed variants must be exhaustive. Open values require a default unless the checker proves coverage. Records support destructuring such as `{name: n, size: s} if s > 1GB => n`. Guards must be Boolean.

`if` as an expression requires both branches and a compatible result. A block yields its final expression for `if` and `match`. Functions with non-Unit results use explicit `return` on every path. `for` consumes a sequence, `while` repeats while a Boolean holds, and `continue` skips to the next iteration. Unbounded work should expose cancellation.

### Structured pipelines

`x | f(a)` means `f(x, a)`. A pipeline stays a value until it reaches a sink. Dropping an unconsumed stream or unused process description is a diagnostic. Top-level scripts never guess an output format.

| Operation | Behavior | Memory implication |
|---|---|---|
| `where(.active)`, `map(.name)`, `select("name", "size")` | Filter, transform or project. Field names are checked when the shape is known. | Stream one row at a time. |
| `take(10)` | Stop requesting rows after ten and close the source. | Bounded. |
| `sort_by(.size)`, `collect()` | Read all rows, preserving source order for ties. | Materialize up to a configured byte limit, then raise `LimitError`. Never silently truncate. |
| `table()`, `json.write(rows)`, `json.lines.write(rows)` | Human-readable display, one complete JSON value or a sequence of independent JSON records. | Table samples a bounded window. JSON arrays require a finite list. Lines stream and can have a valid partial prefix on failure. |

`.size` is shorthand for `row => row.size` inside a row-taking operator. Nested callbacks must use named parameters to avoid ambiguity. A single-use stream cannot be consumed twice. Use `collect()` deliberately if two consumers need the same data. The checker should flag a full sort before `take` on a potentially unbounded source.

## Running programs

The development build supports direct argv, byte pipelines and the options
below. Capture closes stdin and returns final stdout, final stderr and
`errors`, a list of stderr buffers in stage order. There is no input option
yet. A pipeline has at most 64 stages. The shortest timeout applies to
the entire pipeline. Use a positive duration. This is a cooperative
deadline between system calls. A blocked spawn or filesystem call can
delay it. Captured and non-terminal commands use isolated process groups.
With terminal stdin, `run` preserves foreground access and can stop only
its direct children on timeout. Detached grandchildren can outlive a run.

The rightmost unexpected status becomes the Script exit code. An unexpected
zero still fails the script with 1. Launch errors use 126 or 127, timeout
uses 124 and interruption uses 130. Machine diagnostics include the failing
stage and completed pipeline statuses when available. They omit raw stderr
and arguments.

A command is a program plus arguments. Pass each argument once, even if it contains spaces, quotes, a newline or a wildcard. Script never reparses these values as shell source. Use `--` where the called program accepts it to distinguish options from filenames.

```text
let file = path("reports/nightly backup.txt")
run("git", "diff", "--", file)

let result = capture("grep", "-F", "--", "ERROR", file, accept: [0, 1])
if result.code == 1 {
    print("No matching log lines")
} else {
    write_stdout(result.stdout)
}
```

| Primitive | Contract |
|---|---|
| `cmd(program, ...args)` | Build an inert process description. Each String or Path is one argument. `...args` explicitly spreads a list. A NUL byte is invalid. No implicit globbing, alias expansion or environment substitution. |
| `run(program, ...args)` or `run(spec)` | Start and wait. Inherit standard streams by default. Return a status record on accepted exit. |
| `capture(program, ...args)` or `capture(spec)` | Close stdin. Drain stdout and stderr separately and concurrently. Return `{code, stdout, stderr, errors, stages}` with byte buffers. Apply limits and a deadline when supplied. |
| `cwd: dir`, `env: overrides`, `timeout: 30s`, `accept: [0, 1]` | Named options affect only this invocation. Default success is 0. An absent executable, a signal and a timeout are never accepted as numeric statuses. |
| `text.decode(bytes)`, `json.decode(text, as: T)` | Explicitly validate UTF-8 and then a data shape. Preserve trailing newlines unless the caller asks to trim. |
| `run("bash", "./legacy.sh", name)` | Cross into a known Bash script deliberately. The script owns shell expansion and receives the argument as data. |

### Translating familiar Bash tasks

| Task | Bash today | Proposed Script |
|---|---|---|
| Show a file | `cat -- "$file"` | `run("cat", "--", file)` |
| Read an optional environment variable | `region=${REGION-local}` | `let region = env.get("REGION") ?? "local"` |
| Keep a value containing whitespace | `name="nightly backup"` | `let name = "nightly backup"` |
| Pass a list as separate arguments | `tool "${args[@]}"` | `run("tool", ...args)` |
| Get a program's output | `value=$(tool)` | `let value = text.decode(capture("tool").stdout)` |

The last row has an intentional difference. [Bash command substitution](https://www.gnu.org/software/bash/manual/bash.pdf#page=42) removes trailing newlines. Script preserves them so callers can decide. There is no implicit `eval` or automatic invocation of an unrecognized identifier.

### Byte pipes and status

```text
let search = cmd("grep", "-F", "--", "WARN", "app.log", accept: [0, 1])
let report = search | cmd("sort") | cmd("uniq", "-c")
let result = capture(report, timeout: 10s)
write_stdout(result.stdout)
```

The operator between two process descriptions builds a byte pipeline. `run` or `capture` starts its stages together. A record pipeline cannot be attached to a byte pipe without explicit encoding or decoding. `cmd("ls")` invokes the operating system tool. `files(".")` produces records. This prevents a local alias or a different `ls` layout from changing a report.

In Script, check every stage against its own accepted codes. A `[0, 2, 0]` pipeline fails at the second stage. If several fail, report the rightmost unexpected failure and retain every status and signal. Keep per-stage stderr separate in capture mode. The final stdout is the captured value. Earlier stdout flows directly to the next program. A broken pipe is reported unless the caller explicitly chose an early-ending consumer policy. Ordinary Bash continues to use its own pipeline rules.

**Development limits.** Cap each captured stream at 8 MiB and materialized collections at 64 MiB per operation. Exceeding a capture limit stops and reaps children before returning a diagnostic. These figures are design assumptions for measurement. A per-operation limit cannot bound a whole process. Prefer streaming large data.

## Errors and cleanup

In the development build, use a typed catch binding and rethrow unexpected
errors. This example handles a missing file and lets other read errors
reach the caller.

```text
try {
    print(read_text("report.txt"))
} catch err {
    if err.kind != ErrorKind.NotFound { throw err }
    warn("Report is missing")
}
```

The binding exposes `code`, `message`, nullable `stage` and `status`, and
`stages`. Compare `kind` with `ErrorKind.NotFound`, `.Io`, `.Timeout`,
`.Launch`, `.Exit`, `.Signal`, `.Limit`, `.Data` or `.Value`. An explicit
exit 130 is an Exit. Cooperative SIGINT during a process call is Cancelled
and skips catch. The first fault retains its original location on rethrow.
`defer call(...)` evaluates the call at block exit using the bindings then
in scope, in reverse registration order. At most 64 additional failures
are reported as code, byte offset and tool status. Keep cleanup short and
give external cleanup commands a timeout.

The development build also supports match. An unguarded binding or
underscore covers the remaining inputs. The checker requires both Boolean
cases or a fallback. For strings, numbers and other open inputs always
provide a fallback. Guards never count toward coverage. Flat record
patterns bind only the named fields and a matching record without a
guard covers all remaining records of that type. For example,

```text
let item = {name: "large.tgz", size: 2GB}
print(match item {
    {name: n, size: s} if s > 1GB => n,
    _ => "small"
})
```

The same recovery can be written inside a function.

Ordinary failures propagate automatically. Use `try` only where recovery is meaningful. This lets a short script stop on a bad command without making every line repeat a status check. Catching an error must not discard the original source location.

```text
fn show_report(file: Path) {
    try {
        print(read_text(file))
    } catch err {
        match err.kind {
            ErrorKind.NotFound => warn("Report is missing"),
            _ => throw err
        }
    }
}
```

An error includes `kind`, stable diagnostic `code`, source span, message and cause. Process errors also carry stage, exit or signal, duration and bounded stderr. Reports omit argument values, environment values and raw input by default. `warn` goes to stderr. Unhandled failures stop subsequent actions. A catch intended for a missing file cannot absorb cancellation.

```text
fn count_rows(input: Path) -> Int {
    let reader = open_lines(input)
    defer reader.close()
    return reader | count()
}
```

`defer` registers cleanup after successful acquisition. Run it in reverse order when the enclosing block exits, including return, failure and cooperative cancellation. Preserve the first error and attach cleanup errors. Forced termination or power loss cannot guarantee cleanup. Successful earlier effects stay visible.

### Diagnostic contract

Suppose the second inventory record contains `"size":"large"`. The proposed plain terminal diagnostic identifies the input field and where it was decoded.

```text
B2104  inventory.json  $[1].size
Expected Size as a nonnegative integer byte count. Found String.
  large.baax  in main
  stream(json.decode(read_text(inventory), as: List[Entry]))
                                               ^^^^^^^^^^^
Use an integer byte count in the inventory, for example 120000000.
Details  baash --script explain B2104
```

Include file, line and column when available, a short span, the field path and one actionable fix. Machine output uses stable codes and structured spans on stderr. A typo in source fails before the first command. Bad data discovered at runtime can follow earlier output. CI consumers must check the final status.

| Exit | Meaning |
|---|---|
| 0 | Completed, including intentionally accepted tool statuses. |
| 1 | Unhandled runtime, data or assertion failure. |
| 2 | Usage, parse, type or unresolved import error. |
| 124 | Deadline elapsed. |
| 126 or 127 | Program could not be invoked or was absent, respectively. |
| 130 | User interruption. Stop scheduling work and wait for cleanup. |
| Other tool failure | Preserve the failed tool's code when representable. Report a signal as 128 plus its number on Unix. |

Codes can overlap with a tool's own result. Use the diagnostic kind and stage for machine decisions. An explicit `main` result sets the code only on normal completion.

## Operator workflows

### Preview a supported action

In the development build, these two lines only inspect the target.

```text
let change = fs.plan_mkdir(path("new report"))
print(change.summary)
```

Add `print(change.apply())` to explicitly request creation in that same
run. The result is Created or Unchanged. A plan pins an existing parent
directory and any observed target. The Linux implementation requests
0700 subject to umask, rejects a final symlink and never creates missing
parents. A concurrent rename after the identity check can move the pinned
parent, but cannot redirect creation to its replacement. Check the host
and effective uid. The SSH hint only reports the presence of SSH_CONNECTION.
There is no general command preview. The CLI form below is proposed.

```text
/// Create a report directory only when explicitly requested.
fn main(target: Path, *, apply: Bool = false) {
    let change = fs.plan_mkdir(target)
    print(change.summary)
    if apply {
        change.apply()
    }
}
```

`fs.plan_mkdir` resolves the target and observes current state without creating it. Its summary shows the host, absolute path and intended change. An existing directory is a no-op. A conflict is an error. Applying rechecks the relevant parent and target, refuses a stale plan and reports the result. A file operation needs an implementation that handles concurrent changes safely.

Preview belongs to an action that can describe its effects. Arbitrary external tools cannot be assumed safe to simulate. There is no global dry-run switch that executes a command to discover its effects. Operators must be able to tell the difference between displaying arguments and verifying an action.

### Run independent checks with a ceiling

Run from a directory containing engine. Each command receives its own cwd.

```text
let projects = [path("."), path("./engine")]
fn check_project(dir: Path) -> String {
    let output = capture("pwd", cwd: dir, timeout: 2s)
    return text.decode(output.stdout)
}
let results = parallel_map(projects, limit: 2, do: check_project)
json.write(results)
```

Supply a list, a limit of 1 through 32 and a typed one-argument function.
Results preserve input order. Output written directly by workers can
interleave. On failure BAASH stops dispatch, cancels remaining work and
joins workers after their defers. The diagnostic identifies the failing
item and counts completed and cancelled tasks, including unstarted ones.
With `on_error: "collect"` each row contains ok, value and error. The
last two fields are optional. Ctrl-C still cancels the group.

Use materialized data. Each worker owns its streams. Nested batches,
shared stdin and non-regular read_text inputs are unavailable in workers.
External programs get closed stdin and separate process groups. Limit
retained results to 64 MiB in total. Individual captures use their usual
limits, so lower the concurrency for large responses. Cancellation is
cooperative. Blocking filesystem calls and defers can delay it. Supply
timeouts for external cleanup and avoid programs that detach themselves.

### Convert records and timestamps

```text
type Entry = {file: Path, size: Size, ok: Bool, retry: Int?}
let rows = csv.decode(read_stdin(), as: Entry)
rows | where(.ok) | csv.write()
```

Supply a header with distinct names. Columns may appear in any order.
Declare only the fields needed. Each declared column must be present.
CSV supports String, Path, Bool (true or false), Int and Size (nonnegative
bytes). An empty optional cell means null. CSV output uses record order
and emits the header with the first row. Quote validation happens before
iteration. A later conversion error can leave earlier output visible.

Use `json.lines.decode(text, as: Row)` for one JSON value per line,
or omit as for raw Json. Blank lines are invalid. Both decoders consume
a bounded input string and return a stream. Only requested JSON lines
are decoded. Use collect before writing to reject the whole input first.

`time.parse("2024-03-01T00:30:00+01:00")` and `time.now()` return Int
Unix seconds. Use whole-second RFC 3339 timestamps with an offset.
`time.format(seconds)` emits UTC. For a Path, fs.parent returns an
optional Path. fs.name and fs.extension return optional UTF-8 strings.
These component operations perform no filesystem lookup.

### Read an API response

```text
type User = {name: String, email: String?, active: Bool}

fn main(url: String) {
    let response = http.get(url, timeout: 10s, max_bytes: 2MiB)
    let users = json.decode(text.decode(response.body), as: List[User])
    users
        | where(.active)
        | select("name", "email")
        | json.lines.write()
}
```

This example makes an explicit network request. The Linux helper
requires /usr/bin/curl and accepts HTTP or HTTPS. It disables curl
configuration files and URL globbing. Normal proxy environment settings
apply. URLs are process arguments and must not contain secrets. Supply
a positive timeout and a maximum body size from 1 byte to 8 MiB.
The response has an Int status and Bytes body. Non-success HTTP responses raise an error with the status. The helper does not follow redirects or retry by default. A nullable email can stay null. Missing `active` is a data error. A local fixture can exercise the same decoder offline.

## Modules, tests and packages

The current runner checks all tests, runs those in the requested file in
source order and stops at the first failure. Each runs in a fresh temporary
directory with a new set of declarations. Actions outside tests and main
are skipped. A test can refer to literal constants, imported names and
functions. A test cannot depend on an effectful top-level initializer.
No tests is a failure. Assertions give the location, test name and a
bounded comparison, such as a differing list index. Treat test files as
trusted executable code.

The first formatter normalizes indentation, token spacing, blank lines
and final newlines. It preserves comments, literal contents and existing
line breaks inside expressions. It checks token equivalence and formats
twice before returning output. `--check` reports B2702 and exits 1 on
drift. `--write` replaces a changed regular file via a sibling temporary
file. It rejects symlinks, multiple hard links and files owned by other
users. It preserves ordinary mode bits. Extended attributes and ACLs are
outside this first implementation.

A single script needs no setup. Split shared code only when a second caller benefits. The module below could live at `lib/labels.baax`.

```text
export fn status_name(ok: Bool) -> String {
    return if ok { "ready" } else { "needs attention" }
}
```

A sibling script imports the symbol relative to its own location.

```text
use "./lib/labels.baax" {status_name}

test "failure is visible" {
    assert_eq(status_name(false), "needs attention")
}

fn main() {
    print(status_name(true))
}
```

- **Module loading.** An imported file may declare types, functions, tests and literal immutable constants. Reject executable top-level statements and cyclic imports with the import chain. Imports expose only named exports. No package lookup from the caller's working directory.
- **Tests.** Each test gets a fresh temporary working directory and isolated language bindings. `assert` and `assert_eq` report the source expression and a bounded difference. Tests are executable code with the invoking user's access. Temporary fixtures isolate test data. They cannot sandbox arbitrary programs.
- **Formatting.** Four spaces, one space around operators, braces on the opening line, leading pipes on continuation lines and a final newline. Preserve comments and string contents. A second format pass must produce identical bytes.
- **Versioning.** A standalone file with no directive currently uses experimental edition 1. A leading `# edition 1` after an optional shebang pins it explicitly. Unsupported editions fail before any action. Shell versions do not change grammar implicitly.
- **Dependencies.** A project may declare direct dependencies in `baash.toml`. `baash.lock` records exact versions, sources and checksums for the full graph. Explicit package commands resolve or update. Execution, help, formatting and checking never install dependencies. A missing or mismatched entry explains how to prepare it separately.

### Locked local packages

Put `baash.toml` beside the entry script. This example imports the local
formats package with `use "formats" {render}`.

```toml
[package]
name = "ops-reports"
edition = 1

[dependencies]
formats = { path = "./formats" }
```

In formats/baash.toml use a package table with name "formats", edition 1
and an optional exact version such as "1.2.3". Without a version the
identity is local plus its digest. Supply formats/lib.baax with an
export such as `export fn render(n: Int) -> Int { return n + 1 }`.
Run these commands from the entry script directory.

```sh
baash --script pkg lock
# Review and commit baash.lock along with baash.toml.
baash --script pkg sync --locked --offline
baash --script check report.baax
```

Only lock regenerates the canonical JSON lockfile. Sync checks every
manifest and library against its SHA-256 digest and prepares a local
snapshot in .baash-cache.json. A source change requires a fresh lock,
review and sync. Execution reads the verified snapshot even if a working
copy changes. Run sync in CI to detect drift in the source directories.
To populate a clean directory containing the reviewed lock, manifest
and script, pass an approved copy of that snapshot as a bundle.

```sh
baash --script pkg sync --locked --offline --bundle /media/reviewed/formats.json
```

A bundle contains source text. Keep it private. Integrity depends on a
trusted lockfile. No command contacts a registry. Each dependency is a
real subdirectory of its declaring package. A library is one lib.baax
and may import declared packages by name. Use relative imports for
unpackaged code. The loader accepts at most 128 manifest entries,
24 levels and 4 MiB of manifest and module text combined.

## Syntax reference

This is a compact grammar sketch for readers. It illustrates the proposed surface syntax. It leaves detailed error recovery, Unicode identifier policy beyond ASCII and library internals open.

```text
file        = { import | type_decl | function | test | statement }
import      = "use" string "{" names "}"
type_decl   = [ "export" ] "type" name "=" type
function    = [ "export" ] "fn" name "(" parameters ")" [ "->" type ] block
parameter   = name ":" type [ "=" expression ]
parameters  = [ parameter { "," parameter } ] [ separator "*" "," parameter { "," parameter } ]
test        = "test" string block
block       = "{" { statement } "}"
statement   = binding | assignment | expression | "return" [ expression ]
            | "for" name "in" expression block | "while" expression block
            | "break" | "continue" | "defer" call | "throw" expression
            | "try" block "catch" name block
binding     = ( "let" | "var" ) name [ ":" type ] "=" expression
assignment  = name ( "=" | "+=" | "-=" ) expression
expression  = lambda | conditional | match | pipeline
conditional = "if" expression block [ "else" (block | conditional) ]
match       = "match" expression "{" arm { "," arm } [ "," ] "}"
arm         = pattern [ "if" expression ] "=>" (expression | throw_expr)
pipeline    = operand { "|" stage }
stage       = call | qualified_name
lambda      = (name | "(" [ names ] ")") "=>" (expression | block)
call        = callee "(" [ argument { "," argument } [ "," ] ] ")"
argument    = expression | name ":" expression | "..." expression
type        = ( name [ "[" types "]" ] | record_type | function_type ) [ "?" ]
```

`separator` is a comma when positional parameters precede `*` and empty otherwise. `names` and `types` are comma-separated lists. `operand` covers operators, literals, names, calls, field access, indexing and grouped expressions. `throw_expr` is `throw` followed by an expression. A function may use just `fn main(*, verbose: Bool = false)`. Default arguments must be constant expressions or a pure path literal constructor. Required positional parameters precede optional ones. Named arguments follow positional arguments. `as: List[Entry]` in a decoder is a type argument.

| Topic | Rule |
|---|---|
| Layout | UTF-8 source, LF or CRLF. Newlines separate statements. Continue inside delimiters, after an incomplete operator or before a leading pipe. Braces delimit blocks. No indentation-sensitive parsing. |
| Names and comments | Identifiers initially use ASCII letters, digits and underscore, starting with a letter or underscore. `#` comments run to end of line. `///` attaches help text to the next declaration. |
| Strings | Double quotes interpolate simple names and field paths. `{{` and `}}` emit literal braces. Use `\n`, `\t`, `\"` and `\\` escapes. Single quotes are literal. Use a binding for complex expressions. |
| Values and calls | `[a, b]` is a list. `{key: value}` is a record when an expression is expected. `x.field` reads a field. `x[i]` indexes a sequence. `fn(Int) -> Int` describes a function type. |
| Operators, tightest first | Calls, indexing and field access → unary `!` and `-` → `* / %` → `+ -` → comparisons → equality → `&&` → `\|\|` → `??` → pipeline. Parenthesize mixed expressions. Logical and fallback operators short-circuit. |
| Equality and numbers | Compare like types. `Int / Int` truncates toward zero. Division by zero and checked overflow raise arithmetic errors. Compare strings by exact code points. Sorting is stable. |
| Entry rules | A file has either executable top-level statements or one `main`. Declarations and tests can accompany either. The checker rejects both execution styles in one file. |

## Why these choices

Two kinds of evidence inform this design. Surveys describe what developers report valuing. Reference documentation shows how a specific feature works. The tradeoffs below are BAASH recommendations. A popular language alone cannot tell us whether a particular syntax helps an operator.

| Evidence | Friction it addresses | Choice and cost for BAASH |
|---|---|---|
| The [Go developer survey](https://go.dev/blog/survey2025) highlights how the standard library and tooling work together. The [Go command](https://pkg.go.dev/cmd/go) groups common development tasks. | Teams lose time agreeing on a formatter, test invocation and package setup. | Bundle check, fmt, test and offline help. One supported format reduces choice and simplifies review. |
| The [Rust survey](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results/) found value in extended compiler explanations. [Rust matching](https://doc.rust-lang.org/book/ch06-02-match.html) and [recoverable errors](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html) make alternate cases visible. | A terse failure leaves the next operator guessing. | Keep diagnostic codes, exhaustive matching and structured failure data. Use automatic propagation for short scripts, accepting less visible failure sites than Rust's explicit `?`. |
| [Python subprocess](https://docs.python.org/3/library/subprocess.html) accepts argument sequences. [pathlib](https://docs.python.org/3/library/pathlib.html) treats paths as values. | Quoting and string concatenation break on unusual filenames. | Use typed paths and separate arguments. Longer than pasted shell commands, predictable with user data. |
| [Kotlin null safety](https://kotlinlang.org/docs/null-safety.html) and [TypeScript narrowing](https://www.typescriptlang.org/docs/handbook/2/narrowing.html) refine types after checks. | Missing fields, zero and empty text often get confused. | Require guards for optional fields, keep inference for locals and validate external data at the boundary. More checks appear when the source schema is uncertain. |
| [Nushell tables](https://www.nushell.sh/book/working_with_tables.html) and [command signatures](https://www.nushell.sh/book/custom_commands.html) carry meaning beyond display text. [Elvish](https://elv.sh/ref/language.html) distinguishes values and bytes. | Parsing aligned output and maintaining separate CLI documentation both drift over time. | Project named fields, generate help from signatures and require explicit codecs. Authors must pick a data format at tool boundaries. |
| [Go defer](https://go.dev/blog/defer-panic-and-recover) keeps cleanup near acquisition. [Python task groups](https://docs.python.org/3/library/asyncio-task.html#task-groups) scope concurrent work. | Early returns and interrupted batch jobs can leave resources or work behind. | Block-scoped cleanup and bounded groups. Waiting for cleanup can delay cancellation and should be visible. |
| [PowerShell ShouldProcess](https://learn.microsoft.com/en-us/powershell/scripting/learn/deep-dives/everything-about-shouldprocess) enables participating operations to preview change. [Cargo lockfiles](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html) pin dependency resolution. | An operator needs to know what will change and reproduce a successful run. | Require explicit support for previews and a separate package preparation step. General external commands cannot promise simulation. |

## Decisions still open

The explicit mode and edition checks are implemented. The language is still experimental. Proposed syntax and limits outside the implemented subset may change. Compare `where(.size > 100MB)` with the longer `where(file => file.size > 100MB)` in a comprehension test. Ask an operator to predict which stages fail, a developer to pass a filename containing spaces and a newcomer to locate a missing field. If the shorter syntax obscures the answer, prefer the more explicit form. Resolve registry trust, machine-readable diagnostic schema, advanced Unicode rules and additional process platforms before promising compatibility in those areas.
