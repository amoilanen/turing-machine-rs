# `tm` — command-line reference

`tm` is the front-end for the `turing_machine` library. It has three
subcommands: `run`, `check`, and `explain`. All three take a path to a
`.tm` program file; `run` additionally takes an input tape and a handful
of tracing flags.

```console
$ tm --help
Educational Turing-machine interpreter

Usage: tm <COMMAND>

Commands:
  run      Execute a program on a given input tape
  check    Parse and validate a program file without running it
  explain  Parse a program file and print its structural summary
  help     Print this message or the help of the given subcommand(s)

Options:
  -h, --help     Print help
  -V, --version  Print version
```

## Exit codes

Exit codes are machine-friendly so grading scripts can branch on them
without parsing stderr:

| Code | Meaning                                                              |
|------|----------------------------------------------------------------------|
| `0`  | Program halted in an **accept** state (or `check`/`explain` succeeded). |
| `1`  | Program halted in **reject** — either the declared reject state, or no transition defined for `(state, read)`. |
| `2`  | Program hit the `--max-steps` safety budget before halting on its own. |
| `3`  | **Error** before or instead of execution: parse error, I/O error, or input outside `Σ`. The program never ran. |

`run` prints the final (trimmed) tape on stdout on codes `0`, `1`, and
`2`. Diagnostics and trace lines go to stderr — you can redirect them
independently.

## `tm run`

```console
$ tm run --help
Execute a program on a given input tape

Usage: tm run [OPTIONS] <FILE>

Arguments:
  <FILE>  Path to a `.tm` program file

Options:
      --input <INPUT>          Initial tape contents (must use only declared Σ symbols) [default: ""]
      --trace                  Stream one trace line per step to stderr
      --step                   Step through interactively, reading keystrokes from stdin
      --show-state             After the final tape, print a `state=... steps=...` summary line
      --max-steps <MAX_STEPS>  Abort with exit code 2 after this many transitions [default: 1000000]
      --blank-as <BLANK_AS>    Render the program's blank symbol as this character in the final tape. Purely cosmetic — does not affect execution
  -h, --help                   Print help
```

### Flag reference

| Flag                 | Default     | Effect                                                                                                   |
|----------------------|-------------|----------------------------------------------------------------------------------------------------------|
| `<FILE>`             | — (required) | Path to the `.tm` program. Resolved relative to the current working directory.                           |
| `--input <string>`   | `""` (empty) | Initial tape contents. Every character must be a member of the program's input alphabet `Σ`, and none of them may equal the blank symbol. |
| `--trace`            | off         | Print one line to stderr for every step, in the canonical trace format (see below).                      |
| `--step`             | off         | Interactive mode. Same per-step line as `--trace`, but the machine blocks on stdin after each line: `Enter` advances one step, `c` continues non-interactively, `q` quits the prompt (the run still completes; tracers only observe). |
| `--show-state`       | off         | After the final tape, print an extra line `state=<halt_state> steps=<n>` so you can see *how* the machine halted without re-running with `--trace`. |
| `--max-steps <n>`    | `1000000`   | Upper bound on transitions. When reached, the machine halts with `Halt::StepLimit` and `tm` exits with code `2`. Guards against non-halting programs. |
| `--blank-as <char>`  | `None`      | Replace the program's blank character with this character in the printed final tape. Purely cosmetic — does not affect execution. Useful when the blank character is hard to read (e.g. `_`). |

`--trace` and `--step` are mutually exclusive. If you pass both, `--trace`
wins and `tm` prints a warning on stderr so the choice is observable.

### Trace format

Each trace line is a single self-contained record, emitted *before* the
step is applied so the line describes the transition that is about to
fire:

```
step=<n>  state=<q>  head=<signed>  read='<c>'  ->  state=<q'> write='<c'>' move=<L|R|S>
```

When no transition is defined for `(state, read)` — i.e. the machine is
about to halt in reject via the implicit-reject rule — the right-hand
side becomes `HALT (no transition)`.

The format is pinned by `src/trace.rs` unit tests; it is safe to grep
and diff between runs.

### Example session

A full `--trace` capture on the unary successor program, with input
`111`:

```console
$ cargo run --bin tm --quiet -- run examples/unary_successor.tm --input 111 --trace --show-state
step=0  state=q0  head=+0  read='1'  ->  state=q0 write='1' move=R
step=1  state=q0  head=+1  read='1'  ->  state=q0 write='1' move=R
step=2  state=q0  head=+2  read='1'  ->  state=q0 write='1' move=R
step=3  state=q0  head=+3  read='_'  ->  state=q_halt write='1' move=S
1111
state=q_halt steps=4
$ echo $?
0
```

The first four lines are the trace (stderr). The last two lines are the
final tape and the `--show-state` summary (stdout). The exit code is
`0` — the machine halted in `q_halt`, which is in `F_accept`.

A reject example — `even_length` on an odd-length string:

```console
$ cargo run --bin tm --quiet -- run examples/even_length.tm --input 101
rejected: entered reject state

$ echo $?
1
```

A step-limit example — force a small budget on a program that runs
longer than it:

```console
$ cargo run --bin tm --quiet -- run examples/binary_addition.tm --input '1111#1111' --max-steps 10
# (final tape at step 10, stdout)
halted: step limit of 10 reached
$ echo $?
2
```

## `tm check`

Parses and validates the program without executing it. Useful as a
CI/lint step.

```console
$ tm check examples/palindrome.tm
ok: examples/palindrome.tm
$ echo $?
0
```

On failure (exit code `3`) you get a rustc-style diagnostic:

```console
$ tm check broken.tm
error: unknown directive 'staets'
  --> broken.tm:8:1
$ echo $?
3
```

## `tm explain`

Parses the program and prints a structural summary: the 7-tuple plus a
count of transitions. Handy when skimming a program or when the parse
validation rules have done something you didn't expect (e.g. injected
the implicit `__reject__` state).

```console
$ tm explain examples/unary_successor.tm
name: unary_successor
description: Move right past the 1s, write one more 1, halt.
states: __reject__, q0, q_halt
input alphabet: 1
tape alphabet: 1, _
blank: _
start: q0
accept: q_halt
reject: __reject__
transitions: 2
```

## Scripting tips

* **CI gate.** Run `tm check path/to/prog.tm` before running — the parser
  is strict, so catching a typo via `check` gives better diagnostics than
  a mid-run failure.
* **Grep a trace for a specific state.** Trace lines are single-line and
  keyed by `state=`, so `tm run ... --trace 2>&1 1>/dev/null | grep state=q_dec`
  extracts just the transitions involving that state.
* **Bound non-halting runs.** Default `--max-steps` is 1,000,000. For
  classroom exercises where you *expect* small programs, lower it
  (e.g. `--max-steps 1000`) so infinite loops are caught promptly.
* **Cosmetic blanks.** If your program uses `_` for blank but you want
  to take a screenshot with `·` instead, pass `--blank-as '·'`. The
  underlying tape is unchanged; only the printed result is rewritten.
