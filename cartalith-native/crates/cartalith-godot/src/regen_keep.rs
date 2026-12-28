//! **What a same-seed regenerate keeps of the user's own work** (`REFACTOR_PLAN.md` §4.5, step FX-08a; owner Ruling LC
//! items 3, 10 and 12). The state and the rules, free of any Godot type; `regen_bridge.rs` moves the live editors in
//! and out of `WorldGen` around the generate.
//!
//! The one rule behind every function here (Ruling LC item 10): **what no longer resolves is kept and flagged with its
//! reason, never deleted, and never attached to something else.**
//!
//! ## How the civilisation edits find their places again
//!
//! A generate re-issues every `tid` from 1, and everything the user files against a place (vault links, map snapshots,
//! conflict anchors, frozen towns, the recorded timeline years, `place_extras`) is filed by `tid`. So the new world's
//! settlements are moved into the old world's id space ([`reattach`]): a settlement that is the same generated place
//! takes the old `tid`, any other gets one the old world never issued. A reference therefore still names its own place,
//! or names nothing. It cannot name another place, because no old id is issued twice.
//!
//! "The same generated place" is [`match_places`]: the same cell, or the same generated name within the Journey
//! Planner's stop radius. Both are compared on the values the **generator** gave ([`PlaceRecord::generated`]), never on
//! the user's edited ones, so a rename or a changed tier cannot break the match.
//!
//! What the user changed is the difference between the live settlement and the generated record, field by field; the
//! rest is generated data and follows the new world.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use cartalith_civ::timeline::{civ_inherit_way_tids, civ_way_tid_index, WayIdentity};
use cartalith_civ::{SeaRoute, Way};
use cartalith_civ::{Continent, NamedSettlement};
use cartalith_engine::sculpt_commit::commit_sculpt_pass;
use cartalith_spatial::PassBuffer;
use cartalith_terrain::sculpt::SculptStamp;

use crate::civ_roster_bridge::{generation_founding_year, FactionRoster, PlaceExtras, PlaceExtrasTable};
use crate::sculpt_bridge::{SculptEditor, SCULPT_TILE_SIZE};
use crate::CivData;

// ------------------------------------------------------------------------------------------- the same world? ---

/// What makes two generates "the same world, regenerated" (`REFACTOR_PLAN.md` §4.5): the seed, the grid, the width in
/// km and whole-world or region. Every other parameter may differ, because moving one is what a regenerate is for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WorldId {
    /// The generation seed.
    pub seed: i32,
    /// Grid width in cells.
    pub gw: usize,
    /// Grid height in cells.
    pub gh: usize,
    /// The map's width in km. Compared exactly: it is a stored input, not a computed value.
    pub map_width_km: f64,
    /// Whole-world (the map wraps) or region.
    pub world: bool,
}

/// Why regenerating as `next` cannot keep the user's data of the `open` world, in words for the status line; `None`
/// when it can. `origin` is `WorldGen::world_origin`: an imported heightmap or a region resample carries a seed that did
/// not make its ground, so a generate at that seed is another world and never "the same one". An origin the archive did
/// not record (`None`) passes: marks are kept where they stand rather than dropped on a guess.
pub(crate) fn keep_refusal(open: Option<WorldId>, origin: Option<&str>, next: WorldId) -> Option<&'static str> {
    let Some(o) = open else { return Some("there is no open world to regenerate") };
    match origin {
        Some(crate::bake_bridge::ORIGIN_IMPORTED) => return Some("this world was imported from a heightmap, so generating makes a different one"),
        Some(crate::bake_bridge::ORIGIN_REGION) => return Some("this world was cut out of another one, so generating makes a different one"),
        _ => {}
    }
    if o.seed != next.seed {
        Some("the seed is different, so this is another world")
    } else if (o.gw, o.gh) != (next.gw, next.gh) {
        Some("the grid size is different, so nothing would stand where it was placed")
    } else if o.map_width_km != next.map_width_km {
        Some("the map width is different, so nothing would stand where it was placed")
    } else if o.world != next.world {
        Some("the world type (whole world or region) is different, so this is another world")
    } else {
        None
    }
}

// ------------------------------------------------------------------------------------------------- the report ---

/// One item that is kept but no longer fits, or one thing a regenerate cannot carry.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Flag {
    /// What it is: `place`, `years`, `province`, `continent`, `link`, `snapshot`, `timeline_decision`, `event`,
    /// `conflict`, `town`, `poi`, `icon`, `journey`, `label`, `landmark_name`, `terrain`, `borders`, `belief`; and for a
    /// mark that could not be turned whole with a re-centred map `region`, `painted_cells`, `claims`,
    /// `forced_lake_cells`, `colour_marks`.
    pub kind: &'static str,
    /// The item's own id as text (a `tid`, a link id, a POI id); empty for a row that stands for several.
    pub id: String,
    /// A name a person knows it by; empty when it has none (never invented).
    pub name: String,
    /// Why, as a sentence for the user.
    pub reason: String,
    /// `true`: still stored, only not attached. `false`: not carried (an edit of the ground no rule re-applies).
    pub stored: bool,
    /// How many times, for an edit of the ground that is not made again; `0` where there is nothing to count.
    pub count: usize,
    /// The cell a waiting settlement stood on, so that the shell can show it (FX-08c); `None` for every other row.
    pub at: Option<(usize, usize)>,
}

impl Flag {
    /// A flag for an item that is still stored.
    pub fn stored(kind: &'static str, id: impl ToString, name: impl Into<String>, reason: impl Into<String>) -> Self {
        Flag { kind, id: id.to_string(), name: name.into(), reason: reason.into(), stored: true, count: 0, at: None }
    }
}

// ------------------------------------------------------------------------------------- the edits of the ground ---

/// The undo label of a sculpt commit, exactly as `sculpt_commit` pushes it: the log and the undo stack are matched on
/// these words.
pub(crate) const SCULPT_LABEL: &str = "Sculpt commit";

/// One committed edit of the height field.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum HeightOp {
    /// A sculpt commit: the visible stamps it baked, in stack order. A regenerate applies them again.
    Sculpt(Vec<SculptStamp>),
    /// Any other edit of the ground (erosion, fjords, painted rock, an assistant edit), by its undo label. **Not
    /// applied again**: no ruling covers it (`REFACTOR_PLAN.md` §4.5 names sculpt only), so it is reported instead.
    Other(String),
    /// The map was re-centred ("Center landmasses") by `offset` columns. Applied again to the new ground (owner, Ruling LC
    /// item 22); everything of the user's turned when the button was pressed (`regen_turn.rs`).
    Turn { offset: usize },
}

/// The label of a [`HeightOp::Turn`], in the log and in the save.
pub(crate) const TURN_LABEL: &str = "Center landmasses";

impl HeightOp {
    /// The undo label this edit was pushed under.
    fn label(&self) -> &str {
        match self {
            HeightOp::Sculpt(_) => SCULPT_LABEL,
            HeightOp::Other(l) => l,
            HeightOp::Turn { .. } => TURN_LABEL,
        }
    }
}

/// Every committed edit of this world's ground, oldest first.
///
/// Why it exists: a commit bakes the stamps into the height field and empties the draft, so until this log the strokes
/// were nowhere and a regenerate could not apply them again. Saved in `drafts/sculpt.json` (`baked`), because a project
/// reopened tomorrow is regenerated too.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct HeightLog {
    /// The edits in effect.
    pub ops: Vec<HeightOp>,
    /// Edits the user undid and may redo, newest last. Never saved and never applied.
    pub undone: Vec<HeightOp>,
    /// The ground holds a sculpt commit this log does not (a project saved before the log existed). Those strokes
    /// cannot be applied again; [`Self::lost`] says so instead of dropping them in silence.
    pub unlogged: bool,
}

impl HeightLog {
    /// Records a commit. A new edit ends whatever could be redone, as it does on the undo stack.
    pub fn commit(&mut self, op: HeightOp) {
        self.undone.clear();
        self.ops.push(op);
    }

    /// Follows an undo of the edit labelled `label`. Changes nothing when the newest recorded edit is another one: the
    /// undone edit was then made before the log existed.
    pub fn undo(&mut self, label: &str) {
        if self.ops.last().is_some_and(|o| o.label() == label) {
            self.undone.extend(self.ops.pop());
        }
    }

    /// Follows a redo, the mirror of [`Self::undo`].
    pub fn redo(&mut self, label: &str) {
        if self.undone.last().is_some_and(|o| o.label() == label) {
            self.ops.extend(self.undone.pop());
        }
    }

    /// Whether the map was turned.
    pub fn turned(&self) -> bool {
        !self.until_last_turn().is_empty()
    }

    /// The edits up to and with the last turn, and the ones after it.
    fn split(&self) -> (&[HeightOp], &[HeightOp]) {
        self.ops.split_at(self.ops.iter().rposition(|o| matches!(o, HeightOp::Turn { .. })).map_or(0, |i| i + 1))
    }

    /// See [`Self::split`]: what has to be done to the ground before anything is made from it.
    pub fn until_last_turn(&self) -> &[HeightOp] {
        self.split().0
    }

    /// See [`Self::split`].
    pub fn after_last_turn(&self) -> &[HeightOp] {
        self.split().1
    }

    /// By how many columns the ground stands turned, all turns together.
    pub fn total_offset(&self) -> usize {
        self.ops.iter().map(|o| if let HeightOp::Turn { offset } = o { *offset } else { 0 }).sum()
    }

    /// The sculpt commits that baked at least one stamp, in order.
    pub fn sculpts(&self) -> impl Iterator<Item = &Vec<SculptStamp>> {
        sculpts(&self.ops)
    }

    /// What a regenerate cannot carry, one row per kind of edit with how often it was made (`count`), so that the shell can
    /// name each one before the run.
    pub fn lost(&self) -> Vec<Flag> {
        let row = |name: &str, count: usize, reason: String| Flag { kind: "terrain", name: name.to_string(), reason, count, ..Default::default() };
        let mut n: BTreeMap<&str, usize> = BTreeMap::new();
        for o in &self.ops {
            if matches!(o, HeightOp::Other(_)) {
                *n.entry(o.label()).or_insert(0) += 1;
            }
        }
        let mut out: Vec<Flag> = n
            .into_iter()
            .map(|(l, c)| row(l, c, format!("applied {c} time{} to the ground; a regenerate rebuilds the ground without it", if c == 1 { "" } else { "s" })))
            .collect();
        if self.unlogged {
            out.push(row(SCULPT_LABEL, 0, "sculpted and saved before the app recorded strokes, so those strokes cannot be applied again".into()));
        }
        out
    }

    /// The log of the ground a regenerate just made: the sculpting and the turns that were applied again, and nothing else.
    pub fn after_regenerate(mut self) -> Self {
        self.ops.retain(|o| !matches!(o, HeightOp::Other(_)));
        HeightLog { ops: self.ops, undone: Vec::new(), unlogged: false }
    }
}

/// The sculpt commits among `ops` that baked at least one stamp.
fn sculpts(ops: &[HeightOp]) -> impl Iterator<Item = &Vec<SculptStamp>> {
    ops.iter().filter_map(|o| match o {
        HeightOp::Sculpt(s) if !s.is_empty() => Some(s),
        _ => None,
    })
}

/// Bakes every sculpt commit of `ops` into `field` again, each as its own commit in the order it was made, through
/// `commit_sculpt_pass`: the function the Commit button runs, so a painted river locks its channel and a painted lake
/// deposits its mask as they did. Returns how many stamps were applied.
///
/// One commit per recorded commit, not one big one: a commit re-clamps the channels *earlier* commits locked before it
/// carves its own, so merging two would let the second one's mountain bury the first one's river.
///
/// `ed.water` must be the lock state of the **new** ground. The user's own draft in `ed` is not touched.
pub(crate) fn replay_sculpt(ed: &mut SculptEditor, field: &mut [f32], ops: &[HeightOp], sea_level: f64) -> usize {
    let (w, h) = (ed.draft.width(), ed.draft.height());
    let mut applied = 0;
    for stamps in sculpts(ops) {
        let mut pass: PassBuffer<SculptStamp> = PassBuffer::new(w, h, SCULPT_TILE_SIZE);
        for s in stamps {
            pass.push(s.clone());
        }
        applied += commit_sculpt_pass(&mut pass, field, &mut ed.water, &mut ed.tracker, "regenerate", sea_level).pass.stamps_applied;
    }
    ed.committed = applied > 0;
    applied
}

/// FNV-1a over the bits of `field`: "is this the ground it was?" without holding a second height field through the
/// generate. Only equality is asked of it.
pub(crate) fn ground_hash(field: &[f32]) -> u64 {
    // The published 64-bit offset basis and prime (Fowler, Noll, Vo), folded a word at a time for speed.
    field.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, v| (h ^ u64::from(v.to_bits())).wrapping_mul(0x0000_0100_0000_01b3))
}

// --------------------------------------------------------------------------------------------------- places ---

/// Why a place's edits are parked rather than on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParkReason {
    /// The new world has no settlement there.
    NoPlace,
    /// The user put the place there, and the cell is water now.
    Water,
    /// The user put another settlement on that very spot.
    Taken,
    /// As [`Self::NoPlace`], from a project that never recorded what was generated: it may hold no edit at all.
    Unrecorded,
}

impl ParkReason {
    /// The saved word.
    pub fn key(self) -> &'static str {
        match self {
            ParkReason::NoPlace => "no_place",
            ParkReason::Water => "water",
            ParkReason::Taken => "taken",
            ParkReason::Unrecorded => "unrecorded",
        }
    }

    /// The reverse of [`Self::key`]; an unknown word (a newer build's) reads as the general reason.
    pub fn from_key(k: &str) -> Self {
        [ParkReason::Water, ParkReason::Taken, ParkReason::Unrecorded].into_iter().find(|r| r.key() == k).unwrap_or(ParkReason::NoPlace)
    }

    /// The sentence the report shows.
    pub fn sentence(self) -> &'static str {
        match self {
            ParkReason::NoPlace => "this world has no settlement there; its edits are kept and come back if one does",
            ParkReason::Unrecorded => "this world has no settlement there; this project did not record which places you edited, so it is kept",
            ParkReason::Taken => "another settlement you put down stands on its spot; its edits are kept and come back when that spot is free",
            ParkReason::Water => "the place you put there would stand in water; it is kept and comes back when that ground is dry",
        }
    }
}

/// Which fields of a generated settlement are the user's. A value that differs from the generated one is the user's, and
/// **stays** the user's when a later world happens to generate the same value: the difference alone would then say
/// "not edited", and the next world would overwrite it. So every regenerate adds what differs to what was known.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct PlaceSet {
    pub name: bool,
    /// The tier and the capital flag, which the place editor sets together.
    pub tier: bool,
    pub faction: bool,
    pub pop: bool,
    /// The founding year of its place-editor row.
    pub founded: bool,
}

impl PlaceSet {
    /// The saved words, in the order of the fields.
    const KEYS: [&'static str; 5] = ["name", "tier", "faction", "population", "founded"];

    /// The fields in which `l` (with its row) differs from the generated `g`. The cell is not compared: no tool moves a
    /// settlement. `years_given`: this world's settlements were given founding years at all; without them a missing year
    /// is no edit.
    fn differing(l: &NamedSettlement, row: Option<&PlaceExtras>, g: &NamedSettlement, years_given: bool) -> Self {
        let founded = row.is_some_and(|r| r.founded != Some(generation_founding_year(g.pop)) && (r.founded.is_some() || years_given));
        PlaceSet {
            name: l.name != g.name,
            tier: (l.placement.kind, l.placement.capital) != (g.placement.kind, g.placement.capital),
            faction: l.placement.faction != g.placement.faction,
            pop: l.pop != g.pop,
            founded,
        }
    }

    /// The fields as an array, in [`Self::KEYS`]' order.
    fn bits(self) -> [bool; 5] {
        [self.name, self.tier, self.faction, self.pop, self.founded]
    }

    /// The fields set in either.
    fn or(self, o: Self) -> Self {
        let (a, b) = (self.bits(), o.bits());
        let [name, tier, faction, pop, founded] = std::array::from_fn(|i| a[i] || b[i]);
        PlaceSet { name, tier, faction, pop, founded }
    }

    /// Whether any field is the user's.
    pub fn any(self) -> bool {
        self != Self::default()
    }

    /// The saved form.
    pub fn words(self) -> Vec<String> {
        Self::KEYS.iter().zip(self.bits()).filter(|(_, b)| *b).map(|(k, _)| k.to_string()).collect()
    }

    /// The reverse of [`Self::words`]; an unknown word (a newer build's) is skipped.
    pub fn from_words(w: &[String]) -> Self {
        let [name, tier, faction, pop, founded] = Self::KEYS.map(|k| w.iter().any(|x| x == k));
        PlaceSet { name, tier, faction, pop, founded }
    }
}

/// A place whose edits found no place in this world: kept whole and tried again at every later regenerate, so moving a
/// dial away and back loses nothing.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ParkedPlace {
    /// Its id. Never issued again while it is parked.
    pub tid: u64,
    /// What the generator made; `None` for a place the user put down.
    pub generated: Option<NamedSettlement>,
    /// The place as the user left it; `None` when the user deleted it (the deletion is the edit).
    pub live: Option<NamedSettlement>,
    /// Its place-editor row, when it has one.
    pub extras: Option<PlaceExtras>,
    /// Whether it was flagged a village (`CivData::village_tids`).
    pub village: bool,
    /// The fields the user set.
    pub set: PlaceSet,
    /// The user put it back on the map by hand ([`put_on_map`]). It then stays there whatever a world generates, until one
    /// generates the place itself again.
    pub placed: bool,
    /// Why it is parked.
    pub reason: ParkReason,
}

impl ParkedPlace {
    /// Whether it holds an edit. A place can also be kept only because something names it ([`OldCiv::held_ids`], a note):
    /// then that thing is reported, not the place.
    pub fn is_edit(&self) -> bool {
        let differs = |g| self.live.as_ref().is_some_and(|l| PlaceSet::differing(l, None, g, false).any());
        self.reason != ParkReason::NoPlace || self.live.is_none() || self.set.any() || self.extras.as_ref().is_some_and(is_user_row) || self.generated.as_ref().is_none_or(differs)
    }
}

/// The generator's own answer beside the live, editable settlement list: what the user's edits are measured against.
/// Travels with `CivData` (`civ_merge`) and is saved in `entities/settlements.json` (`generated`, `parked`).
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct PlaceRecord {
    /// Every settlement as the last placement made it, under its live `tid`. **`None` is "not recorded"** (a project
    /// saved before this record), never "nothing was generated", which is an empty list.
    pub generated: Option<Vec<NamedSettlement>>,
    /// Each faction's culture and technology as generation seeded them, by faction id. Empty: not recorded.
    pub factions: Vec<(String, String)>,
    /// The fields the user set, by settlement id, as far as an earlier regenerate knew them ([`PlaceSet`]). Edits made
    /// since are not in here: they are the difference from `generated`.
    pub set: BTreeMap<u64, PlaceSet>,
    /// The same for each faction's `(culture, technology)`, by faction id.
    pub faction_set: BTreeMap<usize, (bool, bool)>,
    /// See [`ParkedPlace`].
    pub parked: Vec<ParkedPlace>,
    /// The places that were parked and are on the map by the user's hand ([`put_on_map`]): what the generator had made of
    /// each, so that the place it makes again is known to be this one and there are never two. `live` and `extras` are
    /// `None` here; the settlement itself is in the live list.
    pub placed: Vec<ParkedPlace>,
    /// The settlement ids that the ends of `CivData::ways`, and the seats of `CivData::province_list`, index into, while
    /// that list is longer than the live one: deleting a settlement leaves both as they are until the next recompute, so
    /// their indices then point one place too far. Empty when they fit the live list.
    pub road_order: Vec<u64>,
    pub seat_order: Vec<u64>,
    /// See [`Network`]. `None` is "not recorded": then a removed road cannot be told from one that never was.
    pub network: Option<Network>,
    /// See [`GivenNames`].
    pub given: GivenNames,
    /// See [`AwayRegions`].
    pub away: AwayRegions,
    /// Where the towns that carry an edit, or that something names (`bound` in [`reattach`]), have stood before: every such
    /// place as the generator made it, under the town's id; none for one that has stood in one place. A town's id is given only to a
    /// place that is the same as **every** place it has had ([`match_places`]). Without that a note written while a dial was
    /// away opened back home on a neighbour of another name (seeds 99 and 654, 2026-12-27). Saved.
    pub earlier: Vec<NamedSettlement>,
    /// The ends of saved journeys whose settlement this world does not have: the journey's id, whether it is the last end, and
    /// the settlement's id. A journey holds points and no ids, and another town may stand on that point by now. Saved.
    pub awaited: Vec<JourneyEnd>,
    /// The user cleared every road and lane at once, and nothing laid them again since: then another world's are not wanted
    /// either. Set by that button alone; whoever deletes them one by one removed those and no others.
    pub ways_cleared: bool,
    /// The user cleared the claims, and nothing computed them again since.
    pub claims_cleared: bool,
    /// The user cleared every settlement, with that button and nothing generated any since. A regenerate then makes none
    /// either (owner, Ruling LC item 22); Auto-populate does. **Set by the action alone** (`civ_clear_places_state`), never
    /// concluded from an empty list: a world can also have none because its ground bears none.
    pub places_cleared: bool,
}

/// A row of [`PlaceRecord::awaited`].
pub(crate) type JourneyEnd = (u64, bool, u64);

/// The names Rename all gave to provinces and landmasses, each with what it was given to. A regenerate names both afresh, so
/// without this a name whose landmass changed its coast was gone without a word.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct GivenNames {
    /// The seat's id, the name.
    pub provinces: Vec<(u64, String)>,
    /// The landmass' shape ([`shape`]), the name.
    pub continents: Vec<([usize; 5], String)>,
}

/// The provinces and landmasses that a note, a map picture, a timeline decision or an imported event names and this world
/// does not have: each id with what its region is known by. Without it a region that comes back (a dial moved and put back) is
/// taken for a new one, and the note stays detached from the very province it was written on (2026-12-27; seen since the
/// ground began to follow the climate, `975861b36`). A pass over the open world, which does not know what is named, adds every
/// region it took off the map ([`keep_province_ids`]); the next regenerate drops those nothing names, and a save leaves them
/// out. Saved, so that it also holds over a reopen. Must never name a region that is in the world.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct AwayRegions {
    /// The province's id, its seat's settlement id.
    pub provinces: Vec<(i32, u64)>,
    /// The landmass' id, its shape ([`shape`]).
    pub continents: Vec<(i32, [usize; 5])>,
}

/// The rows of `known` (an id, what its region is known by) that `bound` names and that are not `here`, one an id. The
/// first row of an id wins, so the outgoing world's own regions come before the ones it was already waiting for.
fn still_away<T>(known: impl Iterator<Item = (i32, T)>, bound: &BTreeSet<i32>, here: &BTreeSet<i32>) -> Vec<(i32, T)> {
    let mut rows = BTreeMap::new();
    for (id, by) in known.filter(|k| bound.contains(&k.0) && !here.contains(&k.0)) {
        rows.entry(id).or_insert(by);
    }
    rows.into_iter().collect()
}

/// What a landmass is known by: its cell count and bounds. One whose coast moved is another one, for lack of a better key.
fn shape(c: &Continent) -> [usize; 5] {
    [c.cells, c.min_x, c.min_y, c.max_x, c.max_y]
}

/// Where each landmass of `civ` went when the map was turned: takes its new shape from `lands`, the landmasses of the
/// turned ground, and gives it to the names filed by the old one. A turn changes neither a landmass' rows nor its size, but
/// for the few cells smoothed at the map's old edge; hence the 2 % (a judgement). One without a match keeps its old shape,
/// so its given name waits and is reported.
pub(crate) fn turn_landmasses(civ: &mut CivData, lands: &[Continent]) {
    let mut free: Vec<&Continent> = lands.iter().collect();
    for c in &mut civ.continents {
        let near = |n: &&Continent| n.min_y == c.min_y && n.max_y == c.max_y && n.cells.abs_diff(c.cells) * 50 <= c.cells;
        let Some(i) = (0..free.len()).filter(|&i| near(&free[i])).min_by_key(|&i| free[i].cells.abs_diff(c.cells)) else { continue };
        let was = shape(c);
        let n = free.swap_remove(i);
        (c.cells, c.min_x, c.max_x, c.cx, c.cy) = (n.cells, n.min_x, n.max_x, n.cx, n.cy);
        for g in civ.places.given.continents.iter_mut().filter(|g| g.0 == was) {
            g.0 = shape(c);
        }
    }
}

impl GivenNames {
    /// Records the names that the provinces `ids` and every landmass of `civ` have now. Must be called right after they
    /// were given. An earlier name of the same thing is replaced.
    pub fn note(civ: &mut CivData, ids: &[i32]) {
        let provinces: Vec<_> = seats(civ).into_iter().filter(|p| ids.contains(&p.id)).map(|p| (p.seat, p.name)).collect();
        let continents: Vec<_> = civ.continents.iter().map(|c| (shape(c), c.name.clone())).collect();
        let g = &mut civ.places.given;
        g.provinces.retain(|o| !provinces.iter().any(|n| n.0 == o.0));
        g.continents.retain(|o| !continents.iter().any(|n| n.0 == o.0));
        g.provinces.extend(provinces);
        g.continents.extend(continents);
    }

    /// The names still in force in `civ`: one whose province or landmass is there under another name was taken back.
    /// This is what a save records, so a save and a regenerate say the same.
    pub fn in_force(civ: &CivData) -> Self {
        let mut g = civ.places.given.clone();
        let seats = seats(civ);
        g.provinces.retain(|(seat, name)| seats.iter().find(|p| p.seat == *seat).is_none_or(|p| p.name == *name));
        g.continents.retain(|(at, name)| civ.continents.iter().find(|c| shape(c) == *at).is_none_or(|c| c.name == *name));
        g
    }

    /// A pass over the open world has built `civ`'s provinces or landmasses again, `seats` and `lands` being those before
    /// it: a name whose thing it took off the map goes with it, as the pass always did. One that was not on the map
    /// before either waits for another world and stays. Must not be used by a regenerate, which reports instead.
    pub fn follow(civ: &mut CivData, was_seats: &[OldProvince], was_lands: &[Continent]) {
        let (seats, lands): (HashSet<u64>, HashSet<_>) = (seats(civ).iter().map(|p| p.seat).collect(), civ.continents.iter().map(shape).collect());
        let g = &mut civ.places.given;
        g.provinces.retain(|(s, _)| seats.contains(s) || !was_seats.iter().any(|p| p.seat == *s));
        g.continents.retain(|(at, _)| lands.contains(at) || !was_lands.iter().any(|c| shape(c) == *at));
    }

    /// The report rows of the names whose province or landmass `civ` does not have.
    pub fn rows(civ: &CivData) -> Vec<Flag> {
        let seats = seats(civ);
        let why = |kind: &str| format!("the {kind} you named is not the same in this world; the name is kept for when it is");
        let g = &civ.places.given;
        let provinces = g.provinces.iter().filter(|(seat, _)| !seats.iter().any(|p| p.seat == *seat));
        let continents = g.continents.iter().filter(|(at, _)| !civ.continents.iter().any(|c| shape(c) == *at));
        provinces.map(|(_, n)| Flag::stored("province", n, n, why("province"))).chain(continents.map(|(_, n)| Flag::stored("continent", n, n, why("landmass")))).collect()
    }
}

/// The roads and sea lanes as the app last laid them, beside the live ones the user can delete from. What is in here and
/// not on the map was removed by hand, so a deletion, its undo and Clear ways need no bookkeeping of their own.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Network {
    /// Every road by what it joins, with its id.
    pub roads: Vec<(WayIdentity, u64)>,
    /// Every sea lane by its ends ([`lane_end`]), with a mark that finds it among the live ones ([`lane_mark`]).
    pub lanes: Vec<(WayIdentity, [i64; 5])>,
    /// Removed roads and lanes that this world would not have anyway. Kept for the world that has them again.
    pub gone_roads: BTreeSet<WayIdentity>,
    pub gone_lanes: BTreeSet<WayIdentity>,
}

/// Marks a lane end that is a river mouth: bit 52, which no settlement id reaches and which JSON numbers still hold exactly.
const MOUTH: u64 = 1 << 52;

/// One end of a sea lane as a stable number: the settlement on that cell, or the cell itself for a river mouth ([`MOUTH`],
/// the row from bit 20 on, the column below).
fn lane_end(p: Option<&(f64, f64)>, by_cell: &HashMap<(usize, usize), u64>) -> u64 {
    let (x, y) = p.map_or((0, 0), |p| (p.0.max(0.0) as usize, p.1.max(0.0) as usize));
    by_cell.get(&(x, y)).copied().unwrap_or(MOUTH | ((y as u64) << 20) | x as u64)
}

/// The cells of a lane's ends and its number of points. A lane has no id; these are whole numbers, so they survive a
/// save exactly.
fn lane_mark(r: &SeaRoute) -> [i64; 5] {
    let at = |p: Option<&(f64, f64)>| p.map_or([0, 0], |p| [p.0 as i64, p.1 as i64]);
    let ([a, b], [c, d]) = (at(r.pts.first()), at(r.pts.last()));
    [a, b, c, d, r.pts.len() as i64]
}

/// The identity of every lane, in order: its two ends, lower first, and its ordinal among the lanes of that pair.
fn lane_identities(lanes: &[SeaRoute], settlements: &[NamedSettlement]) -> Vec<WayIdentity> {
    let by_cell: HashMap<(usize, usize), u64> = settlements.iter().map(|s| ((s.placement.x, s.placement.y), s.tid)).collect();
    let mut nth: HashMap<(u64, u64), usize> = HashMap::new();
    lanes
        .iter()
        .map(|r| {
            let (a, b) = (lane_end(r.pts.first(), &by_cell), lane_end(r.pts.last(), &by_cell));
            let pair = (a.min(b), a.max(b));
            let n = nth.entry(pair).or_insert(0);
            *n += 1;
            (pair.0, pair.1, *n - 1)
        })
        .collect()
}

impl Network {
    /// The network as just laid. Must be called before anything is removed from it.
    pub fn of(ways: &[Way], lanes: &[SeaRoute], settlements: &[NamedSettlement]) -> Self {
        let mut roads: Vec<_> = civ_way_tid_index(ways, settlements).into_iter().collect();
        roads.sort_unstable();
        Network { roads, lanes: lane_identities(lanes, settlements).into_iter().zip(lanes.iter().map(lane_mark)).collect(), ..Default::default() }
    }

    /// Moves every cell in it to the column `col` says, with a re-centred map.
    pub fn turn(&mut self, col: impl Fn(usize) -> usize) {
        let end = |e: u64| if e & MOUTH == 0 { e } else { (e & !0xF_FFFF) | col((e & 0xF_FFFF) as usize) as u64 };
        let id = |(a, b, n): WayIdentity| (end(a).min(end(b)), end(a).max(end(b)), n);
        for (k, mark) in &mut self.lanes {
            *k = id(*k);
            for x in [0, 2] {
                mark[x] = col(mark[x].max(0) as usize) as i64;
            }
        }
        self.gone_lanes = std::mem::take(&mut self.gone_lanes).into_iter().map(id).collect();
    }

    /// What the user removed from it: the two last members, `ways` and `lanes` being the live ones.
    pub fn removed(&self, ways: &[Way], lanes: &[SeaRoute]) -> Self {
        let roads_there: HashSet<u64> = ways.iter().map(|w| w.tid).collect();
        let lanes_there: HashSet<[i64; 5]> = lanes.iter().map(lane_mark).collect();
        Network {
            roads: Vec::new(),
            lanes: Vec::new(),
            gone_roads: self.roads.iter().filter(|r| !roads_there.contains(&r.1)).map(|r| r.0).chain(self.gone_roads.iter().copied()).collect(),
            gone_lanes: self.lanes.iter().filter(|r| !lanes_there.contains(&r.1)).map(|r| r.0).chain(self.gone_lanes.iter().copied()).collect(),
        }
    }
}

/// Records the network of `civ` as laid, then takes out again what the user had removed (`removed`,
/// [`Network::removed`]), or everything when the user cleared them all (`cleared`, [`PlaceRecord::ways_cleared`]). What this
/// world does not have stays recorded.
pub(crate) fn remove_ways_again(civ: &mut CivData, removed: &Network, cleared: bool) {
    let mut net = Network::of(&civ.ways, &civ.sea_routes, &civ.settlements);
    let drop_road: HashSet<u64> = net.roads.iter().filter(|r| cleared || removed.gone_roads.contains(&r.0)).map(|r| r.1).collect();
    civ.ways.retain(|w| !cleared && !drop_road.contains(&w.tid));
    let mut ids = net.lanes.iter().map(|r| r.0);
    civ.sea_routes.retain(|_| !cleared && ids.next().is_none_or(|id| !removed.gone_lanes.contains(&id)));
    let not_here = |gone: &BTreeSet<WayIdentity>, here: BTreeSet<WayIdentity>| gone.difference(&here).copied().collect();
    net.gone_roads = not_here(&removed.gone_roads, net.roads.iter().map(|r| r.0).collect());
    net.gone_lanes = not_here(&removed.gone_lanes, net.lanes.iter().map(|r| r.0).collect());
    civ.places.network = Some(net);
    civ.places.ways_cleared = cleared;
}

/// Takes the settlements of factions that `civ`'s roster does not have (the user removed them) out of every faction, as
/// `FactionRoster::remove_last` does. Returns whether there was one; the claims then have to be computed again.
pub(crate) fn unclaim(civ: &mut CivData) -> bool {
    let n = civ.faction_roster.0.len() as i32;
    let mut any = false;
    for s in civ.settlements.iter_mut().filter(|s| s.placement.faction >= n) {
        s.placement.faction = 0;
        any = true;
    }
    any
}

/// How many things the user removed: roads, lanes, the claims (one), factions, and all settlements at once (one). Single
/// settlements are counted by [`place_edits`].
pub(crate) fn removals(civ: &CivData) -> usize {
    let r = civ.places.network.as_ref().map(|n| n.removed(&civ.ways, &civ.sea_routes)).unwrap_or_default();
    let factions = civ.places.factions.len().saturating_sub(civ.faction_roster.0.len());
    r.gone_roads.len() + r.gone_lanes.len() + usize::from(civ.places.claims_cleared) + usize::from(civ.places.places_cleared) + factions
}

impl PlaceRecord {
    /// The record of a fresh placement.
    pub fn of(settlements: &[NamedSettlement], roster: &FactionRoster) -> Self {
        let mut r = PlaceRecord { generated: Some(settlements.to_vec()), ..Default::default() };
        r.note_factions(roster);
        r
    }

    /// Which of faction `i`'s culture and technology are the user's, its row now being `e`: what was known, and what
    /// differs from the seeded values. Both, when those were not recorded.
    fn faction_edits(&self, i: usize, e: &crate::civ_roster_bridge::FactionEntry) -> (bool, bool) {
        let (c, t) = self.faction_set.get(&i).copied().unwrap_or_default();
        self.factions.get(i).map_or((true, true), |(culture, tech)| (c || e.culture != *culture, t || e.ag_tech != *tech))
    }

    /// Every faction of `roster` whose culture or technology is the user's. None when no seeds were recorded.
    pub fn faction_sets(&self, roster: &FactionRoster) -> BTreeMap<usize, (bool, bool)> {
        let rows = roster.0.iter().enumerate().take(self.factions.len()).skip(1);
        rows.map(|(i, e)| (i, self.faction_edits(i, e))).filter(|(_, s)| s.0 || s.1).collect()
    }

    /// The last faction (its index was `idx`) was removed. The places as generated follow, or each of its settlements would
    /// read as one the user edited. The seeds stay longer than the roster: that is what says it was removed.
    pub fn faction_removed(&mut self, idx: i32) {
        self.each_settlement(|s| {
            if s.placement.faction == idx {
                s.placement.faction = 0;
            }
        });
    }

    /// Records what `roster` was seeded with. Must be called before any user's roster is put over it.
    pub fn note_factions(&mut self, roster: &FactionRoster) {
        self.factions = roster.0.iter().map(|e| (e.culture.clone(), e.ag_tech.clone())).collect();
    }

    /// Runs `f` on every settlement this record holds.
    pub fn each_settlement(&mut self, mut f: impl FnMut(&mut NamedSettlement)) {
        let held = self.parked.iter_mut().chain(self.placed.iter_mut()).flat_map(|p| p.generated.iter_mut().chain(p.live.iter_mut()));
        self.generated.iter_mut().flatten().chain(held).chain(&mut self.earlier).for_each(&mut f);
    }

    /// Must be called before a settlement is taken out of `settlements` without the ways and provinces being built again.
    pub fn before_delete(&mut self, settlements: &[NamedSettlement]) {
        for order in [&mut self.road_order, &mut self.seat_order] {
            if order.is_empty() {
                *order = settlements.iter().map(|s| s.tid).collect();
            }
        }
    }
}

/// `settlements` as the indices recorded under `order` see it: one row for each recorded id. `None` when they fit the
/// live list. Only the ids of the rows are meant; a deleted settlement keeps its place with its id.
fn indexed(settlements: &[NamedSettlement], order: &[u64]) -> Option<Vec<NamedSettlement>> {
    let any = settlements.first()?;
    (!order.is_empty()).then(|| {
        let row = |&t: &u64| settlements.iter().find(|s| s.tid == t).cloned().unwrap_or_else(|| NamedSettlement { tid: t, name: String::new(), ..any.clone() });
        order.iter().map(row).collect()
    })
}

/// Where province `p`'s seat stands in `settlements` now, or `None` when the seat was deleted.
///
/// Why: deleting a settlement shifts every later index down and builds no province again, so until the next recompute
/// `p.capital_settlement_index` counts in the list from before the deletion ([`PlaceRecord::seat_order`], `seat_order`
/// here). Every reader that wants the town, not the stored number, asks this.
///
/// Never answer with another town: a deleted seat is `None`, and so is an index past the list it counts in.
pub(crate) fn seat_now(settlements: &[NamedSettlement], seat_order: &[u64], p: &cartalith_civ::Province) -> Option<usize> {
    let i = p.capital_settlement_index;
    if seat_order.is_empty() {
        return (i < settlements.len()).then_some(i);
    }
    let tid = *seat_order.get(i)?;
    settlements.iter().position(|s| s.tid == tid)
}

/// `c`'s provinces as their seats stand now ([`seat_now`]): the rows with the index moved into the live list, and without
/// the ones whose seat was deleted. For a reader that takes the whole list, as the region labels do. Never stored: the
/// stored rows keep counting in `seat_order` until the next recompute.
pub(crate) fn seated_provinces(c: &CivData) -> Vec<cartalith_civ::Province> {
    let row = |p: &cartalith_civ::Province| {
        let i = seat_now(&c.settlements, &c.places.seat_order, p)?;
        Some(cartalith_civ::Province { capital_settlement_index: i, ..p.clone() })
    };
    c.province_list.iter().filter_map(row).collect()
}

/// The ids of `c`'s roads by what they join, right also after a settlement was deleted ([`PlaceRecord::road_order`]).
pub(crate) fn road_ids(c: &CivData) -> HashMap<WayIdentity, u64> {
    let list = indexed(&c.settlements, &c.places.road_order);
    civ_way_tid_index(&c.ways, list.as_deref().unwrap_or(&c.settlements))
}

/// [`road_ids`], then the roads the user removed (laid again for a moment and taken out again, each keeps its own id),
/// then those of the recorded years, newest first: a road that was away with its town is the same road to the timeline.
fn known_road_ids(c: &CivData) -> HashMap<WayIdentity, u64> {
    let mut ids = road_ids(c);
    let removed = c.places.network.iter().flat_map(|n| n.roads.iter().copied());
    let recorded = c.timeline.iter().rev().flat_map(|y| civ_way_tid_index(&y.ways, &y.settlements));
    for (k, t) in removed.chain(recorded) {
        ids.entry(k).or_insert(t);
    }
    ids
}

/// Moves every settlement and road id of `civ`, a layer numbered from 1, up by `base`.
///
/// Auto-populate deals new ids to new places. Dealt from 1 they would be ids that the old places had, and that notes,
/// pictures, frozen towns and waiting edits still name: they would open on unrelated settlements, and an edit that finds
/// its place again would make two settlements with one id. An id is never dealt twice.
pub(crate) fn shift_ids(civ: &mut CivData, base: u64) {
    let up = |t: &mut u64| {
        if *t != 0 {
            *t += base;
        }
    };
    civ.settlements.iter_mut().chain(civ.places.generated.iter_mut().flatten()).for_each(|s| up(&mut s.tid));
    civ.ways.iter_mut().for_each(|w| up(&mut w.tid));
    civ.village_tids = civ.village_tids.iter().map(|t| t + base).collect();
    civ.place_extras = PlaceExtrasTable(std::mem::take(&mut civ.place_extras.0).into_iter().map(|(t, e)| (t + base, e)).collect());
    for r in civ.places.network.iter_mut().flat_map(|n| n.roads.iter_mut()) {
        up(&mut r.1);
    }
    civ.next_tid += base;
}

/// The part of the outgoing civ layer a regenerate needs. Built from the whole [`CivData`] so that its per-cell grids
/// (territory, provinces, density, water) are dropped here and not held through the generate.
pub(crate) struct OldCiv {
    /// The live settlements, edits included.
    pub settlements: Vec<NamedSettlement>,
    /// See [`PlaceRecord`].
    pub places: PlaceRecord,
    /// The place-editor rows.
    pub extras: PlaceExtrasTable,
    /// The village flags.
    pub village_tids: HashSet<u64>,
    /// The id counter. Everything new is numbered from here.
    pub next_tid: u64,
    /// The route network by identity, so an unchanged road keeps its id on the timeline.
    pub way_tids: HashMap<WayIdentity, u64>,
    /// What the user removed from that network.
    pub removed: Network,
    /// The names Rename all gave.
    pub given: GivenNames,
    /// The faction roster.
    pub roster: FactionRoster,
    /// The custom religions the roster names.
    pub religions: cartalith_civ::religion_library::ReligionLibrary,
    /// The recorded years.
    pub timeline: Vec<cartalith_civ::timeline::TimelineSnapshot>,
    /// The year cursor.
    pub year: i64,
    /// The recorded year the claims on screen came from.
    pub territory_year: Option<i64>,
    /// Whether hand-given names were recorded (`CivData::names_tracked`).
    pub names_tracked: bool,
    /// Every province.
    pub provinces: Vec<OldProvince>,
    /// Every landmass.
    pub continents: Vec<Continent>,
    /// The belief simulation and the roster column it was run on.
    pub belief: (Vec<cartalith_civ::belief::SettlementReligionState>, Vec<String>),
}

impl OldCiv {
    /// What stands in for a civilisation that is not there, when there are still things filed by its ids: new settlements are
    /// numbered above `highest`, so none of those ids comes to mean another town.
    pub fn unknown(highest: u64) -> Self {
        OldCiv {
            settlements: Vec::new(),
            places: PlaceRecord { generated: Some(Vec::new()), ..Default::default() },
            extras: PlaceExtrasTable::default(),
            village_tids: HashSet::new(),
            next_tid: highest.saturating_add(1),
            way_tids: HashMap::new(),
            removed: Network::default(),
            given: GivenNames::default(),
            roster: FactionRoster(Vec::new()),
            religions: Default::default(),
            timeline: Vec::new(),
            year: 0,
            territory_year: None,
            names_tracked: true,
            provinces: Vec::new(),
            continents: Vec::new(),
            belief: Default::default(),
        }
    }

    /// This layer with every settlement's column changed by `col`, for the match against settlements in other columns.
    pub fn with_columns(&self, col: impl Fn(usize) -> usize) -> (Vec<NamedSettlement>, PlaceRecord) {
        let (mut live, mut places) = (self.settlements.clone(), self.places.clone());
        live.iter_mut().for_each(|s| s.placement.x = col(s.placement.x));
        places.each_settlement(|s| s.placement.x = col(s.placement.x));
        (live, places)
    }

    /// The settlement ids that this layer itself names: the towns of the recorded years, the ends of removed roads and
    /// lanes, and the seats of provinces with a given name, or that the user's data names (`bound_provinces`, by id). As with
    /// a note's town (`BoundIds`), such a place must have its id again when it comes back, edited or not: the timeline would
    /// otherwise show it as gone and another as new, a removed road would return with it, and a province is known by its
    /// seat alone.
    pub fn held_ids<'a>(&'a self, bound_provinces: &'a BTreeSet<i32>) -> impl Iterator<Item = u64> + 'a {
        let ends = self.removed.gone_roads.iter().chain(&self.removed.gone_lanes).flat_map(|r| [r.0, r.1]);
        let seats = self.seats_known().filter(|p| bound_provinces.contains(&p.0)).map(|p| p.1);
        ends.chain(recorded_ids(&self.timeline)).chain(self.given.provinces.iter().map(|p| p.0)).chain(seats)
    }

    /// The settlements that journey `id`'s ends are looked for among: the ones it waits for ([`PlaceRecord::awaited`]), where
    /// they stood, then those on the map. The first of two on one spot is taken (`journey_progress::bind_endpoint`), so a
    /// town that stands there by now is not mistaken for the one the journey goes to.
    pub fn places_of_journey(&self, id: u64) -> Vec<NamedSettlement> {
        let waits = |q: &&ParkedPlace| self.places.awaited.iter().any(|e| (e.0, e.2) == (id, q.tid));
        self.places.parked.iter().filter(waits).filter_map(|q| q.live.as_ref()).chain(&self.settlements).cloned().collect()
    }

    /// The id and the seat of every province of the outgoing world, then of those it was waiting for ([`AwayRegions`]).
    fn seats_known(&self) -> impl Iterator<Item = (i32, u64)> + '_ {
        self.provinces.iter().map(|o| (o.id, o.seat)).chain(self.places.away.provinces.iter().copied())
    }

    /// The same for landmasses, by shape.
    fn shapes_known(&self) -> impl Iterator<Item = (i32, [usize; 5])> + '_ {
        self.continents.iter().map(|o| (o.id, shape(o))).chain(self.places.away.continents.iter().copied())
    }

    /// The same, from a layer that stays in use: Auto-populate still needs it to merge from. Copies the recorded years.
    pub fn copy_of(c: &CivData) -> Self {
        OldCiv {
            way_tids: known_road_ids(c),
            removed: c.places.network.as_ref().map(|n| n.removed(&c.ways, &c.sea_routes)).unwrap_or_default(),
            provinces: seats(c),
            given: GivenNames::in_force(c),
            settlements: c.settlements.clone(),
            places: c.places.clone(),
            extras: c.place_extras.clone(),
            village_tids: c.village_tids.clone(),
            next_tid: c.next_tid,
            roster: c.faction_roster.clone(),
            religions: c.religions.clone(),
            timeline: c.timeline.clone(),
            year: c.year,
            territory_year: c.territory_year,
            names_tracked: c.names_tracked,
            continents: c.continents.clone(),
            belief: (c.belief.clone(), c.belief_seed_key.clone()),
        }
    }
}

/// A province of the outgoing world. Its identity is its seat (`conflict_bridge`'s rule), and its name comes from the
/// seat's.
pub(crate) struct OldProvince {
    id: i32,
    seat: u64,
    seat_name: String,
    name: String,
}

/// Every province of `c` that has a seat.
pub(crate) fn seats(c: &CivData) -> Vec<OldProvince> {
    let list = indexed(&c.settlements, &c.places.seat_order);
    let list = list.as_deref().unwrap_or(&c.settlements);
    let row = |p: &cartalith_civ::Province| {
        let s = list.get(p.capital_settlement_index)?;
        Some(OldProvince { id: p.id, seat: s.tid, seat_name: s.name.clone(), name: p.name.clone() })
    };
    c.province_list.iter().filter_map(row).collect()
}

/// Every settlement id in `years`, with repeats.
fn recorded_ids(years: &[cartalith_civ::timeline::TimelineSnapshot]) -> impl Iterator<Item = u64> + '_ {
    years.iter().flat_map(|y| y.settlements.iter().map(|s| s.tid))
}

impl From<CivData> for OldCiv {
    /// Takes the small half and drops the grids.
    fn from(c: CivData) -> Self {
        OldCiv {
            way_tids: known_road_ids(&c),
            removed: c.places.network.as_ref().map(|n| n.removed(&c.ways, &c.sea_routes)).unwrap_or_default(),
            provinces: seats(&c),
            given: GivenNames::in_force(&c),
            settlements: c.settlements,
            places: c.places,
            extras: c.place_extras,
            village_tids: c.village_tids,
            next_tid: c.next_tid,
            roster: c.faction_roster,
            religions: c.religions,
            timeline: c.timeline,
            year: c.year,
            territory_year: c.territory_year,
            names_tracked: c.names_tracked,
            continents: c.continents,
            belief: (c.belief, c.belief_seed_key),
        }
    }
}

/// The kept roster over a freshly seeded one. Every row is the user's, except that a culture or a technology level the
/// user never changed ([`PlaceRecord::faction_edits`] in `made`) follows the new parameters: otherwise moving the
/// base technology dial would silently do nothing on a regenerate. `made` without seeds (not recorded) keeps every value.
/// Grown to the new faction count, never shrunk, as `civ_merge`'s Auto-populate arm does; but a faction the user removed
/// does not come back, so then only as many are added as the count was raised by.
pub(crate) fn merge_roster(old: &FactionRoster, made: &PlaceRecord, fresh: &FactionRoster) -> FactionRoster {
    let mut out = old.clone();
    for (i, e) in out.0.iter_mut().enumerate().skip(1) {
        let Some(f) = fresh.0.get(i) else { continue };
        let (culture, tech) = made.faction_edits(i, e);
        if !culture {
            e.culture.clone_from(&f.culture);
        }
        if !tech {
            e.ag_tech.clone_from(&f.ag_tech);
        }
    }
    let seeded = made.factions.len();
    let want = if seeded > old.0.len() { old.0.len() + fresh.0.len().saturating_sub(seeded) } else { fresh.0.len() };
    out.0.extend(fresh.0.iter().take(want).skip(old.0.len()).cloned());
    out
}

/// An old town that looks for itself in a new world.
pub(crate) struct Seek<'a> {
    /// Every place its id has stood at, as the generator made it, the last one first ([`PlaceRecord::earlier`]).
    pub stood: Vec<&'a NamedSettlement>,
    /// It carries an edit, or something names it. Such a one is served before the others.
    pub named: bool,
}

/// The cell a settlement stands on.
fn cell(s: &NamedSettlement) -> (usize, usize) {
    (s.placement.x, s.placement.y)
}

/// Whether two generated records are the very same: cell and name.
fn identical(a: &NamedSettlement, b: &NamedSettlement) -> bool {
    cell(a) == cell(b) && a.name == b.name
}

/// For each of `was`, the index in `now` of the same generated place, or `None`.
///
/// Two places are the same when they have the same cell, or the same **generated** name within `radius` cells: the place
/// moved a little. The radius is the Journey Planner's stop radius and the name is its key, the rule Ruling AO already uses
/// for which town a journey ends at (`journey_progress::bind_endpoint`). A name alone would not do: names are dealt in
/// placement order, so after a change upstream the same name can turn up across the map.
///
/// A chain of such steps leads anywhere (first the name to the next cell, then that cell to another name), so what is found
/// must be the same as **every** place in [`Seek::stood`], not only as the last. Then whatever was written on the id, in any
/// of those worlds, still stands on the place it was written on; a town that fits only some of them is another one.
///
/// Cell and name together come first, then the cell, then the name nearby, and no place of `now` is given out twice.
pub(crate) fn match_places(was: &[Seek], now: &[NamedSettlement], radius: f64, wrap_w: Option<usize>) -> Vec<Option<usize>> {
    let by_cell: HashMap<(usize, usize), usize> = now.iter().enumerate().rev().map(|(i, s)| (cell(s), i)).collect();
    // The square of the distance to a place of the same name, when that is close enough.
    let moved = |a: &NamedSettlement, b: &NamedSettlement| {
        let mut dx = (a.placement.x as f64 - b.placement.x as f64).abs();
        if let Some(gw) = wrap_w {
            dx = dx.min(gw as f64 - dx);
        }
        let dy = a.placement.y as f64 - b.placement.y as f64;
        Some(dx * dx + dy * dy).filter(|d2| a.name == b.name && *d2 < radius * radius)
    };
    let mut taken = vec![false; now.len()];
    let mut out = vec![None; was.len()];
    for step in 0..3 {
        for named in [true, false] {
            for (w, slot) in was.iter().zip(&mut out).filter(|(w, _)| w.named == named) {
                if slot.is_some() {
                    continue;
                }
                let fits = |i: usize, taken: &[bool]| !taken[i] && w.stood.iter().all(|p| cell(p) == cell(&now[i]) || moved(p, &now[i]).is_some());
                let at = |p: &NamedSettlement| match step {
                    0 => by_cell.get(&cell(p)).copied().filter(|&i| identical(p, &now[i]) && fits(i, &taken)),
                    1 => by_cell.get(&cell(p)).copied().filter(|&i| fits(i, &taken)),
                    _ => {
                        let near = now.iter().enumerate().filter_map(|(i, s)| Some((i, moved(p, s)?))).filter(|n| fits(n.0, &taken));
                        near.min_by(|a, b| a.1.total_cmp(&b.1)).map(|n| n.0)
                    }
                };
                *slot = w.stood.iter().find_map(|p| at(p));
                if let Some(i) = *slot {
                    taken[i] = true;
                }
            }
        }
    }
    out
}

/// Whether `row` holds anything a person entered, the founding year aside ([`PlaceSet::founded`]).
fn is_user_row(row: &PlaceExtras) -> bool {
    PlaceExtras { founded: None, ..row.clone() } != PlaceExtras::default()
}

/// The settlements of `old` that have to find their place in a new world: the ones a generator made (whether it did is
/// what a match is asked of), and the ones the user put down. Parked ones are among both.
fn candidates(old: &OldCiv, live: &[NamedSettlement], places: &PlaceRecord) -> (Vec<ParkedPlace>, Vec<ParkedPlace>) {
    let recorded = places.generated.is_some();
    let base: Vec<NamedSettlement> = places.generated.clone().unwrap_or_else(|| {
        live.iter().filter(|s| s.placement.suit != 0.0 || old.village_tids.contains(&s.tid)).cloned().collect()
    });
    let known: HashSet<u64> = base.iter().map(|s| s.tid).chain(places.placed.iter().map(|q| q.tid)).collect();
    let mut on_map: HashMap<u64, NamedSettlement> = live.iter().map(|s| (s.tid, s.clone())).collect();

    // The candidates: the old world's generated places, then what earlier regenerates parked.
    let mut want: Vec<ParkedPlace> = base
        .into_iter()
        .map(|g| ParkedPlace {
            tid: g.tid,
            live: on_map.remove(&g.tid),
            extras: old.extras.0.get(&g.tid).cloned(),
            village: old.village_tids.contains(&g.tid),
            set: places.set.get(&g.tid).copied().unwrap_or_default(),
            generated: Some(g),
            placed: false,
            reason: if recorded { ParkReason::NoPlace } else { ParkReason::Unrecorded },
        })
        .collect();
    want.extend(places.placed.iter().map(|q| ParkedPlace {
        live: on_map.remove(&q.tid),
        extras: old.extras.0.get(&q.tid).cloned(),
        village: old.village_tids.contains(&q.tid),
        ..q.clone()
    }));
    let (parked_generated, parked_by_hand): (Vec<_>, Vec<_>) = places.parked.iter().cloned().partition(|p| p.generated.is_some());
    want.extend(parked_generated);
    let by_hand = live
        .iter()
        .filter(|s| !known.contains(&s.tid))
        .map(|s| ParkedPlace {
            tid: s.tid,
            generated: None,
            live: Some(s.clone()),
            extras: old.extras.0.get(&s.tid).cloned(),
            village: old.village_tids.contains(&s.tid),
            set: PlaceSet::default(),
            placed: false,
            reason: ParkReason::Water,
        })
        .chain(parked_by_hand);
    (want, by_hand.collect())
}

/// Puts the user's place edits onto the freshly generated `civ`, and gives its settlements and ways the old world's
/// ids. Returns whether the settlement list, or a value the derived layers read (tier, faction, population), changed,
/// so that roads, territory and trade must be derived again.
///
/// - A **matched** place takes its old `tid`, every field the user changed, and its place-editor row. One the user
///   deleted is removed again.
/// - A place the **user put down** (absent from the record) is put back at its cell when `stands` says it can stand
///   there. It replaces a newly generated settlement on that very cell.
/// - A world whose settlements the user cleared ([`PlaceRecord::places_cleared`]) gets no generated place at all.
/// - What is the user's stays on the place it was made on: an id that carries an edit, or that `bound` names, is never
///   given to another town ([`match_places`], [`PlaceRecord::earlier`]). The town that is there gets an id of its own.
/// - Everything else that carries an edit, or that `bound` names (a link, a conflict, a frozen town), is **parked**.
///   Places parked by earlier regenerates are tried again.
///
/// With no record (a project saved before it) the user's own fields cannot be told from generated ones, so a matched
/// place keeps all of its old values, a place with zero suitability that is no village is taken for hand-placed (what
/// `civ_drop_settlement` writes, and placement does not), and every other unmatched place is parked.
///
/// `old_live` and `old_places` are `old`'s own, in the columns of `civ` ([`OldCiv::with_columns`]).
///
/// `derive_later`: the caller will derive the layer again whatever this returns, so a way that matches no old one keeps
/// the unassigned id and draws none from the counter; two regenerates of one world then end at the same counter.
#[allow(clippy::too_many_arguments)]
pub(crate) fn reattach(
    old: &OldCiv,
    old_live: &[NamedSettlement],
    old_places: &PlaceRecord,
    civ: &mut CivData,
    radius: f64,
    wrap_w: Option<usize>,
    stands: &dyn Fn(&NamedSettlement) -> bool,
    bound: &HashSet<u64>,
    derive_later: bool,
) -> bool {
    let recorded = old_places.generated.is_some();
    // A founding year of `None` is the user's own clearing only in a world whose places were given years at all.
    let years_given = old.extras.0.values().any(|e| e.founded.is_some());
    let (want, by_hand) = candidates(old, old_live, old_places);
    // An unrecorded world's own places come first and say so; everything else was measured when it was parked.
    let measured = |w: &ParkedPlace| recorded || w.reason != ParkReason::Unrecorded || old_places.parked.iter().any(|q| q.tid == w.tid);
    let mut earlier: HashMap<u64, Vec<&NamedSettlement>> = HashMap::new();
    for p in &old_places.earlier {
        earlier.entry(p.tid).or_default().push(p);
    }
    let seeks: Vec<Seek> = want
        .iter()
        .map(|w| {
            let named = w.is_edit() || bound.contains(&w.tid);
            // Nothing is on an unnamed one yet, so where it stood before does not matter.
            let before = earlier.get(&w.tid).filter(|_| named).into_iter().flatten().copied();
            Seek { stood: w.generated.iter().chain(before).collect(), named }
        })
        .collect();
    let hit = match_places(&seeks, &civ.settlements, radius, wrap_w);
    // Where each named one has stood, for the world after this. Two names on one cell already bind it to that cell.
    let mut stood: Vec<NamedSettlement> = Vec::new();
    for ((w, s), h) in want.iter().zip(&seeks).zip(&hit).filter(|((_, s), _)| s.named && !old_places.places_cleared) {
        let first = stood.len();
        for p in &s.stood {
            let of = &stood[first..];
            if !of.iter().any(|o| identical(o, p)) && of.iter().filter(|o| cell(o) == cell(p)).count() < 2 {
                stood.push(NamedSettlement { tid: w.tid, ..(*p).clone() });
            }
        }
        // One that has only ever stood where it is: that place is on record without this.
        let here = h.map_or(s.stood[0], |i| &civ.settlements[i]);
        if stood.len() == first + 1 && identical(&stood[first], here) {
            stood.pop();
        }
    }

    // Ids first: the old one for a matched place, a never-issued one for any other.
    let first_new = old.next_tid.max(1);
    let mut next = first_new;
    let mut tids: Vec<u64> = vec![0; civ.settlements.len()];
    for (w, h) in want.iter().zip(&hit) {
        if let Some(i) = *h {
            tids[i] = w.tid;
        }
    }
    for t in tids.iter_mut().filter(|t| **t == 0) {
        *t = next;
        next += 1;
    }
    let renumber: HashMap<u64, u64> = civ.settlements.iter().zip(&tids).map(|(s, &t)| (s.tid, t)).collect();
    civ.village_tids = civ.village_tids.iter().filter_map(|t| renumber.get(t).copied()).collect();
    civ.place_extras = PlaceExtrasTable(std::mem::take(&mut civ.place_extras.0).into_iter().filter_map(|(t, e)| Some((*renumber.get(&t)?, e))).collect());
    for (s, &t) in civ.settlements.iter_mut().zip(&tids) {
        s.tid = t;
    }
    // Cleared on purpose: what was generated goes again, and its ids are not used up. Only the user's own come back below.
    let emptied = old_places.places_cleared;
    let mut gone: BTreeSet<usize> = if emptied { (0..civ.settlements.len()).collect() } else { BTreeSet::new() };
    if emptied {
        next = first_new;
    }
    civ.places.places_cleared = emptied;
    civ.places.generated = Some(if emptied { Vec::new() } else { civ.settlements.clone() });

    // The edits.
    let mut derive = false;
    let mut parked: Vec<ParkedPlace> = Vec::new();
    let mut put_back: Vec<ParkedPlace> = Vec::new();
    // What was put back on the map with something of the user's, by its index.
    let mut back: HashMap<usize, ParkedPlace> = HashMap::new();
    civ.places.set.clear();
    civ.places.earlier = stood;
    for (mut w, h) in want.into_iter().zip(hit) {
        let Some(g) = w.generated.clone() else { continue };
        let measured = measured(&w);
        if let Some(l) = w.live.as_ref().filter(|_| measured) {
            w.set = w.set.or(PlaceSet::differing(l, w.extras.as_ref(), &g, years_given));
        }
        let Some(i) = h else {
            if w.placed && w.live.is_some() {
                put_back.push(w);
                continue;
            }
            if w.is_edit() || bound.contains(&w.tid) {
                parked.push(w);
            }
            continue;
        };
        let Some(l) = w.live.as_ref() else {
            gone.insert(i);
            continue;
        };
        if w.is_edit() || bound.contains(&w.tid) {
            back.insert(i, w.clone());
        }
        let s = &mut civ.settlements[i];
        // Not recorded: measured against the new place itself, so every old value that differs is kept.
        let set = if measured { w.set } else { PlaceSet { founded: w.set.founded, ..PlaceSet::differing(l, None, s, false) } };
        let was = s.clone();
        if set.name {
            s.name.clone_from(&l.name);
        }
        if set.tier {
            (s.placement.kind, s.placement.capital) = (l.placement.kind, l.placement.capital);
        }
        if set.faction {
            s.placement.faction = l.placement.faction;
        }
        if set.pop {
            s.pop = l.pop;
        }
        derive |= (was.pop, &was.placement) != (s.pop, &s.placement);
        if set.any() {
            civ.places.set.insert(w.tid, set);
        }
        if let Some(mut row) = w.extras {
            let own_year = if measured { set.founded } else { row.founded != Some(generation_founding_year(g.pop)) && (row.founded.is_some() || years_given) };
            if !own_year {
                row.founded = civ.place_extras.0.get(&w.tid).and_then(|e| e.founded);
            }
            civ.place_extras.0.insert(w.tid, row);
        }
    }

    // The places the user put down.
    let made = civ.settlements.len();
    for p in put_back.into_iter().chain(by_hand) {
        let Some(s) = p.live.as_ref() else { continue };
        if !stands(s) {
            parked.push(ParkedPlace { reason: ParkReason::Water, ..p });
            continue;
        }
        let cell = (s.placement.x, s.placement.y);
        // One settlement a spot. Of two that the user put down the one on the map stays, and one of theirs stays over a
        // generated one; whatever else is of theirs there waits.
        if civ.settlements[made..].iter().any(|o| (o.placement.x, o.placement.y) == cell) {
            parked.push(ParkedPlace { reason: ParkReason::Taken, ..p });
            continue;
        }
        for (i, _) in civ.settlements.iter().enumerate().filter(|(i, o)| (o.placement.x, o.placement.y) == cell && !gone.contains(i)).collect::<Vec<_>>() {
            gone.insert(i);
            // Not generated in this world, then: on record it would read as a settlement the user deleted.
            let tid = civ.settlements[i].tid;
            civ.places.generated.iter_mut().for_each(|g| g.retain(|s| s.tid != tid));
            parked.extend(back.remove(&i).map(|w| ParkedPlace { reason: ParkReason::Taken, ..w }));
        }
        civ.settlements.push(s.clone());
        if let Some(e) = p.extras.clone() {
            civ.place_extras.0.insert(p.tid, e);
        }
        if p.village {
            civ.village_tids.insert(p.tid);
        }
        if p.placed {
            civ.places.placed.push(ParkedPlace { live: None, extras: None, ..p });
        }
        derive = true;
    }
    if !gone.is_empty() {
        remove_places(civ, &gone);
        derive = true;
    }
    parked.sort_by_key(|p| p.tid);
    civ.places.parked = parked;

    // The routes: an unchanged one keeps its id.
    for w in &mut civ.ways {
        w.tid = 0;
    }
    civ_inherit_way_tids(&mut civ.ways, &civ.settlements, &old.way_tids);
    if !(derive || derive_later) {
        for w in &mut civ.ways {
            w.tid = cartalith_civ::timeline::civ_assign_tid(w.tid, &mut next);
        }
    }
    civ.next_tid = next;
    derive
}

/// Puts the waiting edit `tid` on the map as a settlement the user placed, at its old cell and with its id, its values
/// and its place-editor row (owner, Ruling LC item 22). Returns its index, or why not; nothing has changed then.
///
/// `dry` says whether a settlement can stand on a cell of the `dims` map. The roads and borders do not know it until they
/// are computed again; the caller marks them stale.
pub(crate) fn put_on_map(civ: &mut CivData, tid: u64, dims: (usize, usize), dry: &dyn Fn(usize, usize) -> bool) -> Result<usize, String> {
    let at = civ.places.parked.iter().position(|q| q.tid == tid && q.is_edit() && q.live.is_some());
    let Some((at, s)) = at.and_then(|i| Some((i, civ.places.parked[i].live.clone()?))) else {
        return Err("no edited settlement waits under that number".to_string());
    };
    let (x, y) = (s.placement.x, s.placement.y);
    if x >= dims.0 || y >= dims.1 {
        return Err(format!("{} stood outside this map", s.name));
    }
    if !dry(x, y) {
        return Err(format!("the ground where {} stood is water in this world", s.name));
    }
    if let Some(o) = civ.settlements.iter().find(|o| (o.placement.x, o.placement.y) == (x, y) || o.tid == tid) {
        return Err(format!("{} stands on that spot already", o.name));
    }
    let q = civ.places.parked.remove(at);
    if let Some(e) = q.extras.clone() {
        civ.place_extras.0.insert(tid, e);
    }
    if q.village {
        civ.village_tids.insert(tid);
    }
    if q.generated.is_some() {
        civ.places.placed.push(ParkedPlace { live: None, extras: None, placed: true, ..q });
    }
    civ.settlements.push(s);
    Ok(civ.settlements.len() - 1)
}

/// Takes the settlements at `gone` out and moves every index into the list along. A road or a province of a removed
/// place goes with it; the caller derives the layer again, so this only has to leave the ways that stay correctly
/// named by their ends.
fn remove_places(civ: &mut CivData, gone: &BTreeSet<usize>) {
    let to = |i: usize| (!gone.contains(&i)).then(|| i - gone.range(..i).count());
    for &i in gone.iter().rev() {
        let s = civ.settlements.remove(i);
        civ.place_extras.forget(s.tid);
        civ.village_tids.remove(&s.tid);
        if i < civ.trade_balances.len() {
            civ.trade_balances.remove(i);
        }
        if i < civ.explanations.len() {
            civ.explanations.remove(i);
        }
    }
    civ.ways.retain_mut(|w| match (to(w.a_idx), to(w.b_idx)) {
        (Some(a), Some(b)) => {
            (w.a_idx, w.b_idx) = (a, b);
            true
        }
        _ => false,
    });
    civ.road_edges.retain_mut(|e| match (to(e.a), to(e.b)) {
        (Some(a), Some(b)) => {
            (e.a, e.b) = (a, b);
            true
        }
        _ => false,
    });
    civ.province_list.retain_mut(|p| to(p.capital_settlement_index).map(|i| p.capital_settlement_index = i).is_some());
}

// ------------------------------------------------------------------------------------- provinces and landmasses ---

/// New ids for a renumbered list, so that every id in `bound` (the ids the user's links and snapshots name) means the
/// same thing as before or nothing at all. `rows` is `(id now, the old id of the same thing)`. Returns only the ids that
/// change.
///
/// Provinces and landmasses are numbered afresh by every generate, so without this a note on province 3 would open on
/// whatever is third now. The new world is renumbered rather than the links, because a Markdown note carries the id in
/// its own text (`entity="province:3"`), which this app must not rewrite.
pub(crate) fn hold_ids(rows: &[(i32, Option<i32>)], bound: &BTreeSet<i32>) -> BTreeMap<i32, i32> {
    let mut free = rows.iter().map(|r| r.0).chain(bound.iter().copied()).max().unwrap_or(0);
    let mut out = BTreeMap::new();
    for &(now, was) in rows {
        let new = match was.filter(|w| bound.contains(w)) {
            Some(w) => w,
            None if bound.contains(&now) => {
                free += 1;
                free
            }
            None => now,
        };
        if new != now {
            out.insert(now, new);
        }
    }
    out
}

/// Gives the provinces of `civ` the ids in `ids` (now, new), in the list and in the raster.
fn renumber_provinces(civ: &mut CivData, ids: &BTreeMap<i32, i32>) {
    if ids.is_empty() {
        return;
    }
    for p in &mut civ.province_list {
        p.id = ids.get(&p.id).copied().unwrap_or(p.id);
    }
    for c in &mut civ.provinces {
        if let Some(&n) = ids.get(c) {
            *c = n;
        }
    }
}

/// Keeps every province's id through a pass that built `civ`'s provinces again: the one with the same seat as one of
/// `was` ([`seats`] before the pass) gets its id back, and no other gets an id of `was`. The passes number provinces by
/// their seat's position, so without this a note on province 3 opens on another one as soon as a city is added, deleted
/// or changes tier. The same for the ids `civ` still waits for ([`AwayRegions`]): their own province gets them back and no
/// other does. One the pass took off the map waits from now on too, or the pass after this one would deal its number to
/// another. Changes nothing when the seats are the same ones.
pub(crate) fn keep_province_ids(was: &[OldProvince], civ: &mut CivData) {
    let known: Vec<(i32, u64)> = was.iter().map(|o| (o.id, o.seat)).chain(civ.places.away.provinces.iter().copied()).collect();
    let rows: Vec<_> = seats(civ).iter().map(|p| (p.id, known.iter().find(|k| k.1 == p.seat).map(|k| k.0))).collect();
    let ids = known.iter().map(|k| k.0).collect();
    renumber_provinces(civ, &hold_ids(&rows, &ids));
    civ.places.away.provinces = still_away(known.into_iter(), &ids, &civ.province_list.iter().map(|p| p.id).collect());
}

/// Whether `b` can be the landmass `a` after an edit of the open world's ground: no bound moved by more than a quarter of
/// `a`'s longer side, and the cell count by no more than a quarter. The quarter is a judgement, and wide on purpose: a wrong
/// answer is kept out by asking for the only such pair ([`keep_landmass_ids`]), not by this.
fn alike(a: &[usize; 5], b: &[usize; 5]) -> bool {
    let side = (a[3] - a[1]).max(a[4] - a[2]) + 1;
    a[0].abs_diff(b[0]) * 4 <= a[0] && (1..5).all(|i| a[i].abs_diff(b[i]) * 4 <= side)
}

/// The same for landmasses, by shape. One of `was` whose coast the pass moved (a sculpted shore) is still the same when
/// exactly one landmass of the new layer is [`alike`] and that one is like no other of `was`. Otherwise nobody can say which
/// it is: its number then waits with its old shape and no other landmass gets it, so a note on it comes off and is reported
/// (`WorldGen::regenerate_unfitted`) and never opens on another one.
pub(crate) fn keep_landmass_ids(was: &[Continent], civ: &mut CivData) {
    let (old, new): (Vec<_>, Vec<_>) = (was.iter().map(shape).collect(), civ.continents.iter().map(shape).collect());
    let now = |s: &[usize; 5]| {
        let mut like = new.iter().filter(|n| alike(s, n));
        // One that did not change is alike to itself, so this never passes its number to another.
        let one = like.next().filter(|n| like.next().is_none() && old.iter().filter(|o| alike(o, n)).count() == 1);
        one.copied().unwrap_or(*s)
    };
    let known: Vec<_> = was.iter().map(|c| (c.id, now(&shape(c)))).chain(civ.places.away.continents.iter().copied()).collect();
    let rows: Vec<_> = civ.continents.iter().map(|c| (c.id, known.iter().find(|k| k.1 == shape(c)).map(|k| k.0))).collect();
    let ids = known.iter().map(|k| k.0).collect();
    renumber_landmasses(civ, &hold_ids(&rows, &ids));
    civ.places.away.continents = still_away(known.into_iter(), &ids, &civ.continents.iter().map(|c| c.id).collect());
}

/// Gives the landmasses of `civ` the ids in `ids` (now, new).
fn renumber_landmasses(civ: &mut CivData, ids: &BTreeMap<i32, i32>) {
    for c in &mut civ.continents {
        c.id = ids.get(&c.id).copied().unwrap_or(c.id);
    }
}

/// Carries province and landmass identity across: the ids the user's data names ([`hold_ids`]) and the names. The same
/// province is the one with the same seat (by `tid`), and keeps its name while the seat keeps its own, because the one
/// is made from the other; the same landmass is the one with exactly the same cell count and bounds. A landmass whose
/// coast moved is not guessed at: a note on it is then reported. A named region this world does not have is written down
/// ([`AwayRegions`]), and the one that comes back after any number of such worlds has its id again.
pub(crate) fn hold_regions(old: &OldCiv, civ: &mut CivData, bound_provinces: &BTreeSet<i32>, bound_continents: &BTreeSet<i32>) {
    let mut rows = Vec::new();
    for p in &mut civ.province_list {
        let seat = civ.settlements.get(p.capital_settlement_index);
        let same = seat.and_then(|s| old.provinces.iter().find(|o| o.seat == s.tid));
        if let (Some(o), Some(s)) = (same, seat)
            && o.seat_name == s.name
        {
            p.name.clone_from(&o.name);
        }
        if let Some((_, name)) = seat.and_then(|s| old.given.provinces.iter().find(|g| g.0 == s.tid)) {
            p.name.clone_from(name);
        }
        rows.push((p.id, seat.and_then(|s| old.seats_known().find(|k| k.1 == s.tid)).map(|k| k.0)));
    }
    renumber_provinces(civ, &hold_ids(&rows, bound_provinces));
    let mut rows = Vec::new();
    for c in &mut civ.continents {
        let same = old.continents.iter().find(|o| shape(o) == shape(c));
        if let Some(o) = same {
            c.name.clone_from(&o.name);
        }
        if let Some((_, name)) = old.given.continents.iter().find(|g| g.0 == shape(c)) {
            c.name.clone_from(name);
        }
        rows.push((c.id, old.shapes_known().find(|k| k.1 == shape(c)).map(|k| k.0)));
    }
    renumber_landmasses(civ, &hold_ids(&rows, bound_continents));
    civ.places.given.clone_from(&old.given);
    civ.places.away = AwayRegions {
        provinces: still_away(old.seats_known(), bound_provinces, &civ.province_list.iter().map(|p| p.id).collect()),
        continents: still_away(old.shapes_known(), bound_continents, &civ.continents.iter().map(|c| c.id).collect()),
    };
}

/// Everything a regenerate of the open world cannot carry: the ground edits of `log`, and, for a civilisation saved
/// before the app recorded its network, whatever the user had removed; before the placement record, the painted borders. Such a save holds them merged into the
/// claim grid, so nobody can say whether there are any; saying that is better than rebuilding over them unannounced.
pub(crate) fn lost_rows(log: &HeightLog, places: Option<&PlaceRecord>) -> Vec<Flag> {
    let mut out = log.lost();
    // Exactly such a save has no network; every world made or opened since has one.
    if places.is_some_and(|p| p.network.is_none() && !p.places_cleared) {
        out.push(Flag {
            kind: "removals",
            reason: "this project was saved before the app recorded what you remove: roads, sea lanes, borders, factions or whole settlement layers you removed will come back; what you remove from now on stays removed".to_string(),
            ..Default::default()
        });
    }
    if places.is_some_and(|p| p.generated.is_none()) {
        out.push(Flag {
            kind: "borders",
            reason: "this project was saved before the app recorded painted borders, so any you painted are computed afresh".to_string(),
            ..Default::default()
        });
    }
    out
}

/// Every generated settlement on the map with a field that is the user's: what was known and what differs now. This is
/// what a save records, so a save and a regenerate say the same.
pub(crate) fn place_sets(civ: &CivData) -> BTreeMap<u64, PlaceSet> {
    let made: HashMap<u64, &NamedSettlement> = civ.places.generated.iter().flatten().map(|g| (g.tid, g)).collect();
    let years_given = civ.place_extras.0.values().any(|e| e.founded.is_some());
    let set = |s: &NamedSettlement| {
        let differing = PlaceSet::differing(s, civ.place_extras.0.get(&s.tid), made.get(&s.tid)?, years_given);
        Some((s.tid, civ.places.set.get(&s.tid).copied().unwrap_or_default().or(differing)))
    };
    civ.settlements.iter().filter_map(set).filter(|(_, f)| f.any()).collect()
}

/// The report rows of the place edits that wait. A deletion that waits changes nothing the user can see.
pub(crate) fn waiting_rows(places: &PlaceRecord) -> Vec<Flag> {
    let row = |q: &ParkedPlace| q.live.as_ref().map(|l| Flag { at: Some((l.placement.x, l.placement.y)), ..Flag::stored("place", q.tid, &l.name, q.reason.sentence()) });
    places.parked.iter().filter(|q| q.is_edit()).filter_map(row).collect()
}

/// The report row for the settlements of the recorded years that this world does not have: one for all of them, because
/// the years themselves are whole.
pub(crate) fn years_row(civ: &CivData) -> Option<Flag> {
    let recorded: HashSet<u64> = recorded_ids(&civ.timeline).collect();
    let n = civ.places.parked.iter().filter(|q| q.live.is_some() && recorded.contains(&q.tid)).count();
    let why = format!("{n} settlement(s) of the recorded years are not in this world; the years keep them as recorded");
    (n > 0).then(|| Flag::stored("years", "", "", why))
}

/// How many places the user edited, put down or deleted, parked ones included. With no record of the placement only a
/// place-editor row can prove an edit, so then it counts those.
pub(crate) fn place_edits(civ: &CivData) -> usize {
    let set = place_sets(civ);
    let edited = |s: &NamedSettlement| set.contains_key(&s.tid) || civ.place_extras.0.get(&s.tid).is_some_and(is_user_row);
    let on_map = match &civ.places.generated {
        None => civ.settlements.iter().filter(|s| edited(s)).count(),
        Some(made) => {
            let made: HashSet<u64> = made.iter().map(|g| g.tid).collect();
            let kept = civ.settlements.iter().filter(|s| made.contains(&s.tid)).count();
            let edited = civ.settlements.iter().filter(|s| !made.contains(&s.tid) || edited(s)).count();
            edited + (made.len() - kept)
        }
    };
    on_map + civ.places.parked.iter().filter(|q| q.is_edit()).count()
}

/// How many factions differ from what generation seeded (`made`), counting the ones added since.
pub(crate) fn faction_edits(roster: &FactionRoster, made: &[(String, String)]) -> usize {
    let changed = |(i, e): &(usize, &crate::civ_roster_bridge::FactionEntry)| {
        let mut seeded = crate::civ_roster_bridge::FactionEntry::default_for(*i);
        if let Some((culture, tech)) = made.get(*i) {
            (seeded.culture, seeded.ag_tech) = (culture.clone(), tech.clone());
        }
        **e != seeded || (!made.is_empty() && *i >= made.len())
    };
    roster.0.iter().enumerate().skip(1).filter(changed).count()
}

/// The number in an entity key of `kind` (`"settlement:42"`, or a snapshot's `"settlement:42|local"`), or `None` for
/// another kind or a key that is not one.
pub(crate) fn key_id(key: &str, kind: &str) -> Option<i64> {
    key.strip_prefix(kind)?.strip_prefix(':')?.split('|').next()?.parse().ok()
}

/// Tests of the rules above on hand-built worlds (`regen_keep_tests.rs`).
#[cfg(test)]
#[path = "regen_keep_tests.rs"]
mod tests;
