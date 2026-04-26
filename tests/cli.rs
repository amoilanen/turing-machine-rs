//! End-to-end tests for the `tm` binary.
//!
//! These tests exercise the binary through the `assert_cmd` crate: parse
//! errors, accept/reject/step-limit outcomes, and the `check` / `explain`
//! subcommands. Example programs are written into per-test scratch files
//! under the workspace's `target/cli-fixtures/` directory so failures leave a
//! breadcrumb on disk without relying on the shipped `examples/` programs
//! (those are owned by the dedicated examples step).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use assert_cmd::prelude::*;
use predicates::prelude::*;
use std::process::Command;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fixture_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("cli-fixtures");
    fs::create_dir_all(&dir).expect("create fixture dir");
    dir
}

/// Write `contents` to a unique `.tm` file under the fixture dir and return
/// its path. The filename includes the process id and an atomic counter so
/// parallel test threads never collide.
fn write_fixture(label: &str, contents: &str) -> PathBuf {
    let id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let path = fixture_dir().join(format!("{label}-{pid}-{id}.tm", pid = std::process::id(),));
    fs::write(&path, contents).expect("write fixture");
    path
}

fn tm() -> Command {
    Command::cargo_bin("tm").expect("binary built by cargo")
}

const UNARY_SUCCESSOR: &str = "\
name: unary_successor
description: Add one in unary.
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q0 1 R
q0 _ -> q_halt 1 S
";

/// A program that enters its dedicated reject state as soon as it reads a 1.
const REJECT_ON_ONE: &str = "\
name: reject_on_one
description: Walk into the reject state as soon as we see a 1.
states: q0 q_accept q_reject
input: 1
tape: 1 _
blank: _
start: q0
accept: q_accept
reject: q_reject

q0 1 -> q_reject 1 S
q0 _ -> q_accept _ S
";

/// A one-state loop that never halts.
const LOOPER: &str = "\
name: loop_forever
description: Spin to the right forever.
states: q0 q_done
input: 1
tape: 1 _
blank: _
start: q0
accept: q_done

q0 1 -> q0 1 R
q0 _ -> q0 _ R
";

/// Malformed program: bogus directive.
const MALFORMED: &str = "\
name: malformed
staets: q0 q_halt
";

#[test]
fn run_accepts_unary_successor_with_show_state() {
    let path = write_fixture("unary_successor", UNARY_SUCCESSOR);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", "111", "--show-state"])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("1111"))
        .stdout(predicate::str::contains("state=q_halt"))
        .stdout(predicate::str::contains("steps="));
}

#[test]
fn run_reports_reject_with_exit_code_1() {
    let path = write_fixture("reject_on_one", REJECT_ON_ONE);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", "1"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("rejected"));
}

#[test]
fn run_reports_step_limit_with_exit_code_2() {
    let path = write_fixture("looper", LOOPER);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", "1", "--max-steps", "10"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("step limit"));
}

#[test]
fn run_warns_when_trace_and_step_both_passed() {
    let path = write_fixture("unary_warn", UNARY_SUCCESSOR);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", "1", "--trace", "--step"])
        .assert()
        .success()
        .stderr(predicate::str::contains("--trace and --step"));
}

#[test]
fn run_trace_streams_step_lines_to_stderr() {
    let path = write_fixture("unary_trace", UNARY_SUCCESSOR);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", "1", "--trace"])
        .assert()
        .success()
        .stderr(predicate::str::contains("step=0"))
        .stderr(predicate::str::contains("state=q0"));
}

#[test]
fn parse_error_surfaces_diagnostic_and_exit_code_3() {
    let path = write_fixture("malformed", MALFORMED);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", ""])
        .assert()
        .code(3)
        .stderr(predicate::str::contains("error:"))
        .stderr(predicate::str::contains("unknown directive"));
}

#[test]
fn check_reports_ok_on_valid_file() {
    let path = write_fixture("unary_check_ok", UNARY_SUCCESSOR);

    tm().args(["check"])
        .arg(&path)
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("ok:"));
}

#[test]
fn check_reports_error_on_invalid_file() {
    let path = write_fixture("malformed_check", MALFORMED);

    tm().args(["check"])
        .arg(&path)
        .assert()
        .code(3)
        .stderr(predicate::str::contains("error:"));
}

#[test]
fn explain_dumps_program_summary() {
    let path = write_fixture("unary_explain", UNARY_SUCCESSOR);

    tm().args(["explain"])
        .arg(&path)
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("name: unary_successor"))
        .stdout(predicate::str::contains("start: q0"))
        .stdout(predicate::str::contains("transitions: 2"));
}

#[test]
fn blank_as_replaces_blank_in_final_tape() {
    // Program that leaves an internal blank: on "111", rewrite the middle
    // cell as blank and halt. Trimmed tape is "1_1" which renders as "1.1"
    // under --blank-as=..
    let program = "\
name: writes_blank
description: Replace the middle cell with a blank.
states: q0 q1 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q1 1 R
q1 1 -> q_halt _ R
";
    let path = write_fixture("writes_blank", program);

    tm().args(["run"])
        .arg(&path)
        .args(["--input", "111", "--blank-as", "."])
        .assert()
        .success()
        .code(0)
        .stdout(predicate::str::contains("1.1"));
}
