use crate::cell::Cell;
use crate::grid::Grid;
use crate::rule::Rule;

pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Self {
            grid,
            rule,
            generation: 0,
        }
    }

    pub fn step(&mut self) {
        self.grid = self.grid.step(&self.rule);
        self.generation += 1;
    }

    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    pub fn grid_mut(&mut self) -> &mut Grid<C> {
        &mut self.grid
    }

    pub fn generation(&self) -> usize {
        self.generation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::life::{GameOfLife, LifeCell};
    use crate::pattern::parse_pattern;

    #[test]
    fn starts_at_generation_0() {
        let grid: Grid<LifeCell> = Grid::new(3, 3, EdgeMode::Dead);
        let sim = Simulation::new(grid, GameOfLife);
        assert_eq!(sim.generation(), 0);
    }

    #[test]
    fn step_updates_grid_and_generation() {
        let grid = parse_pattern::<LifeCell>("...\n###\n...", EdgeMode::Dead).unwrap();
        let mut sim = Simulation::new(grid, GameOfLife);
        sim.step();
        assert_eq!(sim.generation(), 1);
        assert_eq!(sim.grid().to_string(), ".#.\n.#.\n.#.");
    }

    #[test]
    fn grid_mut_changes_grid() {
        let grid: Grid<LifeCell> = Grid::new(2, 2, EdgeMode::Dead);
        let mut sim = Simulation::new(grid, GameOfLife);
        sim.grid_mut().set(0, 0, LifeCell::Alive).unwrap();
        assert_eq!(sim.grid().to_string(), "#.\n..");
    }
}
