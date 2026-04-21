//! Tracing primitives.
//!
//! This module defines the [`Tracer`] trait and the [`TraceEvent`] record that
//! [`crate::machine::Machine::run`] emits once per step, along with three
//! ready-made tracers:
//!
//! * [`NullTracer`] — silent, zero-cost default.
//! * [`TextTracer`] — one human-readable line per step, suitable for
//!   `--trace` output to stderr.
//! * [`InteractiveTracer`] — same format as [`TextTracer`], but blocks on
//!   `stdin` after each line so the user can step through execution.
//!
//! Trace lines are deliberately single-line and self-contained so they diff,
//! grep, and scroll back cleanly. The format is pinned by unit tests; see
//! [`format_event`] for the canonical layout.

use std::io::{self, BufRead, Write};

use crate::program::{StateId, Symbol, Transition};

/// A per-step observation of the machine, emitted by [`crate::machine::Machine::run`]
/// **before** the transition is applied. Fields capture the full `(state, read) →
/// (next_state, write, move)` picture so a tracer can render the step without
/// reaching back into the machine.
#[derive(Debug, Clone, Copy)]
pub struct TraceEvent<'a> {
    /// Number of steps already taken (so the first emitted event has `step = 0`).
    pub step: u64,
    /// State about to be exited.
    pub state: &'a StateId,
    /// Signed head position relative to the start of the input.
    pub head: isize,
    /// Symbol currently under the head.
    pub read: Symbol,
    /// Transition that will fire, or `None` if no transition is defined for
    /// `(state, read)` — in which case the machine halts in reject after the
    /// event is delivered.
    pub transition: Option<&'a Transition>,
}

/// Observer of step-by-step execution.
pub trait Tracer {
    /// Called once per step, immediately before the transition is applied.
    fn on_step(&mut self, event: &TraceEvent<'_>);
}

/// The no-op tracer. Cheap default when callers don't care about traces.
#[derive(Debug, Default, Clone, Copy)]
pub struct NullTracer;

impl Tracer for NullTracer {
    fn on_step(&mut self, _event: &TraceEvent<'_>) {}
}

/// Render a [`TraceEvent`] as the canonical single-line trace string.
///
/// Format (pinned by tests):
///
/// ```text
/// step=42  state=q1  head=+7  read='0'  ->  state=q2 write='1' move=R
/// ```
///
/// When the event carries no transition (undefined `δ`), the right-hand side
/// becomes `HALT (no transition)` so the trace clearly shows where the
/// machine gave up.
pub fn format_event(event: &TraceEvent<'_>) -> String {
    let head = format!("{:+}", event.head);
    let lhs = format!(
        "step={}  state={}  head={}  read='{}'",
        event.step, event.state, head, event.read
    );
    match event.transition {
        Some(t) => format!(
            "{lhs}  ->  state={} write='{}' move={}",
            t.next, t.write, t.mv
        ),
        None => format!("{lhs}  ->  HALT (no transition)"),
    }
}

/// Writes one line per step to any [`Write`] sink (typically `stderr`).
///
/// The writer is flushed after each line so interleaved stdout/stderr output
/// stays legible in a terminal.
#[derive(Debug)]
pub struct TextTracer<W: Write> {
    writer: W,
}

impl<W: Write> TextTracer<W> {
    /// Build a text tracer that writes to `writer`.
    pub fn new(writer: W) -> Self {
        Self { writer }
    }

    /// Consume the tracer and return the underlying writer.
    pub fn into_inner(self) -> W {
        self.writer
    }
}

impl<W: Write> Tracer for TextTracer<W> {
    fn on_step(&mut self, event: &TraceEvent<'_>) {
        let line = format_event(event);
        // If the terminal/pipe goes away we silently drop the trace rather
        // than panicking mid-run — the machine's outcome is still returned
        // normally to the caller.
        let _ = writeln!(self.writer, "{line}");
        let _ = self.writer.flush();
    }
}

/// Interactive single-step tracer.
///
/// Prints the same line as [`TextTracer`] and then blocks reading one line
/// from an input source. User input controls the loop:
///
/// * `Enter` (empty line) — advance one step.
/// * `c` / `continue` — stop prompting; subsequent events print without blocking.
/// * `q` / `quit` — stop prompting. The tracer does *not* halt the machine by
///   itself (tracers only observe); instead the machine continues to run but
///   silently until it halts on its own. This keeps tracer semantics simple.
/// * EOF (e.g. stdin closed) — same as `c`.
///
/// Any other input re-prompts.
pub struct InteractiveTracer<R: BufRead, W: Write> {
    reader: R,
    writer: W,
    mode: InteractiveMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum InteractiveMode {
    Prompting,
    Continuing,
}

impl InteractiveTracer<io::StdinLock<'static>, io::Stderr> {
    /// Build an interactive tracer reading from a locked `stdin` and writing
    /// to `stderr`. This is the normal CLI wiring.
    pub fn stdio() -> Self {
        Self {
            reader: io::stdin().lock(),
            writer: io::stderr(),
            mode: InteractiveMode::Prompting,
        }
    }
}

impl<R: BufRead, W: Write> InteractiveTracer<R, W> {
    /// Build an interactive tracer over explicit reader/writer handles. Useful
    /// for tests that simulate user keystrokes.
    pub fn with_io(reader: R, writer: W) -> Self {
        Self {
            reader,
            writer,
            mode: InteractiveMode::Prompting,
        }
    }
}

impl<R: BufRead, W: Write> Tracer for InteractiveTracer<R, W> {
    fn on_step(&mut self, event: &TraceEvent<'_>) {
        let line = format_event(event);
        let _ = writeln!(self.writer, "{line}");
        let _ = self.writer.flush();

        while self.mode == InteractiveMode::Prompting {
            let _ = write!(self.writer, "[Enter]=step  c=continue  q=quit > ");
            let _ = self.writer.flush();

            let mut buf = String::new();
            match self.reader.read_line(&mut buf) {
                Ok(0) => {
                    // EOF — stop prompting and let the run finish silently.
                    self.mode = InteractiveMode::Continuing;
                    return;
                }
                Ok(_) => {}
                Err(_) => {
                    self.mode = InteractiveMode::Continuing;
                    return;
                }
            }

            match buf.trim() {
                "" => return,
                "c" | "continue" => {
                    self.mode = InteractiveMode::Continuing;
                    return;
                }
                "q" | "quit" => {
                    self.mode = InteractiveMode::Continuing;
                    return;
                }
                _ => {
                    let _ = writeln!(
                        self.writer,
                        "(unrecognised input; press Enter to step, c to continue, q to quit)"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Move, Transition};

    fn sample_transition() -> Transition {
        Transition {
            next: "q2".into(),
            write: '1',
            mv: Move::Right,
        }
    }

    #[test]
    fn null_tracer_is_a_noop() {
        let mut t = NullTracer;
        let state: StateId = "q0".into();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: None,
        };
        t.on_step(&ev);
    }

    #[test]
    fn format_event_matches_spec_example() {
        let state: StateId = "q1".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 42,
            state: &state,
            head: 7,
            read: '0',
            transition: Some(&tr),
        };
        assert_eq!(
            format_event(&ev),
            "step=42  state=q1  head=+7  read='0'  ->  state=q2 write='1' move=R"
        );
    }

    #[test]
    fn format_event_renders_negative_head_with_sign() {
        let state: StateId = "q0".into();
        let tr = Transition {
            next: "q0".into(),
            write: '_',
            mv: Move::Left,
        };
        let ev = TraceEvent {
            step: 3,
            state: &state,
            head: -2,
            read: '_',
            transition: Some(&tr),
        };
        assert_eq!(
            format_event(&ev),
            "step=3  state=q0  head=-2  read='_'  ->  state=q0 write='_' move=L"
        );
    }

    #[test]
    fn format_event_renders_zero_head_with_plus() {
        let state: StateId = "q0".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: Some(&tr),
        };
        assert!(format_event(&ev).contains("head=+0"));
    }

    #[test]
    fn format_event_marks_halt_when_no_transition() {
        let state: StateId = "q_stuck".into();
        let ev = TraceEvent {
            step: 5,
            state: &state,
            head: 2,
            read: 'X',
            transition: None,
        };
        assert_eq!(
            format_event(&ev),
            "step=5  state=q_stuck  head=+2  read='X'  ->  HALT (no transition)"
        );
    }

    #[test]
    fn text_tracer_writes_one_line_per_step() {
        let state: StateId = "q1".into();
        let tr = sample_transition();
        let events = [
            TraceEvent {
                step: 0,
                state: &state,
                head: 0,
                read: '0',
                transition: Some(&tr),
            },
            TraceEvent {
                step: 1,
                state: &state,
                head: 1,
                read: '1',
                transition: None,
            },
        ];

        let mut buf: Vec<u8> = Vec::new();
        let mut tracer = TextTracer::new(&mut buf);
        for ev in &events {
            tracer.on_step(ev);
        }

        let out = String::from_utf8(buf).unwrap();
        let expected = "\
step=0  state=q1  head=+0  read='0'  ->  state=q2 write='1' move=R
step=1  state=q1  head=+1  read='1'  ->  HALT (no transition)
";
        assert_eq!(out, expected);
    }

    #[test]
    fn interactive_tracer_blocks_then_advances_on_enter() {
        let state: StateId = "q0".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: Some(&tr),
        };

        // A single newline = one Enter press.
        let input: &[u8] = b"\n";
        let mut output: Vec<u8> = Vec::new();
        let mut tracer = InteractiveTracer::with_io(input, &mut output);
        tracer.on_step(&ev);

        let out = String::from_utf8(output).unwrap();
        assert!(out.contains("step=0"));
        assert!(out.contains("[Enter]=step"));
    }

    #[test]
    fn interactive_tracer_continue_stops_prompting() {
        let state: StateId = "q0".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: Some(&tr),
        };

        // "c\n" once, then the second call must not try to read any more input.
        let input: &[u8] = b"c\n";
        let mut output: Vec<u8> = Vec::new();
        let mut tracer = InteractiveTracer::with_io(input, &mut output);
        tracer.on_step(&ev);
        tracer.on_step(&ev); // would deadlock if this tried to read again

        let out = String::from_utf8(output).unwrap();
        // First call prints the prompt; the second call must not.
        let prompt_count = out.matches("[Enter]=step").count();
        assert_eq!(prompt_count, 1);
    }

    #[test]
    fn interactive_tracer_quit_stops_prompting() {
        let state: StateId = "q0".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: Some(&tr),
        };

        let input: &[u8] = b"q\n";
        let mut output: Vec<u8> = Vec::new();
        let mut tracer = InteractiveTracer::with_io(input, &mut output);
        tracer.on_step(&ev);
        tracer.on_step(&ev); // must not read again

        let out = String::from_utf8(output).unwrap();
        assert_eq!(out.matches("[Enter]=step").count(), 1);
    }

    #[test]
    fn interactive_tracer_reprompts_on_unknown_input() {
        let state: StateId = "q0".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: Some(&tr),
        };

        // Garbage, then Enter.
        let input: &[u8] = b"huh?\n\n";
        let mut output: Vec<u8> = Vec::new();
        let mut tracer = InteractiveTracer::with_io(input, &mut output);
        tracer.on_step(&ev);

        let out = String::from_utf8(output).unwrap();
        assert!(out.contains("unrecognised input"));
        assert_eq!(out.matches("[Enter]=step").count(), 2);
    }

    #[test]
    fn interactive_tracer_eof_is_treated_as_continue() {
        let state: StateId = "q0".into();
        let tr = sample_transition();
        let ev = TraceEvent {
            step: 0,
            state: &state,
            head: 0,
            read: '1',
            transition: Some(&tr),
        };

        let input: &[u8] = b"";
        let mut output: Vec<u8> = Vec::new();
        let mut tracer = InteractiveTracer::with_io(input, &mut output);
        tracer.on_step(&ev);
        tracer.on_step(&ev); // must not block/read again
                             // Only the first call prompted (got EOF and switched to continuing).
        let out = String::from_utf8(output).unwrap();
        assert_eq!(out.matches("[Enter]=step").count(), 1);
    }
}
