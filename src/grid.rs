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