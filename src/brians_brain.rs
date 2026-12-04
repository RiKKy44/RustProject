use crate::cell::{Cell, Neighbourhood};
use crate::error::Error;
use crate::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrainCell {
    #[default]
    Off,
    On,
    Dying,
}

impl Cell for BrainCell {
    fn to_char(&self) -> char {
        match self {
            BrainCell::Off => '.',
            BrainCell::On => '#',
            BrainCell::Dying => 'o',
        }
    }

    fn from_char(c: char) -> Result<Self, Error> {
        match c {
            '.' => Ok(BrainCell::Off),
            '#' => Ok(BrainCell::On),
            'o' => Ok(BrainCell::Dying),
            _ => Err(Error::UnknownSymbol { symbol: c, line: 0, col: 0 }),
        }
    }

    fn random() -> Self {
        match rand::random_range(0..10) {
            0 | 1 => BrainCell::On,
            2 => BrainCell::Dying,
            _ => BrainCell::Off,
        }
    }
}

pub struct BriansBrain;

impl Rule<BrainCell> for BriansBrain {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &BrainCell, neighbours: &[BrainCell]) -> BrainCell {
        match current {
            BrainCell::On => BrainCell::Dying,
            BrainCell::Dying => BrainCell::Off,
            BrainCell::Off => {
                let on_count = neighbours.iter().filter(|&&c| c == BrainCell::On).count();
                if on_count == 2 { BrainCell::On } else { BrainCell::Off }
            }
        }
    }
}