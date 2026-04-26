//! The interpreter core: a deterministic single-tape Turing machine.
//!
//! [`Machine`] borrows a parsed [`Program`] and owns the mutable state — the
//! [`Tape`], the current [`StateId`], and a step counter. Execution happens
//! either one step at a time via [`Machine::step`] or through a bounded
//! [`Machine::run`] loop that delivers a [`TraceEvent`] to a [`Tracer`] before
//! each step.
//!
//! Halting conditions are explicit and never surface as panics:
//!
//! * reaching a state in the program's accept set → [`Halt::Accept`];
//! * reaching the reject state, *or* taking a step for which `δ` is undefined
//!   → [`Halt::Reject`] with a [`RejectReason`];
//! * exceeding the caller-provided `max_steps` budget → [`Halt::StepLimit`].
//!
//! Runtime halting is **not** an error — only malformed inputs (symbols
//! outside Σ, or containing the blank) surface as [`InterpreterError`].

use std::fmt;

use crate::error::InterpreterError;
use crate::program::{Program, StateId, Symbol};
use crate::tape::Tape;
use crate::trace::{TraceEvent, Tracer};

/// Why the machine halted in reject.
///
/// Kept as a dedicated enum (rather than a free-form string) so CLI and tests
/// can match on specific reasons without string-sniffing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RejectReason {
    /// The machine entered the program's declared reject state.
    ReachedRejectState,
    /// No transition was defined for `(state, symbol)`. The machine treats
    /// this as an implicit reject per spec §2.5.
    UndefinedTransition {
        /// The state the machine was in when it got stuck.
        state: StateId,
        /// The symbol under the head at the time.
        symbol: Symbol,
    },
}

impl fmt::Display for RejectReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RejectReason::ReachedRejectState => write!(f, "entered reject state"),
            RejectReason::UndefinedTransition { state, symbol } => {
                write!(f, "no transition defined for ({state}, '{symbol}')")
            }
        }
    }
}

/// A halt classification. See the module-level docs for the three cases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Halt {
    /// The machine entered an accept state.
    Accept,
    /// The machine halted in reject (declared reject state, or undefined δ).
    Reject {
        /// Finer-grained classification of *why* the machine rejected.
        reason: RejectReason,
    },
    /// The machine exceeded the caller-provided `max_steps` budget.
    StepLimit,
}

/// Outcome of a single [`Machine::step`] call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepOutcome {
    /// The machine advanced by one transition and is still running.
    Running,
    /// The machine halted. Subsequent `step` calls return the same halt.
    Halted(Halt),
}

/// Outcome of a [`Machine::run`] invocation: final halt, steps taken, and a
/// snapshot of the tape at halt time.
#[derive(Debug, Clone)]
pub struct RunOutcome {
    /// How the machine halted.
    pub halt: Halt,
    /// Total number of transitions successfully applied during this run.
    pub steps: u64,
    /// Snapshot of the tape at halt time. Use [`Tape::trimmed`] for a
    /// blank-stripped rendering suitable for assertions.
    pub tape: Tape,
}

/// A deterministic single-tape Turing machine bound to a parsed [`Program`].
///
/// The machine owns its tape and head; the program is borrowed immutably so
/// the same `Program` can back multiple runs.
#[derive(Debug)]
pub struct Machine<'p> {
    program: &'p Program,
    tape: Tape,
    state: StateId,
    steps: u64,
    halted: Option<Halt>,
}

impl<'p> Machine<'p> {
    /// Construct a machine primed with `input`. Fails if `input` contains the
    /// blank symbol or a character outside Σ. If the start state is itself an
    /// accept or reject state, the machine is born already halted.
    pub fn new(program: &'p Program, input: &str) -> Result<Self, InterpreterError> {
        for c in input.chars() {
            if c == program.blank {
                return Err(InterpreterError::InputContainsBlank(c));
            }
            if !program.input_alphabet.contains(&c) {
                return Err(InterpreterError::InputOutsideAlphabet(c));
            }
        }

        let tape = Tape::new(input, program.blank);
        let state = program.start.clone();
        let halted = classify_halt(program, &state);

        Ok(Self {
            program,
            tape,
            state,
            steps: 0,
            halted,
        })
    }

    /// Immutable view of the tape. Use [`Tape::trimmed`] to assert final output.
    pub fn tape(&self) -> &Tape {
        &self.tape
    }

    /// The current state label.
    pub fn state(&self) -> &StateId {
        &self.state
    }

    /// Number of transitions successfully applied so far.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Take one transition.
    ///
    /// If the machine has already halted, returns the same halt again (this
    /// keeps step-loops trivially safe). If no transition is defined for the
    /// current `(state, read)`, halts with [`RejectReason::UndefinedTransition`].
    pub fn step(&mut self) -> StepOutcome {
        if let Some(halt) = &self.halted {
            return StepOutcome::Halted(halt.clone());
        }

        let read = self.tape.read();
        let transition = self
            .program
            .transitions
            .get(&(self.state.clone(), read))
            .cloned();

        let Some(t) = transition else {
            let halt = Halt::Reject {
                reason: RejectReason::UndefinedTransition {
                    state: self.state.clone(),
                    symbol: read,
                },
            };
            self.halted = Some(halt.clone());
            return StepOutcome::Halted(halt);
        };

        self.tape.write(t.write);
        self.tape.move_head(t.mv);
        self.state = t.next;
        self.steps += 1;

        match classify_halt(self.program, &self.state) {
            Some(halt) => {
                self.halted = Some(halt.clone());
                StepOutcome::Halted(halt)
            }
            None => StepOutcome::Running,
        }
    }

    /// Run until the machine halts or `max_steps` transitions have been taken.
    ///
    /// The tracer receives one [`TraceEvent`] **before** each attempted step —
    /// including the step that discovers an undefined transition, so a trace
    /// renders the halting context. Once halted, `run` returns immediately on
    /// subsequent calls.
    pub fn run(&mut self, max_steps: u64, tracer: &mut dyn Tracer) -> RunOutcome {
        loop {
            if let Some(halt) = &self.halted {
                return RunOutcome {
                    halt: halt.clone(),
                    steps: self.steps,
                    tape: self.tape.clone(),
                };
            }

            if self.steps >= max_steps {
                let halt = Halt::StepLimit;
                self.halted = Some(halt.clone());
                return RunOutcome {
                    halt,
                    steps: self.steps,
                    tape: self.tape.clone(),
                };
            }

            let read = self.tape.read();
            let transition = self.program.transitions.get(&(self.state.clone(), read));
            let event = TraceEvent {
                step: self.steps,
                state: &self.state,
                head: self.tape.head_position(),
                read,
                transition,
            };
            tracer.on_step(&event);

            // Apply the step. `step()` handles undefined-transition halting
            // itself; we simply loop and let the top of the loop observe it.
            let _ = self.step();
        }
    }
}

/// If `state` is already an accept or reject state, return the corresponding
/// halt. Returns `None` when the state is a normal running state.
fn classify_halt(program: &Program, state: &StateId) -> Option<Halt> {
    if program.accept.contains(state) {
        Some(Halt::Accept)
    } else if state == &program.reject {
        Some(Halt::Reject {
            reason: RejectReason::ReachedRejectState,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Move, Transition};
    use crate::trace::NullTracer;
    use std::collections::{BTreeMap, BTreeSet};

    /// Build a minimal program with the given transitions over the alphabet
    /// `{'0', '1'}`, blank `_`, start `q0`, accept `{q_accept}`, implicit
    /// reject `__reject__`.
    fn program_with(transitions: Vec<((StateId, Symbol), Transition)>) -> Program {
        let mut states: BTreeSet<StateId> = ["q0", "q1", "q_accept", "__reject__"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        for ((from, _), t) in &transitions {
            states.insert(from.clone());
            states.insert(t.next.clone());
        }
        let mut input_alphabet = BTreeSet::new();
        input_alphabet.insert('0');
        input_alphabet.insert('1');
        let mut tape_alphabet = input_alphabet.clone();
        tape_alphabet.insert('_');

        let mut tr_map = BTreeMap::new();
        for (k, v) in transitions {
            tr_map.insert(k, v);
        }

        Program {
            name: "test".into(),
            description: String::new(),
            states,
            input_alphabet,
            tape_alphabet,
            blank: '_',
            start: "q0".into(),
            accept: BTreeSet::from(["q_accept".to_string()]),
            reject: "__reject__".into(),
            transitions: tr_map,
        }
    }

    fn tr(next: &str, write: Symbol, mv: Move) -> Transition {
        Transition {
            next: next.into(),
            write,
            mv,
        }
    }

    #[test]
    fn rejects_input_containing_blank() {
        let program = program_with(vec![]);
        let err = Machine::new(&program, "1_1").unwrap_err();
        assert!(matches!(err, InterpreterError::InputContainsBlank('_')));
    }

    #[test]
    fn rejects_input_outside_alphabet() {
        let program = program_with(vec![]);
        let err = Machine::new(&program, "1X0").unwrap_err();
        assert!(matches!(err, InterpreterError::InputOutsideAlphabet('X')));
    }

    #[test]
    fn step_move_right_advances_head_and_writes() {
        let program = program_with(vec![(("q0".into(), '1'), tr("q1", '0', Move::Right))]);
        let mut m = Machine::new(&program, "1").unwrap();
        assert_eq!(m.step(), StepOutcome::Running);
        assert_eq!(m.state(), "q1");
        assert_eq!(m.tape().head_position(), 1);
        assert_eq!(m.tape().peek(0), '0');
        assert_eq!(m.steps(), 1);
    }

    #[test]
    fn step_move_left_goes_negative() {
        let program = program_with(vec![(("q0".into(), '1'), tr("q1", '1', Move::Left))]);
        let mut m = Machine::new(&program, "1").unwrap();
        m.step();
        assert_eq!(m.tape().head_position(), -1);
    }

    #[test]
    fn step_move_stay_keeps_position() {
        let program = program_with(vec![(("q0".into(), '1'), tr("q1", '0', Move::Stay))]);
        let mut m = Machine::new(&program, "1").unwrap();
        m.step();
        assert_eq!(m.tape().head_position(), 0);
        assert_eq!(m.tape().peek(0), '0');
    }

    #[test]
    fn undefined_transition_halts_in_reject_with_reason() {
        // No transitions at all → first step halts.
        let program = program_with(vec![]);
        let mut m = Machine::new(&program, "1").unwrap();
        match m.step() {
            StepOutcome::Halted(Halt::Reject { reason }) => match reason {
                RejectReason::UndefinedTransition { state, symbol } => {
                    assert_eq!(state, "q0");
                    assert_eq!(symbol, '1');
                }
                other => panic!("unexpected reject reason: {other:?}"),
            },
            other => panic!("expected reject halt, got {other:?}"),
        }
    }

    #[test]
    fn undefined_transition_reject_reason_displays_usefully() {
        let reason = RejectReason::UndefinedTransition {
            state: "q0".into(),
            symbol: '1',
        };
        assert_eq!(reason.to_string(), "no transition defined for (q0, '1')");
    }

    #[test]
    fn reaching_accept_state_halts_with_accept() {
        // q0/1 → q_accept; stepping once accepts.
        let program = program_with(vec![(("q0".into(), '1'), tr("q_accept", '1', Move::Stay))]);
        let mut m = Machine::new(&program, "1").unwrap();
        assert_eq!(m.step(), StepOutcome::Halted(Halt::Accept));
        // Stepping again after halt is a no-op returning the same halt.
        assert_eq!(m.step(), StepOutcome::Halted(Halt::Accept));
    }

    #[test]
    fn start_state_already_accepting_halts_immediately() {
        let mut program = program_with(vec![]);
        program.accept.insert("q0".into());
        let m = Machine::new(&program, "1").unwrap();
        assert_eq!(m.steps(), 0);
        // Step returns Accept without touching the tape.
        let mut m = m;
        assert_eq!(m.step(), StepOutcome::Halted(Halt::Accept));
        assert_eq!(m.steps(), 0);
    }

    #[test]
    fn two_state_program_runs_to_accept_with_correct_tape() {
        // Scan right over the 1s, then on blank write X and accept.
        let program = program_with(vec![
            (("q0".into(), '1'), tr("q0", '1', Move::Right)),
            (("q0".into(), '_'), tr("q_accept", 'X', Move::Stay)),
        ]);
        // 'X' isn't in the declared tape alphabet for this helper, but the
        // machine doesn't enforce Γ on writes — that's a parser-side concern.
        let mut m = Machine::new(&program, "111").unwrap();
        let mut tracer = NullTracer;
        let outcome = m.run(1_000, &mut tracer);
        assert_eq!(outcome.halt, Halt::Accept);
        assert_eq!(outcome.steps, 4); // three rights + the final accept step
        assert_eq!(outcome.tape.trimmed(), "111X");
    }

    #[test]
    fn run_respects_step_limit() {
        // A one-state loop: q0/1 → q0/1 R. Never halts on its own.
        let program = program_with(vec![(("q0".into(), '1'), tr("q0", '1', Move::Right))]);
        // Feed infinitely many "1"s effectively: start on "1" and after moving
        // right we read blank, which has no transition → would halt. Use a
        // transition on blank back to itself to guarantee non-halting.
        let program = {
            let mut p = program;
            p.transitions
                .insert(("q0".into(), '_'), tr("q0", '_', Move::Right));
            p
        };
        let mut m = Machine::new(&program, "1").unwrap();
        let mut tracer = NullTracer;
        let outcome = m.run(100, &mut tracer);
        assert_eq!(outcome.halt, Halt::StepLimit);
        assert_eq!(outcome.steps, 100);
    }

    #[test]
    fn run_on_already_halted_machine_returns_immediately() {
        let program = program_with(vec![(("q0".into(), '1'), tr("q_accept", '1', Move::Stay))]);
        let mut m = Machine::new(&program, "1").unwrap();
        assert!(matches!(m.step(), StepOutcome::Halted(Halt::Accept)));
        let mut tracer = NullTracer;
        let outcome = m.run(1_000, &mut tracer);
        assert_eq!(outcome.halt, Halt::Accept);
        assert_eq!(outcome.steps, 1);
    }

    #[test]
    fn run_invokes_tracer_once_per_step_including_halting_step() {
        struct CountingTracer(u64);
        impl Tracer for CountingTracer {
            fn on_step(&mut self, _event: &TraceEvent<'_>) {
                self.0 += 1;
            }
        }

        let program = program_with(vec![
            (("q0".into(), '1'), tr("q0", '1', Move::Right)),
            (("q0".into(), '_'), tr("q_accept", '_', Move::Stay)),
        ]);
        let mut m = Machine::new(&program, "11").unwrap();
        let mut tracer = CountingTracer(0);
        let outcome = m.run(100, &mut tracer);
        assert_eq!(outcome.halt, Halt::Accept);
        // Three running steps (two rights + the accept transition).
        assert_eq!(outcome.steps, 3);
        assert_eq!(tracer.0, 3);
    }

    #[test]
    fn run_emits_trace_event_before_undefined_transition_halt() {
        struct CaptureLast(Option<(String, Symbol, bool)>);
        impl Tracer for CaptureLast {
            fn on_step(&mut self, event: &TraceEvent<'_>) {
                self.0 = Some((event.state.clone(), event.read, event.transition.is_some()));
            }
        }

        let program = program_with(vec![]); // no transitions at all
        let mut m = Machine::new(&program, "1").unwrap();
        let mut tracer = CaptureLast(None);
        let outcome = m.run(100, &mut tracer);
        assert!(matches!(outcome.halt, Halt::Reject { .. }));
        let (state, read, had_transition) = tracer.0.expect("tracer should have fired once");
        assert_eq!(state, "q0");
        assert_eq!(read, '1');
        assert!(!had_transition);
    }
}
