
// 1a
trait Cell: Clone + PartialEq + Default {
    fn set_state(c: char) -> Self;
    fn get_state(&self) -> char;
}

// 1b
#[derive(Debug, Clone)]
enum Neighbourhood {
    Moore, // Moore nieghbourhood
    VonNeumann, // Von Neumann neighbourhood
}

impl Neighbourhood {
    fn neighbours(&self) -> Vec<(isize, isize)> {
        match self {
            // neighbours_state: from left to right, from top to bottom:
            // (-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)
            Neighbourhood::Moore => vec![(-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)],
            Neighbourhood::VonNeumann => vec![(0, 1), (-1, 0), (1, 0), (0, -1)],
        }
    }
}

trait Rule<C: Cell> {
    // neighbours_state: from left to right, from top to bottom:
    // (-1, 1), (0, 1), (1, 1), (-1, 0), (1, 0), (-1, -1), (0, -1), (1, -1)
    fn next_state(&self, c: &C, neighbours_state: Vec<C>) -> C;
    fn neighbourhood_method(&self) -> Neighbourhood;
}

fn main() {
    println!("Hello World!");    
}
