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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::life::LifeCell;

    #[test]
    fn parse_simple_pattern() {
        let grid = parse_pattern::<LifeCell>(".#\n#.", EdgeMode::Dead).unwrap();
        assert_eq!(grid.width(), 2);
        assert_eq!(grid.height(), 2);
        assert_eq!(*grid.get(1, 0).unwrap(), LifeCell::Alive);
    }

    #[test]
    fn unknown_symbol_has_line_and_column() {
        let result = parse_pattern::<LifeCell>(".#\n#x", EdgeMode::Dead);
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol { symbol: 'x', line: 2, col: 2 })
        ));
    }

    #[test]
    fn rows_of_different_length() {
        let result = parse_pattern::<LifeCell>("##\n#", EdgeMode::Dead);
        assert!(matches!(
            result,
            Err(Error::InconsistentRowLength { line: 2, expected: 2, actual: 1 })
        ));
    }

    #[test]
    fn empty_pattern() {
        let result = parse_pattern::<LifeCell>("", EdgeMode::Dead);
        assert!(matches!(result, Err(Error::EmptyPattern)));
    }

    #[test]
    fn paste_at_position() {
        let mut grid = Grid::new(4, 4, EdgeMode::Dead);
        let pattern = parse_pattern::<LifeCell>("##", EdgeMode::Dead).unwrap();
        paste_grid(&mut grid, &pattern, 2, 3).unwrap();
        assert_eq!(grid.to_string(), "....\n....\n....\n..##");
    }

    #[test]
    fn pattern_does_not_fit() {
        let mut grid = Grid::new(2, 2, EdgeMode::Dead);
        let pattern = parse_pattern::<LifeCell>("###", EdgeMode::Dead).unwrap();
        let result = paste_grid(&mut grid, &pattern, 0, 0);
        assert!(matches!(result, Err(Error::PatternDoesNotFit { .. })));
    }

    #[test]
    fn paste_in_the_centre() {
        let mut grid = Grid::new(5, 3, EdgeMode::Dead);
        paste_centered::<LifeCell>(&mut grid, "#").unwrap();
        assert_eq!(grid.to_string(), ".....\n..#..\n.....");
    }

    #[test]
    fn missing_file_gives_io_error() {
        let path = Path::new("this_file_does_not_exist.txt");
        let result = initial_grid::<LifeCell>(5, 5, EdgeMode::Dead, Some(path));
        assert!(matches!(result, Err(Error::Io(_))));
    }

    #[test]
    fn no_file_gives_random_grid() {
        let grid = initial_grid::<LifeCell>(7, 3, EdgeMode::Dead, None).unwrap();
        assert_eq!(grid.width(), 7);
        assert_eq!(grid.height(), 3);
    }
}
