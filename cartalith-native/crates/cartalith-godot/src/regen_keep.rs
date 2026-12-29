//! **What a same-seed regenerate keeps of the ground, and whether it is the same world** (`REFACTOR_PLAN.md` §4.5, step FX-08a;
//! owner Ruling LC items 3, 10 and 12): the world's identity, the log of the ground's edits, and the report of what a regenerate
//! cannot carry. The rules for the places, the regions and the network are `cartalith_civ::regen_keep`, passed on here under
//! this module's name; `regen_bridge.rs` moves the live editors in and out of `WorldGen` around the generate.

use std::collections::BTreeMap;

pub(crate) use cartalith_civ::regen_keep::*;
use cartalith_engine::sculpt_commit::commit_sculpt_pass;
use cartalith_spatial::PassBuffer;
use cartalith_terrain::sculpt::SculptStamp;

use crate::sculpt_bridge::{SculptEditor, SCULPT_TILE_SIZE};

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

/// The number in an entity key of `kind` (`"settlement:42"`, or a snapshot's `"settlement:42|local"`), or `None` for
/// another kind or a key that is not one.
pub(crate) fn key_id(key: &str, kind: &str) -> Option<i64> {
    key.strip_prefix(kind)?.strip_prefix(':')?.split('|').next()?.parse().ok()
}

/// Tests of the rules above on hand-built worlds (`regen_keep_tests.rs`).
#[cfg(test)]
#[path = "regen_keep_tests.rs"]
mod tests;
