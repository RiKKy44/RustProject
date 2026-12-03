use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("unknown symbol '{symbol}' at line {line}, column {col}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        col: usize,
    },

    #[error("coordinates ({x}, {y}) out of bounds for {width}x{height} grid")]
    OutOfBounds{
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },
}