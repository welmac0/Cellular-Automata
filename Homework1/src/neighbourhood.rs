#[derive(Debug, Clone)]
pub enum Neighbourhood {
    Moore,      // Moore nieghbourhood
    VonNeumann, // Von Neumann neighbourhood
}

impl Neighbourhood {
    pub fn neighbours(&self) -> Vec<(isize, isize)> {
        match self {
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
