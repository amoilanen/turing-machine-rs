//! Tracing primitives.
//!
//! This module defines the [`Tracer`] trait and the [`TraceEvent`] record that
//! [`crate::machine::Machine::run`] emits once per step. Concrete tracers
//! (text, interactive) are added in the "Tracing + interactive stepping"
//! implementation step; for now only the trait and a [`NullTracer`] no-op
//! are provided, which is enough to run a machine silently.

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
