use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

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
pub struct LangtonsAnt {
    color: LangtonTileColor,
    ant: Option<LangtonAntFacing>,
}

impl Cell for LangtonsAnt {
    fn get_state(&self) -> char {
        match (&self.color, &self.ant) {
            (LangtonTileColor::Black, None) => '#',
            (LangtonTileColor::White, None) => '.',
            (LangtonTileColor::White, Some(LangtonAntFacing::Down)) => 'v',
            (LangtonTileColor::White, Some(LangtonAntFacing::Left)) => '<',
            (LangtonTileColor::White, Some(LangtonAntFacing::Right)) => '>',
            (LangtonTileColor::White, Some(LangtonAntFacing::Up)) => '^',
            (LangtonTileColor::Black, Some(LangtonAntFacing::Down)) => 'S',
            (LangtonTileColor::Black, Some(LangtonAntFacing::Left)) => 'W',
            (LangtonTileColor::Black, Some(LangtonAntFacing::Right)) => 'E',
            (LangtonTileColor::Black, Some(LangtonAntFacing::Up)) => 'N',
        }
    }

    fn set_state(c: char) -> Option<Self> {
        let (color, ant) = match c {
            '#' => (LangtonTileColor::Black, None),
            '.' => (LangtonTileColor::White, None),
            'v' => (LangtonTileColor::White, Some(LangtonAntFacing::Down)),
            '<' => (LangtonTileColor::White, Some(LangtonAntFacing::Left)),
            '>' => (LangtonTileColor::White, Some(LangtonAntFacing::Right)),
            '^' => (LangtonTileColor::White, Some(LangtonAntFacing::Up)),
            'S' => (LangtonTileColor::Black, Some(LangtonAntFacing::Down)),
            'W' => (LangtonTileColor::Black, Some(LangtonAntFacing::Left)),
            'E' => (LangtonTileColor::Black, Some(LangtonAntFacing::Right)),
            'N' => (LangtonTileColor::Black, Some(LangtonAntFacing::Up)),
            _ => return None,
        };

        Some(Self { color, ant })
    }

    fn random_state() -> Self {
        match rand::random_range(0..2) {
            0 => Self {
                color: LangtonTileColor::Black,
                ant: None,
            },
            _ => Self {
                color: LangtonTileColor::White,
                ant: None,
            },
        }
    }

    fn colour(&self) -> u8 {
        match (&self.ant, &self.color) {
            (Some(_), _) => 31,                    // ant: red
            (None, LangtonTileColor::Black) => 97, // black tile: bright white
            (None, LangtonTileColor::White) => 90, // white tile: grey
        }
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

    // reformatted as it was too long
    fn turn(color: &LangtonTileColor, facing: &LangtonAntFacing) -> LangtonAntFacing {
        match (color, facing) {
            (LangtonTileColor::White, LangtonAntFacing::Up) => LangtonAntFacing::Right,
            (LangtonTileColor::White, LangtonAntFacing::Right) => LangtonAntFacing::Down,
            (LangtonTileColor::White, LangtonAntFacing::Down) => LangtonAntFacing::Left,
            (LangtonTileColor::White, LangtonAntFacing::Left) => LangtonAntFacing::Up,
            (LangtonTileColor::Black, LangtonAntFacing::Up) => LangtonAntFacing::Left,
            (LangtonTileColor::Black, LangtonAntFacing::Left) => LangtonAntFacing::Down,
            (LangtonTileColor::Black, LangtonAntFacing::Down) => LangtonAntFacing::Right,
            (LangtonTileColor::Black, LangtonAntFacing::Right) => LangtonAntFacing::Up,
        }
    }
}

pub struct LangtonsAntRule;

impl Rule<LangtonsAnt> for LangtonsAntRule {
    fn neighbourhood_method(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann // (0, 1), (-1, 0), (1, 0), (0, -1)
        // bottom, left, right, top
    }

    // reformatted as it was too long
    fn next_state(&self, c: &LangtonsAnt, neighbours_state: &[LangtonsAnt]) -> LangtonsAnt {
        let mut next = c.clone();

        // The ant leaves the current cell.
        if next.ant.is_some() {
            next.flip_color();
            next.ant = None;
            return next;
        }

        // Direction an ant must face to step onto this cell (neighbours: bottom, left, right, top).
        let toward_here = [
            LangtonAntFacing::Up,
            LangtonAntFacing::Right,
            LangtonAntFacing::Left,
            LangtonAntFacing::Down,
        ];

        for (nb, incoming) in neighbours_state.iter().zip(toward_here.iter()) {
            let Some(facing) = nb.ant.as_ref() else {
                continue;
            };
            let after_turn = LangtonsAnt::turn(&nb.color, facing);
            if &after_turn == incoming {
                next.ant = Some(after_turn);
                return next;
            }
        }

        next
    }

    // fn next_state(&self, c: &LangtonsAnt, neighbours_state: Vec<LangtonsAnt>) -> LangtonsAnt {
    //     let mut next = c.clone();

    //     // Mrówka opuszcza bieżące pole.
    //     if next.ant.is_some() {
    //         next.flip_color();
    //         next.ant = None;
    //         return next;
    //     }

    //     let toward_here = [
    //         LangtonAntFacing::Up,
    //         LangtonAntFacing::Right,
    //         LangtonAntFacing::Left,
    //         LangtonAntFacing::Down,
    //     ];

    //     for (nb, incoming_direction) in neighbours_state.iter().zip(toward_here.iter()) {
    //         let Some(facing) = nb.ant.as_ref() else {
    //             continue; // Ten sąsiad nie ma mrówki.
    //         };

    //         // Biała płytka: skręt w prawo. Czarna: skręt w lewo.
    //         let after_turn = match (&nb.color, facing) {
    //             (&LangtonTileColor::White, &LangtonAntFacing::Up) => LangtonAntFacing::Right,
    //             (&LangtonTileColor::White, &LangtonAntFacing::Right) => LangtonAntFacing::Down,
    //             (&LangtonTileColor::White, &LangtonAntFacing::Down) => LangtonAntFacing::Left,
    //             (&LangtonTileColor::White, &LangtonAntFacing::Left) => LangtonAntFacing::Up,

    //             (&LangtonTileColor::Black, &LangtonAntFacing::Up) => LangtonAntFacing::Left,
    //             (&LangtonTileColor::Black, &LangtonAntFacing::Left) => LangtonAntFacing::Down,
    //             (&LangtonTileColor::Black, &LangtonAntFacing::Down) => LangtonAntFacing::Right,
    //             (&LangtonTileColor::Black, &LangtonAntFacing::Right) => LangtonAntFacing::Up,
    //         };

    //         if &after_turn == incoming_direction {
    //             next.ant = Some(after_turn);
    //             return next;
    //         }
    //     }

    //     next
    //     // 1. jesli mam mrowke to robie flip kolorow (.flip_color())
    //     // 2. jesli nie mam to sprawdzam czy moj sasiad ma. Jesli ma, to sprawdzam kierunek
    //     //      2a. jesli ma kolor i kierunek taki ze nie idzie do mnie to pass
    //     //      2b. jesli ma kolor i kierunek taki ze idzie do mnie, to oznaczam siebie jako mrowka i zamieniam jej kierunek

    //     // https://en.wikipedia.org/wiki/Langton%27s_ant
    // }
}
