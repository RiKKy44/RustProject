use crate::cell::{Cell, Neighbourhood};


pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;

    fn next_state(&self, current: &C, neighbours: &[C]) -> C;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::life::LifeCell;
    use crate::pattern::parse_pattern;

    struct TakeFromAbove;

    impl Rule<LifeCell> for TakeFromAbove {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next_state(&self, _current: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
            neighbours[0]
        }
    }

    #[test]
    fn first_neighbour_is_the_one_above() {
        let grid = parse_pattern::<LifeCell>("#..\n...\n...", EdgeMode::Dead).unwrap();
        let next = grid.step(&TakeFromAbove);
        assert_eq!(next.to_string(), "...\n#..\n...");
    }
}
