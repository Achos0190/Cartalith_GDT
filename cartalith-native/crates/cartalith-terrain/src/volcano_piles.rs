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
//! What is joined is the volcano with its crater filled to the rim, and the hollows are cut out of the whole. So a caldera cuts whatever older cone it lies in, an older neighbour
//! cannot fill a crater, and since each hollow is less deep than its own cone is high, no cut reaches the ground the pile stands on.
//!
//! **Of the hollows of old volcanoes on a cell the deepest alone counts.** Collapses do add up under the ground, but between two of them lavas and domes fill the hole: some 5 km in 550 000 years at
//! Okataina, New Zealand, rifting included, and no such hole at the surface ("The integrated history of repeated caldera formation and infill at the Okataina Volcanic Centre", *J. Volcanol. Geotherm.
//! Res.* 2022, S0377027322000865). The hollows of young ones are joined by the rule of the cones, and with that one.
//!
//! **A young volcano stands on the floor of an old caldera and fills it by its share of the room**, as it fills all the rest of the room: old hollows are open by `1 - b / R` under `b` of young ones
//! ([`Part::under`]). Young is under [`CALDERA_MIN_YEARS`], too young for a caldera; an old one's collapse is older than that, so it cannot have cut a young cone.
//!
//! Both since 2026-12-28. Until then all hollows were joined and cut old and young alike: two or three calderas in one another made one hole of 2.7 to 2.9 km, its floor under the sea, and
//! a living cone in it had its crater down there too, in a lake (seeds 62041, 62328 and 75213), where Ruling CX item 6 keeps a living crater dry. (Without the height limit a cone laid down after
//! the ice, C-7, always stood whole on the floor.)
//!
//! # What it must never do
//!
//! - Depend on the order of the rows: the rule is the same whichever cone comes first (but for the rounding of an `f64`). Age has a part in the hollows only, by the volcanoes' own years.
//! - Limit the ground: only what the volcanoes add over the land they stand on. A volcano on a range may stand as high over the sea as the two together.
//! - Move a row, a mark (`volcanic_field`) or a draw.

use crate::volcano_age::weathering_of;
use crate::volcano_attr::years;
use crate::volcano_kinds::{column, stamped_shape, CALDERA_MIN_YEARS};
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
    /// Whether its hollow is an old one ([`is_old`]).
    pub(crate) old: bool,
}

/// Whether the hollow of a volcano of `years` counts as an old one (the module's *Craters*): from the age on at which a stratocone has its caldera.
pub(crate) fn is_old(years: f64) -> bool {
    years >= CALDERA_MIN_YEARS
}

impl Cone {
    /// The volcano of the row `e` as it was stamped: worn by its own years where the stamps were (`aged`), its gullies by kind with `gully_cell_km`. `None` for a row without a
    /// kind, whose shape is not known.
    pub(crate) fn of(e: &PlacedEdifice, aged: bool, gully_cell_km: Option<f64>) -> Option<Cone> {
        let (kind, shape) = (e.kind?, stamped_shape(e)?);
        let worn = weathering_of(e).filter(|_| aged);
        Some(Cone { kind, cx: e.cx, cy: e.cy, r: e.r, old: is_old(years(e)), profile: stamped_edifice(shape, kind, worn, gully_cell_km, e.h, e.r, e.cx, e.cy, e.age) })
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

/// The volcanoes of one kind on one cell, joined: their height with the craters filled, all of them and the young ones alone, and the hollows of the young and of the old.
#[derive(Clone, Copy, Default)]
struct Part {
    filled: f64,
    built: f64,
    young: f64,
    old: f64,
}

impl Part {
    fn join(self, o: Part, room: f64) -> Part {
        Part { filled: join(self.filled, o.filled, room), built: join(self.built, o.built, room), young: join(self.young, o.young, room), old: self.old.max(o.old) }
    }

    /// What the young ones of `over` leave open of the old hollow: they stand on its floor and fill it by their share of the `room`, as they fill all the rest of it ([`join`]).
    fn under(self, over: Part, room: f64) -> Part {
        Part { old: self.old * (1.0 - over.built / room), ..self }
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
    /// One volcano more: `c`, which has this thickness here and this hollow ([`Cone::at`]).
    fn add(&mut self, c: &Cone, (thick, hollow): (f64, f64), room: &Room) {
        let (part, room) = match c.kind {
            EdificeKind::Cinder => (&mut self.cinder, room.cinder),
            EdificeKind::Strato => (&mut self.strato, room.strato),
            // S8 stamps no other kind.
            _ => (&mut self.shield, room.shield),
        };
        let filled = thick + hollow;
        *part = part.join(if c.old { Part { filled, old: hollow, ..Part::default() } } else { Part { filled, built: filled, young: hollow, old: 0.0 } }, room);
        (self.cones, self.alone) = (self.cones + 1, thick);
    }

    /// What they add to the ground together. One alone adds its own thickness, to the bit.
    fn height(&self, room: &Room) -> f64 {
        if self.cones < 2 {
            return self.alone;
        }
        self.strato.join(self.shield, room.shield).filled + self.cinder.filled - self.hollow(room)
    }

    /// How deep all the hollows on the cell cut together.
    fn hollow(&self, room: &Room) -> f64 {
        let strato = self.strato.under(self.strato, room.strato).under(self.shield, room.shield);
        let shield = self.shield.under(self.shield, room.shield).under(self.strato, room.shield);
        let (big, cinder) = (strato.join(shield, room.shield), self.cinder.under(self.cinder, room.cinder));
        join(big.old, big.young, room.shield) + join(cinder.old, cinder.young, room.cinder)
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
                c.row(y, gw, wrap).for_each(|(x, at, t)| row[x][side].add(c, c.at(at, y, t), &room));
            }
        }
        for c in stay {
            for (x, at, t) in c.row(y, gw, wrap) {
                if touched(&row[x]) {
                    let one = c.at(at, y, t);
                    row[x].iter_mut().for_each(|p| p.add(c, one, &room));
                }
            }
        }
        for (x, cell) in row.iter_mut().enumerate().filter(|(_, c)| touched(c)) {
            let [b, a] = std::mem::take(cell);
            f(y * gw + x, a.height(&room) - b.height(&room), a.hollow(&room) > b.hollow(&room));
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
        one.add(&cone(S, (0.0, 0.0, 9.0), 0.04, 5e4, true), (0.1, 0.7), &room);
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

    /// Protects the module's rule for old hollows: where the calderas of three old stratocones lie in one another the hole is as deep as the deepest of them on every cell, not deeper;
    /// scoria cones' and shields' old craters likewise. MUTATIONS: `self.old.max(o.old)` as `join(self.old, o.old, room)`, and as `o.old` (the last one's); red.
    #[test]
    fn old_calderas_in_one_another_do_not_add_up() {
        for (kind, h) in [(S, 0.45), (H, 0.9), (C, 0.07)] {
            let cones = || [((60.0, 45.0, 40.0), h, 6e5), ((58.0, 46.0, 33.0), 0.8 * h, 1.4e5), ((61.0, 43.0, 26.0), 0.6 * h, 5e5)].map(|(at, h, years)| cone(kind, at, h, years, true));
            let (open, full) = (pile(&cones()), pile(&cones().map(filled)));
            let mut deepest = [[0.0f64; 2]; GW * GH];
            for c in cones() {
                (0..GH).for_each(|y| c.row(y, GW, false).for_each(|(x, at, t)| {
                    let (own, d) = (c.at(at, y, t).1, &mut deepest[y * GW + x]);
                    *d = [d[0].max(own), d[1] + own];
                }));
            }
            assert!(deepest.iter().any(|d| d[1] > 1.5 * d[0]), "premise: {kind:?}, they lie in one another");
            for (i, d) in deepest.iter().enumerate() {
                assert!((full[i] - open[i] - d[0]).abs() < 1e-12, "{kind:?}, cell {i}: {} deep, the deepest is {}", full[i] - open[i], d[0]);
            }
        }
    }

    /// Protects the module's rule for a young cone in an old caldera: it rises from the caldera's floor by its own height less the share of the room that the old volcano has taken, a young
    /// stratocone or shield in either's and a scoria cone in another's crater, while an old cone in one is cut by it. MUTATIONS, in `Pile::hollow`: any of the five `under` left out; `room.strato` as
    /// `room.shield`; `1.0 - over.built / room` as `1.0 - over.filled / room` in `under`; red.
    #[test]
    fn a_young_cone_stands_on_the_floor_of_an_old_caldera() {
        for (old, h, young, own, r) in [(S, 0.4, S, 0.3, 0.49), (H, 0.9, S, 0.3, 1.02), (S, 0.4, H, 0.6, 1.02), (H, 0.9, H, 0.6, 1.02), (C, 0.06, C, 0.045, 0.0424)] {
            // Not much older than a caldera has to be: a scoria cone's crater is all but gone at 500 000 years.
            let under = || cone(old, (60.0, 45.0, 40.0), h, 2e4, true);
            let on = |years| filled(cone(young, (62.0, 45.0, 30.0), own, years, false));
            let (floor, both, buried) = (pile(&[under()]), pile(&[under(), on(100.0)]), pile(&[under(), on(2e4)]));
            let vent = 45 * GW + 60;
            assert!(pile(&[filled(under())])[vent] - floor[vent] > 0.02 * h, "premise: a caldera");
            for (y, (x, at, t)) in (0..GH).flat_map(|y| on(100.0).row(y, GW, false).map(move |c| (y, c)).collect::<Vec<_>>()) {
                let (i, alone) = (y * GW + x, on(100.0).at(at, y, t).0);
                assert!((both[i] - floor[i] - alone * (1.0 - floor[i] / r)).abs() < 1e-12, "{young:?} on {old:?}, cell {i}: {} on a floor of {}", both[i], floor[i]);
            }
            assert!(buried[vent] < both[vent] - 0.01 * h, "{young:?} on {old:?}: an old one stands {} high, a young one {}", buried[vent], both[vent]);
        }
    }

    /// Protects Ruling CX item 6 on the group that broke it (seed 62041 at half its size): on a sea floor 2 800 m deep three old stratocones with calderas, one in the other, and two young
    /// ones on them. The crater of the living one stands over the sea with all its cells, so no water can close over it, and it is still a crater, not drowned in the caldera's floor.
    /// MUTATIONS: `self.old.max(o.old)` as `join(self.old, o.old, room)` and `under` as `self`: a floor under the sea; `years >= CALDERA_MIN_YEARS` as `years >= 0.0`: no crater; red.
    #[test]
    fn a_living_cone_in_old_calderas_has_its_crater_over_the_sea() {
        const SEA: f64 = 0.28;
        let group = |living: fn(Cone) -> Cone| {
            pile(&[
                cone(S, (65.0, 46.0, 39.0), 0.4521, 653_614.0, true),
                cone(S, (57.5, 47.5, 32.0), 0.3727, 139_194.0, true),
                cone(S, (58.0, 40.5, 26.0), 0.2650, 547_764.0, true),
                cone(S, (64.0, 40.0, 33.0), 0.2579, 60.0, false),
                living(cone(S, (60.0, 45.0, 30.0), 0.1679, 30.0, false)),
            ])
        };
        let (open, full) = (group(|c| c), group(filled));
        // Its rim lies at a tenth of its radius, 3 cells from its vent.
        let crater = (0..GW * GH).filter(|i| js_hypot((i % GW) as f64 - 60.0, (i / GW) as f64 - 45.0) < 3.0);
        let low = crater.map(|i| open[i]).fold(f64::MAX, f64::min);
        assert!(low > SEA, "the crater's floor lies {} m over the sea", (low - SEA) * 1e4);
        // 0.08 of its height, 134 m, less the share of the room that the caldera under it has taken.
        let vent = 45 * GW + 60;
        assert!((0.009..0.01343).contains(&(full[vent] - open[vent])), "its crater is {} m deep", (full[vent] - open[vent]) * 1e4);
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
