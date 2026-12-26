//! R1.5 OG-11d: a user's edits of generated **lake** labels stay with their lake.
//!
//! An edit is filed under the key the label had when the user made it ([`auto_key`], `class|name|x|y`): its **origin**, the
//! place and the lake it was given to. Lake names are dealt out in the order of size, so a change in how the lakes are
//! counted, or in the lakes themselves, gives the same lake another name and another key. **The stored edit is never filed
//! again.** What each label shows is worked out from the origins, after every labelling run and every change of an edit
//! ([`LabelBridge::settle_lakes`]), and never saved. So two lakes that run together and part again have their own edits again.

use super::{auto_key, set_text, AutoOverride, LabelBridge, LabelClass, MapLabel};
use cartalith_civ::labels::{lake_cells, lake_names, LabelCandidate, CELL_CENTRE};
use cartalith_civ::name_style::NameStyle;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// How many more lake names than twice this run's are searched for the name in an edit's key. An older count of the same
/// world can have had more lakes (a lower sea, a lake in two parts); an edit under a name past these is kept and listed as
/// one without a place. A labelled judgement: the twenty planets measured for OG-11d have 7 to 53 named lakes.
const NAMES_SPARE: usize = 64;

/// The place part of a key, as [`auto_key`] writes it: two labels with one spot stand on one place.
fn spot(x: f64, y: f64) -> String {
    format!("{x:.2}|{y:.2}")
}

/// A generated lake label's key taken apart: its name and its anchor. `None` for another class or form.
fn lake_key(key: &str) -> Option<(&str, f64, f64)> {
    let mut p = key.strip_prefix(LabelClass::Water.key())?.strip_prefix('|')?.rsplitn(3, '|');
    let (y, x, name) = (p.next()?, p.next()?, p.next()?);
    Some((name, x.parse().ok()?, y.parse().ok()?))
}

/// Whether the edit filed under `key` holds a name the user typed, not the one the generator gave there.
fn typed(key: &str, o: &AutoOverride) -> bool {
    lake_key(key).is_some_and(|(name, ..)| o.label.name != name)
}

/// Whether the edit filed under `key` is what [`LabelBridge::reset_lake`] leaves on one side of a lake whose other side has a
/// name: no change of the user's, but "this side has the generator's name".
fn plain_side(key: &str, o: &AutoOverride) -> bool {
    !o.hidden && !typed(key, o) && lake_key(key).is_some_and(|(_, x, y)| o.quiet.is_some_and(|q| spot(q.0, q.1) == spot(x, y)))
}

/// The lakes of the last labelling run and what their labels show.
pub struct Lakes {
    /// The water the run named, `gw` cells wide and `gh` high, counted over the date line with `wrap`.
    water: Arc<[u8]>,
    gw: usize,
    gh: usize,
    wrap: bool,
    /// A label for each visible part of each lake, those the cull left out too. The parts of one lake have one name.
    rows: Vec<MapLabel>,
    /// The names the lakes of this world can have had, with their rank.
    names: HashMap<String, usize>,
    /// The nearest row on the lake an origin stands on, as asked for so far; `None`: its lake is gone.
    homes: BTreeMap<String, Option<usize>>,
    /// Whether an origin and a point are on one lake, as asked for so far.
    together: BTreeMap<(String, String), bool>,
    /// By a row's key: what its label shows, and the origin of the edit it has of its own (`None`: only the name typed on
    /// the lake's other side).
    shown: BTreeMap<String, (Option<String>, AutoOverride)>,
    /// By a row's key: where it is locked.
    locked: BTreeMap<String, (f64, f64)>,
    /// The origins of the edits that no label shows, each with the row it would be on, `None` when its lake is gone.
    waiting: Vec<(String, Option<usize>)>,
}

/// Where an origin's edit goes.
struct Claim {
    row: usize,
    /// The row has this very key: what the builds before OG-11d went by.
    same_key: bool,
    /// The row stands on this very place.
    same_spot: bool,
    /// The rank of the origin's name: a larger lake's is lower.
    rank: usize,
}

impl Lakes {
    /// The cell under the label anchor `(x, y)`, as `labels::lake_label_anchors` finds it. `None` off the map.
    fn cell_at(&self, x: f64, y: f64) -> Option<usize> {
        let (cx, cy) = ((x - CELL_CENTRE).round(), (y - CELL_CENTRE).round());
        (cx >= 0.0 && cy >= 0.0 && (cx as usize) < self.gw && (cy as usize) < self.gh).then(|| cy as usize * self.gw + cx as usize)
    }

    /// The cells of the lake under `(x, y)`, ascending; empty on land.
    fn body(&self, x: f64, y: f64) -> Vec<usize> {
        let cell = self.cell_at(x, y).filter(|&i| self.water[i] == 2);
        cell.map_or_else(Vec::new, |i| lake_cells(&self.water, self.gw, self.gh, i, self.wrap))
    }

    /// The row with this key.
    fn row(&self, key: &str) -> Option<usize> {
        self.rows.iter().position(|r| auto_key(r) == key)
    }

    /// Whether `key` certainly names a lake of this world: a river's label is of the same class, and often ends in a lake.
    fn is_lake(&self, key: &str) -> bool {
        lake_key(key).is_some_and(|(name, ..)| self.names.contains_key(name)) || self.row(key).is_some()
    }

    /// Where the edit or lock with this origin goes: a label of **the lake it stands on**, never of another. `None` when that
    /// lake is gone or has no label.
    fn claim(&mut self, key: &str) -> Option<Claim> {
        let (name, x, y) = lake_key(key)?;
        // A name of none of this world's lakes is a lock's made under another name style: `settle_lakes` asks for no such edit.
        let rank = self.names.get(name).copied().unwrap_or(usize::MAX);
        if let Some(row) = self.row(key) {
            return Some(Claim { row, same_key: true, same_spot: true, rank });
        }
        let at = spot(x, y);
        if let Some(row) = self.rows.iter().position(|r| spot(r.x, r.y) == at) {
            return Some(Claim { row, same_key: false, same_spot: true, rank });
        }
        if !self.homes.contains_key(key) {
            let body = self.body(x, y);
            let far = |i: usize| (self.rows[i].x - x).powi(2) + (self.rows[i].y - y).powi(2);
            let on = |i: &usize| self.cell_at(self.rows[*i].x, self.rows[*i].y).is_some_and(|c| body.binary_search(&c).is_ok());
            let home = (0..self.rows.len()).filter(on).min_by(|&a, &b| far(a).total_cmp(&far(b)));
            self.homes.insert(key.to_string(), home);
        }
        self.homes[key].map(|row| Claim { row, same_key: false, same_spot: false, rank })
    }

    /// Whether the point `q` is on the lake the origin `key` stands on.
    fn holds(&mut self, key: &str, q: (f64, f64)) -> bool {
        let id = (key.to_string(), spot(q.0, q.1));
        if let Some(&t) = self.together.get(&id) {
            return t;
        }
        let t = match (lake_key(key), self.cell_at(q.0, q.1)) {
            (Some((_, x, y)), Some(c)) => self.body(x, y).binary_search(&c).is_ok(),
            _ => false,
        };
        self.together.insert(id, t);
        t
    }

    /// The keys of the other labels of the lake that row `row` names.
    fn other_parts(&self, row: usize) -> Vec<String> {
        let one = |i: &usize| *i != row && self.rows[*i].name == self.rows[row].name;
        (0..self.rows.len()).filter(one).map(|i| auto_key(&self.rows[i])).collect()
    }
}

impl LabelBridge {
    /// Notes the lakes that `candidates` (this run's) name on `water`, or that the run names none (`water` `None`).
    /// [`Self::settle_lakes`] must follow. `wrap` and `style` as this run's lakes were counted and named.
    pub fn note_lakes(&mut self, candidates: &[LabelCandidate], water: Option<Arc<[u8]>>, (gw, gh): (usize, usize), wrap: bool, style: Option<&NameStyle>) {
        self.lakes = water.filter(|w| w.len() == gw * gh).map(|water| {
            let lakes = candidates.iter().filter(|c| c.class == LabelClass::Water);
            let rows: Vec<MapLabel> = lakes.map(|c| self.stamped(c.class, c.x, c.y, c.name.clone(), c.weight)).collect();
            let names = lake_names(2 * rows.len() + NAMES_SPARE, style).into_iter().enumerate().map(|(i, n)| (n, i)).collect();
            let (homes, together, shown, locked, waiting) = Default::default();
            Lakes { water, gw, gh, wrap, rows, names, homes, together, shown, locked, waiting }
        });
    }

    /// Works out what every lake label shows. To be called after each labelling run and each change of the edits or locks;
    /// until then the labels show what they did. Changes no stored edit and no stored lock.
    ///
    /// Each edit claims the nearest label of the lake its origin stands on. Where several claim one, the label's own key goes
    /// first (what the builds before did), then its own place, then a typed name, then the larger lake's; the others wait and
    /// are listed ([`Self::waiting_lake_edits`]). A name nobody typed is the lake's name now, and a label nobody moved stands
    /// where the lake's label stands now. A name typed on one side of the date line shows on a side that has none.
    pub fn settle_lakes(&mut self) {
        let Some(mut l) = self.lakes.take() else { return };
        (l.shown, l.locked, l.waiting) = Default::default();
        let mut claims = Vec::new();
        for (key, o) in &self.overrides {
            if !l.is_lake(key) {
                continue;
            }
            let Some(c) = l.claim(key) else {
                l.waiting.push((key.clone(), None));
                continue;
            };
            if !c.same_spot && o.quiet.is_some_and(|q| l.holds(key, q)) {
                l.waiting.push((key.clone(), Some(c.row)));
            } else {
                claims.push(((!c.same_key, !c.same_spot, !typed(key, o), c.rank), c.row, key, o));
            }
        }
        claims.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.2.cmp(b.2)));
        for (_, row, key, o) in claims {
            let r = &l.rows[row];
            let at = auto_key(r);
            if l.shown.contains_key(&at) {
                l.waiting.push((key.clone(), Some(row)));
                continue;
            }
            let mut now = o.clone();
            if !typed(key, o) {
                now.label.name.clone_from(&r.name);
            }
            if lake_key(key).is_some_and(|(_, x, y)| spot(x, y) == spot(o.label.x, o.label.y)) {
                (now.label.x, now.label.y) = (r.x, r.y);
            }
            now.label.weight = r.weight;
            l.shown.insert(at, (Some(key.clone()), now));
        }
        for i in 0..l.rows.len() {
            let (key, name) = (auto_key(&l.rows[i]), l.rows[i].name.clone());
            let typed_name = |k: &String| l.shown.get(k).map(|(_, o)| o.label.name.clone()).filter(|n| *n != name);
            let reset = l.shown.get(&key).is_some_and(|(k, o)| k.as_ref().is_some_and(|k| plain_side(k, o)));
            if reset || typed_name(&key).is_some() {
                continue;
            }
            if let Some(n) = l.other_parts(i).iter().find_map(typed_name) {
                let plain = (None, AutoOverride { label: l.rows[i].clone(), hidden: false, quiet: None });
                l.shown.entry(key).or_insert(plain).1.label.name = n;
            }
        }
        let mut locks = Vec::new();
        for (key, at) in &self.style.locks {
            if let Some(c) = l.claim(key) {
                locks.push(((!c.same_key, !c.same_spot, c.rank), c.row, *at));
            }
        }
        locks.sort_by_key(|k| k.0);
        for (_, row, at) in locks {
            let key = auto_key(&l.rows[row]);
            l.locked.entry(key).or_insert(at);
        }
        self.lakes = Some(l);
    }

    /// Whether `key` is a lake label of the last run.
    pub(super) fn is_lake_label(&self, key: &str) -> bool {
        self.lakes.as_ref().is_some_and(|l| l.row(key).is_some())
    }

    /// The edit the label `key` shows: a lake's as settled, any other label's as stored. `None` when it has none.
    pub fn edit_of(&self, key: &str) -> Option<&AutoOverride> {
        match self.lakes.as_ref().filter(|l| l.row(key).is_some()) {
            Some(l) => l.shown.get(key).map(|(_, o)| o),
            None => self.overrides.get(key),
        }
    }

    /// Where the label `key` is locked, a lake's as settled, any other label's as stored.
    pub fn lock_of(&self, key: &str) -> Option<(f64, f64)> {
        match self.lakes.as_ref().filter(|l| l.row(key).is_some()) {
            Some(l) => l.locked.get(key).copied(),
            None => self.style.locks.get(key).copied(),
        }
    }

    /// The keys of every stored lake lock, those of lakes this run does not have too. Rivers cannot be locked
    /// (`WorldGen::labels_generate`), so every lock of the class is a lake's.
    pub fn lake_locks(&self) -> Vec<String> {
        self.style.locks.keys().filter(|k| lake_key(k).is_some()).cloned().collect()
    }

    /// Whether `key` is an edit of a lake's label, which [`Self::waiting_lake_edits`] lists when no label shows it. `false`
    /// when the last run named no lakes, and for a name of another style than this run's.
    pub fn is_lake_edit(&self, key: &str) -> bool {
        self.lakes.as_ref().is_some_and(|l| l.is_lake(key))
    }

    /// The lake edits no label shows: the origin, the text it holds, and whether its lake is on this world (another edit has
    /// the label then, or the user reset it). Empty before a labelling run.
    pub fn waiting_lake_edits(&self) -> Vec<(&str, &str, bool)> {
        let all = self.lakes.iter().flat_map(|l| l.waiting.iter());
        all.filter_map(|(k, row)| self.overrides.get(k).filter(|o| !plain_side(k, o)).map(|o| (k.as_str(), o.label.name.as_str(), row.is_some()))).collect()
    }

    /// The stored edit behind the lake label `key`, made with this label as its origin when it shows none of its own.
    /// `None` when `key` is no lake label of this run.
    pub(super) fn lake_edit(&mut self, key: &str) -> Option<&mut AutoOverride> {
        let l = self.lakes.as_ref()?;
        let base = &l.rows[l.row(key)?];
        match l.shown.get(key).and_then(|(origin, _)| origin.as_ref()) {
            Some(origin) => self.overrides.get_mut(origin),
            None => Some(self.overrides.entry(key.to_string()).or_insert_with(|| AutoOverride { label: base.clone(), hidden: false, quiet: None })),
        }
    }

    /// The user typed `text` on the lake label `key`. The lake has one name, so the edit that holds the name now is changed,
    /// on whichever side of the date line it was made; a side the user named apart keeps its own. Nothing for another label.
    pub(super) fn rename_lake(&mut self, key: &str, text: &str) {
        let Some((l, row)) = self.lakes.as_ref().and_then(|l| Some((l, l.row(key)?))) else { return };
        let was = l.shown.get(key).map(|(_, o)| o.label.name.clone());
        let sides = std::iter::once(key.to_string()).chain(l.other_parts(row));
        let holds_it = |k: &String| self.overrides.get(k).is_some_and(|o| typed(k, o) && Some(&o.label.name) == was.as_ref());
        let named: Vec<String> = sides.filter_map(|k| l.shown.get(&k)?.0.clone()).filter(holds_it).collect();
        for k in &named {
            if let Some(o) = self.overrides.get_mut(k) {
                set_text(&mut o.label, text.to_string());
            }
        }
        if named.is_empty()
            && let Some(o) = self.lake_edit(key)
        {
            set_text(&mut o.label, text.to_string());
        }
        self.settle_lakes();
    }

    /// Reset of the lake label `key`: it shows the generator's name, place and look, and goes on doing so. The edit it showed
    /// is dropped, and so is that edit's name on the lake's other side. The other edits that stand on this lake are kept and
    /// wait ([`AutoOverride::quiet`]) until the lakes part. `false` when there was nothing to reset.
    pub(super) fn reset_lake(&mut self, key: &str) -> bool {
        let Some((l, row)) = self.lakes.as_ref().and_then(|l| Some((l, l.row(key)?))) else { return false };
        let Some((origin, o)) = l.shown.get(key) else { return false };
        let (base, text) = (l.rows[row].clone(), o.label.name.clone());
        let at = (base.x, base.y);
        let parts = l.other_parts(row);
        let sides: Vec<String> = parts.iter().filter_map(|k| l.shown.get(k)?.0.clone()).collect();
        let here = |r: &Option<usize>| r.is_some_and(|r| l.rows[r].name == l.rows[row].name);
        let (hush, origin): (Vec<String>, _) = (l.waiting.iter().filter(|w| here(&w.1)).map(|w| w.0.clone()).collect(), origin.clone());
        if let Some(k) = origin {
            self.overrides.remove(&k);
        }
        for k in &sides {
            if let (Some(o), Some((name, ..))) = (self.overrides.get_mut(k), lake_key(k))
                && o.label.name == text
            {
                o.label.name = name.to_string();
            }
        }
        for k in hush {
            // Of two edits on one spot under two names (a build before re-edited a label whose name had shifted) the hidden
            // one is an older state of the one just reset, and would come up in its place.
            let same_spot = lake_key(&k).is_some_and(|(_, x, y)| spot(x, y) == spot(at.0, at.1));
            if same_spot {
                self.overrides.remove(&k);
            } else if let Some(o) = self.overrides.get_mut(&k) {
                o.quiet = Some(at);
            }
        }
        self.settle_lakes();
        for k in parts {
            self.prune_lake(&k);
        }
        // The other side is named apart: without a mark this one would show that name now.
        if self.edit_of(key).is_some() {
            self.overrides.insert(key.to_string(), AutoOverride { label: base, hidden: false, quiet: Some(at) });
            self.settle_lakes();
        }
        true
    }

    /// Drops the edit of the lake label `key` when it says nothing any more. `true` if it did.
    pub(super) fn prune_lake(&mut self, key: &str) -> bool {
        let plain = self.lakes.as_ref().is_some_and(|l| {
            let base = l.row(key).map(|i| &l.rows[i]);
            l.shown.get(key).is_some_and(|(origin, o)| origin.as_ref().is_some_and(|k| !plain_side(k, o)) && !o.hidden && Some(&o.label) == base)
        });
        plain && self.reset_lake(key)
    }

    /// [`LabelBridge::restamp_class_sizes`] for the labels noted here.
    pub(super) fn restamp_lakes(&mut self) {
        let size = self.typography[LabelClass::Water.index()].size;
        self.lakes.iter_mut().flat_map(|l| l.rows.iter_mut()).for_each(|r| r.size = size);
    }
}

/// Tests of the edits that stay with their lake: small water grids, the run made by the shipped sweep and pass.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::regen_turn::Turn;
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
        b.note_lakes(&c, Some(Arc::from(w)), (GW, GH), wrap, None);
        b.settle_lakes();
        b.place(&c);
    }

    /// Hides, moves or sizes the label `key`, as the shell's calls do.
    fn change(b: &mut LabelBridge, key: &str, f: impl Fn(&mut AutoOverride)) {
        f(b.auto_edit(key).unwrap());
        b.settle_lakes();
    }

    /// The key of the generated label whose anchor is `(x, y)`.
    fn at(b: &LabelBridge, x: f64, y: f64) -> String {
        let g = b.generated.as_ref().unwrap();
        auto_key(g.labels.iter().find(|l| (l.x, l.y) == (x, y)).unwrap_or_else(|| panic!("no label at {x},{y}: {:?}", g.labels)))
    }

    /// The text the label at `(x, y)` shows.
    fn shown(b: &LabelBridge, x: f64, y: f64) -> String {
        let key = at(b, x, y);
        b.auto_all().find(|(k, ..)| *k == key).map(|(_, l, _)| l.name.clone()).unwrap()
    }

    /// The name the generator gave the label at `(x, y)`.
    fn given(b: &LabelBridge, x: f64, y: f64) -> String {
        lake_key(&at(b, x, y)).unwrap().0.to_string()
    }

    /// The texts of the waiting edits.
    fn waits(b: &LabelBridge) -> Vec<String> {
        b.waiting_lake_edits().iter().map(|w| w.1.to_string()).collect()
    }

    /// Protects: the edits of an older project survive the new count, each on its own lake, though the names shift, and the
    /// stored edits and locks are not touched by it. MUTATIONS: the row of the same spot left out of `claim` and `body`
    /// empty; a typed name overwritten; `lock_of` from the stored locks.
    #[test]
    fn edits_of_an_older_project_stay_on_their_lakes() {
        let w = planet();
        let mut b = LabelBridge::new();
        run(&mut b, &w, false);
        let old = b.generated.clone().unwrap().labels;
        let k = at(&b, 12.5, 14.5); // the lake of 5: hidden, never renamed
        change(&mut b, &k, |o| o.hidden = true);
        let k = at(&b, 16.0, 6.5); // the lake of 12: renamed, moved and locked
        b.rename_lake(&k, "Mine");
        change(&mut b, &k, |o| o.label.x = 20.25);
        b.style.locks.insert(k, (20.25, 6.5));
        let stored = (b.overrides.clone(), b.style.locks.clone());

        run(&mut b, &w, true);
        let now = b.generated.clone().unwrap().labels;
        assert!(old.iter().filter(|o| now.iter().any(|n| (n.x, n.y) == (o.x, o.y) && n.name != o.name)).count() >= 3, "premise: names shift");
        let mine = b.edit_of(&at(&b, 16.0, 6.5)).unwrap();
        assert_eq!((mine.label.name.as_str(), mine.label.x), ("Mine", 20.25));
        assert_eq!(b.lock_of(&at(&b, 16.0, 6.5)), Some((20.25, 6.5)));
        let hidden = b.edit_of(&at(&b, 12.5, 14.5)).unwrap();
        assert_eq!((hidden.hidden, hidden.label.name.clone()), (true, given(&b, 12.5, 14.5)), "hidden, under the name the lake has now");
        assert_eq!((&b.overrides, &b.style.locks), (&stored.0, &stored.1));
        assert!(waits(&b).is_empty());
        // Another name style: the key's name is no lake's of this world any more.
        let k = b.style.locks.pop_first().unwrap();
        b.style.locks.insert("water|Otherwise Mere|16.00|6.50".into(), k.1);
        run(&mut b, &w, true);
        assert_eq!(b.lock_of(&at(&b, 16.0, 6.5)), Some((20.25, 6.5)), "a lock holds under any name");
    }

    /// Protects: an edit whose lake is gone waits and is listed, a river's is not taken, and an edit goes to the label of its
    /// own lake, though another's is nearer. MUTATIONS: the `body` test of `claim` left out; `water[i] == 2` left out;
    /// the `is_lake` test of `settle_lakes` left out.
    #[test]
    fn an_edit_without_its_lake_waits() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), true);
        let (gone, changed) = (at(&b, 12.5, 14.5), at(&b, 14.0, 10.5));
        b.rename_lake(&gone, "Gone");
        b.rename_lake(&changed, "Changed");
        b.overrides.insert("water|Ouse|16.50|6.50".into(), AutoOverride { label: MapLabel::new(16.5, 6.5, "Bee"), hidden: false, quiet: None });

        run(&mut b, &water(&[(2, 0..9), (2, 34..40), (6, 10..22), (10, 13..29), (8, 13..15), (15, 10..15)]), true);
        assert_eq!(shown(&b, 21.0, 10.5), "Changed", "its own lake's label, though the small lake's at 14, 8.5 is nearer");
        assert_eq!(waits(&b), ["Gone"]);
        assert_eq!(b.auto_all().filter(|(_, l, _)| l.name == "Gone" || l.name == "Bee").count(), 0);
        run(&mut b, &planet(), true);
        assert_eq!((shown(&b, 12.5, 14.5), shown(&b, 14.0, 10.5)), ("Gone".into(), "Changed".into()));
    }

    /// Protects: two lakes that run together and part again have their own edits again, with one of them named, with both,
    /// and after a rename or a Reset of the one they were. MUTATIONS: `settle_lakes` files the edit under the label it shows;
    /// `!c.same_spot &&` left out before the quiet test.
    #[test]
    fn lakes_that_part_again_have_their_own_edits() {
        let two = water(&[(6, 4..8), (6, 10..30)]);
        let one = water(&[(6, 4..30)]);
        let mut b = LabelBridge::new();
        run(&mut b, &two, false);
        let (pond, great) = (at(&b, 6.0, 6.5), at(&b, 20.0, 6.5));
        b.rename_lake(&pond, "Pond");
        run(&mut b, &one, false);
        assert_eq!(shown(&b, 17.0, 6.5), "Pond");
        run(&mut b, &two, false);
        assert_eq!((shown(&b, 6.0, 6.5), shown(&b, 20.0, 6.5)), ("Pond".into(), given(&b, 20.0, 6.5)));

        b.rename_lake(&great, "Great");
        run(&mut b, &one, false);
        assert_eq!((shown(&b, 17.0, 6.5), waits(&b)), ("Great".into(), vec!["Pond".into()]));
        let k = at(&b, 17.0, 6.5);
        b.rename_lake(&k, "Greater");
        run(&mut b, &two, false);
        assert_eq!((shown(&b, 6.0, 6.5), shown(&b, 20.0, 6.5)), ("Pond".into(), "Greater".into()));

        run(&mut b, &one, false);
        assert!(b.auto_reset(&k));
        assert_eq!((shown(&b, 17.0, 6.5), waits(&b)), (given(&b, 17.0, 6.5), vec!["Pond".into()]));
        run(&mut b, &two, false);
        assert_eq!((shown(&b, 6.0, 6.5), shown(&b, 20.0, 6.5)), ("Pond".into(), given(&b, 20.0, 6.5)));
        run(&mut b, &water(&[(6, 3..8), (6, 10..30)]), false);
        assert_eq!(shown(&b, 5.5, 6.5), "Pond", "parted again, the pond in another shape");
    }

    /// Protects: the edit whose label stands on its very place goes before one from elsewhere on the lake, typed or not, and
    /// the same for locks. MUTATIONS: `!c.same_spot` as `false` in the order of the edits, or of the locks.
    #[test]
    fn the_edit_of_the_same_spot_goes_first() {
        // The great lake keeps its middle (20.0) when it takes in the pond and as much on its other side; its name changes.
        let two = water(&[(6, 4..8), (6, 10..30), (12, 2..24)]);
        let one = water(&[(6, 4..36), (12, 2..24)]);
        let mut b = LabelBridge::new();
        run(&mut b, &two, false);
        let (pond, great) = (at(&b, 6.0, 6.5), at(&b, 20.0, 6.5));
        b.rename_lake(&pond, "Pond");
        change(&mut b, &great, |o| o.label.size = 31.0);
        b.style.locks.extend([(pond, (6.0, 6.5)), (great.clone(), (21.0, 6.5))]);
        // The pond's name ranks before the great lake's, so that only the place can decide.
        let rename = |k: &str| k.replacen(&given(&b, 6.0, 6.5), &lake_names(9, None)[0], 1);
        let (pond, edits) = (at(&b, 6.0, 6.5), b.overrides.clone());
        let mut edits: BTreeMap<_, _> = edits.into_iter().map(|(k, o)| (if k == pond { rename(&k) } else { k }, o)).collect();
        let locks = b.style.locks.clone().into_iter().map(|(k, p)| (if k == pond { rename(&k) } else { k }, p)).collect();
        std::mem::swap(&mut b.overrides, &mut edits);
        b.style.locks = locks;
        run(&mut b, &one, false);
        assert_ne!(at(&b, 20.0, 6.5), great, "premise: the great lake has another name now");
        assert_eq!(b.edit_of(&at(&b, 20.0, 6.5)).map(|o| o.label.size), Some(31.0));
        assert_eq!((waits(&b), b.lock_of(&at(&b, 20.0, 6.5))), (vec!["Pond".to_string()], Some((21.0, 6.5))));
    }

    /// Protects: a Reset of a lake label drops the older edit that stands on the very same spot under another name (a build
    /// before re-edited a label whose name had shifted, so both are stored): it is an older state of what was reset and must
    /// not come up in its place or wait for ever, while an edit of the same lake from another spot is kept and waits. The
    /// literal expectations are the stored edits themselves. MUTATIONS: `if same_spot {` in `reset_lake` as `if false {`.
    #[test]
    fn a_reset_drops_the_older_edit_of_the_same_spot() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), false);
        let k = at(&b, 16.0, 6.5);
        b.rename_lake(&k, "Mine");
        let older = |x: f64, name: &str| AutoOverride { label: MapLabel::new(x, 6.5, name), hidden: false, quiet: None };
        // Another name that a lake of this world can have (`Lakes::is_lake`), so that the key reads as a lake edit.
        let other = lake_names(8, None).into_iter().find(|n| *n != given(&b, 16.0, 6.5)).unwrap();
        // The same spot as the label (16.00, 6.50), and a spot elsewhere on the lake (18.00, 6.50), both under that name.
        let (same, far) = (format!("water|{other}|16.00|6.50"), format!("water|{other}|18.00|6.50"));
        b.overrides.insert(same.clone(), older(16.0, "Older"));
        b.overrides.insert(far.clone(), older(18.0, "Elsewhere"));
        b.settle_lakes();
        let mut before = waits(&b);
        before.sort();
        assert_eq!(before, ["Elsewhere", "Older"], "premise: both are stored and wait behind the typed name");
        assert!(b.auto_reset(&k));
        assert_eq!(waits(&b), ["Elsewhere"], "the edit of the same spot is gone, the one from elsewhere waits");
        assert!(!b.overrides.contains_key(&same), "the same-spot edit is deleted, not hushed");
        assert_eq!(b.overrides.get(&far).map(|o| o.quiet.is_some()), Some(true), "the other waits quietly");
    }

    /// Protects: the two halves of an older lake, lying whole after a turn, claim the one label: the typed name has it, the
    /// other waits and is listed; an unmoved label takes the new anchor. Reset of the whole holds over later runs and leaves
    /// the other edit waiting. MUTATIONS: `!typed(key, o)` left out of the order; the unmoved label's place kept; `quiet` not set,
    /// not turned or not read back.
    #[test]
    fn a_turned_lake_keeps_its_name() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), false);
        let (west, east) = (at(&b, 4.5, 2.5), at(&b, 37.0, 2.5));
        change(&mut b, &west, |o| o.label.size = 40.0);
        b.rename_lake(&east, "Sea of Glass");
        Turn { off: 20, gw: GW }.labels(&mut b);
        let turned = water(&[(2, 14..29), (6, 30..40), (6, 0..2), (10, 30..38), (14, 30..35)]);
        run(&mut b, &turned, true);
        let key = at(&b, 21.5, 2.5);
        let o = b.edit_of(&key).unwrap();
        assert_eq!((o.label.name.as_str(), o.label.x), ("Sea of Glass", 21.5));
        assert_eq!((b.overrides.len(), b.waiting_lake_edits().len()), (2, 1));
        assert!(b.auto_reset(&key));
        for _ in 0..2 {
            assert_eq!((b.edit_of(&key), b.waiting_lake_edits().len()), (None, 1));
            run(&mut b, &turned, true);
        }
        // Turned once more, so far that the lake lies clear of where it was reset, saved and opened: the Reset holds still.
        Turn { off: 14, gw: GW }.labels(&mut b);
        b = crate::project_bridge::labels_saved_and_opened(&b);
        let again: Vec<u8> = (0..GW * GH).map(|i| turned[i / GW * GW + (i % GW + 14) % GW]).collect();
        run(&mut b, &again, true);
        assert_eq!((b.edit_of(&at(&b, 7.5, 2.5)), b.waiting_lake_edits().len()), (None, 1));
    }

    /// Protects: a rename reaches both labels of a lake over the date line and Reset takes it off both, also when the other
    /// side's label is not on the map; a side the user named apart keeps its name. MUTATIONS: the names of the other parts
    /// left out of `settle_lakes`; `sides` empty in `reset_lake`; `Some(&o.label.name) == was` left out of `rename_lake`.
    #[test]
    fn a_rename_reaches_both_sides_of_the_date_line() {
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), true);
        let (west, east) = (at(&b, 4.5, 2.5), at(&b, 37.0, 2.5));
        let both = |b: &LabelBridge| (shown(b, 4.5, 2.5), shown(b, 37.0, 2.5));
        let name = given(&b, 4.5, 2.5);
        assert_eq!(both(&b), (name.clone(), name.clone()), "one lake, one name");
        b.rename_lake(&west, "Mirror");
        assert_eq!(both(&b), ("Mirror".into(), "Mirror".into()));
        b.rename_lake(&east, "Glass");
        assert_eq!((both(&b), b.overrides.len()), (("Glass".into(), "Glass".into()), 1));
        assert!(b.auto_reset(&east));
        assert_eq!((both(&b), b.overrides.len()), ((name.clone(), name.clone()), 0));

        b.rename_lake(&west, "Mirror");
        change(&mut b, &east, |o| o.label.size = 31.0);
        b.gen_settings.max_per_class[LabelClass::Water.index()] = 2;
        run(&mut b, &planet(), true);
        assert!(b.generated.as_ref().unwrap().labels.iter().all(|l| auto_key(l) != east), "premise: no label in the east");
        assert!(b.auto_reset(&west));
        b.gen_settings.max_per_class[LabelClass::Water.index()] = 0;
        run(&mut b, &planet(), true);
        assert_eq!((both(&b), b.overrides.len()), ((name.clone(), name), 1), "the size in the east is an edit of its own");

        // Two halves named apart in an older count.
        let mut b = LabelBridge::new();
        run(&mut b, &planet(), false);
        let (w0, e0) = (at(&b, 4.5, 2.5), at(&b, 37.0, 2.5));
        b.rename_lake(&w0, "West");
        b.rename_lake(&e0, "Apart");
        run(&mut b, &planet(), true);
        b.rename_lake(&west, "Glass");
        assert_eq!(both(&b), ("Glass".into(), "Apart".into()));
        assert!(b.auto_reset(&west));
        run(&mut b, &planet(), true);
        assert_eq!(both(&b), (given(&b, 4.5, 2.5), "Apart".into()), "Reset of one side, the other named apart");
    }

    /// An edit as the user knows it: the text on it and the place it was given to.
    #[derive(Clone, Debug)]
    struct Known {
        text: String,
        x: f64,
        y: f64,
    }

    /// Every edit the user made is on its lake or in the waiting list, never on another lake, never gone, and nothing else is
    /// on a label.
    fn check(b: &LabelBridge, w: &[u8], known: &[Known], trace: &str) {
        let cell = |x: f64, y: f64| (y - CELL_CENTRE).round() as usize * GW + (x - CELL_CENTRE).round() as usize;
        let waiting = waits(b);
        let labels: Vec<(String, f64, f64)> = b.auto_all().map(|(k, l, _)| (l.name.clone(), lake_key(&k).unwrap().1, lake_key(&k).unwrap().2)).collect();
        for k in known {
            let own = if w[cell(k.x, k.y)] == 2 { lake_cells(w, GW, GH, cell(k.x, k.y), true) } else { Vec::new() };
            let on: Vec<_> = labels.iter().filter(|l| l.0 == k.text).collect();
            assert!(on.iter().all(|l| own.contains(&cell(l.1, l.2))), "{k:?} is on another lake: {on:?}\n{trace}");
            assert_ne!(on.is_empty(), !waiting.contains(&k.text), "{k:?} must be on its lake or wait\n{trace}");
        }
        let alien: Vec<_> = labels.iter().filter(|l| l.0.starts_with("User") && known.iter().all(|k| k.text != l.0)).collect();
        assert!(alien.is_empty(), "nobody made {alien:?}\n{trace}");
        assert_eq!(b.overrides.iter().filter(|(k, o)| typed(k, o)).count(), known.len(), "{trace}");
    }

    /// Protects: the rule of [`check`] over 60 random orders of sea level, generate, turn, undo, rename, Reset, hide, save and
    /// reopen, on small planets whose lakes run together and part. MUTATIONS: those of the tests above that lose or misplace
    /// an edit; `quiet` left out of [`Turn::labels`] or of the saved document.
    #[test]
    fn no_order_of_changes_loses_or_misplaces_an_edit() {
        let mut waited = 0;
        for seed in 1..=60u32 {
            let mut rng = cartalith_rng::Mulberry32::new(seed);
            let mut pick = |n: usize| (rng.next_f64() * n as f64) as usize % n;
            // Hollows of several depths, some over the date line: a higher sea joins them.
            let mut h = vec![9usize; GW * GH];
            for _ in 0..26 {
                let (cx, cy, r) = (pick(GW), 1 + pick(GH - 2), 2 + pick(5));
                for (i, v) in h.iter_mut().enumerate() {
                    let dx = (i % GW).abs_diff(cx);
                    *v = (*v).min((dx.min(GW - dx) + (i / GW).abs_diff(cy) + 7).saturating_sub(r));
                }
            }
            let (mut sea, mut b, mut known, mut undo, mut trace) = (5, LabelBridge::new(), Vec::<Known>::new(), Vec::new(), format!("seed {seed}"));
            let flood = |h: &[usize], sea: usize| -> Vec<u8> { h.iter().map(|&v| if v <= sea { 2 } else { 0 }).collect() };
            let mut w = flood(&h, sea);
            run(&mut b, &w, true);
            for step in 0..24 {
                let keys: Vec<String> = b.auto_all().map(|(k, ..)| k).collect();
                let key = (!keys.is_empty()).then(|| keys[pick(keys.len())].clone());
                let op = pick(9);
                trace += &format!("\n{step}: op {op} sea {sea} {key:?}");
                match (op, key) {
                    (0 | 1, _) => {
                        sea = 3 + pick(5);
                        w = flood(&h, sea);
                        b.forget_generated();
                        undo.clear();
                    }
                    (2, _) => {
                        let off = 1 + pick(GW - 1);
                        h = (0..GW * GH).map(|i| h[i / GW * GW + (i % GW + off) % GW]).collect();
                        w = flood(&h, sea);
                        Turn { off, gw: GW }.labels(&mut b);
                        known.iter_mut().for_each(|k| k.x = (k.x - off as f64).rem_euclid(GW as f64));
                        undo.clear();
                    }
                    (3, _) => {
                        if let Some((o, k)) = undo.pop() {
                            (b.overrides, known) = (o, k);
                            b.settle_lakes();
                        }
                    }
                    (4 | 5, Some(key)) => {
                        undo.push((b.overrides.clone(), known.clone()));
                        let was = b.auto_all().find(|(k, ..)| *k == key).unwrap().1.name.clone();
                        let text = format!("User {step}");
                        b.rename_lake(&key, &text);
                        let (_, x, y) = lake_key(&key).unwrap();
                        match known.iter_mut().find(|k| k.text == was) {
                            Some(k) => k.text = text,
                            None => known.push(Known { text, x, y }),
                        }
                    }
                    (6, Some(key)) => {
                        undo.push((b.overrides.clone(), known.clone()));
                        let was = b.auto_all().find(|(k, ..)| *k == key).unwrap().1.name.clone();
                        b.auto_reset(&key);
                        known.retain(|k| k.text != was);
                        run(&mut b, &w, true);
                        let now = b.auto_all().find(|(k, ..)| *k == key).unwrap().1.name.clone();
                        assert_eq!(now, lake_key(&key).unwrap().0, "Reset must hold\n{trace}");
                    }
                    (7, Some(key)) => {
                        // Hidden or shown again, on a label with a name of the user's, so that it is one edit.
                        if b.edit_of(&key).is_some() && b.lakes.as_ref().unwrap().shown[&key].0.is_some() {
                            undo.push((b.overrides.clone(), known.clone()));
                            change(&mut b, &key, |o| o.hidden = !o.hidden);
                        }
                    }
                    (8, _) => {
                        b = crate::project_bridge::labels_saved_and_opened(&b);
                        assert!(b.joined_lakes);
                    }
                    _ => {}
                }
                if b.lakes.is_none() {
                    run(&mut b, &w, true);
                }
                check(&b, &w, &known, &trace);
                run(&mut b, &w, true);
                check(&b, &w, &known, &trace);
                waited += waits(&b).len();
            }
        }
        assert!(waited > 100, "premise: edits had to wait, {waited} times");
    }
}
