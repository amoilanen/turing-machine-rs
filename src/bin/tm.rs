//! `tm` — command-line front-end for the `turing_machine` library.
//!
//! Three subcommands mirror the learning loop from the PRD: `run` to execute
//! a program, `check` to validate a program file without running it, and
//! `explain` to dump the parsed program so students can see what the parser
//! saw. Exit codes are machine-friendly so grading scripts can branch on them
//! (see `docs/cli.md` and spec §6):
//!
//! * `0` — program halted in accept
//! * `1` — program halted in reject (declared reject state **or** undefined δ)
//! * `2` — program hit the `--max-steps` safety budget
//! * `3` — parse, I/O, or validation error (program never ran)

use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};

use turing_machine::{Halt, InteractiveTracer, Machine, NullTracer, Program, TextTracer, Tracer};

const EXIT_ACCEPT: u8 = 0;
const EXIT_REJECT: u8 = 1;
const EXIT_STEP_LIMIT: u8 = 2;
const EXIT_ERROR: u8 = 3;

const DEFAULT_MAX_STEPS: u64 = 1_000_000;

#[derive(Debug, Parser)]
#[command(name = "tm", about = "Educational Turing-machine interpreter", version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Execute a program on a given input tape.
    Run(RunArgs),
    /// Parse and validate a program file without running it.
    Check(FileArgs),
    /// Parse a program file and print its structural summary.
    Explain(FileArgs),
}

#[derive(Debug, Args)]
struct RunArgs {
    /// Path to a `.tm` program file.
    file: PathBuf,

    /// Initial tape contents (must use only declared Σ symbols).
    #[arg(long, default_value = "")]
    input: String,

    /// Stream one trace line per step to stderr.
    #[arg(long)]
    trace: bool,

    /// Step through interactively, reading keystrokes from stdin.
    #[arg(long)]
    step: bool,

    /// After the final tape, print a `state=... steps=...` summary line.
    #[arg(long)]
    show_state: bool,

    /// Abort with exit code 2 after this many transitions.
    #[arg(long, default_value_t = DEFAULT_MAX_STEPS)]
    max_steps: u64,

    /// Render the program's blank symbol as this character in the final tape.
    /// Purely cosmetic — does not affect execution.
    #[arg(long)]
    blank_as: Option<char>,
}

#[derive(Debug, Args)]
struct FileArgs {
    /// Path to a `.tm` program file.
    file: PathBuf,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match dispatch(cli) {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            let _ = writeln!(io::stderr(), "{err}");
            ExitCode::from(EXIT_ERROR)
        }
    }
}

fn dispatch(cli: Cli) -> Result<u8> {
    match cli.command {
        Command::Run(args) => run_command(args),
        Command::Check(args) => check_command(args),
        Command::Explain(args) => explain_command(args),
    }
}

/// Pick the tracer flavour requested on the CLI. When the user passes both
/// `--trace` and `--step`, `--trace` wins and we emit a warning to stderr so
/// the choice is observable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TracerChoice {
    None,
    Text,
    Interactive,
}

fn tracer_choice(args: &RunArgs) -> TracerChoice {
    match (args.trace, args.step) {
        (true, true) => {
            let _ = writeln!(
                io::stderr(),
                "warning: --trace and --step are mutually exclusive; using --trace"
            );
            TracerChoice::Text
        }
        (true, false) => TracerChoice::Text,
        (false, true) => TracerChoice::Interactive,
        (false, false) => TracerChoice::None,
    }
}

fn run_command(args: RunArgs) -> Result<u8> {
    let program = Program::from_file(&args.file)?;
    let choice = tracer_choice(&args);

    let mut machine = Machine::new(&program, &args.input)?;

    let outcome = match choice {
        TracerChoice::None => {
            let mut tracer = NullTracer;
            machine.run(args.max_steps, &mut tracer as &mut dyn Tracer)
        }
        TracerChoice::Text => {
            let mut tracer = TextTracer::new(io::stderr());
            machine.run(args.max_steps, &mut tracer)
        }
        TracerChoice::Interactive => {
            let mut tracer = InteractiveTracer::stdio();
            machine.run(args.max_steps, &mut tracer)
        }
    };

    let rendered = render_tape(&outcome.tape.trimmed(), program.blank, args.blank_as);

    let stdout = io::stdout();
    let mut out = stdout.lock();
    writeln!(out, "{rendered}")?;
    if args.show_state {
        writeln!(out, "state={} steps={}", machine.state(), outcome.steps)?;
    }
    out.flush()?;

    match outcome.halt {
        Halt::Accept => Ok(EXIT_ACCEPT),
        Halt::Reject { reason } => {
            let _ = writeln!(io::stderr(), "rejected: {reason}");
            Ok(EXIT_REJECT)
        }
        Halt::StepLimit => {
            let _ = writeln!(
                io::stderr(),
                "halted: step limit of {} reached",
                args.max_steps
            );
            Ok(EXIT_STEP_LIMIT)
        }
    }
}

fn check_command(args: FileArgs) -> Result<u8> {
    Program::from_file(&args.file)?;
    let stdout = io::stdout();
    let mut out = stdout.lock();
    writeln!(out, "ok: {}", args.file.display())?;
    Ok(EXIT_ACCEPT)
}

fn explain_command(args: FileArgs) -> Result<u8> {
    let program = Program::from_file(&args.file)?;
    let summary = format_program(&program);
    let stdout = io::stdout();
    let mut out = stdout.lock();
    out.write_all(summary.as_bytes())?;
    Ok(EXIT_ACCEPT)
}

fn render_tape(trimmed: &str, blank: char, display_blank: Option<char>) -> String {
    match display_blank {
        Some(ch) => trimmed.replace(blank, &ch.to_string()),
        None => trimmed.to_string(),
    }
}

fn format_program(program: &Program) -> String {
    let mut s = String::new();
    writeln!(s, "name: {}", program.name).unwrap();
    writeln!(s, "description: {}", program.description).unwrap();
    writeln!(s, "states: {}", join_with(program.states.iter(), ", ")).unwrap();
    writeln!(
        s,
        "input alphabet: {}",
        join_chars(program.input_alphabet.iter().copied())
    )
    .unwrap();
    writeln!(
        s,
        "tape alphabet: {}",
        join_chars(program.tape_alphabet.iter().copied())
    )
    .unwrap();
    writeln!(s, "blank: {}", program.blank).unwrap();
    writeln!(s, "start: {}", program.start).unwrap();
    writeln!(s, "accept: {}", join_with(program.accept.iter(), ", ")).unwrap();
    writeln!(s, "reject: {}", program.reject).unwrap();
    writeln!(s, "transitions: {}", program.transitions.len()).unwrap();
    s
}

fn join_with<'a, I: IntoIterator<Item = &'a String>>(iter: I, sep: &str) -> String {
    iter.into_iter().cloned().collect::<Vec<_>>().join(sep)
}

fn join_chars<I: IntoIterator<Item = char>>(iter: I) -> String {
    let mut first = true;
    let mut out = String::new();
    for c in iter {
        if !first {
            out.push_str(", ");
        }
        out.push(c);
        first = false;
    }
    out
}
