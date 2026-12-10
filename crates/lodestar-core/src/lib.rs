//! Core text primitives for Lodestar.
//!
//! `lodestar-core` owns the document model every other crate builds on: a text
//! buffer plus the mapping between byte offsets and human-facing positions
//! (line + UTF-16 code unit column). That mapping is the unit of exchange for
//! the wire protocol, the LSP / DAP clients and the editor UI alike, so it is
//! defined once, here, rather than re-derived per consumer.

/// A position inside a document: zero-based line, zero-based UTF-16 column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Position {
    /// Zero-based line index.
    pub line: u32,
    /// Zero-based column, counted in UTF-16 code units.
    pub column: u32,
}

impl Position {
    /// Creates a position from a line and a UTF-16 column.
    pub const fn new(line: u32, column: u32) -> Self {
        Self { line, column }
    }
}

/// A text document with a precomputed line index.
#[derive(Debug, Clone)]
pub struct Document {
    text: String,
    line_starts: Vec<usize>,
}

impl Default for Document {
    fn default() -> Self {
        Self::new(String::new())
    }
}

impl Document {
    /// Creates a document from text, computing the line index.
    pub fn new(text: String) -> Self {
        let line_starts = compute_line_starts(&text);
        Self { text, line_starts }
    }

    /// Returns the whole text.
    pub fn text(&self) -> &str {
        self.text.as_str()
    }

    /// Returns the number of lines. A document always has at least one line.
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// Returns the text of a line, without its trailing newline.
    pub fn line_text(&self, line: u32) -> Option<&str> {
        let index = line as usize;
        let start = *self.line_starts.get(index)?;
        let end = self
            .line_starts
            .get(index + 1)
            .copied()
            .unwrap_or(self.text.len());
        Some(self.text[start..end].trim_end_matches(['\n', '\r']))
    }

    /// Converts a byte offset into a position.
    ///
    /// Returns `None` for offsets past the end of the text and for offsets
    /// that fall inside a multi-byte character.
    pub fn position_at(&self, byte_offset: usize) -> Option<Position> {
        if byte_offset > self.text.len() || !self.text.is_char_boundary(byte_offset) {
            return None;
        }
        let line = self
            .line_starts
            .partition_point(|start| *start <= byte_offset)
            - 1;
        let start = self.line_starts[line];
        let column = utf16_len(&self.text[start..byte_offset]);
        Some(Position::new(line as u32, column as u32))
    }

    /// Converts a position into a byte offset.
    ///
    /// Columns beyond the end of the line clamp to the end of that line.
    pub fn offset_at(&self, position: Position) -> Option<usize> {
        let index = position.line as usize;
        let start = *self.line_starts.get(index)?;
        let end = self
            .line_starts
            .get(index + 1)
            .copied()
            .unwrap_or(self.text.len());
        let mut utf16 = 0usize;
        for (byte_index, ch) in self.text[start..end].char_indices() {
            if utf16 >= position.column as usize || ch == '\n' {
                return Some(start + byte_index);
            }
            utf16 += ch.len_utf16();
        }
        Some(end)
    }
}

/// Computes the byte offset at which every line starts.
fn compute_line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    starts
}

/// Counts the UTF-16 code units needed to represent a string.
fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

#[cfg(test)]
mod tests {
    use super::{Document, Position};

    #[test]
    fn counts_lines_and_returns_line_text() {
        let document = Document::new("a\nb\nc".to_owned());
        assert_eq!(document.line_count(), 3);
        assert_eq!(document.line_text(0), Some("a"));
        assert_eq!(document.line_text(1), Some("b"));
        assert_eq!(document.line_text(3), None);
    }

    #[test]
    fn maps_offsets_to_positions() {
        let document = Document::new("hello\nworld".to_owned());
        assert_eq!(document.position_at(0), Some(Position::new(0, 0)));
        assert_eq!(document.position_at(6), Some(Position::new(1, 0)));
        assert_eq!(document.position_at(99), None);
    }

    #[test]
    fn counts_columns_in_utf16_code_units() {
        // A scalar value outside the BMP is two UTF-16 code units wide.
        let document = Document::new("a\u{1f600}b".to_owned());
        assert_eq!(document.position_at(1), Some(Position::new(0, 1)));
        assert_eq!(document.position_at(5), Some(Position::new(0, 3)));
    }

    #[test]
    fn maps_positions_back_to_offsets() {
        let document = Document::new("hello\nworld".to_owned());
        assert_eq!(document.offset_at(Position::new(0, 0)), Some(0));
        assert_eq!(document.offset_at(Position::new(1, 3)), Some(9));
        assert_eq!(document.offset_at(Position::new(9, 0)), None);
    }

    #[test]
    fn empty_document_has_one_line() {
        let document = Document::default();
        assert_eq!(document.line_count(), 1);
        assert_eq!(document.line_text(0), Some(""));
        assert_eq!(document.position_at(0), Some(Position::new(0, 0)));
    }
}
