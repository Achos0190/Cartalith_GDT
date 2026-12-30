//! FX-08a: **a same-seed regenerate that keeps the user's own data** (`REFACTOR_PLAN.md` §4.5; owner Ruling LC items 3,
//! 10 and 12). The rules are `regen_keep.rs` and `cartalith_civ::regen_keep`; this file takes the live editors out of `WorldGen`, runs the ordinary
//! generate, and puts them into the new world.
//!
//! ## The order, and where sculpting enters
//!
//! 1. The terrain is generated and the settlements are placed on it, exactly as a New World does ([`WorldGen::absorb`]).
//! 2. The user's place edits are put on ([`regen_keep::reattach`]).
//! 3. The recorded sculpt commits are baked into the ground again, in their own order, and the forced lakes are set.
//! 4. When 2 or 3 changed anything the civilisation is derived from, it is derived **once more over the kept
//!    settlements** (the pass behind "Recompute civilisation"), with the forced lakes: roads, territory, provinces and
//!    trade then follow the ground and the places the user made.
//!
//! Sculpting comes after the placement because that is the order it was made in: a town the user renamed was placed on
//! the unsculpted ground, so placing on the sculpted one would move towns near a stroke and leave their edits without a
//! place. Regenerating with nothing changed gives back the world as it was, and a second regenerate equals the first.
//!
//! ## What does not come back
//!
//! The height, way, annotation and sphere undo stacks and the last Rename all's undo are empty afterwards: every entry
//! holds a state of the released world. Committed edits of the ground other than sculpting (erosion, fjords, painted
//! rock, an assistant edit, re-centring) are not applied again, because no ruling says how; they are reported
//! ([`regen_keep::HeightLog::lost`]).

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use godot::prelude::*;

use cartalith_civ::conflict::{ConflictAnchor, ConflictStore};
use cartalith_civ::journey_progress::ResnapOutcome;
use cartalith_civ::travel_library::Journey;
use cartalith_civ::NamedSettlement;
use cartalith_engine::staleness::PipelineStage;
use cartalith_engine::WorldParams;
use cartalith_vault::links::{EntityKind, KnowledgeLink};

use crate::regen_turn::{turn_ground, Turn};
use crate::regen_keep::{self as rk, Flag, OldCiv, WorldId};
use crate::story_bridge::JourneyCarry;
use crate::{bake_bridge, civ_rebase_territory_paint, civ_reprovince, civ_unclaim_all, civ_roster_bridge, civ_year_loaded, gen_watch, CivRebuild, WorldGen, WorldSource};

/// Everything the user made in the outgoing world, held while there is no world. Must never hold a per-cell grid of
/// generated data: the outgoing world is released so that two are not in memory at once
/// (`MEMORY_OPTIMIZATION_SCOPE.md` R1). What it does hold per cell is the user's own (paint layers, one byte a cell).
pub(crate) struct KeptUser {
    /// The world all of this belongs to.
    id: Option<WorldId>,
    icons: Option<crate::icon_bridge::IconEditor>,
    labels: Option<crate::label_bridge::LabelBridge>,
    infra: Option<crate::infra_tools_bridge::InfraTools>,
    paint: Option<crate::paint_bridge::PaintEditor>,
    civ_tools: Option<crate::civ_tools_bridge::CivTools>,
    sculpt: Option<crate::sculpt_bridge::SculptEditor>,
    height_log: rk::HeightLog,
    pois: Vec<cartalith_civ::poi::Poi>,
    poi_next_id: u32,
    custom_pins: Vec<cartalith_civ::poi::CustomPin>,
    towns: Arc<crate::town_layout_bridge::TownTable>,
    forced_lakes: Option<Vec<u8>>,
    conflicts: ConflictStore,
    links: Vec<KnowledgeLink>,
    decisions: Vec<cartalith_vault::timelines::TimelineDecision>,
    tl_range: (Option<i64>, Option<i64>),
    events: cartalith_vault::timelines::EventsDoc,
    snapshots: std::collections::BTreeMap<String, String>,
    foreign: std::collections::BTreeMap<String, Vec<u8>>,
    world_art: std::collections::BTreeMap<String, Vec<u8>>,
    library_record: Option<cartalith_assets::held_record::HeldRecord>,
    world_name: (Option<String>, bool), // and whether the user typed it
    civ: Option<OldCiv>,
    /// [`rk::ground_hash`] of the outgoing height field.
    ground: u64,
    /// Whether each POI, then each icon, stood on land.
    on_land: Vec<bool>,
}

/// What the last keeping regenerate did. Label edits and landmark names are not in it: they can be judged only once
/// labels and landmarks have been made again, so [`WorldGen::regenerate_unfitted`] asks the live stores.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RegenReport {
    /// Whether the open world came from a keeping regenerate.
    pub ran: bool,
    /// Kept but not attached, then what was not carried.
    pub flags: Vec<Flag>,
}

/// What [`WorldGen::regen_apply`] worked out for [`WorldGen::regen_settle`].
#[derive(Default)]
struct Applied {
    /// The saved journeys, laid again where they had to be.
    journeys: Vec<Journey>,
    /// Their report rows.
    flags: Vec<Flag>,
    /// Whether the height field is bit for bit the one it was.
    same_ground: bool,
    /// From [`WorldGen::regen_ready`]: the ground's log for the new world, whether the belief simulation still reads true
    /// over it, and whether there was one.
    log: rk::HeightLog,
    belief_holds: bool,
    had_belief: bool,
}

/// **Debug builds only: fails on purpose** when the environment variable `CARTALITH_FAIL_AT` is `at`, so that
/// `_regenkeep_cases_probe.gd` can prove that a failure while the data is put back loses none of it. In a release build
/// this is nothing.
fn fail_point(at: &str) {
    if cfg!(debug_assertions) && std::env::var("CARTALITH_FAIL_AT").is_ok_and(|v| v == at) {
        panic!("forced failure at {at}");
    }
}

/// Whether the ground at cell `(x, y)` is dry by the height field and, when it is a whole grid, the water
/// classification: the test the Settlement tool makes before it drops a place (`cartalith_civ::tools::civ_drop_place`).
fn is_dry(field: &[f32], water: &[u8], (gw, gh): (usize, usize), sea: f64, x: f64, y: f64) -> bool {
    if !(x >= 0.0 && y >= 0.0 && x < gw as f64 && y < gh as f64) {
        return false;
    }
    let i = y as usize * gw + x as usize;
    field.get(i).is_some_and(|&h| f64::from(h) >= sea) && water.get(i).is_none_or(|&w| w == 0)
}

impl WorldGen {
    /// The open world's identity. With no world it is that of the data still held from a regenerate that died half way,
    /// so that generating again brings that data back; `None` when there is none.
    fn world_id(&self) -> Option<WorldId> {
        if self.source.is_none() {
            return self.regen_held.as_ref().and_then(|k| k.id);
        }
        Some(WorldId { seed: self.seed, gw: self.gw.max(0) as usize, gh: self.gh.max(0) as usize, map_width_km: self.map_width_km, world: self.world })
    }

    /// The live height field, from either kind of source.
    pub(crate) fn live_field(&self) -> &[f32] {
        match self.source.as_ref() {
            Some(WorldSource::Generated(ws)) => &ws.field,
            Some(WorldSource::Loaded(s)) => &s.fields.heightmap,
            None => &[],
        }
    }

    /// [`is_dry`] for every POI, then every icon, on the live world.
    fn marks_on_land(&self) -> Vec<bool> {
        let water: &[u8] = self.civ.as_ref().map_or(&[], |c| &c.water_bodies);
        let dims = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let field = self.live_field();
        let icons = self.icons.iter().flat_map(|e| e.icons.iter().map(|c| (c.x, c.y)));
        self.pois.iter().map(|p| (p.x, p.y)).chain(icons).map(|(x, y)| is_dry(field, water, dims, self.sea_level, x, y)).collect()
    }

    /// Generates `p` and replaces the world with it: the one tail of `generate_sized`, `generate_world_structure_sized`
    /// and [`Self::regenerate_sized`]. Without `keep` this is a new world and everything of the old one goes; every
    /// refusal must already have returned. With `keep` the user's data goes across.
    ///
    /// **A keeping run that fails loses nothing.** The data stays in one piece outside the world until every step that
    /// computes is done ([`Self::regen_apply`] only reads it). When one of them panics, the half-made world is dropped,
    /// so that it can never be saved over the user's file; the data waits in `regen_held`; and the answer is `false`. The
    /// next regenerate starts from what waits. Returns whether a world was made.
    pub(crate) fn run_generation(&mut self, p: &WorldParams, seed: i32, keep: bool) -> bool {
        if !keep {
            self.regen_held = None;
            self.release_world();
            self.make_world(p, seed, None);
            return true;
        }
        self.regen_take();
        let Some(mut k) = self.regen_held.take() else { return false };
        // Not with the rest: after a run that failed, that waits while the user can go on with the library, and this record is to
        // hear of it. So it goes back to the library below, and is taken from there again.
        k.library_record = self.asset_library.held.take();
        let roster = k.civ.as_ref().map(|c| rk::merge_roster(&c.roster, &c.places, &self.seeded_roster(p)));
        // `AssertUnwindSafe`: after a panic nothing of the half-made world is read again, it is released whole.
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.release_world();
            let cultures: Option<Vec<String>> = roster.as_ref().map(|r| r.0.iter().map(|e| e.culture.clone()).collect());
            self.make_world(p, seed, cultures.as_deref());
            gen_watch::mark("regenerate: putting the user's data back");
            let mut done = self.regen_apply(&k, roster, p, seed);
            self.regen_ready(&mut k, &mut done);
            done
        }));
        match done {
            Ok(done) => {
                self.regen_settle(k, done);
                true
            }
            Err(_) => {
                self.release_world();
                self.journey_carry = None;
                self.asset_library.held = k.library_record.take();
                self.regen_held = Some(k);
                false
            }
        }
    }

    /// The ordinary generate over a released world: terrain, then [`Self::absorb`].
    fn make_world(&mut self, p: &WorldParams, seed: i32, kept_cultures: Option<&[String]>) {
        // 004 hang report: every step below is named in logcat (`adb logcat -v time | grep cartalith_godot`; the device
        // tags lines with the module path, MISTAKES.md 2026-12-01) and a watchdog speaks every few seconds while one
        // holds on; see `gen_watch`.
        let _run = gen_watch::begin("generate");
        gen_watch::mark("terrain (generate_terrain, engine stages 1-10)");
        let ws = crate::generate_terrain(p);
        self.absorb_with_cultures(ws, p, seed, bake_bridge::ORIGIN_GENERATED, kept_cultures);
    }

    /// The roster a new world with these parameters starts from: `absorb`'s, with the world's default name style.
    fn seeded_roster(&self, p: &WorldParams) -> civ_roster_bridge::FactionRoster {
        let mut r = civ_roster_bridge::FactionRoster::seeded_with_tech(p.civ.factions.max(0) as usize, p.civ.base_ag_tech);
        if let Some(k) = self.name_styles.world_default.as_ref() {
            for e in r.0.iter_mut().skip(1) {
                e.culture.clone_from(k);
            }
        }
        r
    }

    /// The settlement layer: the one on the map, or the one a turn took off it.
    pub(crate) fn held_civ(&self) -> Option<&crate::CivData> {
        self.civ.as_ref().or(self.turned_civ.as_ref())
    }

    /// Moves the user's data out of the outgoing world into `regen_held`. With no world and something still held (the
    /// last regenerate died half way) it leaves what is held alone, so that data is not replaced by nothing.
    fn regen_take(&mut self) {
        if self.source.is_none() && self.regen_held.is_some() {
            return;
        }
        let (id, on_land) = (self.world_id(), self.marks_on_land());
        let ground = rk::ground_hash(self.live_field());
        // The parts of the editors that are grids of the outgoing world, not the user's: dropped before the generate.
        let mut paint = self.paint.take();
        if let Some(e) = paint.as_mut() {
            e.set_water_mask(Arc::from([]));
        }
        let mut civ_tools = self.civ_tools.take();
        if let Some(t) = civ_tools.as_mut() {
            t.territory_base = Vec::new();
        }
        let mut sculpt = self.sculpt.take();
        if let Some(s) = sculpt.as_mut() {
            s.water = cartalith_engine::sculpt_commit::WaterState::new(0);
        }
        let mut labels = self.labels.take();
        if let Some(l) = labels.as_mut() {
            l.forget_generated();
        }
        let store = &mut self.vault.store;
        self.regen_held = Some(KeptUser {
            id,
            icons: self.icons.take(),
            labels,
            infra: self.infra.take(),
            paint,
            civ_tools,
            sculpt,
            height_log: std::mem::take(&mut self.height_log),
            pois: std::mem::take(&mut self.pois),
            poi_next_id: self.poi_next_id,
            custom_pins: std::mem::take(&mut self.custom_pins),
            towns: Arc::clone(&self.town_layouts),
            forced_lakes: self.forced_lakes.take(),
            conflicts: std::mem::take(&mut self.conflicts),
            links: std::mem::take(&mut store.links),
            decisions: std::mem::take(&mut store.timelines),
            tl_range: (store.tl_start, store.tl_end),
            events: std::mem::take(&mut self.vault.events),
            snapshots: std::mem::take(&mut store.snapshots),
            foreign: std::mem::take(&mut self.carried_foreign),
            world_art: std::mem::take(&mut self.world_art),
            library_record: None, // `run_generation` takes it
            world_name: (self.world_name.clone(), self.world_name_typed),
            civ: self.civ.take().or_else(|| self.turned_civ.take()).map(OldCiv::from),
            ground,
            on_land,
        });
    }

    /// Everything of a restore that computes, over the world [`Self::absorb`] has just made; see the module doc for the
    /// order. **It only reads `k`**, so a failure anywhere in here leaves the user's data whole in the caller's hands
    /// ([`Self::run_generation`]). Runs on the shell's worker thread: it must not build a Godot value.
    fn regen_apply(&mut self, k: &KeptUser, roster: Option<civ_roster_bridge::FactionRoster>, p: &WorldParams, seed: i32) -> Applied {
        let dims = (p.gw, p.gh);
        let sea = self.sea_level;
        // The user's data by the id it names, gathered before anything is numbered.
        let mut bound = Named { links: &k.links, snapshots: &k.snapshots, decisions: &k.decisions, conflicts: &k.conflicts, towns: &k.towns, events: &k.events.events }.bound();
        bound.settlements.extend(k.civ.iter().flat_map(|c| c.held_ids(&bound.provinces)));
        let ends = k.civ.as_ref().map(|c| journey_ends(k.infra.as_ref(), c, p.gw, p.world)).unwrap_or_default();
        bound.settlements.extend(ends.iter().map(|e| e.2));

        // Which hand-placed settlements can stand, asked of the generated ground first: a place on ground the user then
        // sculpted or flooded stood there before, too.
        let waiting = k.civ.iter().flat_map(|c| &c.places.parked).filter_map(|q| q.live.as_ref());
        let by_hand: Vec<&NamedSettlement> = k.civ.iter().flat_map(|c| &c.settlements).chain(waiting).collect();
        let dry_now = |w: &WorldGen, x: usize, y: usize| is_dry(w.live_field(), w.civ.as_ref().map_or(&[], |c| &c.water_bodies), dims, sea, x as f64, y as f64);
        // The marks and the old settlements stand on the turned map, when it was turned; the ground just made is not yet.
        let turn = k.height_log.turned().then(|| Turn { off: k.height_log.total_offset() % p.gw, gw: p.gw });
        let before = |x: usize| turn.map_or(x, |t| t.col_before(x));
        let mut stands: HashSet<u64> = by_hand.iter().filter(|s| dry_now(self, before(s.placement.x), s.placement.y)).map(|s| s.tid).collect();

        // The ground: the recorded commits are baked again, on the new world's own locks.
        fail_point("replay");
        let mut stamps = 0;
        if let (Some(t), Some(WorldSource::Generated(ws))) = (turn, self.source.as_mut()) {
            stamps = turn_ground(ws, &k.height_log, dims, seed);
            self.sculpt = Some(crate::sculpt_bridge::SculptEditor::new(p.gw, p.gh, ws.river_mask.clone(), ws.river_floor.clone(), seed as u32));
            if let Some(c) = self.civ.as_mut() {
                cartalith_engine::center::turn_grid(&mut c.water_bodies, p.gw, p.gh, t.off as isize);
            }
        }
        if let (Some(ed), Some(WorldSource::Generated(ws))) = (self.sculpt.as_mut(), self.source.as_mut()) {
            let n = rk::replay_sculpt(ed, Arc::make_mut(&mut ws.field).as_mut_slice(), k.height_log.after_last_turn(), sea);
            stamps += n;
            if n > 0 {
                crate::store_sculpt_locks(ws, &ed.water);
            }
        }
        if stamps > 0 {
            let n = self.stages.tile_count();
            self.stages.mark_changed_tiles(PipelineStage::Height.id(), 0..n, "regenerate");
        }
        stands.extend(by_hand.iter().filter(|s| dry_now(self, s.placement.x, s.placement.y)).map(|s| s.tid));
        let lakes = k.forced_lakes.as_deref().is_some_and(|m| self.merge_forced_lakes(m));
        let same_ground = rk::ground_hash(self.live_field()) == k.ground;

        // The civilisation, with the painted borders: the pass that derives it merges them in.
        if let (Some(kept), Some(fresh)) = (k.civ_tools.as_ref(), self.civ_tools.as_mut()) {
            fresh.territory_paint = kept.territory_paint.clone();
        }
        let unknown;
        let old = match k.civ.as_ref() {
            Some(old) => old,
            None => {
                unknown = OldCiv::unknown(bound.settlements.iter().copied().max().unwrap_or(0));
                &unknown
            }
        };
        self.regen_apply_civ(old, roster, p, &stands, &bound, stamps > 0 || lakes, turn);
        self.note_awaited(ends);
        let (journeys, flags) = self.regen_lay_journeys(k, same_ground);
        Applied { journeys, flags, same_ground, ..Default::default() }
    }

    /// Everything of the move that calls a function, done on `k` where it lies: each step only drops what the new world does
    /// not want, so `k` is whole whenever this stops. Inside the guard of [`Self::run_generation`].
    fn regen_ready(&self, k: &mut KeptUser, done: &mut Applied) {
        if let Some(infra) = k.infra.as_mut() {
            // The way this editor could take back belonged to the undo stack that is gone.
            infra.way_drag_forget();
            infra.resnap_report.clear();
        }
        // The draft and the tool stand on the new world's locks.
        if let (Some(kept), Some(fresh)) = (k.sculpt.as_mut(), self.sculpt.as_ref()) {
            (kept.water, kept.tracker, kept.committed) = (fresh.water.clone(), fresh.tracker.clone(), fresh.committed);
        }
        // Paint: the same cells; only the land gate is the new world's.
        if let Some(e) = k.paint.as_mut() {
            e.set_water_mask(Arc::from(self.civ.as_ref().map_or(&[][..], |c| c.water_bodies.as_slice())));
        }
        done.flags.extend(rk::lost_rows(&k.height_log, k.civ.as_ref().map(|c| &c.places)));
        done.log = k.height_log.clone().after_regenerate();
        done.belief_holds = done.same_ground && k.civ.as_ref().zip(self.civ.as_ref()).is_some_and(|(old, now)| old.settlements == now.settlements);
        done.had_belief = k.civ.as_ref().is_some_and(|c| !c.belief.0.is_empty());
        fail_point("settle");
    }

    /// Moves the user's data into the world that is ready for it. **Moves and nothing else**: no call that computes, so it
    /// cannot stop half way with a part of the data in neither place.
    fn regen_settle(&mut self, mut k: KeptUser, mut done: Applied) {
        self.icons = k.icons.take().or_else(|| self.icons.take());
        self.labels = k.labels.take().or_else(|| self.labels.take());
        // A world made again counts its lakes as a new one does, whatever the project it came from did (OG-11d).
        if let Some(l) = self.labels.as_mut() {
            l.joined_lakes = true;
        }
        if let Some(infra) = k.infra.take() {
            self.infra = Some(infra);
            if let Some(i) = self.infra.as_mut() {
                i.journeys = std::mem::take(&mut done.journeys);
            }
        }
        self.pois = std::mem::take(&mut k.pois);
        self.poi_next_id = k.poi_next_id;
        self.custom_pins = std::mem::take(&mut k.custom_pins);
        self.town_install(Arc::clone(&k.towns));
        // No old editor (a project opened without one) leaves the new one as it is.
        self.sculpt = k.sculpt.take().or_else(|| self.sculpt.take());
        self.height_log = std::mem::take(&mut done.log);
        if let (Some(kept), Some(fresh)) = (k.civ_tools.take(), self.civ_tools.as_mut()) {
            fresh.territory_draft = kept.territory_draft;
            fresh.name_rng = kept.name_rng;
        }
        // The recorded years; and the belief simulation, which is a reading of these very places on this very ground, so over
        // any other it would be a false one.
        if let (Some(old), Some(civ)) = (k.civ.take(), self.civ.as_mut()) {
            civ.timeline = old.timeline;
            if done.belief_holds {
                (civ.belief, civ.belief_seed_key) = old.belief;
            }
        }
        self.paint = k.paint.take().or_else(|| self.paint.take());

        // Filed by id, and the ids agree again.
        self.conflicts = std::mem::take(&mut k.conflicts);
        let store = &mut self.vault.store;
        store.links = std::mem::take(&mut k.links);
        store.timelines = std::mem::take(&mut k.decisions);
        (store.tl_start, store.tl_end) = k.tl_range;
        store.snapshots = std::mem::take(&mut k.snapshots);
        self.vault.events = std::mem::take(&mut k.events);
        self.carried_foreign = std::mem::take(&mut k.foreign);
        self.world_art = std::mem::take(&mut k.world_art);
        self.asset_library.held = k.library_record.take();
        // The same seed names the same world, so a name that differs was given by the user.
        self.world_name = k.world_name.0.take().or_else(|| self.world_name.take());
        self.world_name_typed = k.world_name.1;

        // An undo that would write the released world's values into this one.
        self.name_styles.undo = None;
        self.village_seed_last = None;
        self.regen_report = RegenReport { ran: true, flags: std::mem::take(&mut done.flags) };

        // The data is all in the world now; what follows only adds to the report.
        let mut more = self.drowned_rows(&k.on_land);
        more.extend(self.belief_lost(done.had_belief));
        self.regen_report.flags.extend(more);
    }

    /// The civ half of [`Self::regen_apply`]: boundary state moves across, place edits re-attach, and the layer is
    /// derived again over the result when anything it is derived from changed (`ground` is that answer for the
    /// terrain). `turn`: the ground was turned by this much and the new settlements, placed before that, still have to be;
    /// the ones of `old` are.
    #[allow(clippy::too_many_arguments)]
    fn regen_apply_civ(&mut self, old: &OldCiv, roster: Option<civ_roster_bridge::FactionRoster>, p: &WorldParams, stands: &HashSet<u64>, bound: &BoundIds, ground: bool, turn: Option<Turn>) {
        let Some(civ) = self.civ.as_mut() else { return };
        civ.year = old.year;
        if let Some(r) = roster {
            civ.places.faction_set = old.places.faction_sets(&old.roster);
            civ.faction_roster = r;
        }
        // The seeds of more factions than this world has stay known: a removed one is a seed without a row.
        let seeded = civ.places.factions.len();
        civ.places.factions.extend(old.places.factions.iter().skip(seeded).cloned());
        let ground = rk::unclaim(civ) || ground || turn.is_some();
        civ.religions.clone_from(&old.religions);
        civ.names_tracked = old.names_tracked;
        let radius = cartalith_civ::jp_stop_radius_cells(p.gw);
        let back = turn.map(|t| old.with_columns(|x| t.col_before(x)));
        let (live, places) = back.as_ref().map_or((&old.settlements, &old.places), |b| (&b.0, &b.1));
        let derive = rk::reattach(old, live, places, civ, radius, p.world.then_some(p.gw), &|s| stands.contains(&s.tid), &bound.settlements, ground);
        civ.next_tid = civ.next_tid.max(cartalith_civ::timeline::civ_resync_next_tid_with_timeline(&civ.settlements, &civ.ways, &old.timeline));
        if let Some(t) = turn {
            civ.settlements.iter_mut().for_each(|s| s.placement.x = t.col(s.placement.x));
            civ.places.each_settlement(|s| s.placement.x = t.col(s.placement.x));
        }
        fail_point("second_pass");
        if derive || ground {
            if let Err(e) = self.civ_rebuild_core(CivRebuild::Downstream, &old.way_tids) {
                // Every refusal of that pass is about a missing world, and this one has just been made.
                godot_print!("cartalith-godot: regenerate could not derive the civilisation again: {e}");
            }
        } else if let Some(tools) = self.civ_tools.as_mut() {
            civ_rebase_territory_paint(tools, civ, p.gw, p.gh, true);
        }
        let Some(civ) = self.civ.as_mut() else { return };
        rk::remove_ways_again(civ, &old.removed, old.places.ways_cleared);
        if old.places.claims_cleared {
            civ_unclaim_all(civ, p.gw * p.gh);
            if let Some(tools) = self.civ_tools.as_mut() {
                tools.territory_base.clone_from(&civ.territory);
                if tools.territory_paint.cells().is_some() {
                    tools.recompose(&mut civ.territory);
                    civ_reprovince(civ, p.gw, p.gh);
                }
            }
        }

        // The claims on screen came from a recorded year: show that year again, with the paint made since on top. The
        // year loader drops the paint (Ruling AT), so it is held aside.
        let shown = old.territory_year.and_then(|y| Some((y, cartalith_civ::timeline::civ_territory_at(&old.timeline, y)?)));
        if let (Some((y, claims)), Some(tools)) = (shown, self.civ_tools.as_mut()) {
            let paint = std::mem::take(&mut tools.territory_paint);
            civ.show_claims(&claims, y);
            civ_year_loaded(Some(tools), civ, true);
            tools.territory_paint = paint;
            if tools.territory_paint.cells().is_some() {
                tools.recompose(&mut civ.territory);
                civ_reprovince(civ, p.gw, p.gh);
            }
        }
        rk::hold_regions(old, civ, &bound.provinces, &bound.continents);
    }

    /// The ids that the user's data names now, in the open world. Empty of it during a regenerate, which holds that data apart
    /// ([`KeptUser`]).
    fn bound_now(&self) -> BoundIds {
        let store = &self.vault.store;
        Named { links: &store.links, snapshots: &store.snapshots, decisions: &store.timelines, conflicts: &self.conflicts, towns: &self.town_layouts, events: &self.vault.events.events }.bound()
    }

    /// The regions off the map that something names, for the save. A pass over the open world writes down every region it
    /// takes off; nothing can come to name one that is not on the map, so the others need no record, and a regenerate drops
    /// them too: with them in the file, one that changes nothing would change the save.
    pub(crate) fn named_regions_away(&self, civ: &crate::CivData) -> rk::AwayRegions {
        let (bound, mut away) = (self.bound_now(), civ.places.away.clone());
        away.provinces.retain(|p| bound.provinces.contains(&p.0));
        away.continents.retain(|c| bound.continents.contains(&c.0));
        away
    }

    /// Records which of the journeys' `ends` have no settlement in the world just made ([`rk::PlaceRecord::awaited`]).
    fn note_awaited(&mut self, mut ends: Vec<rk::JourneyEnd>) {
        let Some(civ) = self.civ.as_mut() else { return };
        ends.retain(|e| !civ.settlements.iter().any(|s| s.tid == e.2));
        civ.places.awaited = ends;
    }

    /// The row that says a belief simulation (`had`) was not carried, when it was not.
    fn belief_lost(&self, had: bool) -> Option<Flag> {
        (had && self.civ.as_ref().is_none_or(|c| c.belief.is_empty())).then(|| Flag {
            kind: "belief",
            reason: "the faith simulation was run over other places; run it again".to_string(),
            ..Default::default()
        })
    }

    /// Auto-populate, then the user's place edits put back on: [`Self::civ_populate_keep`] without its dictionary. The
    /// ground does not change here, so only the civ half of a regenerate is needed.
    fn populate_keep(&mut self) -> Result<crate::CivRebuilt, String> {
        let Some(mut old) = self.civ.as_ref().map(OldCiv::copy_of) else { return self.civ_rebuild_core(CivRebuild::Replace, &Default::default()) };
        // This is the button that brings cleared settlements back.
        old.places.places_cleared = false;
        // The pass detaches every conflict from its place, since the ids it knows start again; here they come back.
        let conflicts = std::mem::take(&mut self.conflicts);
        let mut done = match self.civ_rebuild_core(CivRebuild::Replace, &Default::default()) {
            Ok(d) => d,
            Err(e) => {
                self.conflicts = conflicts;
                return Err(e);
            }
        };
        self.conflicts = conflicts;
        let mut bound = self.bound_now();
        bound.settlements.extend(old.held_ids(&bound.provinces));
        let ends = journey_ends(self.infra.as_ref(), &old, self.gw.max(0) as usize, self.world);
        bound.settlements.extend(ends.iter().map(|e| e.2));
        // That pass has merged the painted borders in; the restore does it itself, over the computed claims.
        if let (Some(civ), Some(t)) = (self.civ.as_mut(), self.civ_tools.as_ref()) {
            civ.territory.clone_from(&t.territory_base);
        }
        let p = self.recompute_params();
        let water: &[u8] = self.civ.as_ref().map_or(&[], |c| &c.water_bodies);
        let hand = old.settlements.iter().chain(old.places.parked.iter().filter_map(|q| q.live.as_ref()));
        let stands = hand.filter(|s| is_dry(self.live_field(), water, (p.gw, p.gh), self.sea_level, s.placement.x as f64, s.placement.y as f64)).map(|s| s.tid).collect();
        let had_belief = !old.belief.0.is_empty();
        let roster = Some(rk::merge_roster(&old.roster, &old.places, &self.seeded_roster(&p)));
        self.regen_apply_civ(&old, roster, &p, &stands, &bound, false, None);
        self.note_awaited(ends);
        if let Some(civ) = self.civ.as_mut() {
            civ.timeline = old.timeline;
            if civ.settlements == old.settlements {
                (civ.belief, civ.belief_seed_key) = old.belief;
            }
        }
        self.name_styles.undo = None;
        self.village_seed_last = None;
        self.regen_report = RegenReport { ran: true, flags: self.belief_lost(had_belief).into_iter().collect() };
        if let Some(c) = self.civ.as_ref() {
            (done.settlements, done.ways, done.provinces) = (c.settlements.len(), c.ways.len(), c.province_list.len());
        }
        Ok(done)
    }

    /// The saved journeys of `k` for the new world, in their order, with a row for each that could not stay as it was. One
    /// whose route still holds ([`Self::route_holds`]) stays exactly as saved, because a re-route joins only the two ends
    /// (the snapshot keeps no stops between them) and would straighten a route the user bent. Any other is re-snapped by
    /// Ruling AO's own rule, with one difference: a journey whose end is gone is **kept as it was drawn**, not dropped
    /// (Ruling LC item 10).
    fn regen_lay_journeys(&mut self, k: &KeptUser, same_ground: bool) -> (Vec<Journey>, Vec<Flag>) {
        let (Some(kept), Some(infra)) = (k.infra.as_ref(), self.infra.as_mut()) else { return Default::default() };
        // The route finder reads the hand-drawn ways from the live editor, which is still the new world's empty one.
        infra.ways.clone_from(&kept.ways);
        infra.journeys.clear();
        infra.resnap_report.clear();
        let Some(civ) = self.civ.as_ref() else { return (kept.journeys.clone(), Vec::new()) };
        // Ruling AO's key is the id and the name, because a generate re-numbers. Here the ids agree, so the id alone
        // says it is the same place: the old list is given today's names.
        let today = |s: NamedSettlement| NamedSettlement { name: civ.settlements.iter().find(|n| n.tid == s.tid).map_or(&s.name, |n| &n.name).clone(), ..s };
        // One batch for all the journeys that wait for no town, and one for each of the others: its places are its own.
        let mut batches: Vec<(Vec<Journey>, Vec<NamedSettlement>)> = Vec::new();
        let on_map = k.civ.as_ref().map_or(0, |c| c.settlements.len());
        for j in kept.journeys.iter().filter(|_| !same_ground) {
            let places = k.civ.as_ref().map(|c| c.places_of_journey(j.id)).unwrap_or_default();
            if self.route_holds(j, &places) {
                continue;
            }
            match batches.iter_mut().find(|b| b.1.len() == on_map && places.len() == on_map) {
                Some(b) => b.0.push(j.clone()),
                None => batches.push((vec![j.clone()], places)),
            }
        }
        let batches: Vec<_> = batches.into_iter().map(|(j, places)| (j, places.into_iter().map(today).collect())).collect();
        let (mut laid, mut report) = (std::collections::HashMap::new(), Vec::new());
        for (journeys, old_places) in batches {
            self.journey_carry = Some(JourneyCarry { journeys, next_id: kept.next_journey_id(), old_places, old_dims: (self.gw.max(0) as usize, self.gh.max(0) as usize) });
            self.resnap_carried_journeys();
            let Some(infra) = self.infra.as_mut() else { break };
            laid.extend(std::mem::take(&mut infra.journeys).into_iter().map(|j| (j.id, j)));
            report.append(&mut infra.resnap_report);
        }
        report.sort_by_key(|r| r.0);
        let journeys = kept.journeys.iter().map(|j| laid.remove(&j.id).unwrap_or_else(|| j.clone())).collect();
        let row = |(id, name, o): &(u64, String, ResnapOutcome)| {
            let why = match o {
                ResnapOutcome::MissingStop { name: stop } => format!("it ends at {stop}, which is not in this world; the route is kept as it was drawn"),
                ResnapOutcome::Resnapped { unreachable_legs: 0 } => "the ground under it changed, so its route was laid again between its two ends".to_string(),
                ResnapOutcome::Resnapped { unreachable_legs } => format!("the ground under it changed; its route was laid again and {unreachable_legs} leg(s) cannot be travelled"),
            };
            Flag::stored("journey", id, name, why)
        };
        (journeys, report.iter().map(row).collect())
    }

    /// Whether journey `j`'s saved route still works in this world: each end is still where its town stands (or was in
    /// open country), or a town stands on it that the last world did not have (the route waited for it, and whichever
    /// town was merely near is not its end); and every point is on ground its mode can cross (land dry, water wet, mixed either).
    fn route_holds(&self, j: &Journey, old_places: &[NamedSettlement]) -> bool {
        use cartalith_civ::tools::RouteMode;
        let Some(civ) = self.civ.as_ref() else { return true };
        let dims = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let pts = &j.route.points;
        let on = |l: &[NamedSettlement], p: &(f64, f64)| l.iter().any(|s| (s.placement.x, s.placement.y) == (p.0.max(0.0) as usize, p.1.max(0.0) as usize));
        let end_holds = |p: &(f64, f64)| match cartalith_civ::journey_progress::bind_endpoint(*p, old_places, dims.0, self.world) {
            None => true,
            Some(_) if !on(old_places, p) && on(&civ.settlements, p) => true,
            Some((tid, _)) => {
                let cell = |l: &[NamedSettlement]| l.iter().find(|s| s.tid == tid).map(|s| (s.placement.x, s.placement.y));
                cell(&civ.settlements).is_some_and(|c| Some(c) == cell(old_places))
            }
        };
        let field = self.live_field();
        pts.first().is_none_or(end_holds)
            && pts.last().is_none_or(end_holds)
            && pts.iter().all(|&(x, y)| match j.route.mode {
                RouteMode::Mixed => true,
                mode => is_dry(field, &civ.water_bodies, dims, self.sea_level, x, y) == (mode == RouteMode::Land),
            })
    }

    /// Every kept item that names something this world does not have, as it is now: a row goes when its settlement is put
    /// back on the map ([`rk::put_on_map`]) or the item is deleted.
    fn missing_rows(&self) -> Vec<Flag> {
        let mut out = Vec::new();
        let Some(civ) = self.civ.as_ref() else { return out };
        out.extend(rk::waiting_rows(&civ.places));
        out.extend(rk::years_row(civ));
        out.extend(rk::GivenNames::rows(civ));
        let waiting = |t: u64| civ.places.parked.iter().find(|q| q.tid == t).and_then(|q| q.live.as_ref()).map_or("", |l| &l.name);
        let place = |t: u64| civ.settlements.iter().any(|s| s.tid == t);
        let known = |kind: EntityKind, id: i64| match kind {
            EntityKind::Settlement => u64::try_from(id).is_ok_and(place),
            EntityKind::Province => civ.province_list.iter().any(|q| i64::from(q.id) == id),
            EntityKind::Continent => civ.continents.iter().any(|c| i64::from(c.id) == id),
            EntityKind::Faction => usize::try_from(id).is_ok_and(|i| i < civ.faction_roster.0.len()),
            // Cultures are the same in every world; labels, icons and POIs were put back; landmarks are made again by
            // their own pass, so nothing can be said about one yet.
            _ => true,
        };
        for l in &self.vault.store.links {
            if l.entity_kind.known().is_some_and(|kind| !known(kind, l.entity_id)) {
                let again = if matches!(l.entity_kind.known(), Some(EntityKind::Province | EntityKind::Continent)) { "; attach it again" } else { "" };
                out.push(Flag::stored("link", &l.link_id, &l.entity_label, format!("the note is kept, but {}{again}", not_there(l.entity_kind.as_str()))));
            }
        }
        for key in self.vault.store.snapshots.keys() {
            for kind in [EntityKind::Settlement, EntityKind::Province, EntityKind::Continent, EntityKind::Faction] {
                if rk::key_id(key, kind.as_str()).is_some_and(|id| !known(kind, id)) {
                    out.push(Flag::stored("snapshot", key, "", format!("the map picture is kept, but {}", not_there(kind.as_str()))));
                }
            }
        }
        // A kind this build does not know, and the world-level kind, name nothing that could be missing.
        let missing = |kind: &str, id: Option<i64>| EntityKind::parse(kind).zip(id).is_some_and(|(kind, id)| !known(kind, id));
        for d in &self.vault.store.timelines {
            if let Some(kind) = d.entity_kind.as_deref().filter(|kind| missing(kind, d.entity_id)) {
                out.push(decision_row(d, kind));
            }
        }
        for e in &self.vault.events.events {
            if missing(&e.entity_kind, e.entity_id) {
                out.push(event_row(e));
            }
        }
        for c in &self.conflicts.conflicts {
            if c.anchor.is_some_and(|a| crate::conflict_bridge::anchor_pos(civ, a).is_none()) {
                out.push(Flag::stored("conflict", c.id, &c.name, "the place it was attached to is not in this world; it is drawn where it was"));
            }
        }
        for (tid, row) in &self.town_layouts.rows {
            match civ.settlements.iter().find(|s| s.tid == *tid) {
                None => out.push(Flag::stored("town", tid, waiting(*tid), "its settlement is not in this world; the drawn town is kept")),
                Some(s) => {
                    let cell = row.row.get("recipe").and_then(|r| r.get("cell"));
                    if cell.is_some_and(|c| *c != serde_json::json!([s.placement.x, s.placement.y])) {
                        out.push(Flag::stored("town", tid, &s.name, "its settlement moved; the town is drawn as it was frozen until you lay it out again"));
                    }
                }
            }
        }
        out
    }

    /// The marks that stand in water and did not before (`was_on_land`, in [`Self::marks_on_land`]'s order).
    fn drowned_rows(&self, was_on_land: &[bool]) -> Vec<Flag> {
        let mut out = Vec::new();
        let names = self.pois.iter().map(|q| ("poi", q.id.to_string(), q.name.clone())).chain(self.icons.iter().flat_map(|e| (0..e.icons.len()).map(|i| ("icon", i.to_string(), String::new()))));
        for (((kind, id, name), was), now) in names.zip(was_on_land).zip(self.marks_on_land()) {
            if *was && !now {
                out.push(Flag::stored(kind, id, name, "the ground under it is water now"));
            }
        }
        out
    }

    /// How much user data of each kind the open world holds: `(kind, count)`, the kinds with none left out.
    fn regen_inventory(&self) -> Vec<(&'static str, usize)> {
        let painted = |c: Option<&[u8]>| c.map_or(0, |c| c.iter().filter(|&&v| v != 0).count());
        let mut out: Vec<(&'static str, usize)> = Vec::new();
        if let Some(l) = self.labels.as_ref() {
            // The five class dials are not counted: the panel hands them to the next labelling run, so no world loses them.
            // A category that is only locked is counted by its locked labels.
            let placed = l.style.place.values().filter(|p| p.pos.is_some() || p.off.is_some() || p.other.is_some()).count();
            let set = usize::from(!l.style.global.is_empty()) + l.style.kinds.len() + placed;
            out.extend([("labels", l.labels.len()), ("label_edits", l.overrides.len()), ("label_styles", set), ("label_locks", l.style.locks.len())]);
        }
        out.extend([
            ("icons", self.icons.as_ref().map_or(0, |e| e.icons.len())),
            ("pois", self.pois.len()),
            ("custom_pins", self.custom_pins.len()),
        ]);
        if let Some(i) = self.infra.as_ref() {
            out.extend([("ways", i.ways.len()), ("routes", i.routes.len()), ("journeys", i.journeys.len()), ("region", usize::from(i.region.is_some()))]);
            // Begun, not committed: an armed tool without a point is nothing yet.
            let begun = |points: Option<&Vec<(f64, f64)>>| usize::from(points.is_some_and(|p| !p.is_empty()));
            out.extend([("way_draft", begun(i.way_draft.as_ref().map(|d| &d.points))), ("route_draft", begun(i.route_draft.as_ref().map(|d| &d.points)))]);
        }
        if let Some(e) = self.paint.as_ref() {
            use crate::paint_bridge::PaintTarget as T;
            out.push(("painted_cells", [T::Biome, T::Terrain, T::Splat].into_iter().map(|t| painted(e.layer_cells(t))).sum()));
            out.push(("paint_draft", e.pending_stamps()));
        }
        out.extend([
            ("claimed_cells", self.civ_tools.as_ref().map_or(0, |t| painted(t.territory_paint.cells()))),
            ("border_draft", self.civ_tools.as_ref().map_or(0, |t| t.territory_draft.len())),
            ("colour_marks", self.colour_paint_layer().map_or(0, |l| l.len())),
            ("sculpt_strokes", self.height_log.sculpts().map(Vec::len).sum()),
            ("sculpt_draft", self.sculpt.as_ref().map_or(0, |s| s.draft.len())),
            ("forced_lake_cells", painted(self.forced_lake_mask())),
            ("frozen_towns", self.town_layouts.rows.len()),
            ("vault_links", self.vault.store.links.len()),
            ("map_snapshots", self.vault.store.snapshots.len()),
            ("timeline_decisions", self.vault.store.timelines.len()),
            ("timeline_events", self.vault.events.events.len()),
            ("timeline_range", usize::from(self.vault.store.tl_start.is_some()) + usize::from(self.vault.store.tl_end.is_some())),
            ("conflicts", self.conflicts.conflicts.len()),
            ("landmark_names", self.landmark_user_names.len() + self.landmark_kind_overrides.len()),
        ]);
        // The layer that a turn took off the map counts: a regenerate brings it back.
        if let Some(c) = self.held_civ() {
            out.extend([
                ("place_edits", rk::place_edits(c)),
                ("faction_edits", rk::faction_edits(&c.faction_roster, &c.places.factions)),
                ("religions", c.religions.defs().len()),
                ("recorded_years", c.timeline.len()),
                ("removals", rk::removals(c)),
            ]);
        }
        out.retain(|r| r.1 > 0);
        out
    }

    /// The user's edits of lake labels that no label shows (OG-11d), and of the other date-line labels settled with them.
    /// Nothing before a labelling run.
    fn waiting_lakes(&self) -> Vec<Flag> {
        let all = self.labels.iter().flat_map(|l| l.waiting_lake_edits());
        all.map(|(key, name, here)| {
            let why = if here { "its label has another change of yours here, or was reset" } else { "the lake it names is not on this world" };
            Flag::stored("label", key, name, format!("{why}; the change is kept"))
        })
        .collect()
    }

    /// The user's edits of generated labels and landmarks that match nothing the last labelling run or landmark pass
    /// made. Nothing before such a run: the question has no answer yet.
    fn regen_unmatched_edits(&self) -> Vec<Flag> {
        let mut out = Vec::new();
        if let Some(l) = self.labels.as_ref().filter(|l| l.generated.is_some()) {
            let there: HashSet<String> = l.auto_all().map(|(key, ..)| key).collect();
            for (key, o) in l.overrides.iter().filter(|(key, _)| !there.contains(*key) && !l.is_lake_edit(key)) {
                out.push(Flag::stored("label", key, &o.label.name, "the label it changes is not on this world; the change is kept"));
            }
        }
        if let Some(run) = self.landmark_store.last.as_ref() {
            let there: HashSet<String> = run.landmarks.iter().map(|m| m.key()).collect();
            for (key, name) in self.landmark_user_names.iter().filter(|(key, _)| !there.contains(*key)) {
                out.push(Flag::stored("landmark_name", key, name, "the landmark it names is not on this world; the name is kept"));
            }
            for (key, kind) in self.landmark_kind_overrides.iter().filter(|(key, _)| !there.contains(*key)) {
                out.push(Flag::stored("landmark_name", key, kind, "the landmark whose kind you changed is not on this world; the change is kept"));
            }
            let there: HashSet<i64> = there.iter().map(|key| cartalith_vault::links::landmark_entity_id(key)).collect();
            for l in self.vault.store.links.iter().filter(|l| l.entity_kind.known() == Some(EntityKind::Landmark) && !there.contains(&l.entity_id)) {
                out.push(Flag::stored("link", &l.link_id, &l.entity_label, "the note is kept, but this world has no such landmark"));
            }
            let gone = |kind: Option<&str>, id: Option<i64>| kind == Some(EntityKind::Landmark.as_str()) && id.is_some_and(|id| !there.contains(&id));
            out.extend(self.vault.store.timelines.iter().filter(|d| gone(d.entity_kind.as_deref(), d.entity_id)).map(|d| decision_row(d, "landmark")));
            out.extend(self.vault.events.events.iter().filter(|e| gone(Some(&e.entity_kind), e.entity_id)).map(event_row));
        }
        out
    }
}

/// The parts of the user's data that name an entity by id, wherever they are held at the moment.
struct Named<'a> {
    links: &'a [KnowledgeLink],
    snapshots: &'a std::collections::BTreeMap<String, String>,
    decisions: &'a [cartalith_vault::timelines::TimelineDecision],
    conflicts: &'a ConflictStore,
    towns: &'a crate::town_layout_bridge::TownTable,
    events: &'a [cartalith_vault::timelines::ImportedEvent],
}

/// The ids those parts name.
struct BoundIds {
    /// Settlements, by `tid`: links, map snapshots, timeline decisions, imported events, conflict anchors (a province anchor is its seat)
    /// and frozen towns. A generated place in this set is parked rather than forgotten when the new world does not have
    /// it, so that the reference finds it again if it returns.
    settlements: HashSet<u64>,
    /// Provinces and landmasses, by their own ids.
    provinces: BTreeSet<i32>,
    continents: BTreeSet<i32>,
}

impl Named<'_> {
    /// Every id of `kind` named by a link, a map snapshot, a timeline decision or an imported event.
    fn of(&self, kind: EntityKind) -> impl Iterator<Item = i64> + '_ {
        let links = self.links.iter().filter(move |l| l.entity_kind.known() == Some(kind)).map(|l| l.entity_id);
        let snaps = self.snapshots.keys().filter_map(move |s| rk::key_id(s, kind.as_str()));
        let decisions = self.decisions.iter().filter(move |d| d.entity_kind.as_deref() == Some(kind.as_str())).filter_map(|d| d.entity_id);
        let events = self.events.iter().filter(move |e| e.entity_kind == kind.as_str()).filter_map(|e| e.entity_id);
        links.chain(snaps).chain(decisions).chain(events)
    }

    /// See [`BoundIds`].
    fn bound(&self) -> BoundIds {
        let anchors = self.conflicts.conflicts.iter().filter_map(|c| c.anchor).map(|a| match a {
            ConflictAnchor::Settlement(t) | ConflictAnchor::Province(t) => t,
        });
        let ids = |kind| self.of(kind).filter_map(|id| i32::try_from(id).ok()).collect();
        BoundIds {
            settlements: self.of(EntityKind::Settlement).filter_map(|id| u64::try_from(id).ok()).chain(anchors).chain(self.towns.rows.keys().copied()).collect(),
            provinces: ids(EntityKind::Province),
            continents: ids(EntityKind::Continent),
        }
    }
}

/// The settlement each end of the saved journeys is at, by Ruling AO's rule, the ones they wait for included. A journey holds
/// points and no ids, but it is laid again to the town of the same id, so such an id must not pass to another town either.
fn journey_ends(infra: Option<&crate::infra_tools_bridge::InfraTools>, civ: &OldCiv, gw: usize, world: bool) -> Vec<rk::JourneyEnd> {
    let mut out = Vec::new();
    for j in infra.iter().flat_map(|i| &i.journeys) {
        let places = civ.places_of_journey(j.id);
        for (last, p) in [(false, j.route.points.first()), (true, j.route.points.last())] {
            out.extend(p.and_then(|p| cartalith_civ::journey_progress::bind_endpoint(*p, &places, gw, world)).map(|b| (j.id, last, b.0)));
        }
    }
    out
}

/// Why something that names a thing of `kind` opens nothing. A province is known by its seat and a landmass by its exact
/// cells, and either gets a new number when that changes by one, so nobody can say that such a thing is gone.
fn not_there(kind: &str) -> String {
    match EntityKind::parse(kind) {
        Some(EntityKind::Province) => "its province changed or is gone".to_string(),
        Some(EntityKind::Continent) => "its landmass changed or is gone".to_string(),
        _ => format!("this world has no such {kind}"),
    }
}

/// The report row of a timeline decision whose `kind` of thing is not in this world.
fn decision_row(d: &cartalith_vault::timelines::TimelineDecision, kind: &str) -> Flag {
    let id = format!("{}#{}", d.relative_path, d.ordinal);
    Flag::stored("timeline_decision", id, &d.relative_path, format!("the choice for this note's timeline is kept, but {}", not_there(kind)))
}

/// The same for an imported event.
fn event_row(e: &cartalith_vault::timelines::ImportedEvent) -> Flag {
    Flag::stored("event", e.id, &e.title, format!("the imported event is kept, but {}", not_there(&e.entity_kind)))
}

/// `Flag` rows as the dictionaries the shell reads. `id`, `name` and `x`, `y` (a cell) are left out when there is none.
pub(crate) fn flag_rows(flags: &[Flag]) -> Array<VarDictionary> {
    flags
        .iter()
        .map(|f| {
            let mut d = vdict! { "kind" => f.kind, "reason" => f.reason.as_str(), "stored" => f.stored };
            if !f.id.is_empty() {
                d.set("id", f.id.as_str());
            }
            if !f.name.is_empty() {
                d.set("name", f.name.as_str());
            }
            if f.count > 0 {
                d.set("count", f.count as i64);
            }
            if let Some((x, y)) = f.at {
                d.set("x", x as i64);
                d.set("y", y as i64);
            }
            d
        })
        .collect()
}

/// `(kind, count)` rows as dictionaries.
fn count_rows(rows: &[(&'static str, usize)]) -> Array<VarDictionary> {
    rows.iter().map(|&(kind, n)| vdict! { "kind" => kind, "count" => n as i64 }).collect()
}

/// The `#[func]`s FX-08b's shell calls.
#[godot_api(secondary)]
impl WorldGen {
    /// Generates the open world again with the current parameters and **keeps the user's own data**: every mark, note,
    /// frozen town, sculpt stroke, forced lake and civilisation edit. What no longer fits is kept and listed by
    /// [`Self::regenerate_unfitted`].
    ///
    /// The arguments are `generate_sized`'s. There is none for a World-Structure archetype: the shell writes a chosen
    /// one into the stored parameters, and a text argument could not cross to the worker thread this runs on (gdext
    /// panics converting it there; found by `_regenkeep_probe.gd`'s threaded leg).
    ///
    /// **Returns `false`** in two cases. It refused and changed nothing: the world is finalized, or this is not the open
    /// world's own seed, grid, width and type ([`Self::regenerate_plan`] says why). Or it failed half way: there is no open
    /// world then, the data waits, and [`Self::regenerate_plan`] answers `held`. It never falls back to a generate that drops the data:
    /// the shell must ask the user and call `generate_sized` for that. Safe on a worker thread, like `generate_sized`.
    #[func]
    fn regenerate_sized(&mut self, seed: i32, width_km: f64, grid_w: i32, grid_h: i32) -> bool {
        if let Err(msg) = self.bake.check(cartalith_engine::bake::Mutation::Generation) {
            godot_print!("cartalith-godot: regenerate refused -- {msg}");
            return false;
        }
        let (gw, gh) = (grid_w.max(4) as usize, grid_h.max(4) as usize);
        let mut p = self.call_params(seed, width_km, gw, gh);
        if let Some(why) = self.regen_refusal(&p, seed) {
            godot_print!("cartalith-godot: regenerate refused -- {why}");
            return false;
        }
        // Ruling GL / F29, as in `generate_sized`.
        cartalith_engine::resolve_peak(&mut p);
        self.params.peak_m = p.peak_m;
        self.run_generation(&p, seed, true)
    }

    /// What [`Self::regenerate_sized`] with these arguments would do, changing nothing: `{ok, reason, kept, lost}`.
    ///
    /// - `ok`: it would run and keep the data. `reason` is present only when `ok` is `false`.
    /// - `kept`: `[{kind, count}]`, the user data the open world holds, kinds with none left out. With `ok` false this
    ///   is what a plain generate would drop.
    /// - `held`: present and `true` when the last regenerate failed and its data waits. There is no open world; the same
    ///   call again brings the data back, and anything else that makes or opens a world drops it, so ask first.
    /// - `lost`: `[{kind, name, count, reason, stored}]`: **show these before the run** (Ruling LC item 22). The edits of the ground a regenerate cannot apply again.
    /// - `replaces`: present when no Generate gives the open map again, whatever its settings, because it did not come out of
    ///   one: `"region"` for one cut out of another world, `"import"` for one made from a picture (`WorldGen::world_origin`).
    ///   **Say so before the run** (Ruling LC item 81), also when the user has nothing on it to lose.
    /// - `older_land`: present and `true` when the open map's land was made before today's land rules, so the run gives other
    ///   land: **say so before it** (Ruling LC item 78; which projects: `rules_question.rs`).
    ///
    /// What will no longer *fit* cannot be known before the world is made; ask [`Self::regenerate_unfitted`] afterwards.
    #[func]
    fn regenerate_plan(&self, seed: i32, width_km: f64, grid_w: i32, grid_h: i32) -> VarDictionary {
        let p = self.call_params(seed, width_km, grid_w.max(4) as usize, grid_h.max(4) as usize);
        let why = self.regen_refusal(&p, seed);
        let mut d = vdict! { "ok" => why.is_none() };
        if let Some(why) = why.as_deref() {
            d.set("reason", why);
        }
        if self.source.is_none() && self.regen_held.is_some() {
            d.set("held", true);
        }
        if self.land_is_older() {
            d.set("older_land", true);
        }
        if self.source.is_some()
            && let Some(from @ (crate::bake_bridge::ORIGIN_REGION | crate::bake_bridge::ORIGIN_IMPORTED)) = self.world_origin.as_deref()
        {
            d.set("replaces", from);
        }
        let mut kept = self.regen_inventory();
        if why.is_some() {
            // Colour marks lie at their kilometres over whatever world is drawn (Ruling CN), so another one does not drop them.
            kept.retain(|r| r.0 != "colour_marks");
        }
        d.set("kept", &count_rows(&kept));
        d.set("lost", &flag_rows(&rk::lost_rows(&self.height_log, self.held_civ().map(|c| &c.places))));
        d
    }

    /// Auto-populate ([`Self::civ_populate`]) that **keeps the user's civilisation edits** (Ruling LC item 12, "after a
    /// regenerate or re-populate"): the settlements are placed again on the ground as it is, then every rename, tier,
    /// note, deletion and hand-placed settlement is put back, with the recorded years and the conflicts. An edit whose
    /// place was not made again is kept and listed by [`Self::regenerate_unfitted`]. Same dictionary as `civ_populate`.
    #[func]
    fn civ_populate_keep(&mut self) -> VarDictionary {
        let t0 = std::time::Instant::now();
        crate::civ_rebuild_dict(self.populate_keep(), t0)
    }

    /// Puts the waiting settlement edit `id` (a `place` row of [`Self::regenerate_unfitted`]) on the map at its old spot, as
    /// a settlement placed by hand, with its edits and its id. Returns `{ok, reason, index}`: `reason` (a sentence) only
    /// when `ok` is `false`, and then nothing has changed: the spot is water, off the map or taken, or nothing waits under
    /// that id. `index` is its place in `get_settlements`. Roads and borders are stale afterwards, as after any new
    /// settlement. When a later world generates the place itself, that one becomes this one; there are never two.
    #[func]
    fn civ_put_on_map(&mut self, id: i64) -> VarDictionary {
        let dims = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let sea = self.sea_level;
        let Some(mut civ) = self.civ.take() else { return vdict! { "ok" => false, "reason" => "there is no civilisation to put it in" } };
        let field = self.live_field();
        let water = std::mem::take(&mut civ.water_bodies);
        let dry = |x: usize, y: usize| is_dry(field, &water, dims, sea, x as f64, y as f64);
        let done = rk::put_on_map(&mut civ, u64::try_from(id).unwrap_or(0), dims, &dry);
        civ.water_bodies = water;
        self.civ = Some(civ);
        match done {
            Ok(i) => {
                self.civ_dirty = true;
                self.sync_pin_name(i, true);
                vdict! { "ok" => true, "index" => i as i64 }
            }
            Err(why) => vdict! { "ok" => false, "reason" => why.as_str() },
        }
    }

    /// The user data the open world holds, `[{kind, count}]`; after a regenerate, what it kept. Empty with no world.
    #[func]
    fn regenerate_kept(&self) -> Array<VarDictionary> {
        count_rows(&self.regen_inventory())
    }

    /// What the last [`Self::regenerate_sized`] kept without being able to attach it, and what it could not carry:
    /// `[{kind, id, name, reason, stored, x, y}]`, `id` and `name` left out when there is none; `x`, `y`, the
    /// cell where it stood, only on a `place`. `stored` true is an item that is still saved with the project; false is an
    /// edit of the ground that is gone. Empty when everything fitted. For any world, one just opened or only recomputed too,
    /// it holds the settlement edits that wait, whatever names something the world does not have (a note above all: one that
    /// opens nowhere must always be listed), and the edits of lake labels that no label shows, "Center landmasses" included
    /// (OG-11d).
    ///
    /// Edits of generated labels, landmark names and notes on landmarks join the list only after the next labelling run
    /// and landmark pass, so ask again after those.
    #[func]
    fn regenerate_unfitted(&self) -> Array<VarDictionary> {
        let mut rows = self.missing_rows();
        rows.extend(self.regen_report.flags.iter().cloned());
        rows.extend(self.waiting_lakes());
        if self.regen_report.ran {
            rows.extend(self.regen_unmatched_edits());
        }
        flag_rows(&rows)
    }
}

impl WorldGen {
    /// Why a regenerate with `p` at `seed` cannot keep the data ([`rk::keep_refusal`]), or `None`. Reads the finalize
    /// lock too, so the plan and the call give one answer.
    fn regen_refusal(&self, p: &WorldParams, seed: i32) -> Option<String> {
        if let Err(msg) = self.bake.check(cartalith_engine::bake::Mutation::Generation) {
            return Some(msg.to_string());
        }
        let next = WorldId { seed, gw: p.gw, gh: p.gh, map_width_km: p.map_width_km, world: p.world };
        rk::keep_refusal(self.world_id(), self.world_origin.as_deref(), next).map(str::to_string)
    }
}
