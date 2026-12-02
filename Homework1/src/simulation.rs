use crate::cell::Cell;
use crate::grid::Grid;
use crate::rule::Rule;

pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    pub iteration_counter: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Simulation {
            grid,
            rule,
            iteration_counter: 0,
        }
    }

    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    pub fn step(&mut self) {
        self.grid.calc_generation(&self.rule);
        self.iteration_counter += 1;
    }
}


