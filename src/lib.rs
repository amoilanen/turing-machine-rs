//! Educational Turing-machine interpreter library.
//!
//! The crate exposes a small, deliberately textbook-shaped API:
//!
//! * [`Program`] — a parsed `.tm` program (the 7-tuple).
//! * [`Tape`] — a two-sided, blank-padded tape with signed head positions.
//! * [`Move`], [`Transition`], [`StateId`], [`Symbol`] — primitive building
//!   blocks that mirror the standard notation.
//! * [`ParseError`] / [`InterpreterError`] — diagnostic-friendly errors.
//!
//! Machine execution and tracing live in [`machine`] and [`trace`] and come
//! online in later implementation steps.

pub mod error;
pub mod machine;
pub mod parser;
pub mod program;
pub mod tape;
pub mod trace;

pub use error::{InterpreterError, ParseError, ParseErrorKind};
pub use machine::{Halt, Machine, RejectReason, RunOutcome, StepOutcome};
pub use program::{Move, Program, StateId, Symbol, Transition};
pub use tape::Tape;
pub use trace::{InteractiveTracer, NullTracer, TextTracer, TraceEvent, Tracer};
