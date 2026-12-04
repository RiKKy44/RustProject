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

    fn colour(&self) -> &'static str {
        match self {
            BrainCell::Off => "\x1B[90m",
            BrainCell::On => "\x1B[97m",
            BrainCell::Dying => "\x1B[94m",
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

#[cfg(test)]
mod tests {
    use super::*;

    use BrainCell::{Dying, Off, On};

    #[test]
    fn chars() {
        assert_eq!(BrainCell::from_char('.').unwrap(), Off);
        assert_eq!(BrainCell::from_char('#').unwrap(), On);
        assert_eq!(BrainCell::from_char('o').unwrap(), Dying);
        assert_eq!(Dying.to_char(), 'o');
    }

    #[test]
    fn unknown_char() {
        assert!(matches!(BrainCell::from_char('x'), Err(Error::UnknownSymbol { .. })));
    }

    #[test]
    fn on_becomes_dying() {
        let n = [Off; 8];
        assert_eq!(BriansBrain.next_state(&On, &n), Dying);
    }

    #[test]
    fn dying_becomes_off() {
        let n = [On, On, Off, Off, Off, Off, Off, Off];
        assert_eq!(BriansBrain.next_state(&Dying, &n), Off);
    }

    #[test]
    fn off_with_2_on_neighbours_turns_on() {
        let n = [On, On, Off, Off, Off, Off, Off, Off];
        assert_eq!(BriansBrain.next_state(&Off, &n), On);
    }

    #[test]
    fn off_with_3_on_neighbours_stays_off() {
        let n = [On, On, On, Off, Off, Off, Off, Off];
        assert_eq!(BriansBrain.next_state(&Off, &n), Off);
    }

    #[test]
    fn dying_neighbours_do_not_count() {
        let n = [On, Dying, Off, Off, Off, Off, Off, Off];
        assert_eq!(BriansBrain.next_state(&Off, &n), Off);
    }
}
