// Note: this was copied on 2026-09-06 from the lsp-types crate (released under the MIT license)
// because it takes a few seconds to compile, and it is a nonsense to use a crate just to use two simple types.
//
// https://docs.rs/lsp-types/latest/src/lsp_types/lib.rs.html#235-271

use serde::{Deserialize, Serialize};

/// Position in a text document expressed as zero-based line and character offset.
/// A position is between two characters like an 'insert' cursor in a editor.
#[derive(Debug, Eq, PartialEq, Clone, Copy, Deserialize, Serialize)]
pub struct Position {
    /// Line position in a document (zero-based).
    pub line: u32,
    /// Character offset on a line in a document (zero-based). The meaning of this
    /// offset is determined by the negotiated `PositionEncodingKind`.
    ///
    /// If the character value is greater than the line length it defaults back
    /// to the line length.
    pub character: u32,
}
impl Position {
    pub fn new(line: u32, character: u32) -> Position {
        Position { line, character }
    }
}
/// A range in a text document expressed as (zero-based) start and end positions.
/// A range is comparable to a selection in an editor. Therefore the end position is exclusive.
#[derive(Debug, Eq, PartialEq, Clone, Copy, Deserialize, Serialize)]
pub struct Range {
    /// The range's start position.
    pub start: Position,
    /// The range's end position.
    pub end: Position,
}

impl Range {
    pub fn new(start: Position, end: Position) -> Range {
        Range { start, end }
    }
    pub fn exclude_prefix(&self, key: &str) -> Self {
        Self {
            start: Position {
                line: self.start.line,
                // Skip the key in the error range
                character: self.start.character + key.len() as u32 + 1,
            },
            end: self.end,
        }
    }
    pub fn empty_range_after_prefix(&self, key: &str) -> Self {
        let pos = Position {
            line: self.start.line,
            // Skip the key in the error range
            character: self.start.character + key.len() as u32,
        };
        Self {
            start: pos,
            end: pos,
        }
    }
}
