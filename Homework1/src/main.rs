mod automata;
mod cell;
mod grid;
mod neighbourhood;
mod rule;

use crate::cell::Cell;
use crate::grid::Grid;
use crate::rule::Rule;

struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    iteration_counter: usize,
}

fn main() {
    println!("Hello World!");
}
