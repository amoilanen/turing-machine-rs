# turing-machine-rs

An educational Turing-machine interpreter, written in Rust.

This project is a small, deliberately textbook-shaped implementation of
a deterministic single-tape Turing machine, together with a `tm` CLI for
running, tracing, and stepping through programs. It ships with ten
worked examples — from unary successor up to matrix multiplication and
approximate square root — so you can read real Turing machine programs,
not just definitions.

It is meant to be **read** as much as executed. Every public item in
the library is documented, the parser is a linear top-to-bottom walk
with no parser-generator magic, and the examples deliberately favour
readability over cleverness.

## Quick start

Build and run the interpreter:

```console
$ cargo run --bin tm -- run examples/palindrome.tm --input 1011101
1011101
```

Exit code `0` means the palindrome program accepted the input — and
indeed `1011101` reads the same forwards and backwards. Try a
non-palindrome and the exit code flips to `1`:

```console
$ cargo run --bin tm -- run examples/palindrome.tm --input 1101
```

Add `--trace` to see every step on stderr, or `--step` to advance one
transition at a time by pressing `Enter`:

```console
$ cargo run --bin tm -- run examples/binary_addition.tm --input '101#11' --trace --show-state
# ... 42 trace lines ...
1000
state=q_halt steps=42
```

## Documentation

Start here if you're new to the project:

* **[What is a Turing machine?](docs/what-is-a-turing-machine.md)** —
  intuition, history, the 7-tuple, and what halting really means.
* **[Program file format](docs/program-format.md)** — how to write your
  own `.tm` files, annotated grammar, and a table of common parse
  errors.
* **[CLI reference](docs/cli.md)** — every flag, every exit code, and a
  captured `--trace` session.
* **[Walkthrough: binary addition](docs/walkthrough-binary-addition.md)**
  — a narrated tour of a non-trivial program, phase by phase.
* **[Examples index](examples/README.md)** — ten worked programs in
  easy → hard reading order.

## Using the library

The library is small enough to embed in your own Rust project:

```rust
use turing_machine::{Machine, NullTracer, Program};

let program: Program = std::fs::read_to_string("examples/unary_successor.tm")
    .unwrap()
    .parse()
    .unwrap();
let mut machine = Machine::new(&program, "111").unwrap();
let outcome = machine.run(1_000, &mut NullTracer);
println!("{}", outcome.tape.trimmed()); // -> "1111"
```

The full API is documented at `cargo doc --open`.

## Repository layout

```
src/
  lib.rs            - library entry point + re-exports
  program.rs        - Program / Transition / Move types (the 7-tuple)
  parser.rs         - hand-written `.tm` file parser
  tape.rs           - two-sided infinite tape
  machine.rs        - step/run loop, halt classification
  trace.rs          - Tracer trait + Null / Text / Interactive tracers
  error.rs          - ParseError + InterpreterError
  bin/tm.rs         - the `tm` CLI
examples/           - 10 worked .tm programs
docs/               - long-form documentation (see above)
tests/              - CLI and E2E tests
```

## Running the test suite

```console
$ cargo fmt --all -- --check
$ cargo clippy --all-targets --all-features -- -D warnings
$ cargo test --all-targets
$ cargo doc --no-deps
```

Every example under `examples/` has at least one end-to-end test in
`tests/examples_e2e.rs` that asserts the final trimmed tape and halt
outcome for a known input.

## Licence

MIT. See [`LICENSE`](LICENSE).
