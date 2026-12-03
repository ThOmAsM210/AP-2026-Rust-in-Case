use std::collections::BTreeSet;

use contractors::geometry::{Cell, Direction, Map};

// array to have all the six directions in the same order as the
// variants and of `Cell::neighbours`
// ! proporre Direction::ALL al contractor??
const DIRECTIONS: [Direction; 6] = [
    Direction::East,
    Direction::NorthEast,
    Direction::NorthWest,
    Direction::West,
    Direction::SouthWest,
    Direction::SouthEast,
];

// helper function to check whether a cell i sailable
fn is_sailable(map: &impl Map, cell: Cell) -> bool {
    // ! Probably I will need to change it to consider rocks in a different way
    map.is_water(cell)
}

// helper function to compute where i can go from a given cell and a given wind direction
pub(crate) fn legal_moves(map: &impl Map, dir_wind: Direction, occupied: &BTreeSet<Cell>, from: Cell) -> Vec<Cell> {
    let mut moves: Vec<Cell> = Vec::new();
    for d in DIRECTIONS {
        if d.relative_angle(dir_wind) != 3 {
            let new_cell = from.neighbour(d);
            if is_sailable(map, new_cell) && !occupied.contains(&new_cell) {
                moves.push(new_cell);
            }
        }
    }
    moves
}

/*
pub(crate) fn legal_moves(map: &impl Map, dir_wind: Direction, occupied: &BTreeSet<Cell>, from: Cell) -> Vec<Cell> {
    DIRECTIONS
        .into_iter()
        .filter(|d| d.relative_angle(dir_wind) != 3)
        .map(|d| from.neighbour(d))
        .filter(|new_cell| is_sailable(map, *new_cell) && !occupied.contains(new_cell))
        .collect()
}

*/

#[cfg(test)]
mod tests {
    use contractors::geometry::Terrain;

    use super::*;
    use crate::test_utils::{open_sea, sea_with};

    const CENTRE: Cell = Cell { q: 0, r: 0 };

    /// The direction the wind closes: the one opposite to where it blows.
    fn against(wind: Direction) -> Direction {
        DIRECTIONS
            .into_iter()
            .find(|d| d.relative_angle(wind) == 3)
            .expect("every direction has an opposite")
    }

    #[test]
    fn directions_match_cell_neighbours() {
        let from_directions: Vec<Cell> = DIRECTIONS.iter().map(|&d| CENTRE.neighbour(d)).collect();
        assert_eq!(from_directions, CENTRE.neighbours().to_vec());
    }

    #[test]
    fn open_sea_has_five_moves_whatever_the_wind() {
        let map = open_sea(5);
        for wind in DIRECTIONS {
            let moves = legal_moves(&map, wind, &BTreeSet::new(), CENTRE);
            assert_eq!(moves.len(), 5, "wind towards {wind:?}");
        }
    }

    #[test]
    fn never_moves_into_the_wind() {
        let map = open_sea(5);
        for wind in DIRECTIONS {
            let moves = legal_moves(&map, wind, &BTreeSet::new(), CENTRE);
            let closed = CENTRE.neighbour(against(wind));
            assert!(!moves.contains(&closed), "wind towards {wind:?} must close {closed:?}");
        }
    }

    #[test]
    fn land_and_occupied_cells_are_excluded_rocks_are_not() {
        let east = CENTRE.neighbour(Direction::East);
        let north_east = CENTRE.neighbour(Direction::NorthEast);
        let north_west = CENTRE.neighbour(Direction::NorthWest);
        let west = CENTRE.neighbour(Direction::West);
        let map = sea_with(5, &[(east, Terrain::Cliff), (north_east, Terrain::Rock)]);
        let occupied = BTreeSet::from([north_west]);

        // Wind towards East closes West: a cell excluded for no other reason.
        let moves = legal_moves(&map, Direction::East, &occupied, CENTRE);

        assert!(!moves.contains(&east), "land is excluded");
        assert!(!moves.contains(&north_west), "occupied cells are excluded");
        assert!(!moves.contains(&west), "the course into the wind is excluded");
        assert!(moves.contains(&north_east), "rocks are legal");
        assert_eq!(moves.len(), 3);
    }

    #[test]
    fn cells_outside_the_sea_are_excluded() {
        let map = open_sea(5);
        for corner in map.corners() {
            for wind in DIRECTIONS {
                let moves = legal_moves(&map, wind, &BTreeSet::new(), corner);
                assert!(
                    (2..=3).contains(&moves.len()),
                    "corner {corner:?}, wind {wind:?}: {} moves",
                    moves.len()
                );
                assert!(moves.iter().all(|&m| map.contains(m)));
            }
        }
    }

    #[test]
    fn surrounded_by_land_means_no_moves() {
        let land: Vec<(Cell, Terrain)> = CENTRE.neighbours().into_iter().map(|c| (c, Terrain::Cliff)).collect();
        let map = sea_with(5, &land);
        for wind in DIRECTIONS {
            assert!(legal_moves(&map, wind, &BTreeSet::new(), CENTRE).is_empty());
        }
    }

    #[test]
    fn order_is_deterministic_and_follows_directions() {
        let map = open_sea(5);
        let first = legal_moves(&map, Direction::West, &BTreeSet::new(), CENTRE);
        let second = legal_moves(&map, Direction::West, &BTreeSet::new(), CENTRE);
        assert_eq!(first, second);

        // Wind towards West closes East: the rest, in DIRECTIONS order.
        let expected: Vec<Cell> = DIRECTIONS[1..].iter().map(|&d| CENTRE.neighbour(d)).collect();
        assert_eq!(first, expected);
    }
}
