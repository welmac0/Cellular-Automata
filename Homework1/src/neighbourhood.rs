#[derive(Debug, Clone)]
pub(super) enum Neighbourhood {
    Moore,      // Moore nieghbourhood
    VonNeumann, // Von Neumann neighbourhood
}

impl Neighbourhood {
    pub(super) fn neighbours(&self) -> Vec<(isize, isize)> {
        match self {
            // neighbours_state: from left to right, from top to bottom:
            // (-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)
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
