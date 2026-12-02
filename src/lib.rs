pub mod error;
use crate::error::Error;
pub trait Cell: Clone + PartialEq + Default {
    fn to_char(&self) -> char;
    fn from_char(c: char) -> Result<Self, Error>;
}

#[derive(Clone, PartialEq, Default)]
pub enum LifeCell {
    #[default]
    Dead,
    Alive,
}

impl Cell for LifeCell {
    fn to_char(&self) -> char {
        match self {
            LifeCell::Dead => '.',
            LifeCell::Alive => '#',
        }
    }

    fn from_char(c: char) -> Result<Self, Error> {
        match c {
            '.' => Ok(LifeCell::Dead),
            '#' => Ok(LifeCell::Alive),
            _ => Err(Error::UnknownSymbol { symbol: c, line: 0, col: 0 }),
        }
    }
}