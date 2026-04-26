//! Two-sided infinite tape.
//!
//! Conceptually the tape stretches to infinity in both directions. Concretely
//! we back it with a [`VecDeque`] plus an `origin` offset that records which
//! buffer index corresponds to *position 0* — the first cell of the original
//! input. Head positions are signed (`isize`) so that moves to the left of
//! the input are represented naturally as negative coordinates and can be
//! rendered that way in traces.
//!
//! The tape grows on demand: writing past either end extends the buffer with
//! the program's declared blank symbol, keeping `origin` consistent so the
//! visible coordinate system never shifts under the program's feet.

use std::collections::VecDeque;

use crate::program::{Move, Symbol};

/// A single-tape, two-sided infinite storage area for a Turing machine.
#[derive(Debug, Clone)]
pub struct Tape {
    cells: VecDeque<Symbol>,
    /// The buffer index that represents position `0` (the start of the
    /// original input). Reads and writes translate signed positions through
    /// this offset.
    origin: usize,
    head: isize,
    blank: Symbol,
}

impl Tape {
    /// Build a tape whose initial cells are the characters of `input`
    /// (positions `0..input.chars().count()`). The head starts at position
    /// `0`; `blank` is the symbol used for any cell not explicitly written.
    pub fn new(input: &str, blank: Symbol) -> Self {
        Self {
            cells: input.chars().collect(),
            origin: 0,
            head: 0,
            blank,
        }
    }

    /// The blank symbol in use for this tape.
    pub fn blank(&self) -> Symbol {
        self.blank
    }

    /// Current head position, signed and relative to the start of the
    /// original input.
    pub fn head_position(&self) -> isize {
        self.head
    }

    /// Read the symbol currently under the head.
    ///
    /// Out-of-buffer positions are treated as blank without extending the
    /// buffer — this keeps the common read-scan idiom O(1) in memory.
    pub fn read(&self) -> Symbol {
        self.peek(self.head)
    }

    /// Overwrite the cell under the head, extending the buffer with blanks
    /// if the head sits outside the currently allocated range.
    pub fn write(&mut self, symbol: Symbol) {
        self.ensure_position_exists(self.head);
        let idx = self.buffer_index(self.head).expect("ensured above");
        self.cells[idx] = symbol;
    }

    /// Apply a [`Move`] to the head. Does not touch the buffer; the next
    /// read/write handles any growth.
    pub fn move_head(&mut self, mv: Move) {
        match mv {
            Move::Left => self.head -= 1,
            Move::Right => self.head += 1,
            Move::Stay => {}
        }
    }

    /// Peek at an arbitrary position without moving the head. Out-of-buffer
    /// positions read as blank.
    pub fn peek(&self, position: isize) -> Symbol {
        match self.buffer_index(position) {
            Some(idx) => self.cells[idx],
            None => self.blank,
        }
    }

    /// Return the tape with leading and trailing blanks stripped, as a
    /// `String`. This is the representation most E2E tests assert against
    /// because it ignores the (irrelevant) blank padding around the answer.
    pub fn trimmed(&self) -> String {
        let raw: String = self.cells.iter().collect();
        raw.trim_matches(self.blank).to_string()
    }

    /// Render a two-line window centred on the head: the first line is the
    /// tape contents from `head - radius` to `head + radius`, the second
    /// line places a `^` directly under the head.
    ///
    /// A `radius` of `0` yields a single character and a `^` under it.
    pub fn render_window(&self, radius: usize) -> String {
        let radius = radius as isize;
        let start = self.head - radius;
        let end = self.head + radius;

        let mut tape = String::with_capacity((2 * radius + 1) as usize);
        for p in start..=end {
            tape.push(self.peek(p));
        }

        let mut marker = String::with_capacity((2 * radius + 1) as usize);
        for p in start..=end {
            marker.push(if p == self.head { '^' } else { ' ' });
        }

        format!("{tape}\n{marker}")
    }

    /// Raw cell contents (no trimming, no head marker). Mostly useful in
    /// tests and debug dumps.
    pub fn cells_string(&self) -> String {
        self.cells.iter().collect()
    }

    // --- internals -------------------------------------------------------

    fn buffer_index(&self, position: isize) -> Option<usize> {
        let signed = self.origin as isize + position;
        if signed < 0 {
            None
        } else {
            let idx = signed as usize;
            if idx < self.cells.len() {
                Some(idx)
            } else {
                None
            }
        }
    }

    fn ensure_position_exists(&mut self, position: isize) {
        let signed = self.origin as isize + position;
        if signed < 0 {
            let extend = (-signed) as usize;
            for _ in 0..extend {
                self.cells.push_front(self.blank);
            }
            self.origin += extend;
        } else {
            let idx = signed as usize;
            if idx >= self.cells.len() {
                let needed = idx + 1 - self.cells.len();
                for _ in 0..needed {
                    self.cells.push_back(self.blank);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_mirrors_input() {
        let tape = Tape::new("101", '_');
        assert_eq!(tape.head_position(), 0);
        assert_eq!(tape.read(), '1');
        assert_eq!(tape.cells_string(), "101");
    }

    #[test]
    fn read_out_of_bounds_returns_blank_without_growing() {
        let tape = Tape::new("1", '_');
        assert_eq!(tape.peek(-5), '_');
        assert_eq!(tape.peek(100), '_');
        // Buffer stayed the same length.
        assert_eq!(tape.cells_string(), "1");
    }

    #[test]
    fn moving_and_writing_extends_to_the_right() {
        let mut tape = Tape::new("1", '_');
        tape.move_head(Move::Right);
        tape.move_head(Move::Right);
        tape.write('X');
        assert_eq!(tape.head_position(), 2);
        assert_eq!(tape.peek(0), '1');
        assert_eq!(tape.peek(1), '_');
        assert_eq!(tape.peek(2), 'X');
    }

    #[test]
    fn moving_and_writing_extends_to_the_left() {
        let mut tape = Tape::new("ab", '_');
        tape.move_head(Move::Left);
        tape.move_head(Move::Left);
        tape.write('Z');
        assert_eq!(tape.head_position(), -2);
        assert_eq!(tape.peek(-2), 'Z');
        assert_eq!(tape.peek(-1), '_');
        assert_eq!(tape.peek(0), 'a');
        assert_eq!(tape.peek(1), 'b');
    }

    #[test]
    fn stay_keeps_head_in_place() {
        let mut tape = Tape::new("abc", '_');
        tape.move_head(Move::Stay);
        assert_eq!(tape.head_position(), 0);
        assert_eq!(tape.read(), 'a');
    }

    #[test]
    fn trimmed_strips_blanks_on_both_sides() {
        let mut tape = Tape::new("ab", '_');
        tape.move_head(Move::Left);
        tape.write('_'); // leading blank
        tape.move_head(Move::Right);
        tape.move_head(Move::Right);
        tape.move_head(Move::Right);
        tape.write('_'); // trailing blank
        assert_eq!(tape.trimmed(), "ab");
    }

    #[test]
    fn render_window_centres_on_head() {
        let mut tape = Tape::new("abcde", '_');
        tape.move_head(Move::Right); // head at 'b'
        tape.move_head(Move::Right); // head at 'c'
        let rendered = tape.render_window(2);
        assert_eq!(rendered, "abcde\n  ^  ");
    }

    #[test]
    fn render_window_pads_with_blanks_past_the_ends() {
        let tape = Tape::new("x", '_');
        let rendered = tape.render_window(2);
        assert_eq!(rendered, "__x__\n  ^  ");
    }

    #[test]
    fn render_window_radius_zero_is_head_only() {
        let mut tape = Tape::new("abc", '_');
        tape.move_head(Move::Right);
        assert_eq!(tape.render_window(0), "b\n^");
    }

    #[test]
    fn two_sided_growth_preserves_position_zero() {
        let mut tape = Tape::new("m", '_');
        for _ in 0..3 {
            tape.move_head(Move::Left);
        }
        tape.write('L');
        for _ in 0..6 {
            tape.move_head(Move::Right);
        }
        tape.write('R');
        assert_eq!(tape.peek(-3), 'L');
        assert_eq!(tape.peek(0), 'm');
        assert_eq!(tape.peek(3), 'R');
    }
}
