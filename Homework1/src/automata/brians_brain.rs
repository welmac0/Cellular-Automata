use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

#[derive(Clone, PartialEq, Default)]
pub enum BriansBrainCell {
    #[default]
    Off,
    On,
    Dying,
}

impl Cell for BriansBrainCell {
    fn get_state(&self) -> char {
        match self {
            Self::On => '#',
            Self::Off => '.',
            Self::Dying => 'o',
        }
    }

    fn set_state(c: char) -> Option<Self> {
        match c {
            'o' => Some(BriansBrainCell::Dying),
            '.' => Some(BriansBrainCell::Off),
            '#' => Some(BriansBrainCell::On),
            _ => None,
        }
    }

    fn random_state() -> Self {
        match rand::random_range(0..3) {
            0 => Self::Off,
            1 => Self::On,
            _ => Self::Dying,
        }
    }
}

pub struct BrainsBrainRule;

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
