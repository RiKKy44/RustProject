use std::fmt;

use crate::cell::Cell;
use crate::error::Error;
use crate::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeMode {
    Dead,
    Wrap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    cells: Vec<Vec<C>>,
    edge_mode: EdgeMode,
}

impl<C: Cell> Grid<C> {
    pub fn new(width: usize, height: usize, edge_mode: EdgeMode) -> Self {
        Self {
            width,
            height,
            cells: vec![vec![C::default(); width]; height],
            edge_mode,
        }
    }

    pub fn random(width: usize, height: usize, edge_mode: EdgeMode) -> Self {
        let cells = (0..height)
            .map(|_| (0..width).map(|_| C::random()).collect())
            .collect();
        Self {
            width,
            height,
            cells,
            edge_mode,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn edge_mode(&self) -> EdgeMode {
        self.edge_mode
    }

    fn check_bounds(&self, x: usize, y: usize) -> Result<(), Error> {
        if x < self.width && y < self.height {
            Ok(())
        } else {
            Err(Error::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            })
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Result<&C, Error> {
        self.check_bounds(x, y)?;
        Ok(&self.cells[y][x])
    }

    pub fn set(&mut self, x: usize, y: usize, cell: C) -> Result<(), Error> {
        self.check_bounds(x, y)?;
        self.cells[y][x] = cell;
        Ok(())
    }

    fn neighbour_cell(&self, x: usize, y: usize, dx: isize, dy: isize) -> C {
        let nx = x as isize + dx;
        let ny = y as isize + dy;
        match self.edge_mode {
            EdgeMode::Dead => {
                if nx < 0 || ny < 0 || nx >= self.width as isize || ny >= self.height as isize {
                    return C::default();
                }
                self.cells[ny as usize][nx as usize].clone()
            }
            EdgeMode::Wrap => {
                let wx = nx.rem_euclid(self.width as isize) as usize;
                let wy = ny.rem_euclid(self.height as isize) as usize;
                self.cells[wy][wx].clone()
            }
        }
    }

    pub fn step<R: Rule<C>>(&self, rule: &R) -> Grid<C> {
        let neighbourhood = rule.neighbourhood();
        let offsets = neighbourhood.offsets();
        let mut next_cells = Vec::with_capacity(self.height);
        let mut neighbours = Vec::with_capacity(offsets.len());

        for y in 0..self.height {
            let mut row = Vec::with_capacity(self.width);
            for x in 0..self.width {
                neighbours.clear();
                for &(dx, dy) in offsets {
                    neighbours.push(self.neighbour_cell(x, y, dx, dy));
                }
                row.push(rule.next_state(&self.cells[y][x], &neighbours));
            }
            next_cells.push(row);
        }

        Grid {
            width: self.width,
            height: self.height,
            cells: next_cells,
            edge_mode: self.edge_mode,
        }
    }
}

impl<C: Cell> Grid<C> {
    pub fn to_coloured_string(&self) -> String {
        let mut out = String::new();
        for (y, row) in self.cells.iter().enumerate() {
            for cell in row {
                out.push_str(cell.colour());
                out.push(cell.to_char());
            }
            out.push_str("\x1B[0m");
            if y + 1 < self.height {
                out.push('\n');
            }
        }
        out
    }
}

impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (y, row) in self.cells.iter().enumerate() {
            for cell in row {
                write!(f, "{}", cell.to_char())?;
            }
            if y + 1 < self.height {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::{GameOfLife, LifeCell};
    use crate::pattern::parse_pattern;

    const BLINKER_AT_TOP: &str = ".###.\n.....\n.....\n.....\n.....";

    #[test]
    fn new_grid_is_empty() {
        let grid: Grid<LifeCell> = Grid::new(3, 2, EdgeMode::Dead);
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
        assert_eq!(*grid.get(2, 1).unwrap(), LifeCell::Dead);
    }

    #[test]
    fn set_and_get() {
        let mut grid = Grid::new(3, 3, EdgeMode::Dead);
        grid.set(1, 2, LifeCell::Alive).unwrap();
        assert_eq!(*grid.get(1, 2).unwrap(), LifeCell::Alive);
    }

    #[test]
    fn get_out_of_bounds() {
        let grid: Grid<LifeCell> = Grid::new(3, 3, EdgeMode::Dead);
        assert!(matches!(grid.get(3, 0), Err(Error::OutOfBounds { .. })));
    }

    #[test]
    fn set_out_of_bounds() {
        let mut grid = Grid::new(3, 3, EdgeMode::Dead);
        let result = grid.set(0, 5, LifeCell::Alive);
        assert!(matches!(result, Err(Error::OutOfBounds { .. })));
    }

    #[test]
    fn display_prints_rows() {
        let grid = parse_pattern::<LifeCell>("#.\n.#", EdgeMode::Dead).unwrap();
        assert_eq!(grid.to_string(), "#.\n.#");
    }

    #[test]
    fn coloured_string_has_colours() {
        let grid = parse_pattern::<LifeCell>("#.", EdgeMode::Dead).unwrap();
        assert_eq!(grid.to_coloured_string(), "\x1B[92m#\x1B[90m.\x1B[0m");
    }

    #[test]
    fn random_grid_has_right_size() {
        let grid: Grid<LifeCell> = Grid::random(4, 6, EdgeMode::Wrap);
        assert_eq!(grid.width(), 4);
        assert_eq!(grid.height(), 6);
    }

    #[test]
    fn step_with_dead_edges() {
        let grid = parse_pattern::<LifeCell>(BLINKER_AT_TOP, EdgeMode::Dead).unwrap();
        let next = grid.step(&GameOfLife);
        assert_eq!(next.to_string(), "..#..\n..#..\n.....\n.....\n.....");
    }

    #[test]
    fn step_with_wrapped_edges() {
        let grid = parse_pattern::<LifeCell>(BLINKER_AT_TOP, EdgeMode::Wrap).unwrap();
        let next = grid.step(&GameOfLife);
        assert_eq!(next.to_string(), "..#..\n..#..\n.....\n.....\n..#..");
    }
}
