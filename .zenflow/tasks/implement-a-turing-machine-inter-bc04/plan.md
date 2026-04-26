# Full SDD workflow

## Configuration
- **Artifacts Path**: {@artifacts_path} → `.zenflow/tasks/{task_id}`

---

## Agent Instructions

---

## Workflow Steps

### [x] Step: Requirements
<!-- chat-id: 50e3450d-b3f1-4703-a355-307fffa3690d -->

Create a Product Requirements Document (PRD) based on the feature description.

1. Review existing codebase to understand current architecture and patterns
2. Analyze the feature definition and identify unclear aspects
3. Ask the user for clarifications on aspects that significantly impact scope or user experience
4. Make reasonable decisions for minor details based on context and conventions
5. If user can't clarify, make a decision, state the assumption, and continue

Focus on **what** the feature should do and **why**, not **how** it should be built. Do not include technical implementation details, technology choices, or code-level decisions — those belong in the Technical Specification.

Save the PRD to `{@artifacts_path}/requirements.md`.

### [x] Step: Technical Specification
<!-- chat-id: ebf324c4-4309-4afc-9a1f-6cb92a511758 -->

Create a technical specification based on the PRD in `{@artifacts_path}/requirements.md`.

1. Review existing codebase architecture and identify reusable components
2. Define the implementation approach

Do not include implementation steps, phases, or task breakdowns — those belong in the Planning step.

Save to `{@artifacts_path}/spec.md` with:
- Technical context (language, dependencies)
- Implementation approach referencing existing code patterns
- Source code structure changes
- Data model / API / interface changes
- Verification approach using project lint/test commands

### [x] Step: Planning
<!-- chat-id: e3f5ba32-12d6-4d46-ad81-a483f113e01e -->

Create a detailed implementation plan based on `{@artifacts_path}/spec.md`.

1. Break down the work into concrete tasks
2. Each task should reference relevant contracts and include verification steps
3. Replace the Implementation step below with the planned tasks

Rule of thumb for step size: each step should represent a coherent unit of work (e.g., implement a component, add an API endpoint). Avoid steps that are too granular (single function) or too broad (entire feature).

Important: unit tests must be part of each implementation task, not separate tasks. Each task should implement the code and its tests together, if relevant.

If the feature is trivial and doesn't warrant full specification, update this workflow to remove unnecessary steps and explain the reasoning to the user.

Save to `{@artifacts_path}/plan.md`.

### [x] Step: Project scaffolding
<!-- chat-id: f428face-9755-42ee-af4d-811aca4c3f16 -->

Set up the Cargo project skeleton per spec §1 and §3.

- Create `Cargo.toml` declaring a single package with a library (`turing_machine`) and binary (`tm`). Dependencies: `clap` (derive), `thiserror`, `anyhow` (binary only). Dev-dependencies: `assert_cmd`, `predicates`, optionally `insta`.
- Add `rust-toolchain.toml` pinning a stable channel (1.78+).
- Ensure `.gitignore` covers `target/`, `Cargo.lock` policy (keep for binary), `*.log`, editor dirs.
- Create empty module files referenced in spec §3: `src/lib.rs`, `src/machine.rs`, `src/tape.rs`, `src/program.rs`, `src/parser.rs`, `src/trace.rs`, `src/error.rs`, `src/bin/tm.rs`.
- Create empty `examples/`, `docs/`, and `tests/` directories.
- Verification: `cargo build --all-targets` succeeds; `cargo fmt --check` passes.

### [x] Step: Core data model (program + tape + errors)
<!-- chat-id: a5ed037e-f600-44aa-b1e9-d9e1140fcb28 -->

Implement spec §2, §5 (types), and §7 (error enums), together with unit tests.

- `src/program.rs`: `StateId`, `Symbol`, `Move` (with `L`/`R`/`S` display), `Transition`, `Program`. All `Debug + Clone`.
- `src/tape.rs`: `Tape` backed by `VecDeque<Symbol>` with an origin offset; methods `read`, `write`, `move_head`, `head_position`, `render_window`, `trimmed`. Auto-extend with blanks on out-of-bounds access.
- `src/error.rs`: `ParseError { file, line, col, kind: ParseErrorKind }` and `InterpreterError` variants per spec §7, both via `#[derive(thiserror::Error, Debug)]`.
- Unit tests: tape two-sided growth + rendering; `Move` parse/display roundtrip; error `Display` format matches the rustc-style diagnostic shown in spec §4.3.
- Verification: `cargo test --lib` green; `cargo clippy -- -D warnings` clean.

### [x] Step: Program-file parser
<!-- chat-id: fd7147cb-ea70-4b35-994c-81ee87f5cf2c -->

Implement the hand-written `.tm` parser per spec §4, including error reporting with `(line, col)` positions.

- `src/parser.rs`: public `Program::from_str(src: &str) -> Result<Program, ParseError>` and `Program::from_file(path: &Path) -> Result<Program, ParseError>` (also surfacing I/O errors wrapped into `ParseError`).
- Grammar per spec §4.1: header directives (`name`, `description`, `states`, `input`, `tape`, `blank`, `start`, `accept`, `reject`) and transitions `state symbol -> state symbol move`. Comments (`#`) and blank lines skipped. Headers precede transitions; duplicate headers or duplicate `(state, symbol)` transitions → parse error.
- Validation: every transition references declared states/symbols; blank ∈ `Γ`; `Σ ⊆ Γ \ {blank}`; implicit `__reject__` state synthesised if `reject:` omitted.
- Unit tests: happy path for the unary-successor example embedded in spec §4.2; at least one test per `ParseErrorKind` variant (`UnknownDirective`, `DuplicateTransition`, `UndeclaredState`, `UndeclaredSymbol`, `MissingHeader`, `InvalidMove`, `NonCharSymbol`); position reporting correctness.
- Verification: `cargo test --lib parser` green.

### [x] Step: Machine step/run loop
<!-- chat-id: 043ff589-7659-400b-96e3-17a378fc250b -->
<!-- chat-id: 043ff589-7659-400b-96e3-17a378fc250b -->

Implement the interpreter core per spec §2.5 and §5.

- `src/machine.rs`: `Machine<'p>` holding `&'p Program`, `Tape`, head `isize`, current state, step counter. Constructor validates that `input` contains only `Σ` and no blank.
- `StepOutcome { Running, Halted(Halt) }`, `Halt { Accept, Reject { reason }, StepLimit }`, `RunOutcome` (final tape snapshot, halt, steps). Undefined transition → implicit reject.
- `Machine::step` performs one transition; `Machine::run(max_steps, &mut dyn Tracer)` loops until halt, invoking the tracer before each step.
- Unit tests: single-step semantics for each `Move` (L/R/S), undefined transition routes to reject with a meaningful reason, step-limit returns `Halt::StepLimit`, blank-in-input rejected at construction, a tiny 2-state accept program runs to completion with correct final tape.
- Verification: `cargo test --lib machine` green; non-halting program with `max_steps = 100` returns `Halt::StepLimit` (also pinned as the §10.3 safety test).

### [x] Step: Tracing + interactive stepping
<!-- chat-id: c3614212-0a7a-4aad-b77e-48b59df3e50a -->

Implement spec §5 and §8.

- `src/trace.rs`: `Tracer` trait with `on_step(&mut self, event: &TraceEvent)`, plus `TraceEvent<'a>` carrying `(step, state, head, read, transition)`.
- `NullTracer` (no-op), `TextTracer<W: Write>` writing one line per step in the format shown in spec §8, `InteractiveTracer` which prints the same line and blocks on `stdin` for `Enter` / `q` (quit) / `c` (continue non-interactively).
- Unit tests: `TextTracer` output format is stable on a fixed synthetic `TraceEvent` (snapshot via `insta` or plain `assert_eq!` against an expected string); `NullTracer` is a pure no-op.
- Verification: `cargo test --lib trace` green.

### [x] Step: CLI binary (`tm`)
<!-- chat-id: b4777b2f-ef6f-4ad9-b346-6e55d6ab9089 -->

Implement spec §6 using `clap` derive.

- `src/bin/tm.rs`: subcommands `run`, `check`, `explain`. Flags for `run`: `--input`, `--trace`, `--step`, `--show-state`, `--max-steps`, `--blank-as`. Warn if both `--trace` and `--step` provided, prefer the first.
- Map outcomes to exit codes 0/1/2/3 per spec §6.
- All library calls go through the public API from step 2–5; `main` uses `anyhow::Result` for display.
- CLI tests in `tests/cli.rs` with `assert_cmd` + `predicates`: one accept, one reject, one step-limit, one parse-error path, plus `tm check` and `tm explain` smoke tests. Assertions on exit code and stderr content.
- Verification: `cargo test --test cli` green; `cargo run --bin tm -- run examples/unary_successor.tm --input 111 --show-state` produces the expected final tape.

### [x] Step: Simple example programs + per-example E2E
<!-- chat-id: f5558461-07be-4c72-88f9-caeecdc3d068 -->

Ship the simpler half of the required programs plus their E2E tests. Each `.tm` file must start with `name:` / `description:`, and each example gains ≥1 assertion pair.

- Examples: `unary_successor.tm`, `unary_predecessor.tm`, `unary_addition.tm`, `binary_increment.tm`, `binary_addition.tm`, `even_length.tm`.
- `tests/examples_e2e.rs`: one `#[test]` per example, loading the file via `Program::from_file`, running on inline input constants, asserting `(trimmed_final_tape, Halt)`. Binary examples follow the `<arg1>#<arg2>` tape convention (spec §9).
- Verification: `cargo test --test examples_e2e` green for each of these six programs; `tm check` passes on each file.

### [x] Step: Complex example programs + per-example E2E
<!-- chat-id: b64ed4f6-fce9-4a50-815e-3a27f2cc711e -->

Ship the advanced examples and the non-halting safety E2E.

- Examples: `palindrome.tm`, `binary_multiplication.tm`, `matrix_multiplication.tm` (fixed 2×2, unary entries separated by `,`, operands separated by `#` per spec §9), `approx_sqrt.tm` (floor(sqrt(n)) on unary via successive odd subtraction).
- Extend `tests/examples_e2e.rs`: matrix-mult and approx-sqrt each use a table of ≥3 input/output pairs. Palindrome: one accept and one reject case.
- Add `tests/examples_e2e.rs::non_halting_is_bounded` using a tiny loop-forever program with `max_steps = 1_000` asserting `Halt::StepLimit` (spec §10.3).
- Verification: `cargo test --test examples_e2e` green across all ten examples + the non-halting test.

### [x] Step: Documentation
<!-- chat-id: addb79ed-4bd3-4319-b4ec-3604b4b13339 -->

Author the four docs from spec §11 plus rustdoc coverage.

- `docs/what-is-a-turing-machine.md`: intuition, history, 7-tuple, halting, mapping to this project. No Rust code.
- `docs/program-format.md`: annotated grammar, a worked unary-successor walkthrough, and a table of the common parse errors with example messages.
- `docs/cli.md`: every flag, every exit code, a real `--trace` sample captured from `tm run`.
- `docs/walkthrough-binary-addition.md`: paragraph-by-paragraph narration of `binary_addition.tm` with trace excerpts.
- `README.md` (top-level): project intro, quick start (`cargo run --bin tm -- run examples/palindrome.tm --input 1011101`), links to each doc.
- `examples/README.md`: index with one-line descriptions in easy → hard reading order.
- Doc comments on every public item in `src/lib.rs`, `machine.rs`, `program.rs`, `tape.rs`, `trace.rs`, `error.rs`.
- Verification: `cargo doc --no-deps` builds clean with no warnings; links in `README.md` resolve.

### [x] Step: Final verification
<!-- chat-id: 2c10e504-407f-4583-a5da-df6d60ba3ab4 -->

Run the canonical verification matrix from spec §12 and record results.

- `cargo fmt --all -- --check`
- `cargo clippy --all-targets --all-features -- -D warnings`
- `cargo build --all-targets`
- `cargo test --all-targets`
- `cargo doc --no-deps`
- Hand smoke: `cargo run --bin tm -- run examples/palindrome.tm --input 1011101 --show-state` and `... --trace` on `binary_addition.tm`.
- Map success criteria (PRD §6.1–§6.5) to the specific tests/docs that satisfy them, and record the mapping in a short "Verification log" section appended to this plan.

---

## Verification log

Ran on 2026-04-22.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Initially failed on `tests/examples_e2e.rs` (comment alignment); fixed with `cargo fmt --all`. Clean afterwards. |
| `cargo clippy --all-targets --all-features -- -D warnings` | Clean, no warnings. |
| `cargo build --all-targets` | Clean. |
| `cargo test --all-targets` | 89 tests pass: 65 library, 10 CLI (`tests/cli.rs`), 14 examples E2E (`tests/examples_e2e.rs`), 0 doc tests. |
| `cargo doc --no-deps` | Clean, no warnings. |
| Smoke: `tm run examples/palindrome.tm --input 1011101 --show-state` | Accepts; prints `state=q_accept steps=36`. |
| Smoke: `tm run examples/binary_addition.tm --input 11#11 --trace` | Streams per-step trace to stderr, final tape `110` on stdout. |

### PRD §6 success-criteria traceability

- **§6.1 — Reader with no background can follow docs, run simplest example, read trace, understand it.**
  - `docs/what-is-a-turing-machine.md` (intuition + 7-tuple), `docs/program-format.md` (annotated grammar + unary-successor walkthrough), `docs/cli.md` (flags + captured `--trace` sample), `docs/walkthrough-binary-addition.md` (step-by-step narration), `README.md` quick start, `examples/README.md` easy→hard index.
- **§6.2 — Every listed example runs correctly from the CLI and is covered by E2E.**
  - All ten programs under `examples/*.tm` are exercised by `tests/examples_e2e.rs` (14 tests, including multi-case tables for `unary_addition`, `binary_addition`, `binary_increment`, `binary_multiplication`, `approx_sqrt`, `matrix_multiplication`, plus accept+reject pairs for `even_length` and `palindrome`).
- **§6.3 — `--trace` produces learner-followable output.**
  - Format pinned by `src/trace.rs` unit tests (library suite); end-to-end by `tests/cli.rs::run_trace_streams_step_lines_to_stderr` and a captured excerpt in `docs/cli.md` / `docs/walkthrough-binary-addition.md`.
- **§6.4 — Graceful rejection of malformed and non-halting programs.**
  - Parse errors: `tests/cli.rs::parse_error_surfaces_diagnostic_and_exit_code_3` + `check_reports_error_on_invalid_file`, plus the `ParseErrorKind` coverage in `src/parser.rs` unit tests.
  - Step-budget safety: `tests/cli.rs::run_reports_step_limit_with_exit_code_2` and `tests/examples_e2e.rs::non_halting_is_bounded`.
- **§6.5 — Core code reads as reference material: small modules, descriptive names, doc comments for non-obvious *why*.**
  - Module split under `src/` (`machine.rs`, `tape.rs`, `program.rs`, `parser.rs`, `trace.rs`, `error.rs`, `bin/tm.rs`); rustdoc on every public item verified by a clean `cargo doc --no-deps`; clippy `-D warnings` enforces style.
