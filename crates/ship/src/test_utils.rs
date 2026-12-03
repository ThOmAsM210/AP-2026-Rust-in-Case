//! Helpers shared by the unit tests of every module.

use contractors::geometry::{Cell, DefaultMap, Terrain};
use protocol::{ShipStatus, ShipView};
use std::collections::BTreeSet;

/// Un mare di sola acqua libera, per i test.
pub(crate) fn open_sea(radius: u32) -> DefaultMap {
    let cells = Cell { q: 0, r: 0 }.disc(radius).map(|c| (c, Terrain::Clear));
    DefaultMap::try_new(radius, cells).expect("mare aperto valido")
}

/// Una vista minima: nave a galla al centro, nessuno in vista.
pub(crate) fn afloat_view(position: Cell, hull: u32) -> ShipView {
    ShipView {
        view: Vec::new(),
        ship_status: ShipStatus::Afloat {
            position,
            hull,
            moored: false,
            ally: None,
            owned_clues: BTreeSet::new(),
        },
    }
}

pub(crate) fn sea_with(radius: u32, special: &[(Cell, Terrain)]) -> DefaultMap {
    let cells = Cell { q: 0, r: 0 }.disc(radius).map(|c| {
        let terrain = special
            .iter()
            .find(|(s, _)| *s == c)
            .map_or(Terrain::Clear, |(_, t)| *t);
        (c, terrain)
    });
    DefaultMap::try_new(radius, cells).expect("valid test map")
}
