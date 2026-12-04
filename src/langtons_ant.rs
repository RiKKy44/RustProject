use crate::cell::{Cell, Neighbourhood};
use crate::error::Error;
use crate::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Color {
    #[default]
    White,
    Black,
}

impl Color {
    fn flip(self) -> Self {
        match self {
            Color::White => Color::Black,
            Color::Black => Color::White,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn turn_right(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }

    fn turn_left(self) -> Self {
        match self {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        }
    }

    fn turn_for(self, color: Color) -> Self {
        match color {
            Color::White => self.turn_right(),
            Color::Black => self.turn_left(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntCell {
    Empty(Color),
    Ant(Color, Direction),
}

impl Default for AntCell {
    fn default() -> Self {
        AntCell::Empty(Color::White)
    }
}

impl Cell for AntCell {
    fn to_char(&self) -> char {
        // ant on white: ^ > v <   (up, right, down, left)
        // ant on black: N E S W   (north, east, south, west)
        match self {
            AntCell::Empty(Color::White) => '.',
            AntCell::Empty(Color::Black) => '#',
            AntCell::Ant(Color::White, Direction::North) => '^',
            AntCell::Ant(Color::White, Direction::East) => '>',
            AntCell::Ant(Color::White, Direction::South) => 'v',
            AntCell::Ant(Color::White, Direction::West) => '<',
            AntCell::Ant(Color::Black, Direction::North) => 'N',
            AntCell::Ant(Color::Black, Direction::East) => 'E',
            AntCell::Ant(Color::Black, Direction::South) => 'S',
            AntCell::Ant(Color::Black, Direction::West) => 'W',
        }
    }

    fn from_char(c: char) -> Result<Self, Error> {
        match c {
            '.' => Ok(AntCell::Empty(Color::White)),
            '#' => Ok(AntCell::Empty(Color::Black)),
            '^' => Ok(AntCell::Ant(Color::White, Direction::North)),
            '>' => Ok(AntCell::Ant(Color::White, Direction::East)),
            'v' => Ok(AntCell::Ant(Color::White, Direction::South)),
            '<' => Ok(AntCell::Ant(Color::White, Direction::West)),
            'N' => Ok(AntCell::Ant(Color::Black, Direction::North)),
            'E' => Ok(AntCell::Ant(Color::Black, Direction::East)),
            'S' => Ok(AntCell::Ant(Color::Black, Direction::South)),
            'W' => Ok(AntCell::Ant(Color::Black, Direction::West)),
            _ => Err(Error::UnknownSymbol { symbol: c, line: 0, col: 0 }),
        }
    }

    fn random() -> Self {
        let color = if rand::random_bool(0.5) {
            Color::Black
        } else {
            Color::White
        };
        if !rand::random_bool(0.01) {
            return AntCell::Empty(color);
        }
        let dir = match rand::random_range(0..4) {
            0 => Direction::North,
            1 => Direction::East,
            2 => Direction::South,
            _ => Direction::West,
        };
        AntCell::Ant(color, dir)
    }
}

pub struct LangtonsAnt;

impl Rule<AntCell> for LangtonsAnt {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, current: &AntCell, neighbours: &[AntCell]) -> AntCell {
        // neighbours come as: up, right, down, left
        // an ant coming from there has to be moving: down, left, up, right
        let incoming_dirs = [Direction::South, Direction::West, Direction::North, Direction::East,
        ];
        let mut incoming_ant = None;
        for i in 0..4 {
            if let AntCell::Ant(color, dir) = neighbours[i] {
                // the ant first turns (right on white, left on black), then moves forward
                if dir.turn_for(color) == incoming_dirs[i] {
                    incoming_ant = Some(incoming_dirs[i]);
                    break;
                }
            }
        }
        let new_color = match *current {
            AntCell::Empty(color) => color,
            AntCell::Ant(color, _) => color.flip(),
        };

        match incoming_ant {
            Some(dir) => AntCell::Ant(new_color, dir),
            None => AntCell::Empty(new_color),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::pattern::parse_pattern;

    fn step(pattern: &str, edge_mode: EdgeMode) -> String {
        let grid = parse_pattern::<AntCell>(pattern, edge_mode).unwrap();
        grid.step(&LangtonsAnt).to_string()
    }

    #[test]
    fn chars() {
        assert_eq!(AntCell::from_char('.').unwrap(), AntCell::Empty(Color::White));
        assert_eq!(AntCell::from_char('#').unwrap(), AntCell::Empty(Color::Black));
        assert_eq!(AntCell::from_char('v').unwrap(), AntCell::Ant(Color::White, Direction::South));
        assert_eq!(AntCell::Ant(Color::White, Direction::West).to_char(), '<');
    }

    #[test]
    fn unknown_char() {
        assert!(matches!(AntCell::from_char('x'), Err(Error::UnknownSymbol { .. })));
    }

    #[test]
    fn ant_on_white_turns_right() {
        assert_eq!(step("...\n.^.\n...", EdgeMode::Dead), "...\n.#>\n...");
    }

    #[test]
    fn ant_on_black_turns_left() {
        assert_eq!(step("...\n.N.\n...", EdgeMode::Dead), "...\n<..\n...");
    }

    #[test]
    fn ant_disappears_with_dead_edges() {
        assert_eq!(step("...\n..^\n...", EdgeMode::Dead), "...\n..#\n...");
    }

    #[test]
    fn ant_goes_around_with_wrapped_edges() {
        assert_eq!(step("...\n..^\n...", EdgeMode::Wrap), "...\n>.#\n...");
    }
}
