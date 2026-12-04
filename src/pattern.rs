use std::fs;
use std::path::Path;

use crate::cell::Cell;
use crate::error::Error;
use crate::grid::{EdgeMode, Grid};

pub fn initial_grid<C: Cell>(
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    path: Option<&Path>,
) -> Result<Grid<C>, Error> {
    match path {
        Some(path) => {
            let text = fs::read_to_string(path)?;
            let mut grid = Grid::new(width, height, edge_mode);
            paste_centered(&mut grid, &text)?;
            Ok(grid)
        }
        None => Ok(Grid::random(width, height, edge_mode)),
    }
}

pub fn paste_centered<C: Cell>(target: &mut Grid<C>, input: &str) -> Result<(), Error> {
    let pattern = parse_pattern::<C>(input, target.edge_mode())?;
    let offset_x = target.width().saturating_sub(pattern.width()) / 2;
    let offset_y = target.height().saturating_sub(pattern.height()) / 2;
    paste_grid(target, &pattern, offset_x, offset_y)
}

pub fn parse_pattern<C: Cell>(input: &str, edge_mode: EdgeMode) -> Result<Grid<C>, Error> {
    let lines: Vec<&str> = input.lines().collect();
    if lines.is_empty() {
        return Err(Error::EmptyPattern);
    }

    let width = lines[0].chars().count();
    if width == 0 {
        return Err(Error::EmptyPattern);
    }

    let mut grid = Grid::new(width, lines.len(), edge_mode);
    for (row, line) in lines.iter().enumerate() {
        let row_len = line.chars().count();
        if row_len != width {
            return Err(Error::InconsistentRowLength {
                line: row + 1,
                expected: width,
                actual: row_len,
            });
        }
        for (col, ch) in line.chars().enumerate() {
            let cell = parse_cell::<C>(ch, row + 1, col + 1)?;
            grid.set(col, row, cell)?;
        }
    }
    Ok(grid)
}

fn parse_cell<C: Cell>(ch: char, line: usize, col: usize) -> Result<C, Error> {
    match C::from_char(ch) {
        Ok(cell) => Ok(cell),
        Err(Error::UnknownSymbol { symbol, .. }) => {
            Err(Error::UnknownSymbol { symbol, line, col })
        }
        Err(other) => Err(other),
    }
}

pub fn paste_grid<C: Cell>(
    target: &mut Grid<C>,
    pattern: &Grid<C>,
    offset_x: usize,
    offset_y: usize,
) -> Result<(), Error> {
    let fits_x = offset_x.checked_add(pattern.width()).is_some_and(|end| end <= target.width());
    let fits_y = offset_y.checked_add(pattern.height()).is_some_and(|end| end <= target.height());

    if !fits_x || !fits_y {
        return Err(Error::PatternDoesNotFit {
            pat_w: pattern.width(),
            pat_h: pattern.height(),
            offset_x,
            offset_y,
            grid_w: target.width(),
            grid_h: target.height(),
        });
    }

    for y in 0..pattern.height() {
        for x in 0..pattern.width() {
            let cell = pattern.get(x, y)?;
            target.set(offset_x + x, offset_y + y, cell.clone())?;
        }
    }
    Ok(())
}