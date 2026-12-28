//! **Volcanoes on top of each other** (R1.5; owner, 2026-12-27: "Yes, limit groups too"), behind `VolcanismParams::height_limit`: how high the land rises where the discs of
//! several volcanoes overlap.
//!
//! # Why
//!
//! The reference adds every cone to whatever the cones before it left. [`crate::height_limit_m`] holds each cone to the highest of its kind on Earth, but three of 4 km on one
//! place still made 8 and 10 km.
//!
//! # The rule
//!
//! **Overlapping volcanoes share the room their kind has.** Of a room `R` in which `a` stands already, the next volcano fills the share `b / R` of what is left: `a + b - a b / R`
//! ([`join`]). Low on a flank, where `a` is small, a cone stands nearly whole on it; at a summit near `R` it adds nearly nothing; and no number of cones passes `R`. A volcano alone keeps every bit.
//!
//! Real groups are built like this, and the highest volcanoes of both kinds are groups themselves, so a kind's own limit is its group's too:
//! - Kilimanjaro, whose 4 900 m over its plateau is [`crate::HIGHEST_STRATO_M`], is three cones: Kibo's lavas lie on the older Shira and hide parts of Mawenzi (Geological Society
//!   of London, "Mount Kilimanjaro, Tanzania").
//! - Mauna Kea, [`crate::HIGHEST_SHIELD_M`], stands on the southern flank of Kohala, and Mauna Loa's first lavas on the flanks of its older neighbours (USGS, "Geology and History" of
//!   the two).
//!
//! The formula itself is a judgement; no measured one was found. The higher of the two surfaces, the other candidate, made a cone on another's flank vanish into it wherever it was the lower
//! of the two, and creased the land along their meeting line unless blended by a width that nothing gives.
//!
//! # By kind
//!
//! Stratocones share the stratocone's room and shields the shield's; a pile of stratocones on a shield shares the shield's. A scoria cone counts from the flank it stands on, as hundreds do on
//! Mauna Kea, so scoria cones share theirs with one another only and lie on the rest in full. A stratocone's limit is thus kept over the flank, and scoria cones can lift a summit over it by their own height.
//!
//! # Craters
//!
//! What is joined is the volcano with its crater filled to the rim; the hollows are joined by the same rule and cut out of the whole. So a caldera cuts whatever cone it lies in, an older neighbour
//! cannot fill a crater, a cone in a caldera stands on its floor, and since each hollow is less deep than its own cone is high, no cut reaches the ground the pile stands on.
//!
//! # What it must never do
//!
//! - Depend on the order of the rows: the rule is the same whichever cone comes first (but for the rounding of an `f64`). Age needs no part in it.
//! - Limit the ground: only what the volcanoes add over the land they stand on. A volcano on a range may stand as high over the sea as the two together.
//! - Move a row, a mark (`volcanic_field`) or a draw.

use crate::volcano_age::weathering_of;
use crate::volcano_kinds::{column, stamped_shape};
use crate::{stamped_edifice, Edifice, EdificeKind, EdificeModel, PlacedEdifice, HIGHEST_CINDER_M, HIGHEST_SHIELD_M, HIGHEST_STRATO_M};
use cartalith_jsmath::{js_atan2, js_hypot};

/// How high the volcanoes of each kind may stand on one place together, in the field's own units.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    cinder: f64,
    strato: f64,
    shield: f64,
}

impl Room {
    /// The room under `model`; `None` where volcanoes add up, as in the reference: in every model but the one with the height limit.
    pub fn of(model: EdificeModel) -> Option<Room> {
        let EdificeModel::Morphometric { m_per_unit, height_limit: true, .. } = model else { return None };
        // A scoria cone's limit is its rim's height, and it is joined filled to the rim.
        Some(Room { cinder: HIGHEST_CINDER_M / m_per_unit, strato: HIGHEST_STRATO_M / m_per_unit, shield: HIGHEST_SHIELD_M / m_per_unit })
    }
}

/// `a` and `b` in a `room`: the module's rule. Never over `room` while neither is.
fn join(a: f64, b: f64, room: f64) -> f64 {
    a + b - a * b / room
}

/// One volcano as S8 stamps it: its disc and its profile.
pub(crate) struct Cone {
    pub(crate) kind: EdificeKind,
    pub(crate) cx: f64,
    pub(crate) cy: f64,
    pub(crate) r: f64,
    pub(crate) profile: Edifice,
}

impl Cone {
    /// The volcano of the row `e` as it was stamped: worn by its own years where the stamps were (`aged`), its gullies by kind with `gully_cell_km`. `None` for a row without a
    /// kind, whose shape is not known.
    pub(crate) fn of(e: &PlacedEdifice, aged: bool, gully_cell_km: Option<f64>) -> Option<Cone> {
        let (kind, shape) = (e.kind?, stamped_shape(e)?);
        let worn = weathering_of(e).filter(|_| aged);
        Some(Cone { kind, cx: e.cx, cy: e.cy, r: e.r, profile: stamped_edifice(shape, kind, worn, gully_cell_km, e.h, e.r, e.cx, e.cy, e.age) })
    }

    /// The cells of the disc in row `y`: the column, its place as the disc sees it (past the map's edge where a planet goes on) and its distance from the centre as a share of
    /// the radius. The stamp's own cells (`stamp_one_volcano`).
    pub(crate) fn row(&self, y: usize, gw: usize, wrap: bool) -> impl Iterator<Item = (usize, f64, f64)> + '_ {
        let hit = y as i64 >= (self.cy - self.r) as i64 && y as i64 <= (self.cy + self.r) as i64;
        let span = if hit { (self.cx - self.r) as i64..(self.cx + self.r) as i64 + 1 } else { 0..0 };
        span.filter_map(move |at| {
            let d = js_hypot(at as f64 - self.cx, y as f64 - self.cy);
            (d <= self.r).then_some((column(at, gw, wrap)?, at as f64, d / self.r))
        })
    }

    /// What it adds at that place alone, and the hollow its crater makes there.
    fn at(&self, at: f64, y: usize, t: f64) -> (f64, f64) {
        (self.profile.add_at(t, js_atan2(y as f64 - self.cy, at - self.cx), at, y as f64), self.profile.hollow_at(t))
    }
}

/// The volcanoes of one kind on one cell, joined: their height with the craters filled, and the hollow the craters make.
#[derive(Clone, Copy, Default)]
struct Part {
    filled: f64,
    hollow: f64,
}

impl Part {
    fn join(self, o: Part, room: f64) -> Part {
        Part { filled: join(self.filled, o.filled, room), hollow: join(self.hollow, o.hollow, room) }
    }
}

/// All the volcanoes on one cell.
#[derive(Clone, Copy, Default)]
struct Pile {
    cones: u32,
    /// The thickness of the last one: of the only one, where there is one.
    alone: f64,
    cinder: Part,
    strato: Part,
    shield: Part,
}

impl Pile {
    fn add(&mut self, kind: EdificeKind, (thick, hollow): (f64, f64), room: &Room) {
        let (part, room) = match kind {
            EdificeKind::Cinder => (&mut self.cinder, room.cinder),
            EdificeKind::Strato => (&mut self.strato, room.strato),
            // S8 stamps no other kind.
            _ => (&mut self.shield, room.shield),
        };
        *part = part.join(Part { filled: thick + hollow, hollow }, room);
        (self.cones, self.alone) = (self.cones + 1, thick);
    }

    /// What they add to the ground together. One alone adds its own thickness, to the bit.
    fn height(&self, room: &Room) -> f64 {
        if self.cones < 2 {
            return self.alone;
        }
        let big = self.strato.join(self.shield, room.shield);
        big.filled - big.hollow + self.cinder.filled - self.cinder.hollow
    }

    fn hollow(&self) -> f64 {
        self.cinder.hollow + self.strato.hollow + self.shield.hollow
    }
}

/// **What the land rises by where the volcanoes `before` become `after`**, among the volcanoes `stay` that stand in both. Calls `f` once with every cell that one of `before` or `after`
/// covers: the cell, the rise, and whether a crater there is deeper after than before. S8 lays all of them (`after` alone); the ground under the young ones is the land less what they add to the old (C-7);
/// a caldera is a cone before and a collapsed one after (S13).
///
/// Row by row, so it holds one row of the map and not the map.
#[allow(clippy::too_many_arguments)] // the map's three, the rule, the three sets of volcanoes and what to do
pub(crate) fn change(gw: usize, gh: usize, wrap: bool, room: Room, stay: &[Cone], before: &[Cone], after: &[Cone], mut f: impl FnMut(usize, f64, bool)) {
    let mut row = vec![[Pile::default(); 2]; gw];
    let touched = |c: &[Pile; 2]| c[0].cones + c[1].cones > 0;
    for y in 0..gh {
        for (side, cones) in [before, after].into_iter().enumerate() {
            for c in cones {
                c.row(y, gw, wrap).for_each(|(x, at, t)| row[x][side].add(c.kind, c.at(at, y, t), &room));
            }
        }
        for c in stay {
            for (x, at, t) in c.row(y, gw, wrap) {
                if touched(&row[x]) {
                    let one = c.at(at, y, t);
                    row[x].iter_mut().for_each(|p| p.add(c.kind, one, &room));
                }
            }
        }
        for (x, cell) in row.iter_mut().enumerate().filter(|(_, c)| touched(c)) {
            let [b, a] = std::mem::take(cell);
            f(y * gw + x, a.height(&room) - b.height(&room), a.hollow() > b.hollow());
        }
    }
}

/// The rule on small piles, in a field whose unit is 10 000 m: a stratocone's room is 0.49, a shield's 1.02 and a scoria cone's 0.0424.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::VolcanicSetting;
    use cartalith_rng::Mulberry32;

    const GW: usize = 120;
    const GH: usize = 90;
    const MODEL: EdificeModel = EdificeModel::Morphometric { m_per_unit: 10_000.0, cinder_grid_law: true, gully_by_kind: false, cinder_floor_cull: false, age_weathering: true, height_limit: true };
    const S: EdificeKind = EdificeKind::Strato;
    const H: EdificeKind = EdificeKind::Shield;
    const C: EdificeKind = EdificeKind::Cinder;

    /// A volcano `h` high and `years` old: a stratocone with its summit crater, or with a caldera where `caldera`.
    fn cone(kind: EdificeKind, (cx, cy, r): (f64, f64, f64), h: f64, years: f64, caldera: bool) -> Cone {
        let crater = (kind == S && !caldera).then_some((0.045, 0.1));
        Cone::of(&PlacedEdifice { setting: VolcanicSetting::Arc, cx, cy, r, h, kind: Some(kind), age: 0.1, years: Some(years), crater, rift_bearing: None }, true, None).expect("a kind")
    }

    /// The same volcano with its crater filled to the rim.
    fn filled(mut c: Cone) -> Cone {
        c.profile.floor_h = c.profile.rim_h;
        c
    }

    /// What `new` adds to the land where `stay` stands already, by cell.
    fn pile_on(stay: &[Cone], new: &[Cone]) -> Vec<f64> {
        let mut v = vec![0.0; GW * GH];
        change(GW, GH, false, Room::of(MODEL).expect("the limit"), stay, &[], new, |i, rise, _| v[i] += rise);
        v
    }

    fn pile(all: &[Cone]) -> Vec<f64> {
        pile_on(&[], all)
    }

    /// Fifty groups of three to eight volcanoes of `kinds` in turn, near one place, each half to all of its kind's limit high; every third stratocone with a caldera.
    fn groups(kinds: &[EdificeKind]) -> Vec<Vec<Cone>> {
        let mut rng = Mulberry32::new(77);
        let mut to = |lo: f64, hi: f64| lo + (hi - lo) * rng.next_f64();
        let mut group = || {
            let n = to(3.0, 9.0) as usize;
            (0..n).map(|k| {
                let kind = kinds[k % kinds.len()];
                let (h, r) = match kind { C => (0.0735, to(4.0, 9.0)), S => (0.49, to(20.0, 35.0)), _ => (1.02, to(25.0, 40.0)) };
                cone(kind, (to(50.0, 70.0), to(35.0, 55.0), r), h * to(0.5, 1.0), to(100.0, 9e5), k % 3 == 0)
            }).collect()
        };
        (0..50).map(|_| group()).collect()
    }

    /// Protects the owner's rule: however many stand on one place, stratocones stay under 4 900 m together, shields and a mixed group under 10 200, scoria cones add at most a rim of 424 m more, and
    /// no crater reaches under the ground they stand on. The bars are literals; a tenth of a per cent is for a flank's roughness.
    /// MUTATIONS: `join` as a sum; the stratocones' room as the shields', the scoria cones' as the stratocones'; the hollows added up; stratocones added to shields; red.
    #[test]
    fn a_group_stays_in_its_room() {
        for (kinds, bar) in [(&[S][..], 0.49), (&[H], 1.02), (&[S, H], 1.02), (&[C], 0.0424), (&[S, C], 0.49 + 0.0424)] {
            let mut most = 0.0f64;
            for (k, g) in groups(kinds).iter().enumerate() {
                let (top, low) = pile(g).iter().fold((0.0f64, 0.0f64), |(t, l), v| (t.max(*v), l.min(*v)));
                assert!(top <= bar * 1.001, "{kinds:?}, group {k}: {top} over {bar}");
                // Roughness may dip under nothing at a foot, as in the stamp of one cone, and here several feet meet.
                assert!(low > -0.025 * bar, "{kinds:?}, group {k}: dug to {low}");
                most = most.max(top);
            }
            assert!(most > 0.8 * bar, "premise: {kinds:?} come near the bar, {most} of {bar}");
        }
    }

    /// Protects the order: the same group from its last row to its first, and turned round by one, is the same land. MUTATION: the hollow of the last cone kept; red.
    #[test]
    fn the_order_of_the_rows_does_not_matter() {
        for mut g in groups(&[S, C, H]) {
            let v = pile(&g);
            for turn in [|g: &mut Vec<Cone>| g.reverse(), |g: &mut Vec<Cone>| g.rotate_left(1)] {
                turn(&mut g);
                assert!(pile(&g).iter().zip(&v).all(|(o, v)| (v - o).abs() < 1e-12));
            }
        }
    }

    /// Protects the bits of every world without overlap: volcanoes that do not touch add their own thickness, to the bit, each kind, with its crater. The long way
    /// (fill the crater, take it out again) happens to give the same bits for every shape stamped today, so a cell whose sum rounds stands first. MUTATION: `cones < 2` as `cones < 1`; red.
    #[test]
    fn a_volcano_alone_keeps_every_bit() {
        let room = Room::of(MODEL).expect("the limit");
        let mut one = Pile::default();
        one.add(S, (0.1, 0.7), &room);
        assert!(0.1 + 0.7 - 0.7 != 0.1 && one.height(&room) == 0.1);
        for kind in [S, H, C] {
            let two = [cone(kind, (30.3, 45.0, 22.0), 0.04, 5e4, true), cone(kind, (90.0, 45.0, 22.0), 0.03, 500.0, false)];
            let v = pile(&two);
            for c in &two {
                for y in 0..GH {
                    for (x, at, t) in c.row(y, GW, false) {
                        assert_eq!(v[y * GW + x].to_bits(), c.at(at, y, t).0.to_bits());
                    }
                }
            }
        }
    }

    /// Protects the seams: where volcanoes meet, the land steps from cell to cell by no more than the volcanoes and their craters do each by itself, so joining them makes no wall.
    /// A hundredth more is for a rough foot that dips under nothing: there the room is a little more than whole. MUTATION: `join` as the older alone where it is the higher, else the sum; red.
    #[test]
    fn joining_makes_no_cliff() {
        for g in groups(&[S, H, C]) {
            let v = pile(&g);
            let own: Vec<Vec<(f64, f64)>> = g.iter().map(|c| {
                let mut own = vec![(0.0, 0.0); GW * GH];
                (0..GH).for_each(|y| c.row(y, GW, false).for_each(|(x, at, t)| own[y * GW + x] = c.at(at, y, t)));
                own
            }).collect();
            for (i, j) in (0..GW * (GH - 1)).flat_map(|i| [(i, i + 1), (i, i + GW)]) {
                let steps: f64 = own.iter().map(|o| (o[i].0 + o[i].1 - o[j].0 - o[j].1).abs() + (o[i].1 - o[j].1).abs()).sum();
                assert!((v[i] - v[j]).abs() <= steps * 1.01 + 1e-12, "between {i} and {j}: {} for {steps}", (v[i] - v[j]).abs());
            }
        }
    }

    /// Protects a cone's place on another's flank: it rises from there by its own height less the share of the room that is taken, also where it is no higher than the flank itself, which the higher of the two surfaces would swallow.
    /// MUTATION: `join` as `a.max(b)`; red.
    #[test]
    fn a_cone_on_a_flank_rises_from_it() {
        let big = || filled(cone(S, (60.0, 45.0, 40.0), 0.45, 100.0, false));
        let small = || filled(cone(S, (72.0, 45.0, 12.0), 0.2, 100.0, false));
        let i = 45 * GW + 72;
        let (flank, own, both) = (pile(&[big()])[i], pile(&[small()])[i], pile(&[big(), small()])[i]);
        assert!(flank > 0.17 && own > 0.14 && own < flank, "premise: a cone of {own} on a flank of {flank}");
        assert!((both - flank - own * (1.0 - flank / 0.49)).abs() < 1e-12, "{both}");
        assert!(both - flank > 0.08, "it rises by {}", both - flank);
    }

    /// Protects the craters: on a neighbour's flank a crater and a caldera are as deep as on the plain, whichever volcano is older, and a caldera cuts into the cone it lies in. MUTATION: the hollow as 0 in `at`; red.
    #[test]
    fn craters_stay_open_and_a_caldera_cuts_its_neighbour() {
        for (years, other) in [(100.0, 200.0), (200.0, 100.0)] {
            for caldera in [false, true] {
                let (big, new) = (|| cone(S, (60.0, 45.0, 40.0), 0.45, years, false), || cone(S, (70.0, 45.0, 25.0), 0.3, other, caldera));
                let (open, full, without) = (pile(&[big(), new()]), pile(&[big(), filled(new())]), pile(&[big()]));
                let (i, own) = (45 * GW + 70, 0.3 * if caldera { 0.35 } else { 0.08 });
                assert!((full[i] - open[i] - own).abs() < 1e-12, "caldera {caldera}: {} deep of {own}", full[i] - open[i]);
                assert_eq!(open[i] < without[i], caldera, "the floor at {} and the flank at {}", open[i], without[i]);
            }
        }
    }

    /// Protects scoria cones: on stratocones or shields near their limit one rises by its own thickness, crater and all. MUTATION: the scoria cones joined with the others in the shields' room; red.
    #[test]
    fn a_scoria_cone_counts_from_the_flank_it_stands_on() {
        for (big, h) in [(S, 0.49), (H, 1.02)] {
            let under = [cone(big, (60.0, 45.0, 40.0), h, 100.0, false), cone(big, (64.0, 45.0, 38.0), 0.4, 100.0, false)];
            let scoria = || [cone(C, (70.0, 48.0, 6.0), 0.07, 900.0, true)];
            let (on, alone) = (pile_on(&under, &scoria()), pile(&scoria()));
            assert!(on.iter().zip(&alone).all(|(o, a)| (o - a).abs() < 1e-12));
            assert!(alone.iter().fold(0.0f64, |m, v| m.max(*v)) > 0.03, "premise: it stands");
        }
    }

    /// Protects [`change`]: what comes on top of the volcanoes that stay is the whole pile less theirs, a cell once, and nothing where it does not reach. MUTATIONS: `stay` laid on one side only; the row not cleared; red.
    #[test]
    fn what_comes_on_top_is_the_whole_less_what_stood() {
        for mut g in groups(&[S, C, H]) {
            let whole = pile(&g);
            let new = g.split_off(g.len() / 2);
            let (stood, on) = (pile(&g), pile_on(&g, &new));
            let covered = |i: usize| new.iter().any(|c| js_hypot((i % GW) as f64 - c.cx, (i / GW) as f64 - c.cy) <= c.r);
            for i in 0..GW * GH {
                let want = if covered(i) { whole[i] - stood[i] } else { 0.0 };
                assert!((on[i] - want).abs() < 1e-12, "cell {i}: {} for {want}", on[i]);
            }
        }
    }
}
