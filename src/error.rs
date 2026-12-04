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

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}