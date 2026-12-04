use std::path::PathBuf;
use std::process;
use std::thread;
use std::time::Duration;

use clap::{Parser, ValueEnum};

use cellular_automata::brians_brain::BriansBrain;
use cellular_automata::cell::Cell;
use cellular_automata::error::Error;
use cellular_automata::grid::EdgeMode;
use cellular_automata::langtons_ant::LangtonsAnt;
use cellular_automata::life::GameOfLife;
use cellular_automata::life_like::LifeLike;
use cellular_automata::pattern::initial_grid;
use cellular_automata::rule::Rule;
use cellular_automata::simulation::Simulation;
use cellular_automata::wireworld::Wireworld;

#[derive(Clone, ValueEnum)]
enum Automaton {
    Life,
    BriansBrain,
    LangtonsAnt,
    Wireworld,
}

#[derive(Parser)]
struct Cli {
    #[arg(short, long, value_enum, default_value_t = Automaton::Life)]
    automaton: Automaton,
    #[arg(short, long)]
    rule: Option<String>,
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
    colour: bool,
    #[arg(short, long)]
    pattern: Option<PathBuf>,
}

fn run<C: Cell, R: Rule<C>>(cli: &Cli, rule: R) -> Result<(), Error> {
    let edge = if cli.wrap { EdgeMode::Wrap } else { EdgeMode::Dead };
    let grid = initial_grid::<C>(cli.width, cli.height, edge, cli.pattern.as_deref())?;

    let mut sim = Simulation::new(grid, rule);
    for _ in 0..=cli.steps {
        let text = if cli.colour {
            sim.grid().to_coloured_string()
        } else {
            sim.grid().to_string()
        };
        print!("\x1B[2J\x1B[1;1H");
        println!("Generation: {}\n{}", sim.generation(), text);
        thread::sleep(Duration::from_millis(cli.delay));
        sim.step();
    }
    Ok(())
}

fn start(cli: &Cli) -> Result<(), Error> {
    if let Some(rule) = &cli.rule {
        return run(cli, LifeLike::parse(rule)?);
    }
    match cli.automaton {
        Automaton::Life => run(cli, GameOfLife),
        Automaton::BriansBrain => run(cli, BriansBrain),
        Automaton::LangtonsAnt => run(cli, LangtonsAnt),
        Automaton::Wireworld => run(cli, Wireworld),
    }
}

fn main() {
    let cli = Cli::parse();

    if let Err(e) = start(&cli) {
        eprintln!("Error: {e}");
        process::exit(1);
    }
}
