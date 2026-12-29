//! See [`super`]'s line on this module.

use super::{CIV_FACTION_COUNT, CivData};
use crate::{NamedSettlement, SettlementKind, SettlementPlacement, faction_roster};

/// A village `NamedSettlement` of faction 1 at `(x, 0)` with the given `tid` and name and a
/// population of 100; fixture only.
pub fn mk_settlement(tid: u64, x: usize, name: &str) -> NamedSettlement {
    NamedSettlement {
        tid,
        placement: SettlementPlacement {
            x,
            y: 0,
            suit: 0.5,
            faction: 1,
            capital: false,
            kind: SettlementKind::Village,
            coastal: false,
        },
        name: name.to_string(),
        pop: 100,
    }
}

/// A `CivData` holding only the given settlements and claim grid, with every other layer empty
/// and a default-seeded roster, so a timeline test sees nothing it did not put there.
pub fn empty_civ(settlements: Vec<NamedSettlement>, territory: Vec<i32>) -> CivData {
    CivData {
        rock_column: false,
        provinces_follow_terrain: false,
        settlements,
        ways: Vec::new(),
        sea_routes: Vec::new(),
        road_edges: Vec::new(),
        territory,
        provinces: Vec::new(),
        province_list: Vec::new(),
        continents: Vec::new(),
        trade_balances: Vec::new(),
        explanations: Vec::new(),
        water_bodies: Vec::new(),
        next_tid: 1,
        timeline: Vec::new(),
        year: 0,
        dens: Vec::new(),
        faction_roster: faction_roster::FactionRoster::seeded(CIV_FACTION_COUNT as usize),
        religions: Default::default(),
        place_extras: faction_roster::PlaceExtrasTable::default(),
        village_tids: Default::default(),
        belief: Vec::new(),
        belief_seed_key: Vec::new(),
        territory_year: None,
        names_tracked: false,
        places: Default::default(),
    }
}

/// A bare road `Way` between settlement indices `a` and `b` of length `km`, with no geometry:
/// the belief model reads only endpoints and length.
fn way(a: usize, b: usize, km: f64) -> crate::Way {
    crate::Way {
        tid: 0,
        pts: Vec::new(),
        brks: Vec::new(),
        km,
        name: String::new(),
        way_type: crate::WayType::Road,
        a_idx: a,
        b_idx: b,
        hidden: false,
    }
}

/// A two-settlement world, both in faction 1, joined by one 30 km road.
pub fn linked_pair() -> CivData {
    let mut civ = empty_civ(
        vec![mk_settlement(1, 0, "Alpha"), mk_settlement(2, 9, "Beta")],
        vec![0; 4],
    );
    civ.ways = vec![way(0, 1, 30.0)];
    civ
}
