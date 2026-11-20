use core::fmt;

// 1a
trait Cell: Clone + PartialEq + Default {
    fn set_state(c: char) -> Self;
    fn get_state(&self) -> char;
}

// 1b
#[derive(Debug, Clone)]
enum Neighbourhood {
    Moore,      // Moore nieghbourhood
    VonNeumann, // Von Neumann neighbourhood
}

impl Neighbourhood {
    fn neighbours(&self) -> Vec<(isize, isize)> {
        match self {
            // neighbours_state: from left to right, from top to bottom:
            // (-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)
            Neighbourhood::Moore => vec![
                (-1, 1),
                (0, 1),
                (1, 1),
                (-1, 0),
                (1, 0),
                (-1, -1),
                (0, -1),
                (1, -1),
            ],
            Neighbourhood::VonNeumann => vec![(0, 1), (-1, 0), (1, 0), (0, -1)],
        }
    }
}

trait Rule<C: Cell> {
    // neighbours_state: from left to right, from top to bottom:
    // (-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)
    fn next_state(&self, c: &C, neighbours_state: Vec<C>) -> C;
    fn neighbourhood_method(&self) -> Neighbourhood;
}

// Grid
struct Grid<C: Cell> {
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    content: Vec<Vec<C>>,
}

enum EdgeMode {
    Dead,
    Wrap,
}

impl<C: Cell> Grid<C> {
    fn new(edge_mode: EdgeMode, width: usize, height: usize) -> Grid<C> {
        Grid {
            width,
            height,
            edge_mode,
            content: Self::_create_content(width, height),
        }
    }

    fn _create_content(w: usize, h: usize) -> Vec<Vec<C>> {
        let mut ret_vec: Vec<Vec<C>> = Vec::new();
        for _ in 0..h {
            let mut i_vec: Vec<C> = Vec::new();

            for _ in 0..w {
                i_vec.push(C::default());
            }

            ret_vec.push(i_vec);
        }

        ret_vec
    }

    fn _boundaries_handling(&self, x: usize, y: usize) -> Result<(), String> {
        if x >= self.width || y >= self.height {
            return Err("!!! x or y over boundaries !!!".to_string());
        }

        Ok(())
    }

    // (0, 0) is top left
    fn read(&self, x: usize, y: usize) -> Result<&C, String> {
        self._boundaries_handling(x, y)?;

        Ok(&self.content[y][x])
    }

    fn change(&mut self, x: usize, y: usize, new: C) -> Result<(), String> {
        self._boundaries_handling(x, y)?;

        self.content[y][x] = new;

        Ok(())
    }

    fn calc_generation<R: Rule<C>>(&mut self, rule: &R) {
        let offsets = rule.neighbourhood_method().neighbours();
        let mut new_content = self.content.clone();

        for y in 0..self.height {
            for x in 0..self.width {
                let mut neighbours: Vec<C> = Vec::new();

                for &(dx, dy) in &offsets {
                    neighbours.push(self.neighbourhood_state(x, y, dx, dy));
                }

                new_content[y][x] = rule.next_state(&self.content[y][x], neighbours)
            }
        }

        self.content = new_content;
    }

    fn neighbourhood_state(&self, x: usize, y: usize, dx: isize, dy: isize) -> C {
    let (nx, ny) = (x as isize + dx, y as isize + dy);

    match self.edge_mode {
        EdgeMode::Wrap => {
            let wx = nx.rem_euclid(self.width as isize) as usize;
            let wy = ny.rem_euclid(self.height as isize) as usize;
            self.content[wy][wx].clone()
        }
        EdgeMode::Dead => {
            if nx < 0 || nx >= self.width as isize || ny < 0 || ny >= self.height as isize {
                C::default()
            } else {
                self.content[ny as usize][nx as usize].clone()
            }
        }
    }
}
}

impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output: String = String::new();
        for x in 0..self.height {
            for y in 0..self.width {
                output.push_str(&format!("{}", self.content[y][x].get_state()).to_string());
            }
            output.push_str("\n");
        }
        write!(f, "{}", output)?;
        
        Ok(())
    }
}

struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    iteration_counter: usize,
}

fn main() {
    println!("Hello World!");
}
