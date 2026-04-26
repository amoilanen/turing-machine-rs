//! Error types.
//!
//! Two top-level error enums live here:
//!
//! * [`ParseError`] — raised by the `.tm` file parser. Carries `(line, col)`
//!   plus an optional source path so diagnostics can render in a familiar
//!   rustc-like style.
//! * [`InterpreterError`] — raised when constructing or feeding input to a
//!   [`crate::machine::Machine`]. Normal runtime halting conditions (reject
//!   or step limit) are **not** errors; they are returned as `Halt` values.

use std::fmt;
use std::path::PathBuf;

use thiserror::Error;

/// Parse-time errors with enough metadata to render a rustc-style diagnostic:
///
/// ```text
/// error: unknown directive 'staets'
///   --> examples/foo.tm:3:1
/// ```
#[derive(Debug)]
pub struct ParseError {
    /// Source file, if the program came from disk.
    pub file: Option<PathBuf>,
    /// 1-based line number of the offending token.
    pub line: usize,
    /// 1-based column of the offending token.
    pub col: usize,
    /// Machine-readable classification.
    pub kind: ParseErrorKind,
}

impl ParseError {
    /// Build an in-memory parse error (no source path).
    pub fn new(line: usize, col: usize, kind: ParseErrorKind) -> Self {
        Self {
            file: None,
            line,
            col,
            kind,
        }
    }

    /// Attach (or replace) the source file path. Consumes and returns `self`
    /// so callers can chain: `ParseError::new(..).with_file(path)`.
    pub fn with_file(mut self, file: impl Into<PathBuf>) -> Self {
        self.file = Some(file.into());
        self
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let file = self
            .file
            .as_deref()
            .and_then(|p| p.to_str())
            .unwrap_or("<input>");
        writeln!(f, "error: {}", self.kind)?;
        write!(f, "  --> {}:{}:{}", file, self.line, self.col)
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.kind)
    }
}

/// The machine-readable classification behind a [`ParseError`].
///
/// Each variant's `Display` is a single short phrase — the `ParseError`
/// wrapper prepends `error:` and appends the `--> file:line:col` locator.
#[derive(Debug, Error)]
pub enum ParseErrorKind {
    /// Header directive name is not one of the recognised keywords.
    #[error("unknown directive '{0}'")]
    UnknownDirective(String),

    /// A required header was not provided in the source file.
    #[error("missing required header '{0}'")]
    MissingHeader(&'static str),

    /// The same header directive appears more than once.
    #[error("duplicate header '{0}'")]
    DuplicateHeader(String),

    /// Two transitions share the same `(state, read)` left-hand side.
    #[error("duplicate transition for ({state}, '{symbol}')")]
    DuplicateTransition {
        /// Source state of both conflicting transitions.
        state: String,
        /// Symbol read by both conflicting transitions.
        symbol: char,
    },

    /// A transition references a state that was not listed under `states:`.
    #[error("undeclared state '{0}'")]
    UndeclaredState(String),

    /// A transition references a symbol that is not in `tape:`.
    #[error("undeclared symbol '{0}'")]
    UndeclaredSymbol(char),

    /// The move column was not `L`, `R`, or `S`.
    #[error("invalid move '{0}' (expected one of L, R, S)")]
    InvalidMove(String),

    /// A "symbol" token was more than one character.
    #[error("expected a single-character symbol, found '{0}'")]
    NonCharSymbol(String),

    /// A header directive was present but had no value after the colon.
    #[error("expected header value for '{0}'")]
    EmptyHeaderValue(&'static str),

    /// A transition line did not match the `state read -> state write move` shape.
    #[error("invalid transition syntax: {0}")]
    InvalidTransition(String),

    /// The declared blank symbol is not in the tape alphabet.
    #[error("blank symbol '{0}' must be a member of the tape alphabet")]
    BlankNotInTapeAlphabet(char),

    /// An input-alphabet symbol is equal to the blank symbol.
    #[error("input alphabet symbol '{0}' must not equal the blank")]
    InputContainsBlank(char),

    /// An input-alphabet symbol is not a member of the tape alphabet.
    #[error("input alphabet symbol '{0}' must be a member of the tape alphabet")]
    InputNotInTapeAlphabet(char),

    /// The file could not be read from disk.
    #[error("I/O error: {0}")]
    Io(String),
}

/// Interpreter-side errors: problems constructing a [`crate::machine::Machine`]
/// or feeding it input.
///
/// Runtime halting conditions (reject / step limit) are **not** errors; they
/// are normal outcomes returned as `Halt` values.
#[derive(Debug, Error)]
pub enum InterpreterError {
    /// `--input` contained the blank symbol, which is not a valid tape input.
    #[error("input contains the blank symbol '{0}'")]
    InputContainsBlank(char),

    /// `--input` contained a symbol not listed in `Σ`.
    #[error("input contains symbol '{0}' outside the declared input alphabet")]
    InputOutsideAlphabet(char),

    /// Propagated from the standard library I/O layer.
    #[error("I/O error: {0}")]
    IoError(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_matches_rustc_style_with_file() {
        let err = ParseError::new(3, 1, ParseErrorKind::UnknownDirective("staets".to_string()))
            .with_file("examples/foo.tm");
        let rendered = err.to_string();
        assert_eq!(
            rendered,
            "error: unknown directive 'staets'\n  --> examples/foo.tm:3:1"
        );
    }

    #[test]
    fn display_uses_input_placeholder_without_file() {
        let err = ParseError::new(1, 5, ParseErrorKind::InvalidMove("Q".to_string()));
        let rendered = err.to_string();
        assert_eq!(
            rendered,
            "error: invalid move 'Q' (expected one of L, R, S)\n  --> <input>:1:5"
        );
    }

    #[test]
    fn kind_display_is_stable_per_variant() {
        assert_eq!(
            ParseErrorKind::MissingHeader("start").to_string(),
            "missing required header 'start'"
        );
        assert_eq!(
            ParseErrorKind::DuplicateTransition {
                state: "q0".into(),
                symbol: '1'
            }
            .to_string(),
            "duplicate transition for (q0, '1')"
        );
        assert_eq!(
            ParseErrorKind::UndeclaredState("qx".into()).to_string(),
            "undeclared state 'qx'"
        );
        assert_eq!(
            ParseErrorKind::UndeclaredSymbol('#').to_string(),
            "undeclared symbol '#'"
        );
        assert_eq!(
            ParseErrorKind::NonCharSymbol("ab".into()).to_string(),
            "expected a single-character symbol, found 'ab'"
        );
    }

    #[test]
    fn interpreter_error_display() {
        assert_eq!(
            InterpreterError::InputContainsBlank('_').to_string(),
            "input contains the blank symbol '_'"
        );
        assert_eq!(
            InterpreterError::InputOutsideAlphabet('X').to_string(),
            "input contains symbol 'X' outside the declared input alphabet"
        );
    }

    #[test]
    fn parse_error_source_points_at_kind() {
        let err = ParseError::new(1, 1, ParseErrorKind::MissingHeader("blank"));
        let src = std::error::Error::source(&err);
        assert!(src.is_some());
    }
}
