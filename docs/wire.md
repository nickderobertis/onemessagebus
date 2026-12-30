# The wire

What travels on a onemessagebus stream, how streams are ordered and merged, how
payloads are bounded and redacted, and how the schema registry versions the
shapes — the approved contract, said in this repository's own voice.

## One line, one envelope

A stream is NDJSON: one JSON object per line, appended in the order the
producer wrote them. Every line is an envelope:

| key | type | meaning |
| --- | --- | --- |
| `v` | `u32` | The envelope schema version the producer wrote against. Per producer, not per bus: a relayed envelope keeps its producer's number. |
| `ts` | string | RFC 3339, millisecond precision, UTC — `2026-09-13T05:43:18.700Z`. |
| `stream` | string | A unique id per producing process. |
| `seq` | `u64` | Monotonic per `stream`, from 1. A gap is a lost event. |
| `source` | string | What produced the event, in the vocabulary's words. |
| `kind` | string | What happened, kebab-case. Open on the wire: a relay carries a sibling's kinds without interpreting them. |
| *dimensions* | | The vocabulary's reserved top-level dimensions, carried as named fields here and omitted when absent. `Open` declares none. |
| `labels` | object | The vocabulary's reserved keys plus free-form extras, carried untouched. Absent rather than empty when unknown. |
| `payload` | object | Kind-specific detail, bounded as below. |
| `artifacts` | array | `{id, kind, bytes}` references to evidence too large for a payload, stored by the producing library and read back through it. |

Keys are written in that order, so an envelope round-trips through the reader
and the serializer with no byte changed.

Reading refuses, by name: an unknown top-level key, a `seq` that is not an
unsigned integer, a source word the vocabulary does not admit, a missing
required field.

## Vocabularies

The core knows the shape and none of the words. A **vocabulary** supplies them as
types — the source word (closed enum or open string), the dimensions, the label
set, and what a matcher may ask — plus the data the command line and the SDK
manifest read: which label keys are reserved and what each admits.

`onemessagebus::Open` reserves nothing: any source word, any labels, no
dimensions. The bus compiles in no product's vocabulary; a program declares its
own in its own crate — a billing service's sources `billing` and `ledger`, say,
with a reserved `tenant` label and an integer `attempt` — and proves it the way
`Open` is proven: through `onemessagebus::conformance::drive`, the one table
every vocabulary runs.

## Order and merge

Within a stream, `seq` is the order. Across streams, the merge order is
`(ts, stream, seq)`, and that is the whole promise: a consumer detects loss as a
per-stream gap, and nothing beyond the timestamps orders one stream against
another.

`Reader` reads a file from a byte position at a record boundary and yields each
envelope with the position after it; a later reader opened at that position
yields only what followed. A final line no newline has ended is reported as a
`Torn` reading naming where it starts — never an error that ends the read — and
the resume position stays after the last whole record, so a writer that finishes
the line is read whole next time. A whole line that is not an envelope is
reported as `Refused`, with its position, rather than skipped. `Merge` folds
several readers into `(ts, stream, seq)` order and carries the torn tails and
refused lines beside the records.

## Emitting

`Emitter::new(stream, source, sink)` counts `seq` in memory: one writer, one
stream. `Emitter::shared(stream, source, path)` is for a file several processes
append to at once: each envelope is numbered from what the file already holds,
under an exclusive lock on the file, and written inside that same turn, so the
file carries one gapless series however many processes write it.

An emitter stamps the version its vocabulary says its source writes against
(`Vocabulary::write_version`; `Open` writes 1 for every source), its default
labels (`with_labels`, where the derived emitter's own stamp wins and the base
fills in), its default dimensions (`with_dimensions`), and admits only what its filter
does (`with_filter`). `emit` returns the envelope whether or not the filter let it
reach the sink — a producer acts on what it did not emit — and a suppressed
envelope carries the number the next admitted one takes, because `seq` numbers
what the stream carries: a filtered stream has no gaps.

## Bounds

Two constants, `MAX_PAYLOAD_TEXT_BYTES = 4096` and `MAX_ACTIVITY_DETAIL_CHARS =
160`, and three rules over them:

- `bound_payload(map)` — **the emitter's rule**, applied to the payload before
  the envelope is stamped: every top-level text value keeps its first 4096
  bytes, cut back to a character boundary, and the payload carries
  `"truncated": true` when anything was cut. Non-text values and nested
  objects are carried untouched; a payload already inside the bound passes
  unchanged and unstamped.
- `bound_text(text) -> (text, cut)` — a producer's rule over a field of its own
  typed payload: the **last** 4096 bytes, moved forward to a character
  boundary, with the cut reported for the producer to record. What names a
  failure is the tail of a process's output.
- `bound_detail(text) -> (text, cut)` — the rule over a one-line summary: runs
  of whitespace collapse to one space, and the first 160 **characters** are kept.

Every cut leaves valid UTF-8 inside the bound.

## Redaction

Redaction happens before an envelope leaves the producing library. A `Redactor`
replaces two kinds of value with `[redacted]`: every value this process's
environment carries under a credential-shaped name — one containing `TOKEN`,
`SECRET`, `PASSWORD`, `PASSWD`, `CREDENTIAL`, `APIKEY`, `API_KEY` or
`PRIVATE_KEY` — and every token carrying a credential prefix (`ghp_`, `gho_`,
`ghs_`, `ghu_`, `ghr_`, `github_pat_`, `AKIA`) with a token's worth of
characters after it. An emitter redacts with `Redactor::from_env()` unless given
another; the redaction walks every string in the payload, however nested.

Where a credential stands does not matter:

- **A prefixed token** is found at the start of a word, after any mark — the `+`
  or `-` of a diff line, `=`, `:`, a quote, a bracket, a slash — and after an
  escape: `\n` and its kind as two characters of JSON text, `%3D` in a URL, a
  terminal colour. What stands before it stays. At the start of a word the token
  is the whole word less its closing punctuation; elsewhere it is the letters,
  digits and `_`, `.` and `-` that follow the prefix, less any `.` or `-` at the
  end.
- **A prefix run into a name** is not a token: `highs_and_lows` and
  `check_ghs_identifiers` come through as they are. An underscore counts as part
  of a name. The exception is a prefix followed by 16 or more unbroken letters
  and digits with a capital and a digit among them, which is a token anywhere; a
  number and an underscore may stand between the two, as in `ghs_12_`.
- **A value of several lines**, such as a private key, is replaced whole and also
  line by line, so it is found with a mark or an indent before each line. A value
  or a line shorter than 8 bytes is not looked for on its own.

A replacement never adds or removes a line break: a value of several lines
becomes one `[redacted]` per line.

## The registry

A schema id is `<namespace>.<name>@<version>`: `shop.order@2`. The
namespace ends at the first dot, and the name may itself be dot-joined parts —
`example.frame.notice@3` is the name `frame.notice` in `example`. A
*family* is the id without its version. The registry records a JSON Schema
under an id — a Rust type's generated one through `register::<M>()`, or a
document handed in through `register_schema` — and refuses a second, different
document under an id it holds.

`check(id, payload)` validates against the registered document and names the id
and the JSON pointer of the first violation. `read_set(family)` answers the
versions this build reads, newest first; `writes(family)` the newest of them;
and `read_at(family, declared)` how a document declaring a version is read:
**forward-carry** — a version in the read set reads as the version this build
writes, since every bump within a set is additive — and `Read::Unknown`
otherwise, naming the declared version and the set for the caller to refuse
with.

The binary registers the bus's own shapes and no product's: the transport
plugin protocol's three — `onemessagebus.transport-hello@1`,
`onemessagebus.transport-request@1` and `onemessagebus.transport-reply@1`,
stated in docs/transport.md — and the resident protocol's
`bus.resident-protocol@1` (docs/sdk.md), so a client in another language
validates against the documents this build reads and writes. A program's own
messages are not registered here: they ride in the schema bundle that program
publishes and a configuration links (docs/schema-links.md).
