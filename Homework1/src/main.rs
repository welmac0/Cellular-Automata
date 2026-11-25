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
                output.push_str(&format!("{}", self.content[x][y].get_state()).to_string());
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

// Conway's Game of Life
#[derive(Clone, PartialEq, Default)]
enum ConwayCell {
    Alive,
    #[default]
    Dead,
}

#[derive(Clone, PartialEq, Default)]
enum BriansBrainCell {
    #[default]
    Off,
    On,
    Dying,
}

#[derive(Clone, PartialEq, Default)]
enum LangtonTileColor {
    Black,
    #[default]
    White,
}

#[derive(Clone, PartialEq)]
enum LangtonAntFacing {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, PartialEq, Default)]
struct LangtonsAnt {
    color: LangtonTileColor,
    ant: Option<LangtonAntFacing>,
}

impl Cell for LangtonsAnt {
    fn get_state(&self) -> char {
        match &self.ant {
            Some(LangtonAntFacing::Down) => 'v',
            Some(LangtonAntFacing::Left) => '<',
            Some(LangtonAntFacing::Right) => '>',
            Some(LangtonAntFacing::Up) => '^',
            None => match &self.color {
                LangtonTileColor::Black => '#',
                LangtonTileColor::White => '.',
            },
        }
    }

    fn set_state(c: char) -> Self {
        let (color, ant) = match c {
            '#' => (LangtonTileColor::Black, None),
            '.' => (LangtonTileColor::White, None),
            'v' => (LangtonTileColor::White, Some(LangtonAntFacing::Down)),
            '<' => (LangtonTileColor::White, Some(LangtonAntFacing::Left)),
            '>' => (LangtonTileColor::White, Some(LangtonAntFacing::Right)),
            '^' => (LangtonTileColor::White, Some(LangtonAntFacing::Up)),
            _ => panic!("Nieznany stan: {c}"),
        };

        Self { color, ant }
    }
}

impl LangtonsAnt {
    fn flip_color(&mut self) {
        if self.color == LangtonTileColor::Black {
            self.color = LangtonTileColor::White
        } else {
            self.color = LangtonTileColor::Black
        }
    }
}

impl Cell for BriansBrainCell {
    fn get_state(&self) -> char {
        match self {
            Self::On => '#',
            Self::Off => '.',
            Self::Dying => 'o',
        }
    }

    fn set_state(c: char) -> Self {
        match c {
            'o' => BriansBrainCell::Dying,
            '.' => BriansBrainCell::Off,
            '#' => BriansBrainCell::On,
            _ => panic!(),
        }
    }
}

impl Cell for ConwayCell {
    fn get_state(&self) -> char {
        match self {
            Self::Alive => '#',
            Self::Dead => '.',
        }
    }

    fn set_state(c: char) -> Self {
        match c {
            '#' => ConwayCell::Alive,
            '.' => ConwayCell::Dead,
            _ => panic!(),
        }
    }
}

struct ConwayRule;

impl Rule<ConwayCell> for ConwayRule {
    fn neighbourhood_method(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, c: &ConwayCell, neighbours_state: Vec<ConwayCell>) -> ConwayCell {
        let mut alive_counter = 0;

        for nb in &neighbours_state {
            match nb {
                ConwayCell::Alive => alive_counter += 1,
                _ => continue,
            }
        }

        if *c == ConwayCell::Dead && alive_counter == 3 {
            return ConwayCell::Alive;
        } else if *c == ConwayCell::Alive && (alive_counter == 2 || alive_counter == 3) {
            return ConwayCell::Alive;
        }

        ConwayCell::Dead
    }
}

struct BrainsBrainRule;

impl Rule<BriansBrainCell> for BrainsBrainRule {
    fn neighbourhood_method(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(
        &self,
        c: &BriansBrainCell,
        neighbours_state: Vec<BriansBrainCell>,
    ) -> BriansBrainCell {
        let mut onc = 0;

        for nb in &neighbours_state {
            match nb {
                BriansBrainCell::On => onc += 1,
                _ => continue,
            }
        }

        if *c == BriansBrainCell::Off && onc == 2 {
            return BriansBrainCell::On;
        } else if *c == BriansBrainCell::On {
            return BriansBrainCell::Dying;
        } else {
            return BriansBrainCell::Off;
        }
    }
}

struct LangtonsAntRule;

impl Rule<LangtonsAnt> for LangtonsAntRule {
    fn neighbourhood_method(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann // (0, 1), (-1, 0), (1, 0), (0, -1)
        // up, left, right, down
    }

    fn next_state(&self, c: &LangtonsAnt, neighbours_state: Vec<LangtonsAnt>) -> LangtonsAnt {
        todo!()
        // 1. jesli mam mrowke to robie flip kolorow (.flip_color())
        // 2. jesli nie mam to sprawdzam czy moj sasiad ma. Jesli ma, to sprawdzam kierunek
        //      2a. jesli ma kolor i kierunek taki ze nie idzie do mnie to pass
        //      2b. jesli ma kolor i kierunek taki ze idzie do mnie, to oznaczam siebie jako mrowka i zamieniam jej kierunek

        // https://en.wikipedia.org/wiki/Langton%27s_ant
    }
}

fn main() {
    println!("Hello World!");
}
