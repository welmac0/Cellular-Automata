use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;

pub trait Rule<C: Cell> {
    /// `neighbours_state` is in the order of `Neighbourhood::neighbours()`.
    /// Offsets are (dx, dy); y grows downwards (row 0 is the top row).
    /// Moore:      bottom-left, bottom, bottom-right, left, right, top-left, top, top-right
    /// VonNeumann: bottom, left, right, top
    fn next_state(&self, c: &C, neighbours_state: Vec<C>) -> C;
    fn neighbourhood_method(&self) -> Neighbourhood;
}
