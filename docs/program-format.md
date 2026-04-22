# The `.tm` program file format

A `.tm` file is a plain-text description of a Turing machine: first a
block of header directives that declare the 7-tuple, then a block of
transition rules that define `δ`. Comments start with `#` and run to end
of line; blank lines are ignored.

The parser is hand-written in [`src/parser.rs`](../src/parser.rs) and is
deliberately strict about position reporting — every error comes back
with a 1-based `(line, col)` so diagnostics read like rustc.

## Grammar at a glance

```
program      := { comment_or_blank } { header_line } { transition_line }
header_line  := directive ":" value
directive    := "name" | "description" | "states" | "input" | "tape"
              | "blank" | "start" | "accept" | "reject"
transition_line := state WS symbol WS "->" WS state WS symbol WS move
state        := any non-whitespace token
symbol       := single character (any non-whitespace Unicode scalar)
move         := "L" | "R" | "S"
```

All headers must appear before any transition line. Order *within* the
header block does not matter. Each directive may appear at most once.

## Header directives

| Directive     | Required? | Type / shape                                   | Notes                                                                 |
|---------------|-----------|------------------------------------------------|-----------------------------------------------------------------------|
| `name`        | yes       | free-form string (rest of line)                | Shown in `tm explain`.                                                |
| `description` | yes       | free-form string                               | Shown in `tm explain`.                                                |
| `states`      | yes       | whitespace-separated list of state labels      | Declares `Q`.                                                         |
| `input`       | yes       | whitespace-separated list of single-char symbols | Declares `Σ`. Must not contain the blank.                           |
| `tape`        | yes       | whitespace-separated list of single-char symbols | Declares `Γ`. Must contain every `input` symbol and the blank.      |
| `blank`       | yes       | single character                                | Must be a member of `tape`.                                           |
| `start`       | yes       | a state from `states`                          | `q0`.                                                                 |
| `accept`      | yes       | whitespace-separated list of states            | `F_accept`. At least one.                                             |
| `reject`      | no        | a single state                                  | If omitted, the parser injects `__reject__` and that is your reject state. |

## Transition rules

Each transition is one line:

```
<state> <read> -> <next_state> <write> <move>
```

Every state referenced on either side must be in `states` (or be the
implicit `__reject__`). Every read/write symbol must be in `tape`. The
pair `(state, read)` must be unique — duplicates are a parse error, not
a "last one wins" override.

`L`, `R`, and `S` are the only valid moves, and they are case-sensitive.
`S` (Stay) is included because several pedagogical examples use it; it
does not change computational power.

## A worked example: unary successor

Here is [`examples/unary_successor.tm`](../examples/unary_successor.tm)
in full:

```text
# Adds 1 to a unary number (run of 1s).
name: unary_successor
description: Move right past the 1s, write one more 1, halt.
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q0 1 R
q0 _ -> q_halt 1 S
```

Read it as:

* **The 7-tuple.** `Q = {q0, q_halt}`, `Σ = {1}`, `Γ = {1, _}`, blank is
  `_`, start is `q0`, `F_accept = {q_halt}`. No `reject:` directive, so
  the parser will quietly add an `__reject__` state (unused here).
* **The transitions.** In `q0`, if we read a `1` we write `1` back and
  move right — effectively scanning past the existing ones. In `q0`, if
  we read the blank, we're past the rightmost `1`; we write a fresh `1`
  into that blank cell, stay put, and jump to `q_halt`. Halting in an
  accept state means: the machine is satisfied with its answer.

Run it with:

```console
$ tm run examples/unary_successor.tm --input 111 --show-state
1111
state=q_halt steps=4
```

## Common parse errors

All of these are surfaced as `ParseError` (`ParseErrorKind::*`) with a
line/column pointer. The first column is `1`.

| `ParseErrorKind`         | Typical cause                                                      | Example diagnostic                                                                 |
|--------------------------|---------------------------------------------------------------------|-------------------------------------------------------------------------------------|
| `UnknownDirective`       | A header directive is misspelled.                                   | `error: unknown directive 'staets'`<br>`  --> examples/foo.tm:8:1`                  |
| `MissingHeader`          | One of the required directives is absent.                           | `error: missing required header 'start'`<br>`  --> examples/foo.tm:1:1`             |
| `DuplicateHeader`        | A directive appears twice.                                          | `error: duplicate header 'states'`<br>`  --> examples/foo.tm:4:1`                   |
| `DuplicateTransition`    | Two rules share the same `(state, read)` pair.                      | `error: duplicate transition for (q0, '1')`<br>`  --> examples/foo.tm:14:1`         |
| `UndeclaredState`        | A rule references a state that was not declared under `states:`.   | `error: undeclared state 'qx'`<br>`  --> examples/foo.tm:12:7`                      |
| `UndeclaredSymbol`       | A rule references a symbol not in `tape:`.                          | `error: undeclared symbol '#'`<br>`  --> examples/foo.tm:9:4`                       |
| `InvalidMove`            | The move column is not one of `L`, `R`, `S`.                        | `error: invalid move 'X' (expected one of L, R, S)`<br>`  --> examples/foo.tm:9:18` |
| `NonCharSymbol`          | A "symbol" is more than one character (e.g. `ab`).                  | `error: expected a single-character symbol, found 'ab'`<br>`  --> examples/foo.tm:4:8` |
| `EmptyHeaderValue`       | A directive has no value after the colon (e.g. `start:`).           | `error: expected header value for 'start'`<br>`  --> examples/foo.tm:7:7`           |
| `InvalidTransition`      | Transition line does not have the expected 5-token shape + `->`.    | `error: invalid transition syntax: ...`                                             |
| `BlankNotInTapeAlphabet` | The declared `blank` is not listed under `tape`.                    | `error: blank symbol '_' must be a member of the tape alphabet`                     |
| `InputContainsBlank`     | The blank symbol appears in `input`.                                | `error: input alphabet symbol '_' must not equal the blank`                         |
| `InputNotInTapeAlphabet` | An `input` symbol is not listed in `tape`.                          | `error: input alphabet symbol '1' must be a member of the tape alphabet`            |
| `Io`                     | The file could not be opened/read.                                  | `error: I/O error: No such file or directory (os error 2)`                          |

You can reproduce any of these by passing a deliberately broken file to
`tm check`, which exits with code `3` on parse failure.

## Tips for writing readable programs

* **Name states for the job they do, not alphabetically.** `q_find_b_end`
  scrolls far better than `q7` when you come back to a program a week
  later.
* **Group transitions by state.** Put a short `#` comment above each
  state's block explaining its invariant (what the head is pointing at,
  what was just decided). The `.tm` files under `examples/` all follow
  that convention.
* **Use `S` (Stay) freely when halting.** Writing `-> q_halt X S` on
  the final transition makes the machine's last action obvious in the
  trace.
* **Lean on `--` the implicit reject**. If your program only accepts a
  subset of strings, you don't need to enumerate every failure. Just
  leave the `(state, bad_symbol)` pair without a rule — the interpreter
  will halt with `UndefinedTransition` and the trace will show exactly
  where your program got stuck.
