pub trait Cell: Clone + PartialEq + Default {
    fn set_state(c: char) -> Option<Self>;
    fn get_state(&self) -> char;
    fn random_state() -> Self;
    fn colour(&self) -> u8 {
        39 // (39 = terminal default).
    }
}
