use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;

pub(super) trait Rule<C: Cell> {
    // neighbours_state: from left to right, from top to bottom:
    // (-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)
    fn next_state(&self, c: &C, neighbours_state: Vec<C>) -> C;
    fn neighbourhood_method(&self) -> Neighbourhood;
}