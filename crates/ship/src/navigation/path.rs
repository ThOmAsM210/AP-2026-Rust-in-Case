use contractors::{geometry::Cell, shared::Round};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Step {
    Move(Cell), // moving to a cell
    Wait,       // waiting (it's better to wait that the wind changes)
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Path {
    pub steps: Vec<Step>, // the best computed path
    pub arrival: Round,   // i will arrive at this round
    pub rocks: u32,       // number of rocks in the path
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct MoveCosts {
    pub round_cost: u32,    // cost of losing one round
    pub rock_penality: u32, // penality of a rock, probabily it will depend on the hull
}

// TODO I NEED TO DECIDE THIS VALUES
impl Default for MoveCosts {
    fn default() -> Self {
        Self {
            round_cost: 10,
            rock_penality: 40,
        }
    }
}
