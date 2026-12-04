# Cellular Automata

Simple cellular automata simulator in Rust. It supports Conway's Game of Life, Brian's Brain and Langton's ant.

## How to run

```
cargo run -- -a life -w 40 -H 20 --wrap
cargo run -- -a brians-brain -p pattern.txt
cargo run -- -a langtons-ant -s 200 -d 50
```

Options:

- `-a, --automaton` - `life`, `brians-brain` or `langtons-ant` (default `life`)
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
- `pattern.rs` - parsing patterns from text and pasting them onto a grid
- `error.rs` - `Error` enum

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
