use std::str::Chars;

/// A stateful character iterator.
pub struct Cursor<'a> {
    initial_len: usize,
    chars: Chars<'a>,
}

pub const EOF_CHAR: char = '\0';

impl<'a> Cursor<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            initial_len: input.len(),
            chars: input.chars(),
        }
    }

    /// Returns the number of bytes consumed.
    pub fn pos_within_token(&self) -> u32 {
        (self.initial_len - self.chars.as_str().len()) as u32
    }

    /// Resets the number of bytes consumed by advancing the "start" of the cursor to its current position.
    pub fn reset_pos_within_token(&mut self) {
        self.initial_len = self.chars.as_str().len();
    }

    /// Peeks at the next character without consuming it.
    pub fn peek(&self) -> char {
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }

    /// Peeks at the second next character.
    pub fn peek_next(&self) -> char {
        let mut iter = self.chars.clone();
        iter.next();
        iter.next().unwrap_or(EOF_CHAR)
    }

    /// Consumes and returns the next character.
    pub fn bump(&mut self) -> Option<char> {
        self.chars.next()
    }

    /// Consumes characters while the predicate matches.
    pub fn eat_while(&mut self, mut predicate: impl FnMut(char) -> bool) {
        while predicate(self.peek()) && !self.is_eof() {
            self.bump();
        }
    }

    /// Returns true if there are no more characters.
    pub fn is_eof(&self) -> bool {
        self.chars.as_str().is_empty()
    }
}
