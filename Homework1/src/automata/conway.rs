use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

#[derive(Clone, PartialEq, Default)]
enum ConwayCell {
    Alive,
    #[default]
    Dead,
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
