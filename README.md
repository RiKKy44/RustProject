# Cellular Automata

Simple cellular automata simulator in Rust. It supports Conway's Game of Life, Brian's Brain, Langton's ant, Wireworld and any Life-like rule written as B/S.

## How to run

```
cargo run -- -a life -w 40 -H 20 --wrap
cargo run -- -a brians-brain -p pattern.txt -c
cargo run -- -a langtons-ant -s 200 -d 50
cargo run -- -a wireworld -p patterns/wireworld.txt -c
cargo run -- -r B36/S23 --wrap
```

Options:

- `-a, --automaton` - `life`, `brians-brain`, `langtons-ant` or `wireworld` (default `life`)
- `-r, --rule` - Life-like rule like `B3/S23`, `B36/S23` or `B2/S` (if given, `-a` is ignored)
- `-c, --colour` - print cells in colour
- `-p, --pattern` - pattern file, without it the grid is random
- `-w, --width`, `-H, --height` - grid size (default 30x15)
- `--wrap` - wrap edges (torus), without it cells outside the grid are dead
- `-s, --steps` - number of generations (default 50)
- `-d, --delay` - delay between frames in ms (default 100)

## Project structure

- `main.rs` - the application: arguments, main loop, printing
- `lib.rs` - declares the library modules
- `cell.rs` - `Cell` trait and `Neighbourhood` enum
- `rule.rs` - `Rule` trait
- `grid.rs` - `Grid`, `EdgeMode` and computing the next generation
- `simulation.rs` - `Simulation` (grid + rule + generation counter)
- `life.rs` - Game of Life
- `brians_brain.rs` - Brian's Brain
- `langtons_ant.rs` - Langton's ant
- `life_like.rs` - Life-like rules from a B/S string
- `wireworld.rs` - Wireworld
- `pattern.rs` - parsing patterns from text and pasting them onto a grid
- `error.rs` - `Error` enum
- `patterns/wireworld.txt` - example Wireworld pattern

## Additional functionality

- `rule_strings` - `LifeLike` rule parsed from a string like `B36/S23`. `B` is the list of neighbour counts that make a dead cell alive, `S` is the list that keeps a live cell alive. Wrong strings give an `InvalidRule` error.
- `colour` - every cell type has a `colour()` method that returns an ANSI colour code and `Grid::to_coloured_string()` prints the grid with these colours. Turned on with `-c`.
- `automaton` - Wireworld, described below.

## Wireworld

Wireworld simulates electricity flowing through wires. It has 4 states and uses the Moore neighbourhood:

- `.` empty - stays empty forever
- `#` conductor (wire) - becomes an electron head if exactly 1 or 2 neighbours are electron heads, otherwise stays a conductor
- `H` electron head - becomes an electron tail
- `t` electron tail - becomes a conductor

So an electron (`tH`) moves along the wire in the direction of the head. It can't be written as a B/S rule because it has 4 states and conductors are never created or destroyed.

`patterns/wireworld.txt` is a closed loop of wire with one electron that goes around it forever (period 18).

## Order of neighbours

The rule gets the neighbours in the same order as `Neighbourhood::offsets()` returns them:

- von Neumann: up, right, down, left
- Moore: row by row from the top left corner, without the cell itself:
  `(-1,-1), (0,-1), (1,-1), (-1,0), (1,0), (-1,1), (0,1), (1,1)`

## Things not described in the task

- Ant on a black cell uses the symbols `N`, `E`, `S`, `W`.
- Random grid: in Life 30% of cells are alive, in Brian's Brain 20% are on and 10% dying, in Langton's ant colours are random and about 1% of cells have an ant.
- If two ants want to move onto the same cell, only the first one (in the neighbour order) gets there, the other one disappears.
- If the pattern is bigger than the grid, the program prints an error.

## Favourite module

`langtons_ant.rs`, because it was the hardest one. Every cell is updated on its own, so the ant can't just move itself and the cell has to check if an ant from a neighbour is coming in. It took me a while to figure out the directions.
