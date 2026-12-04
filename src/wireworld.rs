use crate::cell::{Cell, Neighbourhood};
use crate::error::Error;
use crate::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WireCell {
    #[default]
    Empty,
    Head,
    Tail,
    Conductor,
}

impl Cell for WireCell {
    fn to_char(&self) -> char {
        match self {
            WireCell::Empty => '.',
            WireCell::Head => 'H',
            WireCell::Tail => 't',
            WireCell::Conductor => '#',
        }
    }

    fn from_char(c: char) -> Result<Self, Error> {
        match c {
            '.' => Ok(WireCell::Empty),
            'H' => Ok(WireCell::Head),
            't' => Ok(WireCell::Tail),
            '#' => Ok(WireCell::Conductor),
            _ => Err(Error::UnknownSymbol { symbol: c, line: 0, col: 0 }),
        }
    }

    fn random() -> Self {
        match rand::random_range(0..20) {
            0 => WireCell::Head,
            1 => WireCell::Tail,
            2..=9 => WireCell::Conductor,
            _ => WireCell::Empty,
        }
    }

    fn colour(&self) -> &'static str {
        match self {
            WireCell::Empty => "\x1B[90m",
            WireCell::Head => "\x1B[94m",
            WireCell::Tail => "\x1B[91m",
            WireCell::Conductor => "\x1B[93m",
        }
    }
}

pub struct Wireworld;

impl Rule<WireCell> for Wireworld {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &WireCell, neighbours: &[WireCell]) -> WireCell {
        match current {
            WireCell::Empty => WireCell::Empty,
            WireCell::Head => WireCell::Tail,
            WireCell::Tail => WireCell::Conductor,
            WireCell::Conductor => {
                let heads = neighbours.iter().filter(|&&c| c == WireCell::Head).count();
                if heads == 1 || heads == 2 {
                    WireCell::Head
                } else {
                    WireCell::Conductor
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::pattern::parse_pattern;

    use WireCell::{Conductor, Empty, Head, Tail};

    #[test]
    fn chars() {
        assert_eq!(WireCell::from_char('H').unwrap(), Head);
        assert_eq!(WireCell::from_char('t').unwrap(), Tail);
        assert_eq!(WireCell::from_char('#').unwrap(), Conductor);
        assert_eq!(Empty.to_char(), '.');
    }

    #[test]
    fn unknown_char() {
        assert!(matches!(WireCell::from_char('x'), Err(Error::UnknownSymbol { .. })));
    }

    #[test]
    fn empty_stays_empty() {
        let n = [Head; 8];
        assert_eq!(Wireworld.next_state(&Empty, &n), Empty);
    }

    #[test]
    fn head_becomes_tail() {
        let n = [Empty; 8];
        assert_eq!(Wireworld.next_state(&Head, &n), Tail);
    }

    #[test]
    fn tail_becomes_conductor() {
        let n = [Empty; 8];
        assert_eq!(Wireworld.next_state(&Tail, &n), Conductor);
    }

    #[test]
    fn conductor_with_1_head_becomes_head() {
        let n = [Head, Empty, Empty, Empty, Empty, Empty, Empty, Empty];
        assert_eq!(Wireworld.next_state(&Conductor, &n), Head);
    }

    #[test]
    fn conductor_with_3_heads_stays_conductor() {
        let n = [Head, Head, Head, Empty, Empty, Empty, Empty, Empty];
        assert_eq!(Wireworld.next_state(&Conductor, &n), Conductor);
    }

    #[test]
    fn electron_moves_along_wire() {
        let grid = parse_pattern::<WireCell>("tH##", EdgeMode::Dead).unwrap();
        let next = grid.step(&Wireworld);
        assert_eq!(next.to_string(), "#tH#");
    }
}
