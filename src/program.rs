//! Core program data model: states, symbols, moves, transitions, and the
//! [`Program`] struct that represents a parsed `.tm` file.
//!
//! The types mirror the textbook 7-tuple
//! `(Q, Σ, Γ, δ, q0, F_accept, q_reject)` so the code reads as reference
//! material for students.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

/// State label. States are identified by string names (e.g. `"q0"`,
/// `"carry"`) so programs stay human-readable.
pub type StateId = String;

/// Tape symbol. Restricting symbols to single `char`s keeps tape rendering
/// trivial and traces legible.
pub type Symbol = char;

/// Head movement after a transition.
///
/// `Stay` is included because several pedagogical examples allow it; it does
/// not change computational power.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Move {
    /// Move the head one cell to the left.
    Left,
    /// Move the head one cell to the right.
    Right,
    /// Leave the head where it is.
    Stay,
}

impl Move {
    /// Parse a move from a single character (`'L'`, `'R'`, or `'S'`).
    pub fn from_char(c: char) -> Option<Self> {
        match c {
            'L' => Some(Move::Left),
            'R' => Some(Move::Right),
            'S' => Some(Move::Stay),
            _ => None,
        }
    }

    /// The one-character display form: `'L'`, `'R'`, or `'S'`.
    pub fn as_char(self) -> char {
        match self {
            Move::Left => 'L',
            Move::Right => 'R',
            Move::Stay => 'S',
        }
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_char())
    }
}

impl FromStr for Move {
    type Err = InvalidMove;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Move::from_char(c).ok_or_else(|| InvalidMove(s.to_string())),
            _ => Err(InvalidMove(s.to_string())),
        }
    }
}

/// Returned by [`Move::from_str`] when the input is not one of `L`, `R`, `S`.
///
/// This is a small, local error type. The public parser wraps it into
/// [`crate::error::ParseError`] with position information.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidMove(pub String);

impl fmt::Display for InvalidMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid move '{}' (expected one of L, R, S)", self.0)
    }
}

impl std::error::Error for InvalidMove {}

/// A single transition: from `(state, read_symbol)` to
/// `(next_state, write_symbol, move)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    /// The state the machine enters after applying this transition.
    pub next: StateId,
    /// The symbol written into the current cell.
    pub write: Symbol,
    /// How the head moves after the write.
    pub mv: Move,
}

/// A fully parsed Turing-machine program.
///
/// This mirrors the 7-tuple definition with two small concessions to
/// practice: an `accept` *set* (to allow multiple accept states) and an
/// explicit `reject` state (synthesised by the parser if the program omits
/// it).
///
/// Collections are ordered (`BTreeSet`/`BTreeMap`) so that diagnostics and
/// debug dumps are deterministic.
#[derive(Debug, Clone)]
pub struct Program {
    /// Human-readable program name, from the `name:` header.
    pub name: String,
    /// One-line program description, from the `description:` header.
    pub description: String,
    /// `Q` — the finite set of states.
    pub states: BTreeSet<StateId>,
    /// `Σ` — input alphabet. Symbols legal in `--input`.
    pub input_alphabet: BTreeSet<Symbol>,
    /// `Γ` — tape alphabet. Superset of `Σ ∪ {blank}`.
    pub tape_alphabet: BTreeSet<Symbol>,
    /// The blank symbol; cells that have never been written read as this.
    pub blank: Symbol,
    /// `q0` — the state the machine begins in.
    pub start: StateId,
    /// `F_accept` — the set of accepting states.
    pub accept: BTreeSet<StateId>,
    /// `q_reject` — the rejecting state. Synthesised as `__reject__` when
    /// omitted from the source.
    pub reject: StateId,
    /// `δ` — the transition table, keyed by `(state, read_symbol)`.
    pub transitions: BTreeMap<(StateId, Symbol), Transition>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_display_matches_single_char() {
        assert_eq!(Move::Left.to_string(), "L");
        assert_eq!(Move::Right.to_string(), "R");
        assert_eq!(Move::Stay.to_string(), "S");
    }

    #[test]
    fn move_parse_display_roundtrip() {
        for mv in [Move::Left, Move::Right, Move::Stay] {
            let s = mv.to_string();
            let parsed: Move = s.parse().unwrap();
            assert_eq!(parsed, mv);
        }
    }

    #[test]
    fn move_from_char_accepts_upper_letters_only() {
        assert_eq!(Move::from_char('L'), Some(Move::Left));
        assert_eq!(Move::from_char('R'), Some(Move::Right));
        assert_eq!(Move::from_char('S'), Some(Move::Stay));
        assert_eq!(Move::from_char('l'), None);
        assert_eq!(Move::from_char('X'), None);
    }

    #[test]
    fn move_from_str_rejects_multi_char() {
        assert!("LL".parse::<Move>().is_err());
        assert!("".parse::<Move>().is_err());
        assert!("left".parse::<Move>().is_err());
    }

    #[test]
    fn invalid_move_display_mentions_input() {
        let err = "Q".parse::<Move>().unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("'Q'"), "message was: {msg}");
        assert!(msg.contains("L, R, S"));
    }

    #[test]
    fn transition_is_clone_and_debug() {
        let t = Transition {
            next: "q1".to_string(),
            write: '1',
            mv: Move::Right,
        };
        let cloned = t.clone();
        assert_eq!(t, cloned);
        assert!(!format!("{t:?}").is_empty());
    }
}
