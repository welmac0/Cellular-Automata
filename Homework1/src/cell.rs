pub(super) trait Cell: Clone + PartialEq + Default {
    fn set_state(c: char) -> Self;
    fn get_state(&self) -> char;
}
