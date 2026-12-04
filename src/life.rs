use crate::cell::{Cell, Neighbourhood};
use crate::error::Error;
use crate::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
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

    fn random() -> Self {
        if rand::random_bool(0.3) {
            LifeCell::Alive
        } else {
            LifeCell::Dead
        }
    }

    fn colour(&self) -> &'static str {
        match self {
            LifeCell::Dead => "\x1B[90m",
            LifeCell::Alive => "\x1B[92m",
        }
    }
}

pub struct GameOfLife;

impl Rule<LifeCell> for GameOfLife {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        let alive = neighbours.iter().filter(|&&c| c == LifeCell::Alive).count();
        match (current, alive) {
            (LifeCell::Alive, 2 | 3) | (LifeCell::Dead, 3) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::pattern::parse_pattern;

    use LifeCell::{Alive, Dead};

    #[test]
    fn chars() {
        assert_eq!(LifeCell::from_char('#').unwrap(), Alive);
        assert_eq!(LifeCell::from_char('.').unwrap(), Dead);
        assert_eq!(Alive.to_char(), '#');
        assert_eq!(Dead.to_char(), '.');
    }

    #[test]
    fn unknown_char() {
        assert!(matches!(LifeCell::from_char('x'), Err(Error::UnknownSymbol { .. })));
    }

    #[test]
    fn dead_cell_with_3_neighbours_is_born() {
        let n = [Alive, Alive, Alive, Dead, Dead, Dead, Dead, Dead];
        assert_eq!(GameOfLife.next_state(&Dead, &n), Alive);
    }

    #[test]
    fn alive_cell_with_2_neighbours_survives() {
        let n = [Alive, Alive, Dead, Dead, Dead, Dead, Dead, Dead];
        assert_eq!(GameOfLife.next_state(&Alive, &n), Alive);
    }

    #[test]
    fn alive_cell_with_1_neighbour_dies() {
        let n = [Alive, Dead, Dead, Dead, Dead, Dead, Dead, Dead];
        assert_eq!(GameOfLife.next_state(&Alive, &n), Dead);
    }

    #[test]
    fn alive_cell_with_4_neighbours_dies() {
        let n = [Alive, Alive, Alive, Alive, Dead, Dead, Dead, Dead];
        assert_eq!(GameOfLife.next_state(&Alive, &n), Dead);
    }

    #[test]
    fn block_does_not_change() {
        let grid = parse_pattern::<LifeCell>("....\n.##.\n.##.\n....", EdgeMode::Dead).unwrap();
        let next = grid.step(&GameOfLife);
        assert_eq!(next, grid);
    }

    #[test]
    fn blinker_oscillates() {
        let grid = parse_pattern::<LifeCell>(".....\n..#..\n..#..\n..#..\n.....", EdgeMode::Dead).unwrap();
        let next = grid.step(&GameOfLife);
        assert_eq!(next.to_string(), ".....\n.....\n.###.\n.....\n.....");
        assert_eq!(next.step(&GameOfLife), grid);
    }
}
