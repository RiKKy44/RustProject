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