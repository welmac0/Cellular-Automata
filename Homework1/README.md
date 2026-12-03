# Cellular Automata

## Project Structure

The project is split into a library (`src/lib.rs`) and a terminal application (`src/main.rs`).

**Library**

- `cell.rs` – `Cell` trait: a single cell state, conversion to/from a character, random state.
- `neighbourhood.rs` – `Neighbourhood` enum (Moore, von Neumann) listing neighbour offsets.
- `rule.rs` – `Rule<C>` trait: computes the next state of a cell from its neighbours.
  Neighbour order: offsets are (dx, dy), y grows downwards; Moore: bottom-left, bottom,
  bottom-right, left, right, top-left, top, top-right; von Neumann: bottom, left, right, top.
- `grid.rs` – `Grid<C>` and `EdgeMode`: reading/changing cells, computing a generation,
  parsing patterns from text/files, pasting a pattern, random filling, `Display`.
- `simulation.rs` – `Simulation<C, R>`: a grid, a rule and a generation counter.
- `error.rs` – `Error` enum for all library errors (`thiserror`).
- `automata/` – the three rule sets, each with its own cell type and rule:
  `conway.rs`, `brians_brain.rs`, `langtons_ant.rs`.

**Application**

- `main.rs` – command line parsing (`clap`), choosing the rule, the main loop
  (clear the terminal, print the grid and generation number, wait) and error reporting.

## Additional Functionality

- Langton's ant on a black cell is shown as `N`/`E`/`S`/`W` (facing up/right/down/left).
- When Langton's ant is started without a pattern file, the cell colours are random and a single ant facing up is placed in the centre of the grid.
- The grid is square: `--grid-size` sets the length of its side.
- Default argument values: edge mode `wrap`, 100 steps, 500 ms delay between frames.

## Favourite Module

I really liked implementing main.rs and simulation.rs, as it was gluing all modules into one.
