//! R1.5 OG-11d: a user's edits of generated **lake** labels follow their lake.
//!
//! An edit is filed under the label's [`auto_key`], `class|name|x|y`, and lake names are dealt out in the order of size. So
//! a change in how the lakes are counted, or in the lakes themselves, gives the same lake another name and would leave the
//! edit on no label. What stays is the place: before each labelling run [`LabelBridge::follow_lakes`] files such an edit
//! again under the label of the lake it stands on.

use super::{auto_key, AutoOverride, LabelBridge, LabelClass, MapLabel};
use cartalith_civ::labels::{lake_cells, lake_names, LabelCandidate, CELL_CENTRE};
use std::collections::{BTreeSet, HashSet};

/// How many more lake names than this run dealt out are searched for the name in an edit's key. An older count of the same
/// world can have had more lakes (a lower sea, a lake in two parts); an edit under a name past these is kept and listed as
/// one without a place. A labelled judgement: the twenty planets measured for OG-11d have 7 to 53 named lakes, and the list
/// searched is twice the run's plus this.
const NAMES_SPARE: usize = 64;

/// A generated lake label's key taken apart: its name and its anchor. `None` for another class or form.
fn lake_key(key: &str) -> Option<(&str, f64, f64)> {
    let mut p = key.strip_prefix(LabelClass::Water.key())?.strip_prefix('|')?.rsplitn(3, '|');
    let (y, x, name) = (p.next()?, p.next()?, p.next()?);
    Some((name, x.parse().ok()?, y.parse().ok()?))
}

/// The cell under the label anchor `(x, y)`, as `labels::lake_label_anchors` finds it. `None` off the map.
fn cell_at(x: f64, y: f64, gw: usize, gh: usize) -> Option<usize> {
    let (cx, cy) = ((x - CELL_CENTRE).round(), (y - CELL_CENTRE).round());
    (cx >= 0.0 && cy >= 0.0 && (cx as usize) < gw && (cy as usize) < gh).then(|| cy as usize * gw + cx as usize)
}

impl LabelBridge {
    /// Files each edit and each lock of a lake label that `candidates` (the run about to be placed) no longer has under
    /// the label of **the lake it stands on**: the label at the same spot, else the nearest one on that same body of
    /// `water` that has none yet. A name the user typed is kept; one they never changed becomes the lake's name now, and
    /// a label they never moved stands where the lake's label stands now.
    ///
    /// Where two edits claim one label (the two halves' of a lake that lies whole now), the one with a typed name goes
    /// first, then the larger half's; the other stays filed as it was. So does an edit whose lake is gone, and
    /// `WorldGen::regenerate_unfitted` lists both. Must never file an edit on another lake, over another edit, or for a
    /// river: a river's label is of the same class and ends in a lake often enough, so the key must hold a lake's name
    /// (`labels::lake_names`). `wrap` and `style` as this run's lakes were counted and named.
    pub fn follow_lakes(&mut self, candidates: &[LabelCandidate], water: &[u8], (gw, gh): (usize, usize), wrap: bool, style: Option<&cartalith_civ::name_style::NameStyle>) {
        let rows: Vec<MapLabel> = candidates
            .iter()
            .filter(|c| c.class == LabelClass::Water)
            .map(|c| {
                let mut lb = MapLabel::new(c.x, c.y, c.name.clone());
                lb.class = c.class;
                lb
            })
            .collect();
        let live: HashSet<String> = rows.iter().map(auto_key).collect();
        let lost: BTreeSet<String> = self.overrides.keys().chain(self.style.locks.keys()).filter(|k| !live.contains(*k) && lake_key(k).is_some()).cloned().collect();
        if lost.is_empty() {
            return;
        }
        let names = lake_names(2 * rows.len() + NAMES_SPARE, style);
        let spot = |x: f64, y: f64| format!("{x:.2}|{y:.2}");
        let mut todo = Vec::new();
        for key in &lost {
            let Some((name, x, y)) = lake_key(key) else { continue };
            let Some(rank) = names.iter().position(|n| n == name) else { continue };
            let Some(cell) = cell_at(x, y, gw, gh).filter(|&i| water[i] == 2) else { continue };
            let body = lake_cells(water, gw, gh, cell, wrap);
            let mut here: Vec<&MapLabel> = rows.iter().filter(|r| cell_at(r.x, r.y, gw, gh).is_some_and(|i| body.binary_search(&i).is_ok())).collect();
            let far = |r: &MapLabel| (r.x - x).powi(2) + (r.y - y).powi(2);
            here.sort_by(|a, b| far(a).total_cmp(&far(b)));
            let elsewhere = here.first().is_none_or(|r| spot(r.x, r.y) != spot(x, y));
            let untyped = self.overrides.get(key).is_none_or(|o| o.label.name == name);
            todo.push(((elsewhere, untyped, rank), key, name, spot(x, y), here));
        }
        todo.sort_by_key(|t| t.0);
        for (_, key, name, was, here) in todo {
            if let Some(r) = here.iter().find(|r| !self.overrides.contains_key(&auto_key(r)))
                && let Some(mut o) = self.overrides.remove(key)
            {
                if o.label.name == name {
                    o.label.name.clone_from(&r.name);
                }
                if spot(o.label.x, o.label.y) == was {
                    (o.label.x, o.label.y) = (r.x, r.y);
                }
                self.overrides.insert(auto_key(r), o);
            }
            if let Some(r) = here.iter().find(|r| !self.style.locks.contains_key(&auto_key(r)))
                && let Some(at) = self.style.locks.remove(key)
            {
                self.style.locks.insert(auto_key(r), at);
            }
        }
    }

    /// The generated labels that name one lake with the label `key`, itself left out: the other side of a lake over the
    /// date line. Lake names are unique, so the class and the generated name say it. Empty for every other label.
    fn other_parts(&self, key: &str) -> Vec<MapLabel> {
        let rows = || self.generated.iter().flat_map(|g| g.labels.iter()).filter(|l| l.class == LabelClass::Water);
        let Some(base) = rows().find(|l| auto_key(l) == key) else { return Vec::new() };
        rows().filter(|l| l.name == base.name && auto_key(l) != key).cloned().collect()
    }

    /// The user gave the lake label `key` the name `now` where it read `was`: the lake's other labels that read `was` too
    /// read `now`. One that the user named apart keeps its own name. Nothing for any other label.
    pub(super) fn name_other_parts(&mut self, key: &str, was: &str, now: &str) {
        for part in self.other_parts(key) {
            let k = auto_key(&part);
            if self.overrides.get(&k).map_or(&part.name, |o| &o.label.name) == was {
                self.overrides.entry(k.clone()).or_insert_with(|| AutoOverride { label: part, hidden: false }).label.name = now.to_string();
                self.auto_prune(&k);
            }
        }
    }

    /// After a run: a lake over the date line whose one label carries a name the user typed (filed there by
    /// [`Self::follow_lakes`], or typed while the other was not on the map) shows it on its other labels as well.
    pub fn share_lake_names(&mut self) {
        let typed: Vec<(String, String, String)> = (self.generated.iter().flat_map(|g| g.labels.iter()))
            .filter(|l| l.class == LabelClass::Water)
            .filter_map(|l| self.overrides.get(&auto_key(l)).filter(|o| o.label.name != l.name).map(|o| (auto_key(l), l.name.clone(), o.label.name.clone())))
            .collect();
        for (key, was, now) in typed {
            self.name_other_parts(&key, &was, &now);
        }
    }
}

/// Tests of the edits that follow a lake: small water grids, the run made by the shipped sweep and pass.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_civ::labels::{label_candidates, LabelWorld};

    /// The grid of every test here.
    const GW: usize = 40;
    /// See [`GW`].
    const GH: usize = 20;

    /// A water grid with a lake at each `(row, columns)`.
    fn water(lakes: &[(usize, std::ops::Range<usize>)]) -> Vec<u8> {
        let mut w = vec![0u8; GW * GH];
        for (y, xs) in lakes {
            xs.clone().for_each(|x| w[y * GW + x] = 2);
        }
        w
    }

    /// A lake over the date line (9 west, 6 east) and three lakes of 12, 8 and 5.
    fn planet() -> Vec<u8> {
        water(&[(2, 0..9), (2, 34..40), (6, 10..22), (10, 10..18), (14, 10..15)])
    }

    /// One labelling run as `labels_generate` makes it, nothing culled.
    fn run(b: &mut LabelBridge, w: &[u8], wrap: bool) {
        b.gen_settings.cull = None;
        let c = label_candidates(&LabelWorld { water: Some(w), gw: GW, gh: GH, lake_min_cells: 1, lakes_wrap: wrap, ..Default::default() });
        b.follow_lakes(&c, w, (GW, GH), wrap, None);
        b.place(&c);
        b.share_lake_names();
    }

    /// The key of the generated label whose anchor is `(x, y)`.
    fn at(b: &LabelBridge, x: f64, y: f64) -> String {
        let g = b.generated.as_ref().unwrap();
        auto_key(g.labels.iter().find(|l| (l.x, l.y) == (x, y)).unwrap_or_else(|| panic!("no label at {x},{y}: {:?}", g.labels)))
    }

    /// The text the label at `(x, y)` shows and whether it is hidden.
    fn shown(b: &LabelBridge, x: f64, y: f64) -> (String, bool) {
        let key = at(b, x, y);
        b.auto_all().find(|(k, ..)| *k == key).map(|(_, l, h)| (l.name.clone(), h)).unwrap()
    }

    /// Protects: the edits of an older project survive the new count, each on its own lake, though every name shifts by it.
    /// MUTATIONS: `follow_lakes` not called; the nearest label of all lakes (`body` left out); `water[i] == 2` left out;
    /// the typed name overwritten; the lock left behind.
    #[test]
    fn edits_of_an_older_project_stay_on_their_lakes() {
        let w = planet();
        let mut b = LabelBridge::new();
        run(&mut b, &w, false);
        let old = b.generated.clone().unwrap().labels;
        let k = at(&b, 12.5, 14.5); // the lake of 5: hidden, never renamed
        b.auto_edit(&k).unwrap().hidden = true;
        let k = at(&b, 16.0, 6.5); // the lake of 12: renamed, moved and locked
        let o = b.auto_edit(&k).unwrap();
        (o.label.name, o.label.x) = ("Mine".into(), 20.25);
        b.style.locks.insert(k, (20.25, 6.5));

        run(&mut b, &w, true);
        let now = b.generated.clone().unwrap().labels;
        assert!(old.iter().filter(|o| now.iter().any(|n| (n.x, n.y) == (o.x, o.y) && n.name != o.name)).count() >= 3, "premise: names shift");
        assert_eq!(shown(&b, 16.0, 6.5), ("Mine".into(), false));
        let gen_name = |x: f64, y: f64| now.iter().find(|l| (l.x, l.y) == (x, y)).unwrap().name.clone();
        assert_eq!(shown(&b, 12.5, 14.5), (gen_name(12.5, 14.5), true), "hidden, under the name the lake has now");
        assert_eq!(b.overrides[&at(&b, 16.0, 6.5)].label.x, 20.25);
        assert_eq!(b.style.locks.get(&at(&b, 16.0, 6.5)), Some(&(20.25, 6.5)));
        assert_eq!((b.overrides.len(), b.style.locks.len()), (2, 1));
        let before = (b.overrides.clone(), b.style.locks.clone());
        run(&mut b, &w, true);
        assert_eq!((b.overrides, b.style.locks), before, "a second run moves nothing");
    }

    /// Protects: an edit whose lake is gone, or that is a river's, is left as it was, never put on another lake; and a
    /// lake of another shape keeps its edit while the place is still its water. MUTATIONS: as the test above; the search in
    /// `lake_names` left out.
    #[test]
    fn an_edit_without_its_lake_waits() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), true);
        let gone = at(&b, 12.5, 14.5);
        b.auto_edit(&gone).unwrap().label.name = "Gone".into();
        b.auto_edit(&at(&b, 14.0, 10.5)).unwrap().label.name = "Changed".into();
        let river = "water|Ouse|16.50|6.50".to_string();
        b.overrides.insert(river.clone(), AutoOverride { label: MapLabel::new(16.5, 6.5, "Bee"), hidden: false });

        run(&mut b, &water(&[(2, 0..9), (2, 34..40), (6, 10..22), (10, 13..29), (8, 13..15), (15, 10..15)]), true);
        assert_eq!(shown(&b, 21.0, 10.5).0, "Changed", "its own lake's label, though the small lake's at 14, 8.5 is nearer");
        assert!(b.overrides.contains_key(&gone) && b.overrides.contains_key(&river));
        assert_eq!(b.overrides.len(), 3);
        let texts: Vec<String> = b.auto_all().map(|(_, l, _)| l.name.clone()).collect();
        assert!(!texts.iter().any(|t| t == "Gone" || t == "Bee"), "{texts:?}");
    }

    /// Protects: the two halves of an older lake, lying whole after a turn, give their edits to the one label: the typed
    /// name first, the other kept and not shown; an unmoved label takes the new anchor. And turned back, the name is on
    /// both sides. MUTATIONS: `untyped` left out of the order; the unmoved label's place kept; `share_lake_names` empty.
    #[test]
    fn a_turned_lake_keeps_its_name() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), false);
        let (west, east) = (at(&b, 4.5, 2.5), at(&b, 37.0, 2.5));
        b.auto_edit(&west).unwrap().label.size = 40.0;
        b.auto_edit(&east).unwrap().label.name = "Sea of Glass".into();
        // Turned by 20 columns, as `regen_turn` turns the edits' keys and places.
        let turned = water(&[(2, 14..29), (6, 30..40), (6, 0..2), (10, 30..38), (14, 30..35)]);
        for (k, dx) in [(&west, 20.0), (&east, -20.0)] {
            let mut o = b.overrides.remove(k).unwrap();
            o.label.x += dx;
            let (name, x, y) = lake_key(k).unwrap();
            b.overrides.insert(format!("water|{name}|{:.2}|{y:.2}", x + dx), o);
        }
        run(&mut b, &turned, true);
        assert_eq!(shown(&b, 21.5, 2.5).0, "Sea of Glass");
        assert_eq!(b.overrides[&at(&b, 21.5, 2.5)].label.x, 21.5);
        assert_eq!(b.overrides.len(), 2, "the other half's edit is kept");

        let mut b = LabelBridge::new();
        run(&mut b, &turned, true);
        b.auto_edit(&at(&b, 21.5, 2.5)).unwrap().label.name = "Sea of Glass".into();
        let (k, mut o) = b.overrides.pop_first().unwrap();
        o.label.x = 1.5;
        b.overrides.insert(k.replace("|21.50|", "|1.50|"), o);
        run(&mut b, &planet(), true);
        assert_eq!((shown(&b, 4.5, 2.5).0, shown(&b, 37.0, 2.5).0), ("Sea of Glass".into(), "Sea of Glass".into()));
    }

    /// Protects: a rename reaches both labels of a lake over the date line and Reset takes it off both; a side the user
    /// named apart keeps its name, and no other lake is touched. MUTATIONS: `name_other_parts` empty; its `== was` left out.
    #[test]
    fn a_rename_reaches_both_sides_of_the_date_line() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), true);
        let (west, east) = (at(&b, 4.5, 2.5), at(&b, 37.0, 2.5));
        let name = shown(&b, 4.5, 2.5).0;
        assert_eq!(shown(&b, 37.0, 2.5).0, name, "one lake, one name");
        let rename = |b: &mut LabelBridge, key: &str, to: &str| {
            let was = std::mem::replace(&mut b.auto_edit(key).unwrap().label.name, to.to_string());
            b.name_other_parts(key, &was, to);
        };
        rename(&mut b, &west, "Mirror");
        assert_eq!(shown(&b, 37.0, 2.5).0, "Mirror");
        assert_eq!(b.overrides.len(), 2);
        assert!(b.auto_reset(&east));
        assert_eq!((shown(&b, 4.5, 2.5).0, b.overrides.len()), (name, 0));
        rename(&mut b, &west, "Mirror");
        b.auto_edit(&east).unwrap().label.name = "Apart".into();
        rename(&mut b, &west, "Glass");
        assert_eq!((shown(&b, 4.5, 2.5).0, shown(&b, 37.0, 2.5).0), ("Glass".into(), "Apart".into()));
    }
}
