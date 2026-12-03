use crate::cell::Cell;
use crate::rule::Rule;
use std::{fmt::{self}, path::Path};

pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    content: Vec<Vec<C>>,
}

pub enum EdgeMode {
    Dead,
    Wrap,
}

#[derive(Debug, PartialEq)]
pub enum GridError {
    CharNotKnown { char: char, line: usize, col: usize },
    LengthNotConstant { line: usize },
    LackOfData,
    PatternTooBig,
    IO,
}

impl<C: Cell> Grid<C> {
    pub fn new(edge_mode: EdgeMode, width: usize, height: usize) -> Grid<C> {
        Grid {
            width,
            height,
            edge_mode,
            content: Self::_create_content(width, height),
        }
    }

    pub fn fill_random(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                self.content[y][x] = C::random_state();
            }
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
    pub fn read(&self, x: usize, y: usize) -> Result<&C, String> {
        self._boundaries_handling(x, y)?;

        Ok(&self.content[y][x])
    }

    pub fn change(&mut self, x: usize, y: usize, new: C) -> Result<(), String> {
        self._boundaries_handling(x, y)?;

        self.content[y][x] = new;

        Ok(())
    }

    pub fn calc_generation<R: Rule<C>>(&mut self, rule: &R) {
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

    pub fn from_text(text: &str, edge_mode: EdgeMode) -> Result<Grid<C>, GridError> {
        // let mut lines_iter = text.lines();
        let lines_vec: Vec<&str> = text.lines().collect();
        let h = lines_vec.len();
        let vf = lines_vec.first();
        let w;
        match vf {
            Some(&vf) => w = vf.chars().count(),
            None => return Err(GridError::LackOfData),
        }

        if w == 0 {
            return Err(GridError::LackOfData);
        }

        let mut grid = Grid::new(edge_mode, w, h);

        for (y, l) in lines_vec.iter().enumerate() {
            if l.chars().count() != w {
                return Err(GridError::LengthNotConstant { line: y });
            }

            for (x, c) in l.chars().enumerate() {
                match C::set_state(c) {
                    None => {
                        return Err(GridError::CharNotKnown {
                            char: c,
                            line: y,
                            col: x,
                        });
                    }
                    Some(cell) => {
                        grid.content[y][x] = cell;
                    }
                }
            }
        }

        Ok(grid)
    }

    pub fn paste(&mut self, pattern: &Grid<C>, x: usize, y: usize) -> Result<(), GridError> {
        // self duza siatka, grid wzor ktory czytam, x y lewy gorny rog wklejki

        // 1. sprawdz czy wklejka sie zmiesci: x + w grid <= self.w
        // 2. petla po wklejce for i in 0..grid.w: for j in 0..grid.h: grid(x + i, y + j) = grid.get_state(i, j)
        if x + pattern.width > self.width || y + pattern.height > self.height {
            return Err(GridError::PatternTooBig);
        }
        for py in 0..pattern.height {
            for px in 0..pattern.width {
                self.content[y + py][x + px] = pattern.content[py][px].clone();
            }
        }

        Ok(())
    }

    pub fn from_file(
        path: &Path,
        edge_mode: EdgeMode,
        width: usize,
        height: usize,
    ) -> Result<Grid<C>, GridError> {
        let text = std::fs::read_to_string(path).map_err(|_| GridError::IO)?;
        let pattern: Grid<C> = Grid::from_text(&text, EdgeMode::Dead)?; // edge mode nie jest wazny

        if pattern.width > width || pattern.height > height {
            return Err(GridError::PatternTooBig);
        }

        let x = (width - pattern.width) / 2;
        let y = (height - pattern.height) / 2;

        let mut grid = Grid::new(edge_mode, width, height);
        grid.paste(&pattern, x, y)?;

        Ok(grid)
    }
}

impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output: String = String::new();
        for x in 0..self.height {
            for y in 0..self.width {
                output.push_str(&format!("{}", self.content[x][y].get_state()).to_string());
            }
            output.push_str("\n");
        }
        write!(f, "{}", output)?;

        Ok(())
    }
}
