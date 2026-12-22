//! The reference's `erode()` op — `PARITY_AUDIT.md` §23 F11 — and the
//! force-lake post-pass — §23 F13.
//!
//! `dropletKernel` → `erodeThermal` → clamp → `isostaticRebound` (reference
//! line 3898; `erodeFinish` at 3892). All three kernels are ported in
//! `cartalith-erosion` with golden-parity coverage; nothing ever assembled
//! them, and `cartalith-engine` imports `isostatic_rebound` alone.
//!
//! **This is an op, not a generation stage.** In the reference it is a button
//! that mutates the existing `field` after generation — `state.erosion`'s
//! parameters are op parameters, and `generate()` does not run it. Putting it
//! here rather than in `generate_terrain` keeps that true, and keeps every
//! existing golden and every `generate()`-derived hash bit-identical.
//!
//! Its own file rather than `lib.rs` so this work cannot collide with the
//! other §23 agents editing that file — the same `#[godot_api(secondary)]`
//! split `project_bridge.rs` and `vault_bridge.rs` already use.
//!
//! # Why the op itself is in `cartalith-engine`, not here
//!
//! `cartalith-godot` **does not depend on `cartalith-erosion`**. Only
//! `cartalith-engine` does (`grep -l cartalith-erosion crates/*/Cargo.toml`
//! returns exactly two files: the erosion crate itself and the engine), and
//! `cartalith-engine`'s import of it is a private `use`, not a `pub use` —
//! `lib.rs:125` brings `isostatic_rebound` and friends into the engine's own
//! namespace and re-exports none of them. So `droplet_kernel`,
//! `erode_thermal`, `isostatic_rebound` and `DropletParams` are not merely
//! uncalled from this crate: they are **unnameable** from it. Rust 2018+
//! resolves `cartalith_erosion::…` only against a direct dependency.
//!
//! Rather than open this crate's dependency list, the assembly lives in
//! [`cartalith_engine::erode_op`] — which is the better home regardless:
//! *"cartalith-engine orchestrates; it does not compute"*, and
//! `ARCHITECTURE.md` wants this crate thin. Read that module for the op's
//! semantics, its reference provenance and the climate-coupling fallback.
//! What is left here is the `Variant` conversion, the undo/ledger push and
//! the staleness refresh — the three things the engine deliberately cannot do.
//!
//! # F13 · `apply_force_lake` — built, below
//!
//! `cartalith-civ` **is** a direct dependency, so the other half of this task
//! is here in full. [`WorldGen::apply_force_lake`] is the consumer
//! `WaterState::lake_mask`'s own doc comment has been waiting for since
//! `UNIFIED_TOOL_PLAN.md` milestone C wrote it: *"Pass this mask to it after
//! classifying, and a painted lake is a lake."*

use crate::{undo, WorldGen, WorldSource};
use cartalith_engine::erode_op::{erode_op as run_erode_op, ErodeOpts, ErodeSummary};
use cartalith_engine::staleness::{recompute_stale, PipelineStage, RecomputeReport};
use cartalith_engine::{WorldParams, WorldState};
use godot::prelude::*;

/// The recompute-then-op-then-recompute sequence `WorldGen::erode_op` runs
/// over the live world, pulled out into a plain function so it can be
/// exercised without a `Gd<WorldGen>` — the same isolation `force_lakes`
/// below already relies on.
///
/// **This is the fix for "Droplet erosion after an undo reads the undone
/// surface's rainfall"** (`OUTSTANDING_WORK.md`). `erode_op` reads
/// `ws.rainfall` directly to decide where its droplets spawn.
/// `WorldGen::undo_last`/`undo_revert_to` restore `ws.field` alone and mark
/// `Height` stale (`mark_changed_tiles`) without recomputing, so without the
/// leading [`recompute_stale`] here, an erode with droplets on, run right
/// after an undo, would spawn its droplets through the *undone* surface's
/// rainfall rather than this one's. `recompute_stale` only does work when
/// something is actually stale, so a world that is already current (the
/// common case) pays nothing for the extra call.
fn run_erode_with_recompute(
    stages: &mut cartalith_spatial::StageGraph,
    p: &WorldParams,
    ws: &mut WorldState,
    opts: &ErodeOpts,
) -> (ErodeSummary, RecomputeReport) {
    recompute_stale(stages, p, ws);
    let s = run_erode_op(ws, p, opts);
    // Droplets can start anywhere on the map and isostatic rebound is a
    // whole-field Gaussian blur, so this is never tile-local -- the whole
    // graph is marked, which is also all a whole-field recompute could act
    // on.
    let n = stages.tile_count();
    stages.mark_changed_tiles(PipelineStage::Height.id(), 0..n, "erode");
    let report = recompute_stale(stages, p, ws);
    (s, report)
}

/// [`run_erode_with_recompute`] for the refactor's world digest (`world_digest.rs`, gate GT-world, `REFACTOR_PLAN.md`
/// G0-b), which digests the world after the real Erode op. A pass-through, so the digest follows the function and not a
/// copy of it. Test-only.
#[cfg(test)]
pub(crate) fn erode_with_recompute_for_tests(
    stages: &mut cartalith_spatial::StageGraph,
    p: &WorldParams,
    ws: &mut WorldState,
    opts: &ErodeOpts,
) -> (ErodeSummary, RecomputeReport) {
    run_erode_with_recompute(stages, p, ws, opts)
}

/// Reads the op's `Dictionary` argument, falling back to
/// [`ErodeOpts::default`] — `state.erosion`'s own literal, reference HTML line
/// 2268 — for every key the caller omits. Same shape as `lib.rs`'s
/// `slice_params_from`.
///
/// No clamping here: [`cartalith_engine::erode_op::erode_op`] runs
/// [`ErodeOpts::sanitized`] itself, so the guard lives with the code that
/// knows why it is needed rather than being restated at each call site.
fn erode_opts_from(opts: &VarDictionary) -> ErodeOpts {
    let d = ErodeOpts::default();
    let i_of = |k: &str, dv: i32| {
        opts.get(k).and_then(|v| v.try_to::<i64>().ok()).unwrap_or(dv as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32
    };
    let f_of = |k: &str, dv: f64| opts.get(k).and_then(|v| v.try_to::<f64>().ok()).unwrap_or(dv);
    ErodeOpts {
        droplets: i_of("droplets", d.droplets),
        inertia: f_of("inertia", d.inertia),
        capacity: f_of("capacity", d.capacity),
        min_slope: f_of("min_slope", d.min_slope),
        deposit: f_of("deposit", d.deposit),
        erode: f_of("erode", d.erode),
        evaporate: f_of("evaporate", d.evaporate),
        gravity: f_of("gravity", d.gravity),
        max_lifetime: i_of("max_lifetime", d.max_lifetime),
        init_speed: f_of("init_speed", d.init_speed),
        init_water: f_of("init_water", d.init_water),
        radius: i_of("radius", d.radius),
        talus: f_of("talus", d.talus),
        thermal_passes: i_of("thermal_passes", d.thermal_passes),
    }
}

/// `{"ok": false, "reason": …}` with every count zeroed — [`WorldGen::erode_op`]'s
/// single refusal shape, so GDScript has one thing to check.
fn refuse_erode(reason: &str) -> VarDictionary {
    vdict! {
        "ok" => false, "reason" => reason,
        "cells_changed" => 0i64, "cells_lowered" => 0i64, "cells_raised" => 0i64,
        "climate_coupled" => false, "thermal_on_gpu" => false, "ms" => 0.0f64,
    }
}

/// [`cartalith_civ::apply_force_lake`] plus the two counts a caller needs to
/// tell "nothing was painted" from "everything painted was already water".
///
/// Free function rather than a method so the whole behaviour is exercised by
/// this file's own `#[cfg(test)]` block with no Godot runtime involved — the
/// same isolation `sculpt_bridge.rs`'s module doc argues for.
///
/// Returns `(newly_forced, lake_cells_after)`. `newly_forced` counts only
/// cells the call actually changed: a stamp dropped on a basin that already
/// pooled into a lake by itself is a no-op, and reporting it as work done
/// would make the UI claim a change that did not happen.
fn force_lakes(classification: &mut [u8], mask: &[u8]) -> (i64, i64) {
    let before = classification
        .iter()
        .zip(mask.iter())
        .filter(|&(&c, &m)| m != 0 && c != 2)
        .count() as i64;
    cartalith_civ::apply_force_lake(classification, mask);
    let lakes = classification.iter().filter(|&&c| c == 2).count() as i64;
    (before, lakes)
}

/// `{"ok": false, "reason": …}` with the two counts zeroed — one refusal
/// shape, so GDScript has exactly one thing to check.
fn refuse(reason: &str) -> VarDictionary {
    vdict! { "ok" => false, "reason" => reason, "forced" => 0i64, "lake_cells" => 0i64 }
}

#[godot_api(secondary)]
impl WorldGen {
    /// The reference's `#erodeBtn` (`erode()`, reference HTML line 3898):
    /// particle hydraulic erosion over the finished surface, then thermal
    /// talus relaxation, the `[0,1]` clamp and isostatic rebound of the
    /// unloaded crust (`erodeFinish`, line 3892). `PARITY_AUDIT.md` §23 F11.
    ///
    /// A thin caller of [`cartalith_engine::erode_op::erode_op`] — read that
    /// module for the algorithm, the reference provenance and the
    /// climate-coupling fallback.
    ///
    /// An **opt-in** op, exactly as in the reference: it never runs during
    /// `generate()`, so a default world is bit-identical with or without this
    /// binding existing, and no `WorldParams` field, `world_key` input,
    /// golden fixture or `save_round_trip` assertion is touched.
    ///
    /// # Parameters
    ///
    /// `opts` carries the **op's own** parameters, not world parameters.
    /// Every key is optional and falls back to `state.erosion`'s literal
    /// (reference line 2268):
    ///
    /// | key | default | reference control |
    /// |---|---|---|
    /// | `droplets` | `60000` | `#drops` (slider 0-100, x1500) |
    /// | `erode` | `0.35` | `#estr` (/100) |
    /// | `deposit` | `0.30` | `#edep` (/100) |
    /// | `thermal_passes` | `8` | `#ethr` |
    /// | `talus` | `0.012` | `#etal` (/1000) |
    /// | `inertia` | `0.05` | none |
    /// | `capacity` | `4.0` | none |
    /// | `min_slope` | `0.01` | none |
    /// | `evaporate` | `0.02` | none |
    /// | `gravity` | `4.0` | none |
    /// | `max_lifetime` | `30` | none |
    /// | `init_speed` | `1.0` | none |
    /// | `init_water` | `1.0` | none |
    /// | `radius` | `3` | none |
    ///
    /// The nine with no reference control are not a superset of the
    /// reference's parameters: they are fields of the same `state.erosion`
    /// literal that the reference's Erosion panel never exposed. They are
    /// accepted here beyond the panel's five controls and default to that
    /// literal's own values ([`ErodeOpts::default`], pinned by
    /// `defaults_match_the_reference_state_literal`) — the reference's
    /// defaults, not a choice made by this engine. (Corrected 2026-09-24; this
    /// said "a superset, at the engine's own default".)
    ///
    /// `g`, `ck` and `seed` are deliberately **not** accepted: `dropletParams`
    /// reads them from `state.planet.g`, `state.stream.climateK` and
    /// `state.tect.seed`, so the op takes them from this world's own live
    /// parameters and a caller cannot erode with a gravity or a seed that
    /// disagrees with the world being eroded.
    ///
    /// # Returns
    ///
    /// `ok` (bool), `cells_changed` / `cells_lowered` / `cells_raised` (int),
    /// `climate_coupled` (bool — false when this world carries no rainfall
    /// and the droplets spawned uniformly), `thermal_on_gpu` (bool — the
    /// thermal passes ran on the GPU because `use_gpu` is on and a device took
    /// them), `recomputed` / `still_stale`
    /// (`PackedStringArray`), `ms` (float), and `reason` (String, only when
    /// `ok` is false).
    ///
    /// # What it re-runs, and what it does not
    ///
    /// Flow and climate **are** recomputed, through the same staleness-graph
    /// path [`Self::sculpt_commit`] and [`Self::carve_fjords`] use — this
    /// port's `computeFlow(true)` + `refreshClimate()`, which is
    /// `erodeFinish`'s own tail. The **vector river network** (`channels`,
    /// `stream_order`, the carve-time `river_mask`) is not re-derived: the
    /// same documented ceiling `carve_fjords` carries, since re-deriving the
    /// vector network is not part of what `refresh_climate` does.
    #[func]
    fn erode_op(&mut self, opts: VarDictionary) -> VarDictionary {
        // A finalized world's baked atlas is the authoritative surface; an
        // edit under it would show in the live view and vanish at the next
        // zoom (`sculpt_commit`'s own reasoning, reference `applyFinalizedUI`).
        if let Err(msg) = self.bake.check(cartalith_engine::bake::Mutation::HeightEdit) {
            return refuse_erode(&msg);
        }
        let t0 = std::time::Instant::now();
        let eo = erode_opts_from(&opts);
        // The live world parameters -- `p.gw`/`gh`/`world`/`tect.seed`/
        // `tect.blur_r`/`planet.g`/`stream.climate_k` are exactly what the op
        // reads from `state`. `recompute_params()` is the same accessor
        // `mark_and_recompute` uses, so the op and the refresh that follows it
        // cannot disagree about which world they are working on. Taken before
        // the `source` borrow, since it needs `&self` whole.
        let p = self.recompute_params();
        let n = p.gw * p.gh;

        let Some(WorldSource::Generated(ws)) = self.source.as_mut() else {
            return refuse_erode(&format!(
                "Erode needs the full world, to refresh flow and climate through afterwards: {}.",
                self.full_world_refusal()
            ));
        };
        if n == 0 || ws.field.len() != n {
            return refuse_erode("No world.");
        }
        // Global heightmap undo at the same point `carve_fjords` pushes it:
        // below every refusal, so no undo step is spent on a call that changed
        // nothing. The reference's own `#erodeBtn` handler opens with
        // `pushUndo()` and has no such refusals to avoid.
        self.undo.push("Erode (droplet)", &ws.field);
        self.height_log.commit(crate::regen_keep::HeightOp::Other("Erode (droplet)".to_string()));
        self.ledger.record(
            "height",
            "Erode (droplet)",
            format!("{} x {}", self.gw, self.gh),
            undo::EntryKind::HeightSnapshot,
        );
        // The fix and the recompute both live in `run_erode_with_recompute`
        // — see that function's own doc for why the leading `recompute_stale`
        // is there.
        let (s, report) = run_erode_with_recompute(&mut self.stages, &p, ws, &eo);
        let names = |v: Vec<&'static str>| -> PackedStringArray { v.into_iter().map(GString::from).collect() };
        let (recomputed, still_stale) = (names(report.ran), names(report.still_stale));
        vdict! {
            "ok" => true,
            "reason" => "",
            "cells_changed" => s.cells_changed as i64,
            "cells_lowered" => s.cells_lowered as i64,
            "cells_raised" => s.cells_raised as i64,
            "climate_coupled" => s.climate_coupled,
            "thermal_on_gpu" => s.thermal_on_gpu,
            "recomputed" => &recomputed,
            "still_stale" => &still_stale,
            "ms" => t0.elapsed().as_secs_f64() * 1000.0,
        }
    }

    /// `buildWaterBodies`' `opts.forceLake` (reference HTML lines 5808-5809),
    /// applied to the live classification — `PARITY_AUDIT.md` §23 F13.
    ///
    /// The Sculpt editor's **Lake** stamp accumulates a `lake_mask`
    /// (`cartalith_engine::sculpt_commit::WaterState::lake_mask`, built by
    /// every `sculpt_commit` that deposits one). This press reclassifies every
    /// cell that mask marks as a lake (`2`), unconditionally — the reference's
    /// own semantic: a user-deposited lake is a lake whether or not its floor
    /// ends up below sea level or its basin catches enough rain to pool.
    ///
    /// # Where the forcing goes (Ruling BO, 2026-09-28: "draw forced lakes")
    ///
    /// **Into [`WorldGen::forced_lakes`]**, the mask
    /// [`WorldGen::drawn_water_bodies`] applies — so the forced lake is real
    /// drawn water: the map texture, the LOD tiles, RV-4's smooth shore field,
    /// the river mouths (`river_draws` cuts at the drawn water), the lake
    /// labels, Sample's `water` and the context card all see it. Until this
    /// ruling the forcing was written only into `CivData::water_bodies`, so
    /// the civ tools saw a lake the map never drew.
    ///
    /// **And into `CivData::water_bodies`**, as before, when the world has a
    /// civilisation layer — the copy settlement placement, routing, trade,
    /// military and the Journey Planner read — with the Paint editor's
    /// land-only gate refreshed from it. A later `recompute_civilisation`
    /// re-applies the mask (`compute_civilisation`'s `forced_lakes`), so the
    /// civ layer no longer loses it there.
    ///
    /// The mask is saved (`rasters/forced_lakes.u8`, `project_bridge.rs`) and
    /// reset with the world. **An opt-in op, like [`Self::carve_fjords`]**: it
    /// never runs during `generate()` and changes no height; it marks no stage
    /// stale, and moves `forced_lakes_epoch` instead, which every drawn-water
    /// cache key reads.
    ///
    /// Returns `ok` (bool), `forced` (int, cells this call newly made lake in
    /// the **drawn** classification — `0` with `ok: true` means every painted
    /// cell was already lake), `lake_cells` (int, lake cells the map draws
    /// afterwards) and `reason` (String, only when `ok` is false).
    #[func]
    fn apply_force_lake(&mut self) -> VarDictionary {
        let Some(sculpt) = self.sculpt.as_ref() else {
            // A legacy import is not told to regenerate: that discards the
            // settlements, labels and icons it imported (`substrate::
            // LEGACY_NEEDS_SUBSTRATE`'s own note).
            return refuse(if self.loaded_legacy_zip {
                "Force lake needs a Sculpt session, which a world imported from a legacy .zip does not have: that format stores no hydrology and tectonic rasters. Regenerating would replace the imported settlements, labels and icons, and nothing carries them across."
            } else {
                "Force lake needs a Sculpt session, which a world opened from a project saved without its hydrology and tectonic rasters (saved before 2026-09-24) does not have -- regenerate to use it; that places the settlements afresh and does not keep the project's labels and icons."
            });
        };
        let Some(mask) = sculpt.water.lake_mask.clone() else {
            return refuse("No lake has been stamped yet — commit a Lake stamp in Sculpt first.");
        };
        // The counts are over the classification the map draws, so the
        // status line reports what the user will see change.
        let Some(before) = self.drawn_water_classification() else {
            return refuse("No world.");
        };
        // Checked before the merge, which would silently ignore it: a mask
        // over another grid forces the wrong cells, so it is refused aloud.
        if before.len() != mask.len() {
            return refuse("The stamped lake mask was drawn over a different grid from this world's.");
        }
        // `false` here only means every stamped cell was already forced; the
        // counts below say what the map shows either way.
        self.merge_forced_lakes(&mask);
        let mut after = before.to_vec();
        let (forced, lake_cells) = force_lakes(&mut after, &mask);
        // The civ copy, as before this ruling: `self.civ` is a disjoint field
        // from everything read above. `CivData` is a private type of the
        // crate root; this module is a descendant of it, which is the whole
        // reason the `#[godot_api(secondary)]` split works.
        //
        // The Paint editor's land-only gate is a copy of the civ array when
        // there is one, and of the drawn water when there is not (a project
        // saved without a civ layer, `WorldGen::loaded_water_mask`). Until
        // 2026-12-22 the second kind was not refreshed, so a lake forced there
        // stayed paintable (OG-11a, the same fault as L-06).
        let refreshed: std::sync::Arc<[u8]> = if let Some(civ) = self.civ.as_mut().filter(|c| !c.water_bodies.is_empty()) {
            force_lakes(&mut civ.water_bodies, &mask);
            // Refreshed here and only here: this is the one op that edits the
            // classification, so the per-dab cache stays a cache. A cheap
            // `Arc` allocation once per press against the 417 ms per stroke
            // that recomputing it would cost.
            std::sync::Arc::from(civ.water_bodies.as_slice())
        } else {
            std::sync::Arc::from(after)
        };
        if let Some(paint) = self.paint.as_mut() {
            paint.set_water_mask(refreshed);
        }
        vdict! { "ok" => true, "reason" => "", "forced" => forced, "lake_cells" => lake_cells }
    }

    /// GF-7's stage-06 readout (`GEOLOGY_FIRST_SCOPE.md` §4.12 "The UI"): the
    /// effective counts the world's processes would run at geological age
    /// `tau`, from the live parameters, and whether the clock acts at all.
    /// See [`geo_clock_readout_parts`] for the keys and the wording.
    ///
    /// Why it lives here: this file is the erosion ops' own bridge, and the
    /// GUI must ask the engine's one copy of the count laws
    /// (`cartalith_engine::geo_clock`) rather than re-derive them in GDScript.
    /// Read-only: it never writes a parameter or regenerates.
    #[func]
    fn geo_clock_readout(&self, tau: f64) -> VarDictionary {
        let (active, counts, reason) = geo_clock_readout_parts(&self.params, tau);
        vdict! { "active" => active, "counts" => counts.as_str(), "reason" => reason }
    }
}

/// The reason the geological-age row is inert while the processes are off.
/// One copy, read by the GUI through [`WorldGen::geo_clock_readout`].
pub(crate) const GEO_CLOCK_INERT_REASON: &str = "Inert in this build: geological age scales only the landform processes that read the rock column, and those are off in the app (GEOLOGY_FIRST_SCOPE.md §5.6, pending their bars). Moving it changes nothing until they are turned on.";

/// `(active, counts, reason)` for the stage-06 readout.
///
/// - `active`: whether the clock acts on this world (`geology_model` and
///   `geology_processes` both on, the engine's own gate).
/// - `counts`: the counts at `tau` **as the clock would run them once
///   active** (with the gate forced on), one clause per process that runs,
///   a floored count marked "(floor)" (§4.12: "the clamp is not hidden").
///   The glacial, coastal and sediment-fill clauses appear only when their
///   pass is on, since a count for a pass that does not run says nothing.
///   The weathered mantle is **not** listed: §4.12's mantle term is unwired
///   (`cartalith_engine::geo_clock::mantle_thickness_m`'s doc), and a
///   readout must not show a thickness no world has.
/// - `reason`: empty when active; [`GEO_CLOCK_INERT_REASON`] otherwise.
/// - **Under the relief switch** (`relief_model` on and world-structure off,
///   GF-13, `GEOLOGY_FIRST_SCOPE.md` §4.16 "The clock under BM"): the first
///   clause is `construction ×τ (in place of stream power)` instead of the
///   stream-power count, because there τ scales construction's lowering
///   budget linearly (§4.14) and the light pass's stream power and rebound do
///   not run (`generate_terrain`'s `if !constructed`, Ruling BY). τ is shown
///   after `GeoClock`'s clamp, the value the engine reads. With
///   world-structure on, construction skips
///   (`ConstructionSkip::WorldStructureOn`) and stream power runs, so the
///   stream-power clause stays. The other two skips (no land, no two-layer
///   land) depend on the generated world, not on parameters, so this
///   parameter-only readout cannot see them; on such a world the clause
///   over-states construction. Recorded rather than guessed.
///
/// Must never report counts for a gate state the engine does not use: it
/// derives both from `cartalith_engine::geo_clock::effective_counts`, and the
/// construction clause from the same three conditions `generate_terrain`
/// tests (`rock_on && p.relief_model`, then `world_structure.enabled`).
pub(crate) fn geo_clock_readout_parts(p: &cartalith_engine::WorldParams, tau: f64) -> (bool, String, &'static str) {
    use cartalith_engine::geo_clock::{effective_counts, Count, GeoClock};
    let active = effective_counts(p, tau).active;
    let forced = WorldParams { geology_model: true, geology_processes: true, ..p.clone() };
    let c = effective_counts(&forced, tau);
    let show = |n: Count, unit: &str| format!("{} {unit}{}", n.n, if n.floored { " (floor)" } else { "" });
    let first = if p.relief_model && !p.world_structure.enabled {
        format!("construction \u{d7}{:.2} (in place of stream power)", GeoClock::new(true, tau).age())
    } else {
        format!("stream power {}", show(c.stream_power, "it"))
    };
    let mut parts = vec![first, format!("hillslope {}", show(c.hillslope, "passes"))];
    if p.passes.glacial {
        parts.push(format!("glacial {}", show(c.glacial, "passes")));
    }
    if p.passes.coastal {
        parts.push(format!("coastal {}", show(c.coastal, "passes")));
    }
    if p.passes.sediment_fill {
        parts.push(format!("sediment fill {}", show(c.sediment_fill, "it")));
    }
    (active, parts.join(" \u{b7} "), if active { "" } else { GEO_CLOCK_INERT_REASON })
}

/// Tests for the geological-clock readout parts, which are plain Rust so no Godot runtime is needed.
#[cfg(test)]
mod geo_clock_readout_tests {
    use super::{geo_clock_readout_parts, GEO_CLOCK_INERT_REASON};

    /// Protects: GF-7's readout (§4.12 "The UI") on the app's own parameters:
    /// inert with its reason while `geology_processes` is off (the app
    /// today), the would-be counts still shown so the slider says what it
    /// will do, glacial listed because the app runs that pass and coastal not
    /// because it does not, and a floor marked. Literal strings, so a changed
    /// count law or a dropped clause turns this red.
    /// Protects: the readout's counts string and inert/active flag against literal expected text on the app's real parameters (processes off, then on), including the `(floor)` marker at a small tau, so a change to the geo-clock counts or the inert reason cannot ship unnoticed.
    #[test]
    fn readout_on_the_app_parameters() {
        let mut p = crate::params::defaults();
        let (active, counts, reason) = geo_clock_readout_parts(&p, 4.0);
        assert!(!active);
        assert_eq!(reason, GEO_CLOCK_INERT_REASON);
        assert_eq!(counts, "stream power 36 it \u{b7} hillslope 32 passes \u{b7} glacial 18 passes");
        p.geology_processes = true;
        let (active, counts, reason) = geo_clock_readout_parts(&p, 0.25);
        assert!(active);
        assert_eq!(reason, "");
        assert_eq!(counts, "stream power 4 it (floor) \u{b7} hillslope 2 passes \u{b7} glacial 2 passes");
        let (_, counts, _) = geo_clock_readout_parts(&p, 1.0);
        assert_eq!(counts, "stream power 9 it \u{b7} hillslope 8 passes \u{b7} glacial 8 passes");
    }

    /// Protects: GF-13's model-time wording under the relief switch
    /// (`GEOLOGY_FIRST_SCOPE.md` §4.16, §7 GF-13): with `relief_model` on the
    /// first clause names construction scaled by τ, since the light pass's
    /// stream power does not run there; τ is shown clamped (4.5 reads 4.00,
    /// `GEO_AGE_MAX`); with world-structure on the construction skips, so the
    /// stream-power count comes back; and the row is inert with the processes
    /// off even when the relief switch is on, because the engine gates
    /// construction on them. Literal strings, so dropping either condition,
    /// the clamp or the clause turns this red.
    #[test]
    fn readout_under_the_relief_switch() {
        let mut p = crate::params::defaults();
        p.relief_model = true;
        let (active, counts, reason) = geo_clock_readout_parts(&p, 1.0);
        assert!(!active, "relief alone does not open the gate: the processes are off");
        assert_eq!(reason, GEO_CLOCK_INERT_REASON);
        assert_eq!(counts, "construction \u{d7}1.00 (in place of stream power) \u{b7} hillslope 8 passes \u{b7} glacial 8 passes");
        p.geology_processes = true;
        let (active, counts, reason) = geo_clock_readout_parts(&p, 4.5);
        assert!(active);
        assert_eq!(reason, "");
        assert_eq!(counts, "construction \u{d7}4.00 (in place of stream power) \u{b7} hillslope 32 passes \u{b7} glacial 18 passes");
        let (_, counts, _) = geo_clock_readout_parts(&p, 0.25);
        assert_eq!(counts, "construction \u{d7}0.25 (in place of stream power) \u{b7} hillslope 2 passes \u{b7} glacial 2 passes");
        p.world_structure.enabled = true;
        let (_, counts, _) = geo_clock_readout_parts(&p, 1.0);
        assert_eq!(counts, "stream power 9 it \u{b7} hillslope 8 passes \u{b7} glacial 8 passes");
    }
}

/// Tests for the erode op's call path and the force-lake helper; the `#[func]` wrappers need a live Godot runtime and are covered by probes instead.
#[cfg(test)]
mod tests {
    use super::{force_lakes, run_erode_with_recompute};
    use cartalith_engine::erode_op::ErodeOpts;
    use cartalith_engine::staleness::{pipeline_stage_graph, PipelineStage};
    use cartalith_engine::WorldParams;
    use std::sync::Arc;

    /// **The residual filed alongside the `9e9dc4b` determinism fix**
    /// (`OUTSTANDING_WORK.md`, "Droplet erosion after an undo reads the
    /// undone surface's rainfall"), driven through the **real** call path —
    /// [`run_erode_with_recompute`] itself, the function `WorldGen::erode_op`
    /// calls, not a re-implementation of its shape. With droplets on,
    /// `erode_op` (`cartalith_engine::erode_op::erode_op`) reads
    /// `ws.rainfall` directly to decide where the droplets spawn.
    ///
    /// The undo step is `WorldGen::undo_last`'s own shape, reproduced by
    /// hand rather than called (that method needs a `Gd<WorldGen>`): restore
    /// `ws.field` and mark `Height` stale via `mark_changed_tiles`, nothing
    /// else. If `run_erode_with_recompute`'s leading `recompute_stale` is
    /// ever removed, this must fail: the second `erode_op` would then read
    /// the *first* run's own post-erode rainfall instead of a fresh one for
    /// the restored surface.
    /// Protects: eroding, undoing and eroding again with droplets on gives bit-identical elevation, temperature, rainfall and discharge, i.e. the leading `recompute_stale` in `run_erode_with_recompute` really removes the dependence of the droplet pass on stale rainfall left by history.
    #[test]
    fn erode_undo_erode_with_droplets_on_through_the_real_call_path() {
        let mut p = WorldParams::defaults(64, 40, 1234);
        p.integrate_drainage = true;
        // As in `cartalith-engine`'s own equivalent fixture
        // (`erode_undo_erode_with_droplets_on_recomputes_bit_identical_elevation_and_climate`,
        // `staleness.rs`): with every erosion pass off, `generate_terrain`'s
        // own tail is the carve block's inline climate, which keeps the
        // reference's pre-fix order on purpose (golden-pinned) and so does
        // not agree with what a `recompute_stale` flush would compute — a
        // separate, already-documented residual. Turning `glacial` on makes
        // generation's own last stage `refresh_climate` itself, so the
        // starting rainfall already agrees with a flush, isolating the
        // droplet defect this test is actually about.
        p.passes.glacial = true;
        assert!(p.stream.climate_k > 0.0, "this test needs the droplets to actually read rainfall");
        let mut ws = cartalith_engine::generate_terrain(&p);
        let f0 = ws.field.as_ref().clone();
        // Enough droplets that the rain-weighted spawn distribution actually
        // moves the outcome, not so many the fixture is slow.
        let opts = ErodeOpts { droplets: 6000, ..Default::default() };
        let mut stages = pipeline_stage_graph(1);

        run_erode_with_recompute(&mut stages, &p, &mut ws, &opts);
        let f1 = ws.field.as_ref().clone();
        let d1 = (ws.temperature.as_ref().clone(), ws.rainfall.as_ref().clone(), ws.flow_discharge.as_ref().clone());
        assert_ne!(f1, f0, "the droplets must actually move the surface");

        // `WorldGen::undo_last`'s own shape: the height field comes back,
        // every derived field stays, and `Height` is marked stale with
        // nothing recomputed here.
        ws.field = Arc::new(f0);
        stages.mark_changed_tiles(PipelineStage::Height.id(), 0..stages.tile_count(), "undo");

        run_erode_with_recompute(&mut stages, &p, &mut ws, &opts);
        let f2 = ws.field.as_ref().clone();
        let d2 = (ws.temperature.as_ref().clone(), ws.rainfall.as_ref().clone(), ws.flow_discharge.as_ref().clone());

        assert_eq!(f1, f2, "the same op on the same surface must erode identically regardless of history");
        assert_eq!(d1, d2, "drainage/rainfall/temperature must not depend on history either");
    }

    /// The reference's own `if(force[i]) out[i]=2` — ocean and land alike
    /// become lake, and the count reports only the cells that moved.
    /// Protects: `force_lakes` turns every masked cell into a lake whatever it was, counts only cells that actually changed, and reports the total lake cells afterwards.
    #[test]
    fn forcing_reclassifies_land_and_ocean_and_counts_only_changes() {
        //            land ocean lake land
        let mut cls = [0u8, 1, 2, 0];
        let mask = [1u8, 1, 1, 0];
        let (forced, lakes) = force_lakes(&mut cls, &mask);
        assert_eq!(cls, [2, 2, 2, 0], "every masked cell is a lake, whatever it was");
        assert_eq!(forced, 2, "cell 2 was already a lake; cell 3 is unmasked");
        assert_eq!(lakes, 3);
    }

    /// Idempotent: pressing the button twice is not two changes.
    /// Protects: forcing is idempotent: a second call with the same mask changes nothing and reports zero newly forced cells, so a repeated press cannot inflate the status-line count.
    #[test]
    fn a_second_call_forces_nothing_new() {
        let mut cls = [0u8, 0, 1, 1];
        let mask = [1u8, 0, 1, 0];
        let (first, _) = force_lakes(&mut cls, &mask);
        let snapshot = cls;
        let (second, lakes) = force_lakes(&mut cls, &mask);
        assert_eq!(first, 2);
        assert_eq!(second, 0, "nothing left to force");
        assert_eq!(cls, snapshot, "and nothing left to change");
        assert_eq!(lakes, 2);
    }

    /// `apply_force_lake`'s own documented tolerance: a mask shorter than the
    /// classification simply does not force the tail, exactly as the
    /// reference's `if(force[i])` on a short `Uint8Array` does not.
    /// Protects: a mask shorter than the classification forces only the cells it covers and leaves the tail untouched (the underlying `apply_force_lake` zip truncates; the Godot op refuses a length mismatch before calling it).
    #[test]
    fn a_short_mask_leaves_the_tail_alone() {
        let mut cls = [0u8, 0, 0, 0];
        let mask = [1u8, 1];
        let (forced, lakes) = force_lakes(&mut cls, &mask);
        assert_eq!(cls, [2, 2, 0, 0]);
        assert_eq!((forced, lakes), (2, 2));
    }

    /// An empty mask is the state before the first Lake stamp is committed,
    /// and it must be a clean no-op rather than a panic.
    /// Protects: an empty mask changes nothing and forces zero cells, while the lake count still reports the existing lake.
    #[test]
    fn an_empty_mask_is_a_no_op() {
        let mut cls = [0u8, 1, 2];
        let (forced, lakes) = force_lakes(&mut cls, &[]);
        assert_eq!(cls, [0, 1, 2]);
        assert_eq!((forced, lakes), (0, 1));
    }

    /// **The regression this pass exists to stop.** `apply_force_lake` edits
    /// `CivData::water_bodies`; the Biome brush gates against a *copy* of that
    /// array cached at `generate()` time. Before
    /// [`crate::paint_bridge::PaintEditor::set_water_mask`] the copy was never
    /// refreshed, so a forced lake stayed paintable land — `ok: true`, nothing
    /// in the console, and the only symptom was a brush that painted through
    /// water it should have refused.
    ///
    /// Drives the same two calls [`WorldGen::apply_force_lake`] makes, in the
    /// same order, with no Godot runtime involved (`force_lakes` and
    /// `PaintEditor` are both `godot`-free by design, which is why either can
    /// be tested at all).
    ///
    /// **What it covers and what it cannot.** Emptying
    /// [`crate::paint_bridge::PaintEditor::set_water_mask`]'s body fails this
    /// on its second assertion — verified, not assumed. The one line it
    /// cannot reach is the *call* in `apply_force_lake` above, which needs a
    /// `Gd<WorldGen>` and therefore a Godot runtime; that line is guarded by
    /// nothing but this comment and the audit harness.
    /// Protects: after a forced lake, refreshing the Paint editor's water mask makes the land-only brush refuse those cells, while `land_only: false` still paints through, so the refresh in `apply_force_lake` neither goes missing nor hardens the toggle into a gate.
    #[test]
    fn a_forced_lake_reaches_the_paint_gate() {
        use crate::paint_bridge::PaintEditor;
        use std::sync::Arc;

        // 16 x 12 of land. Radius 0.0 clamps up to `PAINT_RADIUS_RANGE`'s own
        // 1.0, which paints a five-cell plus rather than one cell
        // (`radius_one_paints_a_plus_not_a_square`, `cartalith-spatial`), so
        // the Lake stamp covers all five and the counts below are 5 or 0
        // rather than 5 or 4.
        let (gw, gh) = (16usize, 12usize);
        let n = gw * gh;
        let mut classification = vec![0u8; n];
        let mut lake_stamp = vec![0u8; n];
        for (cx, cy) in [(8, 8), (7, 8), (9, 8), (8, 7), (8, 9)] {
            lake_stamp[cy * gw + cx] = 1;
        }

        // The editor as `WorldGen::absorb` builds it: a copy of the
        // classification *as it stood at generation time*, all land.
        let mut paint = PaintEditor::new(gw, gh, Arc::from(classification.as_slice()));
        // `set_brush(value, radius, hardness, softness, erase, land_only)`.
        paint.set_brush(5, 0.0, 1.0, 0.0, false, true);

        paint.stroke_at(8.0, 8.0);
        assert_eq!(paint.painted_counts(n).0, 5, "before forcing it is land, and paints");
        assert_eq!(paint.discard_all(), 1);

        // The op itself, both halves, in `apply_force_lake`'s own order.
        let (forced, _) = force_lakes(&mut classification, &lake_stamp);
        assert_eq!(forced, 5, "the fixture must actually force something");
        paint.set_water_mask(Arc::from(classification.as_slice()));

        paint.stroke_at(8.0, 8.0);
        assert_eq!(
            paint.painted_counts(n).0,
            0,
            "the forced lake must now gate the land-only brush"
        );

        // And the port's own `land_only: false` affordance still bypasses it,
        // so the refresh did not quietly turn the toggle into a hard gate.
        paint.discard_all();
        paint.set_brush(5, 0.0, 1.0, 0.0, false, false);
        paint.stroke_at(8.0, 8.0);
        assert_eq!(paint.painted_counts(n).0, 5, "land_only off still paints through");
    }
}
