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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AntCell {
    pub color: Color,
    pub ant: Option<Direction>,
}

impl Cell for AntCell {
    fn to_char(&self) -> char {
        match (self.color, self.ant) {
            (Color::White, None) => '.',
            (Color::Black, None) => '#',
            (Color::White, Some(Direction::North)) => '^',
            (Color::White, Some(Direction::East)) => '>',
            (Color::White, Some(Direction::South)) => 'v',
            (Color::White, Some(Direction::West)) => '<',
            (Color::Black, Some(Direction::North)) => 'N',
            (Color::Black, Some(Direction::East)) => 'E',
            (Color::Black, Some(Direction::South)) => 'S',
            (Color::Black, Some(Direction::West)) => 'W',
        }
    }

    fn from_char(c: char) -> Result<Self, Error> {
        let (color, ant) = match c {
            '.' => (Color::White, None),
            '#' => (Color::Black, None),
            '^' => (Color::White, Some(Direction::North)),
            '>' => (Color::White, Some(Direction::East)),
            'v' => (Color::White, Some(Direction::South)),
            '<' => (Color::White, Some(Direction::West)),
            'N' => (Color::Black, Some(Direction::North)),
            'E' => (Color::Black, Some(Direction::East)),
            'S' => (Color::Black, Some(Direction::South)),
            'W' => (Color::Black, Some(Direction::West)),
            _ => return Err(Error::UnknownSymbol { symbol: c, line: 0, col: 0 }),
        };
        Ok(AntCell { color, ant })
    }
}

pub struct LangtonsAnt;

impl Rule<AntCell> for LangtonsAnt {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, current: &AntCell, neighbours: &[AntCell]) -> AntCell {
        let incoming_dirs = [
            Direction::South,
            Direction::West,
            Direction::North,
            Direction::East,
        ];

        let incoming_ant = neighbours
            .iter()
            .zip(incoming_dirs)
            .find_map(|(n, needed_dir)| {
                let dir = n.ant?;
                (dir.turn_for(n.color) == needed_dir).then_some(needed_dir)
            });

        let new_color = if current.ant.is_some() {
            current.color.flip()
        } else {
            current.color
        };

        AntCell {
            color: new_color,
            ant: incoming_ant,
        }
    }
}