# Turing Machine Interpreter — Technical Specification

This specification translates the PRD in `requirements.md` into concrete
technical decisions: language, dependencies, module layout, data model, file
format, CLI surface, and verification approach. Implementation ordering and
task breakdown are deliberately out of scope here — they belong in `plan.md`.

## 1. Technical context

### 1.1 Language & toolchain

- **Rust**, edition `2021`, minimum stable toolchain (no nightly features).
  `rust-toolchain.toml` pins a stable channel (e.g. `1.78+`) so reviewers and
  CI build against the same compiler.
- Project layout: a single Cargo package (no workspace) with a **library
  crate** (`turing_machine`) and a thin **binary crate** (`tm`). This keeps
  the core reusable for tests and future embedding (§7 of PRD) while exposing
  only a small CLI surface.

### 1.2 Dependencies

Small, well-known crates only. Each choice is justified against the "textbook
readability" success criterion.

| Crate | Purpose | Why chosen |
|---|---|---|
| `clap` (v4, `derive` feature) | CLI argument parsing | De-facto standard; derive API keeps the CLI struct a one-screen reference. |
| `thiserror` | Ergonomic error enums | Keeps error types declarative; no macros the reader must learn beyond `#[derive]`. |
| `anyhow` (binary only) | Error reporting in `main` | Confined to the binary; the library never returns `anyhow::Error`. |
| `serde` + `serde_json` | Optional: loading programs in a structured format | **Not used.** The program format is a hand-written parser (see §4) so that there is no opaque serde layer between the student and the file. |

The library crate has **no** transitive dev-time-only dependencies beyond
`thiserror`. Dev-dependencies may include `insta` for snapshot tests of trace
output and `assert_cmd` + `predicates` for CLI end-to-end tests. Snapshot
tests are optional; if they complicate reviewability they can be replaced with
plain `assert_eq!` comparisons against fixture files.

### 1.3 Non-dependencies (deliberate)

- No `regex` — the program-file parser is line-oriented and hand-written.
- No `tokio`/async — the interpreter is synchronous.
- No `crossterm` for interactive stepping; basic blocking `stdin().read_line`
  is sufficient and keeps the binary dependency-light.

## 2. Conceptual model

### 2.1 Machine definition

A deterministic single-tape Turing machine is the 7-tuple
`(Q, Σ, Γ, δ, q0, qaccept, qreject)`. The implementation mirrors this
vocabulary literally — field and type names map one-for-one to the textbook
notation so the core reads as reference material.

- **States** (`Q`): non-empty set of string labels.
- **Tape alphabet** (`Γ`): finite set of `Symbol`s (see §2.2). Must contain
  the blank.
- **Input alphabet** (`Σ`): declared subset of `Γ` that excludes the blank.
  The interpreter enforces that the initial tape uses only `Σ`.
- **Transition function** (`δ`): partial map
  `(state, read_symbol) → (next_state, write_symbol, move)`.
  Partiality is allowed: an undefined transition is treated as an implicit
  transition to the reject state (no crash).
- **Start state** `q0`, **accept states** (set, to allow multiple halts
  classified as "accept"), **reject state** (single, implicit if omitted).

### 2.2 Symbols

A `Symbol` is a single Unicode character (`char`). The blank is a distinguished
`Symbol` declared by the program — typically `_` but configurable, because
students will want to use `_` as a literal symbol in some programs. Using
`char` (not arbitrary strings) keeps the tape printable and makes traces
human-readable. This is a deliberate simplification over general
string-symbol alphabets; the 8 shipped examples all fit this constraint.

### 2.3 Tape

- Conceptually two-sided infinite; concretely a growable `VecDeque<Symbol>`
  with an `origin` offset so the head position can be rendered as a signed
  integer relative to the original input's start.
- On read/write past either end, the tape extends with blanks on demand.
- The head is an `isize` index (relative to origin). This representation is
  chosen for clarity, not performance; it trivially handles
  left-of-start moves which palindrome / square-root programs need.

### 2.4 Moves

`Move::Left`, `Move::Right`, `Move::Stay`. `Stay` is included because several
pedagogical examples (and most modern textbooks) allow it, and its presence
does not change computational power. The parser accepts `L`, `R`, `S`.

### 2.5 Halting

The interpreter halts under any of:

1. Current state is in the accept set → `Halt::Accept`.
2. Current state equals the reject state, or transition is undefined →
   `Halt::Reject { reason }`.
3. Step count reached `max_steps` → `Halt::StepLimit`.

Halting is explicit and surfaces via a returned enum — never via panics.

## 3. Crate layout and module structure

```
turing-machine-rs/
├── Cargo.toml
├── rust-toolchain.toml
├── README.md                       # top-level entry / intro
├── docs/
│   ├── what-is-a-turing-machine.md
│   ├── program-format.md
│   ├── cli.md
│   └── walkthrough-binary-addition.md
├── examples/                       # NOT cargo examples; program files
│   ├── unary_successor.tm
│   ├── unary_predecessor.tm
│   ├── unary_addition.tm
│   ├── binary_increment.tm
│   ├── binary_addition.tm
│   ├── even_length.tm
│   ├── palindrome.tm
│   ├── binary_multiplication.tm
│   ├── matrix_multiplication.tm
│   ├── approx_sqrt.tm
│   └── README.md                   # index + descriptions
├── src/
│   ├── lib.rs                      # re-exports public API
│   ├── machine.rs                  # Machine struct + step/run loop
│   ├── tape.rs                     # Tape + head
│   ├── program.rs                  # Program / Transition / State types
│   ├── parser.rs                   # .tm file parser
│   ├── trace.rs                    # TraceEvent + Tracer trait + formatters
│   ├── error.rs                    # InterpreterError, ParseError
│   └── bin/
│       └── tm.rs                   # CLI (clap) entry point
└── tests/
    ├── examples_e2e.rs             # end-to-end per example (library-level)
    ├── cli.rs                      # assert_cmd CLI tests
    └── fixtures/                   # optional: expected-trace snapshots
```

The `examples/` directory holds `.tm` program files (not Cargo examples). The
binary name is `tm` so invocations read naturally: `tm run examples/palindrome.tm --input 1011101`.

## 4. Program file format (`.tm`)

A line-oriented, whitespace-tolerant format. The parser is hand-written so the
student can read `parser.rs` and see exactly how the file becomes a
`Program`. The grammar is intentionally tiny.

### 4.1 Grammar (informal)

```
program     := header+ transition+
header      := directive ':' value
directive   := 'name' | 'description' | 'states' | 'input'
             | 'tape'  | 'blank' | 'start' | 'accept' | 'reject'
transition  := state symbol '->' state symbol move
move        := 'L' | 'R' | 'S'
comment     := '#' .*              (skipped)
```

- Blank lines and `#` comments are ignored.
- Lists (`states`, `input`, `tape`, `accept`) are whitespace- or
  comma-separated.
- `reject` is optional; when omitted, an implicit reject state `__reject__`
  is synthesised and any undefined transition routes to it.
- Order: headers come before transitions. Duplicate headers → parse error.
- A transition whose `(state, symbol)` pair was already defined → parse error
  (the machine is deterministic by construction at parse time).
- Symbols are single unicode chars. `\s` / `\b` / `\_` escapes are **not**
  added in v1; blanks are written using whatever char the program declared
  with `blank:`.

### 4.2 Example (unary successor)

```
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

### 4.3 Parser error reporting

All parse errors carry a `(line, col)` pair and render like:

```
error: unknown directive 'staets'
  --> examples/foo.tm:3:1
```

This mirrors the rustc diagnostic style so learners encounter a familiar
format.

## 5. Public library API

The `turing_machine` crate exposes a deliberately small surface. All types
are `Debug + Clone` (except `Machine` which owns a tape and is only `Debug`).

```rust
// src/lib.rs — re-exports
pub use error::{InterpreterError, ParseError};
pub use machine::{Machine, RunOutcome};
pub use program::{Move, Program, StateId, Symbol, Transition};
pub use tape::Tape;
pub use trace::{TraceEvent, Tracer};

// src/program.rs
pub struct Program {
    pub name: String,
    pub description: String,
    pub states: BTreeSet<StateId>,
    pub input_alphabet: BTreeSet<Symbol>,
    pub tape_alphabet: BTreeSet<Symbol>,
    pub blank: Symbol,
    pub start: StateId,
    pub accept: BTreeSet<StateId>,
    pub reject: StateId,
    pub transitions: BTreeMap<(StateId, Symbol), Transition>,
}

pub type StateId = String;
pub type Symbol  = char;

pub struct Transition {
    pub next: StateId,
    pub write: Symbol,
    pub mv:   Move,
}

pub enum Move { Left, Right, Stay }

// src/machine.rs
pub struct Machine<'p> { /* program, tape, head, state, steps */ }

impl<'p> Machine<'p> {
    pub fn new(program: &'p Program, input: &str) -> Result<Self, InterpreterError>;
    pub fn step(&mut self) -> Result<StepOutcome, InterpreterError>;
    pub fn run(&mut self, max_steps: u64, tracer: &mut dyn Tracer)
        -> Result<RunOutcome, InterpreterError>;
    pub fn tape(&self) -> &Tape;
    pub fn state(&self) -> &StateId;
    pub fn steps(&self) -> u64;
}

pub enum StepOutcome { Running, Halted(Halt) }
pub enum Halt  { Accept, Reject { reason: RejectReason }, StepLimit }
pub enum RunOutcome { /* final tape snapshot, halt, steps */ }

// src/trace.rs
pub trait Tracer {
    fn on_step(&mut self, event: &TraceEvent);
}
pub struct TraceEvent<'a> { /* step, state, head, read, transition */ }

pub struct NullTracer;       // no-op, default
pub struct TextTracer<W: Write>; // one-line-per-step human output
pub struct InteractiveTracer;    // blocks on stdin between steps
```

The `Tracer` trait is the extension point that unifies `--trace`, `--step`,
and future tracers (e.g. a `JsonTracer` or colorised terminal tracer). This
keeps `Machine::run` free of CLI concerns.

## 6. CLI surface (`tm`)

`clap` derive; subcommands:

- `tm run <FILE> --input <TAPE>` — execute. Flags:
  - `--trace` — attach `TextTracer` to stderr.
  - `--show-state` — append `state=... steps=...` line after final tape.
  - `--max-steps N` (default `1_000_000`).
  - `--step` — attach `InteractiveTracer` (mutually exclusive with `--trace`
    at the CLI layer; the first trace wins with a warning).
  - `--blank-as <CH>` — override the program's declared blank for display
    (e.g. render `_` as `·`). Does not alter execution.
- `tm check <FILE>` — parse and validate only; useful for grading scripts.
- `tm explain <FILE>` — dump the parsed `Program` (name, description,
  transition count, states) so learners can inspect what the parser saw.

Exit codes: `0` accept, `1` reject, `2` step-limit, `3` parse/IO/validation
error. These are documented in `docs/cli.md`.

## 7. Error model

Two top-level error enums, both `#[derive(thiserror::Error, Debug)]`:

- `ParseError { file: Option<PathBuf>, line: usize, col: usize, kind: ParseErrorKind }`
  with variants like `UnknownDirective`, `DuplicateTransition`,
  `UndeclaredState`, `UndeclaredSymbol`, `MissingHeader`, `InvalidMove`,
  `NonCharSymbol`.
- `InterpreterError` with variants `InputContainsBlank`,
  `InputOutsideAlphabet`, `IoError`. Runtime halting conditions
  (reject / step limit) are **not** errors — they are normal outcomes of
  execution and are returned as `Halt` values.

The distinction matters pedagogically: parse errors mean the program is
malformed, runtime halts mean the program is well-formed and produced a
result (even if that result is "rejected").

## 8. Tracing & interactive stepping

- `TextTracer` emits, per step, a single line:
  ```
  step=42  state=q1  head=+7  read='0'  ->  state=q2 write='1' move=R
  ```
  Chosen over multi-line rendering to keep traces diffable and scannable. A
  `--trace-wide` flag may render the tape window around the head; this is
  deferred until after the library is stable.
- `InteractiveTracer` prints the same line, then blocks on `stdin` for a
  newline, `q` (quit), or `c` (continue without further prompts). It shares
  the formatting helpers in `trace.rs`.

## 9. Example programs — technical shape

The 8 required examples (§4.4 of PRD) are shipped as `.tm` files. Their
encodings are a design decision captured here rather than deferred to
implementation:

- **Unary** examples use `1` as the tally symbol and `_` as blank.
- **Binary** examples use `0`/`1`. The tape convention for multi-argument
  programs is `<arg1>#<arg2>` (e.g. `101#11` for `5 * 3`), with `#` a
  designated separator symbol in `Γ`.
- **Palindrome** accepts over `{0,1}`.
- **Matrix multiplication** ships at a fixed dimension (2×2) with the tape
  encoded as `<row-major A>#<row-major B>` using unary entries separated by
  `,`. The fixed dimension lets the transition table stay under a few hundred
  entries and readable.
- **Approx sqrt** computes `floor(sqrt(n))` for a unary `n`, using repeated
  subtraction of successive odd numbers. This is the textbook approach and
  keeps the transition table small enough to read.

Each example file starts with `name:` and `description:` headers; the
`examples/README.md` aggregates descriptions into a reading order (easy →
hard) that doubles as a learning path.

## 10. Testing strategy

### 10.1 Unit tests (`#[cfg(test)]` inside each module)

- `tape.rs`: two-sided growth, head bounds, rendering.
- `parser.rs`: happy path per directive, each `ParseErrorKind` has at least
  one test, position reporting.
- `machine.rs`: single-step semantics for each `Move`, undefined transition
  routes to reject, step-limit returns `Halt::StepLimit`, input containing
  blank is rejected up-front.
- `trace.rs`: `TextTracer` formatting is snapshot-stable.

### 10.2 End-to-end tests

Two layers, both required:

1. **Library-level** (`tests/examples_e2e.rs`): for each shipped example,
   call `Program::from_file` → `Machine::run` on representative inputs, and
   assert on `(final_tape_trimmed, halt)`. This is the primary "a program
   without an E2E test is not shipped" gate.
2. **CLI-level** (`tests/cli.rs`, via `assert_cmd`): smoke-test one accept,
   one reject, one step-limit, and one parse-error path end-to-end through
   the `tm` binary, asserting on exit codes and stderr content.

Test inputs for each example live as inline constants in
`examples_e2e.rs` — not as additional files — so the assertions and their
inputs are co-located. Matrix multiplication and approx-sqrt use a table of
at least three input/output pairs each to make regressions visible.

### 10.3 Non-halting safety

A dedicated test runs a deliberately non-halting program (a one-state loop)
with a small `max_steps` and asserts `Halt::StepLimit` — this guards the
"CLI must not hang" success criterion.

## 11. Documentation plan

Four markdown files under `docs/`, all linked from `README.md`:

1. `what-is-a-turing-machine.md` — intuition, history, the 7-tuple, halting,
   and how this project maps to each element. No Rust.
2. `program-format.md` — annotated grammar, worked unary-successor example,
   common parse errors explained.
3. `cli.md` — every flag, every exit code, a `--trace` sample output.
4. `walkthrough-binary-addition.md` — a paragraph-by-paragraph narration of
   what `binary_addition.tm` does, interleaved with real trace excerpts
   captured from `tm run ... --trace`.

Doc comments on every public item in `src/lib.rs`, `machine.rs`, `program.rs`
— `cargo doc --no-deps` must build without warnings.

## 12. Verification approach

Commands the reviewer (or CI) runs. These are the canonical "is it green?"
checks and should be scripted in a future `justfile` or GitHub Action but are
plain `cargo` for v1.

| Command | What it checks |
|---|---|
| `cargo fmt --all -- --check` | Formatting is consistent. |
| `cargo clippy --all-targets --all-features -- -D warnings` | No lints, including on tests and the binary. |
| `cargo build --all-targets` | Library + binary + tests compile. |
| `cargo test --all-targets` | Unit tests + E2E tests + CLI tests. |
| `cargo doc --no-deps` | Public API is documented and rustdoc is clean. |
| `cargo run --bin tm -- run examples/palindrome.tm --input 1011101 --show-state` | Hand-smoke for the CLI. |

Success criteria mapping (PRD §6):

- PRD §6.1 (doc-followable simplest example) → validated by
  `walkthrough-binary-addition.md` + running the trace command above.
- PRD §6.2 (every example covered by E2E) → enforced by
  `tests/examples_e2e.rs` having one test per `.tm` file (an `include_dir!`
  or explicit list keeps this honest — explicit list chosen for readability).
- PRD §6.3 (readable traces) → `TextTracer` snapshot tests.
- PRD §6.4 (graceful rejection of malformed / non-halting) → `ParseError`
  tests + the dedicated non-halting test in §10.3.
- PRD §6.5 (textbook-quality code) → enforced via clippy `-D warnings`,
  module boundaries described in §3, and doc-comment coverage in §11.

## 13. Explicit non-decisions (deferred to spec extensions)

To keep v1 scope tight, the following remain open; they are listed here so
they are not accidentally implemented:

- JSON / structured trace output.
- Coloured terminal rendering of the tape.
- A watcher mode (`tm watch <FILE>`) for live re-running on file change.
- A library-facing `Program::builder()` for constructing programs
  programmatically; for v1 all programs come from `.tm` files.

These are candidates for follow-up work after the v1 spec is realised.
