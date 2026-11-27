use crate::cell::Cell;
use crate::rule::Rule;
use std::fmt;

pub(super) struct Grid<C: Cell> {
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    content: Vec<Vec<C>>,
}

pub(super) enum EdgeMode {
    Dead,
    Wrap,
}

impl<C: Cell> Grid<C> {
    pub(super) fn new(edge_mode: EdgeMode, width: usize, height: usize) -> Grid<C> {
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
    pub(super) fn read(&self, x: usize, y: usize) -> Result<&C, String> {
        self._boundaries_handling(x, y)?;

        Ok(&self.content[y][x])
    }

    pub(super) fn change(&mut self, x: usize, y: usize, new: C) -> Result<(), String> {
        self._boundaries_handling(x, y)?;

        self.content[y][x] = new;

        Ok(())
    }

    pub(super) fn calc_generation<R: Rule<C>>(&mut self, rule: &R) {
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
                output.push_str(&format!("{}", self.content[x][y].get_state()).to_string());
            }
            output.push_str("\n");
        }
        write!(f, "{}", output)?;

        Ok(())
    }
}

