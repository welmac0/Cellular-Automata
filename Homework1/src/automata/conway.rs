use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

#[derive(Clone, PartialEq, Default)]
pub enum ConwayCell {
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

    fn set_state(c: char) -> Option<Self> {
        match c {
            '#' => Some(ConwayCell::Alive),
            '.' => Some(ConwayCell::Dead),
            _ => None,
        }
    }

    fn random_state() -> Self {
        if rand::random_bool(0.3) {
            Self::Alive
        } else {
            Self::Dead
        }
    }

    fn colour(&self) -> u8 {
        match self {
            Self::Alive => 32, // green
            Self::Dead => 90,  // grey
        }
    }
}

pub struct ConwayRule;

impl Rule<ConwayCell> for ConwayRule {
    fn neighbourhood_method(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, c: &ConwayCell, neighbours_state: &[ConwayCell]) -> ConwayCell {
        let mut alive_counter = 0;

        for nb in neighbours_state {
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
