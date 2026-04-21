# Turing Machine Interpreter — Product Requirements Document

## 1. Overview

A Rust-based Turing machine interpreter intended as an educational resource. The
project should make the abstract model of computation concrete and approachable:
students and curious readers can load example programs, watch them run
step-by-step on a simulated tape, and experiment with their own machines from
the command line.

The repository currently contains only a README stub and license. Everything
below is greenfield.

## 2. Why

Turing machines are the canonical formal model of computation, yet most
introductions to them remain diagrammatic. A working interpreter that is:

- easy to read (clean Rust, well-commented core),
- easy to run (single `cargo run` from the CLI),
- accompanied by progressively harder real programs,

lets learners build intuition by *doing* rather than by reading proofs. The
explicit goal is pedagogy first, performance second.

## 3. Target audience

- Students encountering computability theory for the first time.
- Self-learners who want to see how a Turing machine *actually* runs.
- Instructors looking for runnable examples to reference in class.

The audience is assumed to be comfortable running `cargo` commands and reading
plain-text program files, but not assumed to know Rust or formal language
theory in depth.

## 4. In scope

### 4.1 Interpreter core

- Execute a user-supplied Turing machine program against a tape and produce
  the resulting tape plus halt status.
- Model a deterministic, single-tape Turing machine (classical textbook
  formulation). Multi-tape / nondeterministic extensions are out of scope for
  v1 (see §7).
- Support a configurable blank symbol and a finite, program-declared alphabet.
- Support a designated start state, one or more accept/halt states, and a
  reject/error state for programs that read undefined transitions.
- Enforce a user-controllable maximum step count so non-halting programs do
  not hang the CLI.

### 4.2 Program format

- Programs live in plain-text files checked into the repo, human-readable and
  hand-editable without special tooling.
- Each program declares its states, alphabet, blank symbol, start state,
  accept/halt states, and its transition table.
- Each example program is accompanied by a short natural-language description
  of what it computes and how.

(The exact syntax is a technical decision and belongs in the spec.)

### 4.3 CLI

The interpreter is invoked from the command line:

- Run a program against an input tape and print the final tape.
- Flags for:
  - `--trace`: print each step (state, head position, tape symbol under head,
    transition taken).
  - `--show-state`: print the final state and step count alongside the tape.
  - `--max-steps N`: override the step budget.
  - `--step`: interactive stepping — the user presses a key to advance one
    transition at a time, useful for debugging and demonstration.
- Clear, actionable error messages for malformed programs, undefined
  transitions, and step-budget exhaustion.

### 4.4 Example programs

Ship a progression of example programs, from trivial to non-trivial, each with
its own file, description, and expected-output documentation. The progression
must at minimum include examples illustrating:

- Unary successor / predecessor.
- Unary or binary addition.
- Binary increment.
- Parity / even-length checker.
- Palindrome recognizer.
- Binary multiplication.
- Matrix multiplication (small, fixed-dimension).
- Approximate integer square root.

The last two are the declared "advanced" anchors of the progression. The exact
list may expand; this is the minimum.

### 4.5 Tests

- Unit tests for the interpreter core (tape, transitions, halting conditions,
  error paths).
- End-to-end tests for every shipped example program, asserting on the final
  tape and halt state for representative inputs. A program without an E2E test
  is not considered shipped.

### 4.6 Documentation

- A top-level explanation of what a Turing machine is, why it matters, and how
  this project models one — written for a reader who has never seen a Turing
  machine before.
- A guide to the program file format.
- A guide to the CLI (flags, examples of invocation).
- A walk-through of at least one non-trivial example, showing the trace and
  explaining what the machine is doing at each phase.

Documentation lives inside the repository (markdown), not in an external site.

## 5. Out of scope (v1)

- Multi-tape machines.
- Nondeterministic machines.
- Graphical / web-based visualization.
- A language that compiles *down* to Turing machine programs.
- Performance tuning beyond "runs the shipped examples in reasonable time on a
  laptop."
- Packaging / publishing to crates.io.

## 6. Success criteria

1. A reader who has never heard of a Turing machine can follow the docs, run
   the simplest example, read its trace, and understand what happened.
2. Every listed example in §4.4 runs correctly from the CLI and is covered by
   an E2E test.
3. Running `--trace` on any example produces output a learner can follow line
   by line.
4. The interpreter gracefully rejects malformed programs and non-halting
   programs (via the step budget) with a clear message.
5. The Rust code in the interpreter core reads as textbook-quality reference
   material: small modules, descriptive names, explanatory comments where the
   *why* is non-obvious.

## 7. Open questions / future work

These are deferred, not decided against:

- Multi-tape support — pedagogically valuable for showing how it does (not)
  change computational power.
- Program visualization in the terminal (e.g., highlighting the head position
  with color).
- A library API in addition to the CLI, for embedding the interpreter in
  other tools or notebooks.

## 8. Assumptions made without user clarification

The task description is self-contained; the following minor decisions were
made by this document rather than asked back to the user. Any of them can be
revisited in the spec:

- **Single-tape, deterministic** is the right default for v1 — it is the
  textbook model and the simplest to reason about.
- **Text-based program files** in the repo (rather than programs embedded in
  Rust source) — so examples can be edited, diffed, and added without
  recompiling.
- **CLI-first, no GUI** — matches the task's "right from the command line"
  requirement and keeps scope tight.
- **Docs in markdown inside the repo** — no external site.
- **Max-steps safety net** on by default — non-halting programs are a normal
  teaching scenario and must not require Ctrl-C to recover from.
