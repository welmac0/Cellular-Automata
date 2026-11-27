use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

#[derive(Clone, PartialEq, Default)]
enum BriansBrainCell {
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

    fn set_state(c: char) -> Self {
        match c {
            'o' => BriansBrainCell::Dying,
            '.' => BriansBrainCell::Off,
            '#' => BriansBrainCell::On,
            _ => panic!(),
        }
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
