use clap::{Parser, ValueEnum};

use Homework1::automata::brians_brain::{BrainsBrainRule, BriansBrainCell};
use Homework1::automata::conway::{ConwayCell, ConwayRule};
use Homework1::automata::langtons_ant::{LangtonsAnt, LangtonsAntRule};
use Homework1::cell::Cell;
use Homework1::grid::{EdgeMode, Grid, GridError};
use Homework1::rule::Rule;
use Homework1::simulation::Simulation;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

#[derive(Debug, Clone, ValueEnum)]
enum RuleKindArg {
    Conway,
    BriansBrain,
    Langton,
}

#[derive(Debug, Clone, ValueEnum)]
enum EdgeModeArg {
    Dead,
    Wrap,
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Rule
    #[arg(short, long)]
    rule: RuleKindArg,

    /// File with pattern
    #[arg(short, long)]
    pattern_file: Option<PathBuf>, // os string

    /// Size of the grid
    #[arg(short, long)]
    grid_size: usize,

    /// Edge Mode
    #[arg(short, long, value_enum, default_value_t = EdgeModeArg::Wrap)]
    egde_mode: EdgeModeArg,

    /// number of steps
    #[arg(short, long, default_value_t = 100)]
    num_of_steps: usize,

    /// Delay between frames
    #[arg(short, long, default_value_t = 500)]
    delay: u64,
}

fn make_grid<C: Cell>(args: &Args, edge_mode: EdgeMode) -> Result<Grid<C>, GridError> {
    let size = args.grid_size;

    if let Some(path) = &args.pattern_file {
        Grid::from_file(path, edge_mode, size, size)
    } else {
        let mut grid = Grid::new(edge_mode, size, size);
        grid.fill_random();
        Ok(grid)
    }
}

fn config(args: &Args) -> Result<(), GridError> {
    let edge_mode = match args.egde_mode {
        EdgeModeArg::Dead => EdgeMode::Dead,
        EdgeModeArg::Wrap => EdgeMode::Wrap,
    };

    match args.rule {
        RuleKindArg::Conway => {
            let grid = make_grid::<ConwayCell>(args, edge_mode)?;
            run(Simulation::new(grid, ConwayRule), args);
        }
        RuleKindArg::BriansBrain => {
            let grid = make_grid::<BriansBrainCell>(args, edge_mode)?;
            run(Simulation::new(grid, BrainsBrainRule), args);
        }
        RuleKindArg::Langton => {
            let mut grid = make_grid::<LangtonsAnt>(args, edge_mode)?;
            if args.pattern_file.is_none() {
                if let Some(ant) = LangtonsAnt::set_state('^') {
                    if let Err(e) = grid.change(args.grid_size / 2, args.grid_size / 2, ant) {
                        eprintln!("{e}");
                    }
                }
            }
            run(Simulation::new(grid, LangtonsAntRule), args);
        }
    }
    Ok(())
}

fn run<C: Cell, R: Rule<C>>(mut sim: Simulation<C, R>, args: &Args) {
    for _ in 0..args.num_of_steps {
        print!("\x1B[2J\x1B[H");
        print!("{}\nGeneration: {}\n", sim.grid(), sim.iteration_counter);
        std::thread::sleep(Duration::from_millis(args.delay));
        sim.step();
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    match config(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("!!! Error: {e:?}");
            ExitCode::FAILURE
        }
    }
}
