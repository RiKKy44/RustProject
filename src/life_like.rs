use crate::cell::Neighbourhood;
use crate::error::Error;
use crate::life::LifeCell;
use crate::rule::Rule;

pub struct LifeLike {
    birth: [bool; 9],
    survive: [bool; 9],
}

impl LifeLike {
    /// Parses a rule like "B3/S23".
    pub fn parse(rule: &str) -> Result<Self, Error> {
        let Some((birth_part, survive_part)) = rule.split_once('/') else {
            return Err(invalid_rule(rule));
        };
        let Some(birth_digits) = birth_part.strip_prefix('B') else {
            return Err(invalid_rule(rule));
        };
        let Some(survive_digits) = survive_part.strip_prefix('S') else {
            return Err(invalid_rule(rule));
        };

        let (Some(birth), Some(survive)) = (parse_numbers(birth_digits), parse_numbers(survive_digits)) else {
            return Err(invalid_rule(rule));
        };

        Ok(LifeLike { birth, survive })
    }
}

fn invalid_rule(rule: &str) -> Error {
    Error::InvalidRule { rule: rule.to_string() }
}

/// Turns "36" into a table where only positions 3 and 6 are true.
/// Returns None for anything that is not a digit from 0 to 8.
fn parse_numbers(text: &str) -> Option<[bool; 9]> {
    let mut table = [false; 9];

    for character in text.chars() {
        let digit = character.to_digit(10)? as usize;
        if digit > 8 {
            return None;
        }
        table[digit] = true;
    }

    Some(table)
}

impl Rule<LifeCell> for LifeLike {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, current: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        let mut alive_neighbours = 0;
        for neighbour in neighbours {
            if *neighbour == LifeCell::Alive {
                alive_neighbours += 1;
            }
        }

        let will_be_alive = match current {
            LifeCell::Dead => self.birth[alive_neighbours],
            LifeCell::Alive => self.survive[alive_neighbours],
        };

        if will_be_alive {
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
