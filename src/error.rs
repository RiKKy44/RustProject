use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("coordinates ({x}, {y}) out of bounds for grid {width}x{height}")]
    OutOfBounds {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },

    #[error("unknown symbol '{symbol}' at line {line}, column {col}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        col: usize,
    },

    #[error("pattern cannot be empty")]
    EmptyPattern,

    #[error("inconsistent row length at line {line}: expected {expected}, got {actual}")]
    InconsistentRowLength {
        line: usize,
        expected: usize,
        actual: usize,
    },

    #[error("pattern ({pat_w}x{pat_h}) does not fit at ({offset_x}, {offset_y}) in grid ({grid_w}x{grid_h})")]
    PatternDoesNotFit {
        pat_w: usize,
        pat_h: usize,
        offset_x: usize,
        offset_y: usize,
        grid_w: usize,
        grid_h: usize,
    },

    #[error("invalid rule '{rule}', expected something like B3/S23")]
    InvalidRule { rule: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_pattern_message() {
        assert_eq!(Error::EmptyPattern.to_string(), "pattern cannot be empty");
    }

    #[test]
    fn unknown_symbol_message() {
        let err = Error::UnknownSymbol { symbol: 'x', line: 2, col: 3 };
        assert_eq!(err.to_string(), "unknown symbol 'x' at line 2, column 3");
    }
}
