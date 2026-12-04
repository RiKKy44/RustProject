use std::fs;
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use clap::{Parser, ValueEnum};

use cellular_automata::brians_brain::BriansBrain;
use cellular_automata::cell::Cell;
use cellular_automata::error::Error;
use cellular_automata::grid::{EdgeMode, Grid};
use cellular_automata::langtons_ant::LangtonsAnt;
use cellular_automata::life::GameOfLife;
use cellular_automata::pattern::paste_pattern;
use cellular_automata::rule::Rule;
use cellular_automata::simulation::Simulation;

#[derive(Clone, ValueEnum)]
enum Automaton {
    Life,
    BriansBrain,
    LangtonsAnt,
}

#[derive(Parser)]
struct Cli {
    #[arg(short, long, value_enum, default_value_t = Automaton::Life)]
    automaton: Automaton,
    #[arg(short, long, default_value_t = 30)]
    width: usize,
    #[arg(short = 'H', long, default_value_t = 15)]
    height: usize,
    #[arg(short, long, default_value_t = 50)]
    steps: usize,
    #[arg(short, long, default_value_t = 100)]
    delay: u64,
    #[arg(long)]
    wrap: bool,
    #[arg(short, long)]
    pattern: Option<PathBuf>,
}

fn run<C: Cell, R: Rule<C>>(cli: &Cli, rule: R, default_pattern: &str) -> Result<(), Error> {
    let edge = if cli.wrap { EdgeMode::Wrap } else { EdgeMode::Dead };
    let mut grid = Grid::<C>::new(cli.width, cli.height, edge);

    let text = match &cli.pattern {
        Some(path) => fs::read_to_string(path)?,
        None => default_pattern.to_string(),
    };
    paste_pattern(&mut grid, &text, 1, 1)?;

    let mut sim = Simulation::new(grid, rule);
    for _ in 0..=cli.steps {
        print!("\x1B[2J\x1B[1;1H");
        println!("Generation: {}\n{}", sim.generation(), sim.grid());
        thread::sleep(Duration::from_millis(cli.delay));
        sim.step();
    }
    Ok(())
}

fn main() -> Result<(), Error> {
    let cli = Cli::parse();

    match cli.automaton {
        Automaton::Life => run(&cli, GameOfLife, ".#.\n..#\n###"),
        Automaton::BriansBrain => run(&cli, BriansBrain, ".##.\n#..#\n.##."),
        Automaton::LangtonsAnt => run(&cli, LangtonsAnt, "^"),
    }
}