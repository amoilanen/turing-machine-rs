//! End-to-end tests for the shipped `.tm` example programs.
//!
//! Each test parses a real file under `examples/` (the same artefact the
//! CLI consumes), runs it through the library on inline inputs, and
//! asserts on `(trimmed_final_tape, Halt)`. If you're reading this file
//! to see what a program is *supposed* to do, you're in the right place:
//! the inputs here double as documentation.
//!
//! Conventions used across the examples:
//!
//! * unary numbers — `1`s (e.g. `"111"` is 3);
//! * multi-argument programs — `<arg1>#<arg2>` (spec §9);
//! * binary numbers — big-endian, `0`s and `1`s.

use std::path::{Path, PathBuf};

use turing_machine::{Halt, Machine, NullTracer, Program};

/// Loop-forever program used by [`non_halting_is_bounded`].
const LOOP_PROGRAM: &str = "\
name: loop
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 _ -> q0 _ R
q0 1 -> q0 1 R
";

/// All example runs use the same generous step budget. The largest simple
/// example (binary addition via repeated inc/dec) needs a few hundred steps
/// for our test inputs; 10_000 leaves plenty of headroom while still
/// failing fast on a runaway program.
const MAX_STEPS: u64 = 10_000;

fn example_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join(name)
}

/// Run `program` on `input`, returning the trimmed final tape and halt.
fn run(program: &Program, input: &str) -> (String, Halt) {
    let mut machine = Machine::new(program, input).expect("input within Σ");
    let outcome = machine.run(MAX_STEPS, &mut NullTracer);
    (outcome.tape.trimmed(), outcome.halt)
}

fn load(name: &str) -> Program {
    Program::from_file(&example_path(name)).expect("parse example")
}

#[test]
fn unary_successor_adds_one() {
    let p = load("unary_successor.tm");
    for (input, expected) in [("", "1"), ("1", "11"), ("111", "1111")] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn unary_predecessor_removes_one() {
    let p = load("unary_predecessor.tm");
    for (input, expected) in [("1", ""), ("11", "1"), ("1111", "111")] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn unary_predecessor_rejects_empty_input() {
    // Predecessor of 0 is undefined — the machine walks past the input and
    // finds no 1 to erase, so it falls into an undefined transition and
    // rejects.
    let p = load("unary_predecessor.tm");
    let (_tape, halt) = run(&p, "");
    assert!(matches!(halt, Halt::Reject { .. }), "halt was {halt:?}");
}

#[test]
fn unary_addition_sums_operands() {
    let p = load("unary_addition.tm");
    for (input, expected) in [
        ("#", ""),            // 0 + 0 = 0 (empty)
        ("#11", "11"),        // 0 + 2 = 2
        ("11#", "11"),        // 2 + 0 = 2
        ("111#11", "11111"),  // 3 + 2 = 5
        ("1#1111", "11111"),  // 1 + 4 = 5
    ] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn binary_increment_handles_simple_and_carry_cases() {
    let p = load("binary_increment.tm");
    for (input, expected) in [
        ("0", "1"),
        ("1", "10"),
        ("10", "11"),
        ("11", "100"),
        ("111", "1000"),
        ("1010", "1011"),
        ("10111", "11000"),
    ] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn binary_addition_sums_operands() {
    let p = load("binary_addition.tm");
    for (input, expected) in [
        ("0#0", "0"),      // 0 + 0
        ("1#0", "1"),      // 1 + 0
        ("0#1", "1"),      // 0 + 1
        ("1#1", "10"),     // 1 + 1 (carry out)
        ("10#1", "11"),    // 2 + 1
        ("11#1", "100"),   // 3 + 1 (propagating carry)
        ("101#11", "1000"),// 5 + 3
        ("11#11", "110"),  // 3 + 3
    ] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn even_length_accepts_even_strings() {
    let p = load("even_length.tm");
    for input in ["", "00", "01", "10", "11", "0011", "101010"] {
        let (_tape, halt) = run(&p, input);
        assert_eq!(halt, Halt::Accept, "expected accept for {input:?}");
    }
}

#[test]
fn even_length_rejects_odd_strings() {
    let p = load("even_length.tm");
    for input in ["0", "1", "010", "11111"] {
        let (_tape, halt) = run(&p, input);
        assert!(
            matches!(halt, Halt::Reject { .. }),
            "expected reject for {input:?}, got {halt:?}",
        );
    }
}

#[test]
fn palindrome_accepts_palindromes() {
    let p = load("palindrome.tm");
    for input in ["", "0", "1", "00", "11", "010", "0110", "01010", "1001001"] {
        let (_tape, halt) = run(&p, input);
        assert_eq!(halt, Halt::Accept, "expected accept for {input:?}");
    }
}

#[test]
fn palindrome_rejects_non_palindromes() {
    let p = load("palindrome.tm");
    for input in ["01", "10", "001", "100", "0111"] {
        let (_tape, halt) = run(&p, input);
        assert!(
            matches!(halt, Halt::Reject { .. }),
            "expected reject for {input:?}, got {halt:?}",
        );
    }
}

#[test]
fn approx_sqrt_computes_floor_sqrt() {
    // The classic "sum of odd numbers" identity: floor(sqrt(n)) == k whenever
    // k² ≤ n < (k+1)². Each pair below is (n-as-unary, floor(sqrt(n))-as-unary).
    let p = load("approx_sqrt.tm");
    for (input, expected) in [
        ("", ""),                    // sqrt(0)   = 0
        ("1", "1"),                  // sqrt(1)   = 1
        ("111", "1"),                // sqrt(3)   = 1
        ("1111", "11"),              // sqrt(4)   = 2
        ("11111111", "11"),          // sqrt(8)   = 2
        ("111111111", "111"),        // sqrt(9)   = 3
        ("1111111111111111", "1111"),// sqrt(16)  = 4
    ] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn binary_multiplication_multiplies_operands() {
    let p = load("binary_multiplication.tm");
    for (input, expected) in [
        ("0#0", "0"),
        ("1#0", "0"),
        ("0#1", "0"),
        ("1#1", "1"),
        ("10#10", "100"),   // 2 * 2 = 4
        ("11#11", "1001"),  // 3 * 3 = 9
        ("101#11", "1111"), // 5 * 3 = 15
        ("11#111", "10101"),// 3 * 7 = 21
    ] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn matrix_multiplication_computes_product() {
    // 2×2 matrices encoded row-major as `a11,a12,a21,a22#b11,b12,b21,b22`
    // with each entry a unary tally (spec §9). Empty entries are zero.
    let p = load("matrix_multiplication.tm");
    for (input, expected) in [
        (",,,#,,,",               ",,,"),              // 0 × 0 = 0
        ("1,,,1#1,,,1",           "1,,,1"),            // I × I = I
        ("1,,,#1,,,",             "1,,,"),             // only c11 nonzero
        ("1,1,1,1#1,1,1,1",       "11,11,11,11"),      // J × J = 2J
        ("11,,,1#1,,,1",          "11,,,1"),           // diag(2,1) × I
        ("11,1,1,11#1,11,11,1",   "1111,11111,11111,1111"),
    ] {
        assert_eq!(run(&p, input), (expected.to_string(), Halt::Accept));
    }
}

#[test]
fn non_halting_is_bounded() {
    // A one-state loop that keeps walking right forever: without a step
    // budget the interpreter would run indefinitely. Spec §10.3 requires
    // the CLI never hangs — `max_steps` is the backstop.
    let program: Program = LOOP_PROGRAM.parse().expect("parse loop program");
    let mut machine = Machine::new(&program, "").expect("input within Σ");
    let outcome = machine.run(1_000, &mut NullTracer);
    assert_eq!(outcome.halt, Halt::StepLimit);
    assert_eq!(outcome.steps, 1_000);
}
