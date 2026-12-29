//! See [`super`]'s line on this module.

use super::*;
use crate::pipeline::fixtures::empty_civ;
use crate::{SettlementKind, SettlementPlacement, WayType};

/// A generated town: suitability 0.5 (a hand-placed one has 0), population 1000.
pub fn town(tid: u64, name: &str, x: usize, y: usize) -> NamedSettlement {
    NamedSettlement {
        tid,
        placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital: false, kind: SettlementKind::Town, coastal: false },
        name: name.into(),
        pop: 1000,
    }
}

/// A civ layer as a placement leaves it: `towns` recorded as generated, and one road between the first two.
pub fn placed(towns: Vec<NamedSettlement>, next_tid: u64) -> CivData {
    let mut c = empty_civ(towns, vec![0; 100]);
    c.next_tid = next_tid;
    c.places = PlaceRecord::of(&c.settlements, &c.faction_roster);
    c.ways = vec![way(9, 0, 1)];
    c
}

/// A road between two settlement indices.
pub fn way(tid: u64, a: usize, b: usize) -> Way {
    Way { tid, pts: vec![], brks: vec![], km: 1.0, name: String::new(), way_type: WayType::Road, a_idx: a, b_idx: b, hidden: false }
}

/// Three towns at the same cells and names a second generate of the same world gives, numbered from 1 again.
pub fn generated() -> Vec<NamedSettlement> {
    vec![town(1, "Ard", 10, 10), town(2, "Bel", 40, 10), town(3, "Cor", 70, 10)]
}

/// [`reattach`] with no wrap, every hand-placed town on dry ground and nothing bound: the ordinary call.
pub fn run(old: CivData, fresh: &mut CivData) -> (OldCiv, bool) {
    let old = OldCiv::from(old);
    let d = attach(&old, fresh, 5.0, None, &|_| true, &HashSet::new(), false);
    (old, d)
}

/// [`reattach`] on a map that was not turned.
pub fn attach(old: &OldCiv, fresh: &mut CivData, radius: f64, wrap_w: Option<usize>, stands: &dyn Fn(&NamedSettlement) -> bool, bound: &HashSet<u64>, later: bool) -> bool {
    reattach(old, &old.settlements, &old.places, fresh, radius, wrap_w, stands, bound, later)
}

/// A landmass known by `cells` and its first column, for the tests of who gets which id.
pub fn mass(id: i32, cells: usize, min_x: usize) -> Continent {
    Continent { id, name: String::new(), cells, min_x, min_y: 0, max_x: min_x + 9, max_y: 9, cx: 0.0, cy: 0.0, faction: 1 }
}
