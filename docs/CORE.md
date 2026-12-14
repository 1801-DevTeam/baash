# BAASH Core API 1

Use the engine crate as a Rust path dependency. The public interface
is `baash_engine::api`. Cargo builds an rlib in addition to the static
library used by BAASH. No shell is linked into an API consumer. Run
`cargo test --release --locked --manifest-path engine/Cargo.toml --test core`
for a small standalone consumer.

## One request

[Request and response schema](core-v1.schema.json) · [Conformance tests](../interactive/test_adapters.py)

```sh
baash --capabilities
printf '%s\n' '{"api":1,"private":true,"cwd":"/tmp","prefix":"on","candidates":["one item","two"]}' | baash --core
```

Pass a physical absolute working directory, a Boolean private flag and
the API number. The library inspects project metadata under that context
without reading BAASH configuration or a history database. The caller
can supply up to 2,048 recent outcomes as command, absolute cwd and
integer status. Pass only entries the user has chosen to share with
this local process. Private requests ignore all outcomes. BAASH filters
excluded entries and scopes scoring to the package. Outcomes contribute
to ranking, never to the list of available commands.

Candidates are optional, provider-quoted strings. Matching uses a literal
case-sensitive prefix, preserving bytes and order. The prefix defaults
to empty and both lists default to empty. Text is UTF-8. Limit individual
candidates to 4,096 bytes and the list to 3,000 entries and 128 KiB.
Control characters are rejected. The CLI accepts at most 1 MiB from
standard input. Close the input after sending exactly one object.
Exit 2 indicates invalid input or an unsupported version. Exit 1 indicates
an unavailable lookup. Both leave stdout empty.

## Cancellation and compatibility

Pass an AtomicBool to Request::query. A caller can set it between phases
to discard the result. A filesystem call already in progress may block.
For a hard UI deadline use an isolated process. The CLI allows 300 ms
for the query after reading its input on Linux x86-64. Kill a pending
helper on cancellation or ignore its result when the buffer, directory
or generation changes. Never attach a delayed result to a new draft.

Check api before consuming a reply. Version 1 accepts only documented
request keys. Consumers must ignore extra reply fields. Removing or
reinterpreting a required field, changing ordering rules or changing
the quoting contract requires another API number. A new capability
may be advertised independently. An unavailable or incompatible backend
must leave the draft and cursor unchanged. All inserted text requires
a separate submit action.
