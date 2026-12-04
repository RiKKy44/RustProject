use crate::cell::Neighbourhood;
use crate::error::Error;
use crate::life::LifeCell;
use crate::rule::Rule;

pub struct LifeLike {
    birth: [bool; 9],
    survive: [bool; 9],
}

impl LifeLike {
    pub fn parse(rule: &str) -> Result<Self, Error> {
        let invalid = || Error::InvalidRule { rule: rule.to_string() };

        let (b, s) = rule.split_once('/').ok_or_else(invalid)?;
        let b = b.strip_prefix('B').ok_or_else(invalid)?;
        let s = s.strip_prefix('S').ok_or_else(invalid)?;

        Ok(LifeLike {
            birth: parse_numbers(b).ok_or_else(invalid)?,
            survive: parse_numbers(s).ok_or_else(invalid)?,
        })
    }
}

fn parse_numbers(text: &str) -> Option<[bool; 9]> {
    let mut numbers = [false; 9];
    for c in text.chars() {
        let n = c.to_digit(10)? as usize;
        if n > 8 {
            return None;
        }
        numbers[n] = true;
    }
    Some(numbers)
}

impl Rule<LifeCell> for LifeLike {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        let alive = neighbours.iter().filter(|&&c| c == LifeCell::Alive).count();
        let becomes_alive = match current {
            LifeCell::Dead => self.birth[alive],
            LifeCell::Alive => self.survive[alive],
        };
        if becomes_alive {
            LifeCell::Alive
        } else {
            LifeCell::Dead
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::life::GameOfLife;
    use crate::pattern::parse_pattern;

    use LifeCell::{Alive, Dead};

    #[test]
    fn b3_s23_works_like_game_of_life() {
        let grid = parse_pattern::<LifeCell>(".....\n..#..\n..#..\n..#..\n.....", EdgeMode::Dead).unwrap();
        let rule = LifeLike::parse("B3/S23").unwrap();
        assert_eq!(grid.step(&rule), grid.step(&GameOfLife));
    }

    #[test]
    fn highlife_birth_with_6_neighbours() {
        let rule = LifeLike::parse("B36/S23").unwrap();
        let n = [Alive, Alive, Alive, Alive, Alive, Alive, Dead, Dead];
        assert_eq!(rule.next_state(&Dead, &n), Alive);
    }

    #[test]
    fn seeds_alive_cell_always_dies() {
        let rule = LifeLike::parse("B2/S").unwrap();
        let n = [Alive, Alive, Dead, Dead, Dead, Dead, Dead, Dead];
        assert_eq!(rule.next_state(&Alive, &n), Dead);
        assert_eq!(rule.next_state(&Dead, &n), Alive);
    }

    #[test]
    fn invalid_rules() {
        for rule in ["B3S23", "X3/S23", "B3/X23", "B9/S23", "B3/S2a", ""] {
            assert!(matches!(LifeLike::parse(rule), Err(Error::InvalidRule { .. })));
        }
    }
}
