//! Hand-written parser for `.tm` program files.
//!
//! The grammar is tiny (see `docs/program-format.md` and spec §4.1) and the
//! parser is deliberately linear: one line at a time, splitting on whitespace.
//! Students should be able to read this file top-to-bottom and understand
//! exactly how a textual program becomes a [`Program`] value.
//!
//! Two entry points are exposed on [`Program`]:
//!
//! * `Program::from_str` (via [`std::str::FromStr`]) — parse an in-memory
//!   program source.
//! * [`Program::from_file`] — read a file from disk and parse it, attaching
//!   the path to every diagnostic.
//!
//! All parse errors carry a [`ParseError`] with 1-based `(line, col)` so the
//! rustc-style diagnostics in [`crate::error`] render useful locations.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::str::FromStr;

use crate::error::{ParseError, ParseErrorKind};
use crate::program::{Move, Program, StateId, Symbol, Transition};

/// The state label used when the program does not declare a `reject:` header.
///
/// Transitions that name this state are accepted even though the name is not
/// in the user-declared `states` set — the parser injects it in [`finalize`].
const IMPLICIT_REJECT: &str = "__reject__";

impl FromStr for Program {
    type Err = ParseError;

    /// Parse a program from an in-memory string.
    ///
    /// On success returns a fully validated [`Program`]: every transition
    /// refers to declared states/symbols, the blank is in Γ, and Σ ⊆ Γ \ {⊔}.
    fn from_str(src: &str) -> Result<Program, ParseError> {
        Parser::new(src).parse()
    }
}

impl Program {
    /// Parse a program from a file on disk.
    ///
    /// I/O failures (e.g. file not found) are surfaced as a [`ParseError`] with
    /// `kind = ParseErrorKind::Io(...)` so callers have a single error type to
    /// handle. Parse errors from [`Program::from_str`] are re-raised with the
    /// file path attached.
    pub fn from_file(path: &Path) -> Result<Program, ParseError> {
        let src = fs::read_to_string(path).map_err(|e| ParseError {
            file: Some(path.to_path_buf()),
            line: 1,
            col: 1,
            kind: ParseErrorKind::Io(e.to_string()),
        })?;
        Program::from_str(&src).map_err(|e| e.with_file(path))
    }
}

/// Mutable parser state accumulated while walking the source line-by-line.
struct Parser<'a> {
    src: &'a str,

    name: Option<String>,
    description: Option<String>,
    states: Option<BTreeSet<StateId>>,
    input: Option<BTreeSet<Symbol>>,
    tape: Option<BTreeSet<Symbol>>,
    blank: Option<Symbol>,
    start: Option<StateId>,
    accept: Option<BTreeSet<StateId>>,
    reject: Option<StateId>,

    transitions: BTreeMap<(StateId, Symbol), Transition>,
}

impl<'a> Parser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            src,
            name: None,
            description: None,
            states: None,
            input: None,
            tape: None,
            blank: None,
            start: None,
            accept: None,
            reject: None,
            transitions: BTreeMap::new(),
        }
    }

    fn parse(mut self) -> Result<Program, ParseError> {
        for (idx, line) in self.src.lines().enumerate() {
            let line_no = idx + 1;
            self.parse_line(line_no, line)?;
        }
        self.finalize()
    }

    fn parse_line(&mut self, line_no: usize, raw: &str) -> Result<(), ParseError> {
        let trimmed = raw.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            return Ok(());
        }

        if let Some((directive, value, col)) = split_directive(raw) {
            self.parse_directive(line_no, col, directive, value)
        } else {
            self.parse_transition(line_no, raw)
        }
    }

    fn parse_directive(
        &mut self,
        line: usize,
        col: usize,
        directive: &str,
        value: &str,
    ) -> Result<(), ParseError> {
        match directive {
            "name" => {
                let v = value.trim().to_string();
                if v.is_empty() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::EmptyHeaderValue("name"),
                    ));
                }
                if self.name.replace(v).is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("name".into()),
                    ));
                }
            }
            "description" => {
                let v = value.trim().to_string();
                if self.description.replace(v).is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("description".into()),
                    ));
                }
            }
            "states" => {
                if self.states.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("states".into()),
                    ));
                }
                let names = split_items(value);
                if names.is_empty() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::EmptyHeaderValue("states"),
                    ));
                }
                self.states = Some(names.into_iter().map(String::from).collect());
            }
            "input" => {
                if self.input.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("input".into()),
                    ));
                }
                let syms = collect_symbols(line, col, value)?;
                if syms.is_empty() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::EmptyHeaderValue("input"),
                    ));
                }
                self.input = Some(syms.into_iter().collect());
            }
            "tape" => {
                if self.tape.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("tape".into()),
                    ));
                }
                let syms = collect_symbols(line, col, value)?;
                if syms.is_empty() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::EmptyHeaderValue("tape"),
                    ));
                }
                self.tape = Some(syms.into_iter().collect());
            }
            "blank" => {
                if self.blank.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("blank".into()),
                    ));
                }
                let syms = collect_symbols(line, col, value)?;
                match syms.as_slice() {
                    [c] => self.blank = Some(*c),
                    [] => {
                        return Err(ParseError::new(
                            line,
                            col,
                            ParseErrorKind::EmptyHeaderValue("blank"),
                        ))
                    }
                    _ => {
                        return Err(ParseError::new(
                            line,
                            col,
                            ParseErrorKind::NonCharSymbol(value.trim().to_string()),
                        ))
                    }
                }
            }
            "start" => {
                if self.start.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("start".into()),
                    ));
                }
                let names = split_items(value);
                match names.as_slice() {
                    [n] => self.start = Some(String::from(*n)),
                    [] => {
                        return Err(ParseError::new(
                            line,
                            col,
                            ParseErrorKind::EmptyHeaderValue("start"),
                        ))
                    }
                    _ => {
                        return Err(ParseError::new(
                            line,
                            col,
                            ParseErrorKind::InvalidTransition(format!(
                                "expected a single state for 'start', found {}",
                                names.len()
                            )),
                        ))
                    }
                }
            }
            "accept" => {
                if self.accept.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("accept".into()),
                    ));
                }
                let names = split_items(value);
                if names.is_empty() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::EmptyHeaderValue("accept"),
                    ));
                }
                self.accept = Some(names.into_iter().map(String::from).collect());
            }
            "reject" => {
                if self.reject.is_some() {
                    return Err(ParseError::new(
                        line,
                        col,
                        ParseErrorKind::DuplicateHeader("reject".into()),
                    ));
                }
                let names = split_items(value);
                match names.as_slice() {
                    [n] => self.reject = Some(String::from(*n)),
                    [] => {
                        return Err(ParseError::new(
                            line,
                            col,
                            ParseErrorKind::EmptyHeaderValue("reject"),
                        ))
                    }
                    _ => {
                        return Err(ParseError::new(
                            line,
                            col,
                            ParseErrorKind::InvalidTransition(format!(
                                "expected a single state for 'reject', found {}",
                                names.len()
                            )),
                        ))
                    }
                }
            }
            other => {
                return Err(ParseError::new(
                    line,
                    col,
                    ParseErrorKind::UnknownDirective(other.to_string()),
                ));
            }
        }
        Ok(())
    }

    fn parse_transition(&mut self, line_no: usize, raw: &str) -> Result<(), ParseError> {
        let tokens = tokenize_with_cols(raw);
        // Expected token sequence:
        //   [state_from, sym_read, "->", state_to, sym_write, move]
        if tokens.len() != 6 {
            let col = tokens.first().map(|t| t.0).unwrap_or(1);
            return Err(ParseError::new(
                line_no,
                col,
                ParseErrorKind::InvalidTransition(format!(
                    "expected 'state symbol -> state symbol move', got {} token(s)",
                    tokens.len()
                )),
            ));
        }
        let (from_col, from_tok) = &tokens[0];
        let (read_col, read_tok) = &tokens[1];
        let (arrow_col, arrow_tok) = &tokens[2];
        let (to_col, to_tok) = &tokens[3];
        let (write_col, write_tok) = &tokens[4];
        let (move_col, move_tok) = &tokens[5];

        if arrow_tok != "->" {
            return Err(ParseError::new(
                line_no,
                *arrow_col,
                ParseErrorKind::InvalidTransition(format!("expected '->', found '{arrow_tok}'")),
            ));
        }

        let read = parse_single_symbol(line_no, *read_col, read_tok)?;
        let write = parse_single_symbol(line_no, *write_col, write_tok)?;
        let mv = parse_move(line_no, *move_col, move_tok)?;

        // Declarations must exist at the point we start consuming transitions.
        let states = self.states.as_ref().ok_or_else(|| {
            ParseError::new(line_no, *from_col, ParseErrorKind::MissingHeader("states"))
        })?;
        let tape = self.tape.as_ref().ok_or_else(|| {
            ParseError::new(line_no, *read_col, ParseErrorKind::MissingHeader("tape"))
        })?;

        let from_state: StateId = from_tok.clone();
        let to_state: StateId = to_tok.clone();

        if !states.contains(&from_state) {
            return Err(ParseError::new(
                line_no,
                *from_col,
                ParseErrorKind::UndeclaredState(from_state),
            ));
        }
        // The implicit reject state is always addressable, even when not in `states`.
        if to_state != IMPLICIT_REJECT && !states.contains(&to_state) {
            return Err(ParseError::new(
                line_no,
                *to_col,
                ParseErrorKind::UndeclaredState(to_state),
            ));
        }
        if !tape.contains(&read) {
            return Err(ParseError::new(
                line_no,
                *read_col,
                ParseErrorKind::UndeclaredSymbol(read),
            ));
        }
        if !tape.contains(&write) {
            return Err(ParseError::new(
                line_no,
                *write_col,
                ParseErrorKind::UndeclaredSymbol(write),
            ));
        }

        let key = (from_state, read);
        if self.transitions.contains_key(&key) {
            return Err(ParseError::new(
                line_no,
                *from_col,
                ParseErrorKind::DuplicateTransition {
                    state: key.0,
                    symbol: key.1,
                },
            ));
        }
        self.transitions.insert(
            key,
            Transition {
                next: to_state,
                write,
                mv,
            },
        );
        Ok(())
    }

    fn finalize(self) -> Result<Program, ParseError> {
        let states_set = self
            .states
            .ok_or_else(|| ParseError::new(1, 1, ParseErrorKind::MissingHeader("states")))?;
        let input_set = self
            .input
            .ok_or_else(|| ParseError::new(1, 1, ParseErrorKind::MissingHeader("input")))?;
        let tape_set = self
            .tape
            .ok_or_else(|| ParseError::new(1, 1, ParseErrorKind::MissingHeader("tape")))?;
        let blank = self
            .blank
            .ok_or_else(|| ParseError::new(1, 1, ParseErrorKind::MissingHeader("blank")))?;
        let start = self
            .start
            .ok_or_else(|| ParseError::new(1, 1, ParseErrorKind::MissingHeader("start")))?;
        let accept_set = self
            .accept
            .ok_or_else(|| ParseError::new(1, 1, ParseErrorKind::MissingHeader("accept")))?;

        if !tape_set.contains(&blank) {
            return Err(ParseError::new(
                1,
                1,
                ParseErrorKind::BlankNotInTapeAlphabet(blank),
            ));
        }
        for c in &input_set {
            if *c == blank {
                return Err(ParseError::new(
                    1,
                    1,
                    ParseErrorKind::InputContainsBlank(*c),
                ));
            }
            if !tape_set.contains(c) {
                return Err(ParseError::new(
                    1,
                    1,
                    ParseErrorKind::InputNotInTapeAlphabet(*c),
                ));
            }
        }

        if !states_set.contains(&start) {
            return Err(ParseError::new(
                1,
                1,
                ParseErrorKind::UndeclaredState(start),
            ));
        }
        for a in &accept_set {
            if !states_set.contains(a) {
                return Err(ParseError::new(
                    1,
                    1,
                    ParseErrorKind::UndeclaredState(a.clone()),
                ));
            }
        }

        let reject = self.reject.unwrap_or_else(|| IMPLICIT_REJECT.to_string());
        let mut states = states_set;
        if !states.contains(&reject) {
            if reject == IMPLICIT_REJECT {
                states.insert(reject.clone());
            } else {
                return Err(ParseError::new(
                    1,
                    1,
                    ParseErrorKind::UndeclaredState(reject),
                ));
            }
        }

        Ok(Program {
            name: self.name.unwrap_or_default(),
            description: self.description.unwrap_or_default(),
            states,
            input_alphabet: input_set,
            tape_alphabet: tape_set,
            blank,
            start,
            accept: accept_set,
            reject,
            transitions: self.transitions,
        })
    }
}

/// If a line looks like `directive: value`, return `(directive, value, col)`
/// where `col` is the 1-based column of the directive name. Returns `None` for
/// transition lines.
fn split_directive(line: &str) -> Option<(&str, &str, usize)> {
    let colon = line.find(':')?;
    let before = &line[..colon];
    let trimmed = before.trim_start();
    if trimmed.is_empty() || trimmed.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    let leading_bytes = before.len() - trimmed.len();
    let col = line[..leading_bytes].chars().count() + 1;
    Some((trimmed, &line[colon + 1..], col))
}

/// Split a header value on whitespace and commas, dropping empty items.
fn split_items(value: &str) -> Vec<&str> {
    value
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .collect()
}

/// Parse a whitespace-separated list of single-character symbols.
///
/// Symbol lists are split on whitespace only (not commas) so that `,` itself
/// may be declared as a tape symbol — e.g. the matrix-multiplication example
/// uses `,` to separate unary entries.
fn collect_symbols(line: usize, col: usize, value: &str) -> Result<Vec<Symbol>, ParseError> {
    let mut out = Vec::new();
    for item in value.split_whitespace() {
        out.push(parse_single_symbol(line, col, item)?);
    }
    Ok(out)
}

fn parse_single_symbol(line: usize, col: usize, tok: &str) -> Result<char, ParseError> {
    let mut chars = tok.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Ok(c),
        _ => Err(ParseError::new(
            line,
            col,
            ParseErrorKind::NonCharSymbol(tok.to_string()),
        )),
    }
}

fn parse_move(line: usize, col: usize, tok: &str) -> Result<Move, ParseError> {
    let mut chars = tok.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) => Move::from_char(c).ok_or_else(|| {
            ParseError::new(line, col, ParseErrorKind::InvalidMove(tok.to_string()))
        }),
        _ => Err(ParseError::new(
            line,
            col,
            ParseErrorKind::InvalidMove(tok.to_string()),
        )),
    }
}

/// Whitespace-tokenise a line, recording each token's 1-based starting column
/// (counted in characters).
fn tokenize_with_cols(line: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut col = 1usize;
    let mut start: Option<usize> = None;
    let mut buf = String::new();
    for c in line.chars() {
        if c.is_whitespace() {
            if let Some(s) = start.take() {
                out.push((s, std::mem::take(&mut buf)));
            }
        } else {
            if start.is_none() {
                start = Some(col);
            }
            buf.push(c);
        }
        col += 1;
    }
    if let Some(s) = start {
        out.push((s, buf));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The unary-successor program from spec §4.2. Used as the happy-path
    /// fixture in several tests below.
    const UNARY_SUCCESSOR: &str = "\
# Adds 1 to a unary number (run of 1s).
name: unary_successor
description: Move right past the 1s, write one more 1, halt.
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q0 1 R
q0 _ -> q_halt 1 S
";

    #[test]
    fn parses_unary_successor_happy_path() {
        let p = Program::from_str(UNARY_SUCCESSOR).expect("parse");
        assert_eq!(p.name, "unary_successor");
        assert_eq!(
            p.description,
            "Move right past the 1s, write one more 1, halt."
        );
        assert_eq!(p.start, "q0");
        assert_eq!(p.blank, '_');
        assert!(p.states.contains("q0"));
        assert!(p.states.contains("q_halt"));
        // Implicit reject state is synthesised.
        assert_eq!(p.reject, "__reject__");
        assert!(p.states.contains("__reject__"));

        assert!(p.input_alphabet.contains(&'1'));
        assert!(!p.input_alphabet.contains(&'_'));
        assert!(p.tape_alphabet.contains(&'_'));

        assert!(p.accept.contains("q_halt"));

        assert_eq!(p.transitions.len(), 2);
        let t = &p.transitions[&("q0".into(), '1')];
        assert_eq!(t.next, "q0");
        assert_eq!(t.write, '1');
        assert_eq!(t.mv, Move::Right);

        let t = &p.transitions[&("q0".into(), '_')];
        assert_eq!(t.next, "q_halt");
        assert_eq!(t.write, '1');
        assert_eq!(t.mv, Move::Stay);
    }

    #[test]
    fn blank_and_comment_lines_are_ignored() {
        let src = "\
# top-level comment
name: t

# another comment
states: q0
input: 1
tape: 1 _
blank: _
start: q0
accept: q0
";
        Program::from_str(src).expect("parse");
    }

    #[test]
    fn explicit_reject_state_is_honoured() {
        let src = "\
name: t
states: q0 q_halt q_bad
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt
reject: q_bad

q0 1 -> q_halt 1 S
";
        let p = Program::from_str(src).expect("parse");
        assert_eq!(p.reject, "q_bad");
        assert!(!p.states.contains("__reject__"));
    }

    // ---- error variants ----

    fn err_kind(src: &str) -> ParseErrorKind {
        Program::from_str(src).expect_err("should fail").kind
    }

    #[test]
    fn unknown_directive_reports_kind_and_position() {
        let src = "\
name: t
staets: q0 q1
";
        let err = Program::from_str(src).expect_err("should fail");
        match &err.kind {
            ParseErrorKind::UnknownDirective(name) => assert_eq!(name, "staets"),
            other => panic!("wrong kind: {other:?}"),
        }
        assert_eq!(err.line, 2);
        assert_eq!(err.col, 1);
    }

    #[test]
    fn duplicate_transition_is_rejected() {
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q0 1 R
q0 1 -> q_halt 1 S
";
        match err_kind(src) {
            ParseErrorKind::DuplicateTransition { state, symbol } => {
                assert_eq!(state, "q0");
                assert_eq!(symbol, '1');
            }
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn undeclared_state_in_transition_is_rejected() {
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q_missing 1 R
";
        match err_kind(src) {
            ParseErrorKind::UndeclaredState(s) => assert_eq!(s, "q_missing"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn undeclared_symbol_in_transition_is_rejected() {
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 X -> q_halt 1 S
";
        match err_kind(src) {
            ParseErrorKind::UndeclaredSymbol(c) => assert_eq!(c, 'X'),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn missing_required_header_is_reported() {
        // `blank:` missing — detected in `finalize`.
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
start: q0
accept: q_halt
";
        match err_kind(src) {
            ParseErrorKind::MissingHeader(name) => assert_eq!(name, "blank"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn missing_header_before_transition_is_reported() {
        // Transition appears before `states:` is declared.
        let src = "q0 1 -> q0 1 R\n";
        match err_kind(src) {
            ParseErrorKind::MissingHeader(name) => assert_eq!(name, "states"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn invalid_move_is_reported() {
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q_halt 1 X
";
        match err_kind(src) {
            ParseErrorKind::InvalidMove(s) => assert_eq!(s, "X"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn non_char_symbol_in_transition_is_reported() {
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 11 -> q_halt 1 S
";
        match err_kind(src) {
            ParseErrorKind::NonCharSymbol(s) => assert_eq!(s, "11"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn duplicate_header_is_reported() {
        let src = "\
name: a
name: b
";
        match err_kind(src) {
            ParseErrorKind::DuplicateHeader(name) => assert_eq!(name, "name"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn blank_outside_tape_alphabet_is_reported() {
        let src = "\
name: t
states: q0
input: 1
tape: 1
blank: _
start: q0
accept: q0
";
        match err_kind(src) {
            ParseErrorKind::BlankNotInTapeAlphabet(c) => assert_eq!(c, '_'),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn input_cannot_equal_blank() {
        let src = "\
name: t
states: q0
input: _
tape: 1 _
blank: _
start: q0
accept: q0
";
        match err_kind(src) {
            ParseErrorKind::InputContainsBlank(c) => assert_eq!(c, '_'),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn input_must_be_subset_of_tape() {
        let src = "\
name: t
states: q0
input: X
tape: 1 _
blank: _
start: q0
accept: q0
";
        match err_kind(src) {
            ParseErrorKind::InputNotInTapeAlphabet(c) => assert_eq!(c, 'X'),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn position_reporting_is_accurate_for_unknown_directive() {
        // The offending token sits on line 3, column 3 (two leading spaces).
        let src = "\
name: t

  bogus: foo
";
        let err = Program::from_str(src).expect_err("should fail");
        assert_eq!(err.line, 3);
        assert_eq!(err.col, 3);
        match err.kind {
            ParseErrorKind::UnknownDirective(d) => assert_eq!(d, "bogus"),
            other => panic!("wrong kind: {other:?}"),
        }
    }

    #[test]
    fn position_reporting_points_at_undeclared_state_token() {
        let src = "\
name: t
states: q0 q_halt
input: 1
tape: 1 _
blank: _
start: q0
accept: q_halt

q0 1 -> q_missing 1 R
";
        let err = Program::from_str(src).expect_err("should fail");
        assert_eq!(err.line, 9);
        // Column of `q_missing` on that line: "q0 1 -> q_missing" → col 9.
        assert_eq!(err.col, 9);
    }

    #[test]
    fn from_file_reports_io_error_with_path() {
        let missing = std::path::Path::new("/definitely/does/not/exist.tm");
        let err = Program::from_file(missing).expect_err("should fail");
        assert_eq!(err.file.as_deref(), Some(missing));
        assert!(matches!(err.kind, ParseErrorKind::Io(_)));
    }

    #[test]
    fn from_file_attaches_path_to_parse_error() {
        use std::io::Write;
        let mut tmp = std::env::temp_dir();
        tmp.push(format!("tm_parser_test_{}.tm", std::process::id()));
        {
            let mut f = std::fs::File::create(&tmp).unwrap();
            f.write_all(b"staets: q0\n").unwrap();
        }
        let err = Program::from_file(&tmp).expect_err("should fail");
        assert_eq!(err.file.as_deref(), Some(tmp.as_path()));
        assert!(matches!(err.kind, ParseErrorKind::UnknownDirective(_)));
        let _ = std::fs::remove_file(&tmp);
    }
}
