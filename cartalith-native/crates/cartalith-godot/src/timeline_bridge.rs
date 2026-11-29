//! `TIMELINE_SCOPE.md` §5 milestone 5 -- the Godot boundary for the mechanistic
//! collapse/recovery simulator: `_civRunCollapseSimulation`'s impure wiring (reference
//! lines 24896-24950), translated to this port's own established boundary-isolation
//! pattern (`journey_bridge.rs`/`civ_tools_bridge.rs`/`infra_tools_bridge.rs`/
//! `sculpt_bridge.rs`).
//!
//! Deliberately free of any `godot` dependency -- `lib.rs` owns the thin
//! `Variant`<->Rust conversion, the `#[func]` surface and the `VarDictionary`
//! flattening; this module owns everything that can be expressed without one: the
//! sim-panel request-form parser (mirroring `journey_bridge::plan_from_pairs`'s own
//! shape) and the actual impure wiring ([`run_collapse_simulation`]) milestone 4's
//! `civ_simulate_timeline` needed a caller for. `civ_add_year`/`civ_goto_year`/
//! `civ_remove_year`/`civ_year_diff` need NO new logic here -- they are already real
//! methods on `CivData` (milestone 4, `lib.rs`); `lib.rs` gives each a thin `#[func]`
//! wrapper directly, matching this milestone's own framing ("thin `#[func]` wrappers
//! over `CivData`'s already-built milestone-4 methods"). The one read the diff
//! could not answer -- where a *removed* settlement stood -- is
//! [`civ_year_diff_removed_settlements`] and [`civ_year_diff_removed_ways`] at the
//! foot of this module, added for the Timeline's *Ghost removed* toggle (CV-03).
//!
//! Its own `#[cfg(test)]` suite below runs under `cargo test -p cartalith-godot` with
//! no Godot runtime involved, the same isolation every sibling bridge module already
//! establishes.
//!
//! ## `fortified`/`ruins`: stored beside the snapshot, not on `NamedSettlement`
//!
//! `TIMELINE_SCOPE.md` milestone 3's own `CollapsePlace`
//! (`cartalith-civ/src/timeline.rs`) carries `fortified`/`ruins` -- new surface a
//! settlement demoted from an exchange tier gains mid-simulation. `TimelineSnapshot`
//! stores `settlements: Vec<NamedSettlement>`, and `NamedSettlement` has no
//! `fortified`/`ruins` field. Until 2026-09-23 that meant the status was dropped when
//! each step was written out (this block used to disclose exactly that gap). SP-3
//! closed it with a side table, `TimelineSnapshot::collapse_flags` keyed by `tid`, which
//! [`run_collapse_simulation`] fills for every step it writes -- see
//! `cartalith_civ::timeline::CollapseFlags` for the measured blast radius that decided
//! against widening `NamedSettlement`.
//!
//! What is still NOT carried: a run's STARTING status. [`collapse_place_from_named_settlement`]
//! still seeds every settlement `false`/`false` from live `NamedSettlement`s, so a second
//! run does not see the first run's fortifications -- unchanged behaviour, stated rather
//! than fixed here (seeding would move the stepper's output). And the side table is in
//! memory only: a project save/reload drops it (see the field's own doc comment).

use cartalith_civ::timeline::{
    CollapseCharacter, CollapseFlags, CollapsePlace, SimulateMode, SimulateTimelineOpts, SimulateWorldParams,
    TimelineSnapshot, TimelineStepStats, civ_simulate_timeline, civ_snapshot_save,
    civ_territory_at, civ_year_diff,
};
use cartalith_civ::{NamedSettlement, SettlementPlacement, Way};

// ===================== the Variant-shaped scalar =====================

/// The four `Variant` kinds the sim-panel request actually uses, narrowed to
/// something this `godot`-free module can name -- the same split
/// `journey_bridge::JpValue` already establishes for the Journey Planner's own form.
#[derive(Debug, Clone, PartialEq)]
pub enum SimValue {
    Int(i64),
    Num(f64),
    Str(String),
    Bool(bool),
}

/// Kind-narrowing accessors over [`SimValue`]. Each returns `None` for a kind it does not accept;
/// [`collapse_sim_request_from_pairs`] turns that `None` into a rejected key, so these must
/// never coerce a wrong kind into a value (a string is never a number, a number never a flag).
impl SimValue {
    /// The value as `f64`: `Num` as is, `Int` widened (a Godot `int` slider tick is a legal
    /// number for `severity`/`rate`); `Str`/`Bool` give `None`.
    fn num(&self) -> Option<f64> {
        match self {
            SimValue::Num(n) => Some(*n),
            SimValue::Int(n) => Some(*n as f64),
            _ => None,
        }
    }

    /// The value as `i64`: `Int` as is; `Num` only when it is a **whole, finite number inside
    /// `i64`'s range** (a Godot `float` spin box handing back `1200.0` is a legal year);
    /// `Str`/`Bool` give `None`.
    ///
    /// A fractional, NaN, infinite or out-of-range `Num` gives `None`, which
    /// [`collapse_sim_request_from_pairs`] reports as a rejected key. Found-bug sweep
    /// 2026-10-11, R3: this used to truncate with `as i64` (`1200.7` -> `1200`, NaN -> `0`,
    /// `1e30` -> `i64::MAX`), so a malformed year silently became a plausible one -- year 0
    /// for a NaN. Must never coerce a non-integer into a year.
    fn int(&self) -> Option<i64> {
        match self {
            SimValue::Int(n) => Some(*n),
            SimValue::Num(n) => whole_i64(*n),
            _ => None,
        }
    }

    /// The value as `&str` for the `mode`/`character` names; any non-`Str` kind gives `None`.
    fn text(&self) -> Option<&str> {
        match self {
            SimValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// The value as `bool` for `confirm_overwrite`; deliberately strict, so `Int(1)` is
    /// rejected rather than read as `true`.
    fn flag(&self) -> Option<bool> {
        match self {
            SimValue::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

/// `n` as an `i64` when it is finite, has no fractional part and lies inside `i64`'s range;
/// `None` otherwise. The upper bound is exclusive at `2^63` (`9.223372036854775808e18`,
/// exactly representable), because `i64::MAX` itself is not an `f64` and the nearest `f64`
/// above it would saturate; the lower bound `-2^63` is `i64::MIN` exactly. Arithmetic, not a
/// judgement.
fn whole_i64(n: f64) -> Option<i64> {
    /// `2^63` as an `f64` (exact): one past `i64::MAX`.
    const TWO_POW_63: f64 = 9_223_372_036_854_775_808.0;
    (n.is_finite() && n.fract() == 0.0 && (-TWO_POW_63..TWO_POW_63).contains(&n)).then(|| n as i64)
}

// ===================== the request =====================

/// `_civRunCollapseSimulation`'s own sim-panel UI fields (reference lines
/// 24900-24906), already unit-converted -- `severity`/`rate` are the reference's OWN
/// already-divided values (`(+slider.value)/100`, `(+slider.value)/1000`), not the
/// raw 0-100/1-30 slider ticks, since this port has no slider to divide; a future
/// milestone-6 UI does that division on its own side, same as
/// `journey_bridge::JpValue`'s numeric fields are already real units, not raw form
/// ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollapseSimRequest {
    pub mode: SimulateMode,
    pub character: CollapseCharacter,
    pub severity: f64,
    pub rate: f64,
    pub start_year: i64,
    pub duration: i64,
    pub step_years: i64,
    /// F11 (owner finding 2026-11-21: start 4200 / end 4700 overflowed to 8064). **Not a reference
    /// field**: the reference has only `duration`, so a user who meant "end" typed it into
    /// `duration` and got `start + end`. When `Some`, the run ends exactly on this year: `duration`
    /// is read as `end_year - start_year`, the step count rounds UP, and the last step is clipped
    /// to the end (see [`step_year`]), so the timeline's last recorded year IS the end year and
    /// the strip's range stops there. `None` is the reference's own `duration` rule, unchanged.
    pub end_year: Option<i64>,
    /// Not a reference field -- the reference's own warn-before-overwrite is a
    /// blocking `confirm()` dialog (line 24911); this boundary can't block on one, so
    /// a first call with clobbering years pending returns
    /// [`CollapseSimOutcome::NeedsConfirmation`] instead of running, and the caller
    /// re-sends the SAME request with this set `true` to proceed -- the "response
    /// field the caller checks before confirming" pattern `TIMELINE_SCOPE.md` itself
    /// predicted, matching `jp_compute`'s own `rejected`-not-panic boundary style.
    pub confirm_overwrite: bool,
}

impl Default for CollapseSimRequest {
    /// The reference's own `||`-fallback defaults (line 24900-24906), unit-converted
    /// per this struct's own doc comment: `severity` 50% -> `0.5`, `rate` slider `10`
    /// (tenths of a percent) -> `0.01`.
    fn default() -> Self {
        CollapseSimRequest {
            mode: SimulateMode::Collapse,
            character: CollapseCharacter::Mixed,
            severity: 0.5,
            rate: 0.01,
            start_year: 0,
            duration: 100,
            step_years: 10,
            end_year: None,
            confirm_overwrite: false,
        }
    }
}

/// Maps the form's lowercase `mode` string to [`SimulateMode`]; `None` for anything else
/// (including a wrong-case spelling), which the caller reports as a rejected key. Must
/// never default silently to `Collapse`.
fn mode_from_str(s: &str) -> Option<SimulateMode> {
    match s {
        "collapse" => Some(SimulateMode::Collapse),
        "recovery" => Some(SimulateMode::Recovery),
        _ => None,
    }
}

/// Maps the form's lowercase `character` string to [`CollapseCharacter`]; `None` for an
/// unknown name, reported as a rejected key by the caller. Must never fall back to `Mixed`.
fn character_from_str(s: &str) -> Option<CollapseCharacter> {
    match s {
        "mixed" => Some(CollapseCharacter::Mixed),
        "trade" => Some(CollapseCharacter::Trade),
        "disease" => Some(CollapseCharacter::Disease),
        "conflict" => Some(CollapseCharacter::Conflict),
        _ => None,
    }
}

/// Builds a [`CollapseSimRequest`] from a flat key/value form, starting from
/// [`CollapseSimRequest::default`] -- a partial request is legal, matching
/// `journey_bridge::plan_from_pairs`'s own precedent. Returns the request plus every
/// key that was unrecognised **or** carried the wrong type/value (an unrecognised
/// `mode`/`character` string included) -- this codebase's "a typo'd key is a bug
/// worth seeing" policy, same as `plan_from_pairs`.
pub fn collapse_sim_request_from_pairs(pairs: &[(String, SimValue)]) -> (CollapseSimRequest, Vec<String>) {
    let mut req = CollapseSimRequest::default();
    let mut rejected: Vec<String> = Vec::new();
    for (k, v) in pairs {
        let applied = match k.as_str() {
            "mode" => v.text().and_then(mode_from_str).map(|m| req.mode = m).is_some(),
            "character" => v.text().and_then(character_from_str).map(|c| req.character = c).is_some(),
            "severity" => v.num().map(|n| req.severity = n).is_some(),
            "rate" => v.num().map(|n| req.rate = n).is_some(),
            "start_year" => v.int().map(|n| req.start_year = n).is_some(),
            "duration" => v.int().map(|n| req.duration = n).is_some(),
            "step_years" => v.int().map(|n| req.step_years = n).is_some(),
            "end_year" => v.int().map(|n| req.end_year = Some(n)).is_some(),
            "confirm_overwrite" => v.flag().map(|b| req.confirm_overwrite = b).is_some(),
            _ => false,
        };
        if !applied {
            rejected.push(k.clone());
        }
    }
    (req, rejected)
}

// ===================== `CollapsePlace` <-> `NamedSettlement` =====================

/// A live settlement as the collapse/recovery stepper sees it at the START of a run
/// -- `fortified`/`ruins` both start `false` (a live `NamedSettlement` carries
/// neither; a previous run's recorded `TimelineSnapshot::collapse_flags` are not read
/// back in -- see this module's own top-of-file doc comment). `port` is the
/// placement pass's own ocean-port flag, which is exactly what the reference's
/// `traits.includes('port')` records.
fn collapse_place_from_named_settlement(s: &NamedSettlement) -> CollapsePlace {
    CollapsePlace {
        tid: s.tid,
        x: s.placement.x,
        y: s.placement.y,
        kind: s.placement.kind,
        pop: f64::from(s.pop),
        fortified: false,
        ruins: false,
        port: s.placement.coastal,
    }
}

/// The inverse, for writing one step's result back into a [`TimelineSnapshot`] --
/// `name`/`faction`/`capital`/`suit`/`coastal` are NOT part of [`CollapsePlace`] (the
/// stepper never reads or changes them), so they're recovered from `originals` by
/// `tid` rather than invented. `None` if `p.tid` matches nothing in `originals` --
/// unreachable in practice (the stepper only ever narrows the input set, never adds a
/// new tid), but this is the Godot boundary, so a caller bug degrades to "drop the
/// entry" rather than panicking.
fn named_settlement_from_collapse_place(originals: &[NamedSettlement], p: &CollapsePlace) -> Option<NamedSettlement> {
    let orig = originals.iter().find(|s| s.tid == p.tid)?;
    Some(NamedSettlement {
        tid: p.tid,
        placement: SettlementPlacement {
            x: p.x,
            y: p.y,
            suit: orig.placement.suit,
            faction: orig.placement.faction,
            capital: orig.placement.capital,
            kind: p.kind,
            coastal: orig.placement.coastal,
        },
        name: orig.name.clone(),
        pop: p.pop.max(0.0).round() as u32,
    })
}

// ===================== the impure wiring =====================

/// One completed run's totals -- `died`/`migrated`/`unplaced`/`failed` sum every
/// collapse step's own stats (reference lines 24927-24931); `grew` is the
/// recovery-mode equivalent (both are `0` in the mode that doesn't produce them,
/// matching `TimelineStepStats`'s own per-mode split, milestone 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CollapseSimReport {
    pub steps: u32,
    pub end_year: i64,
    pub died: i64,
    pub migrated: i64,
    pub unplaced: i64,
    pub failed: u32,
    pub grew: u32,
    pub final_settlement_count: usize,
}

/// [`run_collapse_simulation`]'s result.
#[derive(Debug, Clone, PartialEq)]
pub enum CollapseSimOutcome {
    /// Reference line 24898: `alert('No settlements to simulate...')`. This port's
    /// `settlements` list is settlements-only (no mixed-place filter needed, see this
    /// module's own top-of-file doc), so "empty" here is exactly the reference's own
    /// guard.
    NoSettlements,
    /// Reference lines 24910-24911: simulated years would land on `n`
    /// already-recorded entries. The caller re-sends the same request with
    /// `confirm_overwrite: true` to proceed -- see
    /// [`CollapseSimRequest::confirm_overwrite`]'s own doc comment.
    NeedsConfirmation { clobber_years: Vec<i64> },
    Ran(CollapseSimReport),
}

/// The year step `t` (1-based) is written at: `start + t * step`, except that with
/// [`CollapseSimRequest::end_year`] set no year passes the end (F11), so the last, possibly short,
/// step lands exactly on it.
fn step_year(req: &CollapseSimRequest, t: i64, step_years: u32) -> i64 {
    let y = req.start_year + t * i64::from(step_years);
    req.end_year.map_or(y, |end| y.min(end.max(req.start_year + 1)))
}

/// `_civRunCollapseSimulation` (reference lines 24896-24950): the impure wiring.
/// Reads `live_settlements` (reference `state.places.filter(category==='settlement')`
/// -- this port's settlements list already IS that filtered set) + `req`, runs
/// milestone 4's pure [`civ_simulate_timeline`], and writes one [`TimelineSnapshot`]
/// per step into `timeline`.
///
/// `active_year` is the CURRENT timeline cursor (`CivData::year`) BEFORE this call --
/// reference `civYear`, read (not written) here; `lib.rs` is what advances the real
/// cursor afterward via `CivData::civ_goto_year`, reusing milestone 4's own method
/// rather than duplicating its snapshot-load half here (this function only ever
/// writes `timeline`, the same "explicit values in, explicit values out, no borrowed
/// `CivData`" shape every function in this module and `cartalith_civ::timeline`
/// already has).
///
/// Never panics on a malformed `req` -- `duration`/`step_years` are clamped to at
/// least `1` (reference: `Math.max(1,...)`, lines 24905-24906) exactly as the
/// reference clamps them, and `steps` the same way (line 24907).
pub fn run_collapse_simulation(
    timeline: &mut Vec<TimelineSnapshot>,
    active_year: i64,
    live_settlements: &[NamedSettlement],
    live_ways: &[Way],
    live_territory: &[i32],
    world: &SimulateWorldParams,
    req: &CollapseSimRequest,
) -> CollapseSimOutcome {
    run_collapse_simulation_with(timeline, active_year, live_settlements, live_ways, live_territory, world, req, None)
}

/// What a recovery step may found: called once per recovery step with the step's year, the
/// settlements standing then (junction hamlets already founded included) and the ways carried
/// forward, it returns the settlements founded that year.
pub type FoundAtStep<'a> = &'a mut dyn FnMut(i64, &[NamedSettlement], &[Way]) -> Vec<NamedSettlement>;

/// [`run_collapse_simulation`] plus owner finding F27 / Ruling GL's timeline half: in recovery mode
/// `found` (the junction rule, `civ.junction_settlements`) adds the hamlets that arise where the
/// carried-forward roads converge, each step, and they stay in every later step's list. `None` is
/// [`run_collapse_simulation`] by control flow. Collapse mode never founds anything.
#[allow(clippy::too_many_arguments)]
pub fn run_collapse_simulation_with(
    timeline: &mut Vec<TimelineSnapshot>,
    active_year: i64,
    live_settlements: &[NamedSettlement],
    live_ways: &[Way],
    live_territory: &[i32],
    world: &SimulateWorldParams,
    req: &CollapseSimRequest,
    mut found: Option<FoundAtStep>,
) -> CollapseSimOutcome {
    let mut founded: Vec<NamedSettlement> = Vec::new();
    if live_settlements.is_empty() {
        return CollapseSimOutcome::NoSettlements;
    }
    let step_years = req.step_years.max(1) as u32;
    let duration = req.duration.max(1) as f64;
    let steps = match req.end_year {
        Some(end) => {
            let span = (end - req.start_year).max(1);
            ((span + i64::from(step_years) - 1) / i64::from(step_years)).max(1) as u32
        }
        None => ((duration / f64::from(step_years)).round() as i64).max(1) as u32,
    };

    // Warn-before-overwrite (reference lines 24910-24911): which of the years THIS
    // run would write already carry a recorded entry.
    let clobber_years: Vec<i64> = (1..=i64::from(steps))
        .map(|t| step_year(req, t, step_years))
        .filter(|y| timeline.iter().any(|s| s.year == *y))
        .collect();
    if !clobber_years.is_empty() && !req.confirm_overwrite {
        return CollapseSimOutcome::NeedsConfirmation { clobber_years };
    }

    // Anchor (reference lines 24915-24919): the currently-active year's live state
    // is never lost (civAddYear's own rule, reused here verbatim), and a "before"
    // frame exists at the simulation's own start year even if nothing was ever
    // recorded there.
    if !timeline.is_empty() {
        civ_snapshot_save(timeline, active_year, live_territory.to_vec(), live_settlements.to_vec(), live_ways.to_vec());
    }
    if !timeline.iter().any(|s| s.year == req.start_year) {
        civ_snapshot_save(timeline, req.start_year, live_territory.to_vec(), live_settlements.to_vec(), live_ways.to_vec());
    }

    // Territory/ways carried forward unchanged from the nearest prior entry at/before
    // `start_year` (reference lines 24921-24925: "collapse doesn't redraw political
    // borders"), ported call-for-call including the reference's own `None` fallback
    // even though it is unreachable here in practice: the block just above guarantees
    // an entry now sits at exactly `start_year` (freshly written from live state if
    // none existed) BEFORE this search runs, so `anchor` always resolves to at least
    // that one -- either a pre-existing recorded start-year entry (the one case this
    // is actually distinguishable from "just use the live grid", see this function's
    // own test `territory_and_ways_carry_forward_unchanged_from_the_nearest_prior_entry`),
    // or the live snapshot this call itself just captured there.
    //
    // `civ_territory_at`, not `a.territory.clone()`, since owner ruling 27: the anchor's
    // `territory` is a `TerritoryFrame` now, and what this needs is the raster it reconstructs
    // to. The `None` arm is still the reference's own unreachable fallback, unchanged.
    let anchor = timeline
        .iter()
        .filter(|s| s.year <= req.start_year)
        .max_by_key(|s| s.year)
        .map(|a| (a.year, a.ways.clone()));
    let (terr0, ways0): (Vec<i32>, Vec<Way>) = match anchor {
        Some((y, ways)) => (civ_territory_at(timeline, y).unwrap_or_default(), ways),
        None => (Vec::new(), live_ways.to_vec()),
    };

    let start_places: Vec<CollapsePlace> = live_settlements.iter().map(collapse_place_from_named_settlement).collect();
    let opts = SimulateTimelineOpts {
        mode: req.mode,
        steps,
        step_years,
        character: req.character,
        severity: req.severity,
        // Reference's own internal `opts.kNearest||4`/`opts.maxLinkKm||(cellKm*GW*0.5)`
        // defaulting lives INSIDE `civ_collapse_step` (milestone 3's own doc comment)
        // -- `0`/`0.0` here reproduce that default, not a value this wiring layer
        // invents.
        k_nearest: 0,
        max_link_km: 0.0,
        rate: req.rate,
        world: *world,
    };
    let snapshots = civ_simulate_timeline(&start_places, &opts);

    let mut report = CollapseSimReport { steps, ..Default::default() };
    for (t, snap) in snapshots.iter().enumerate() {
        let year = step_year(req, t as i64 + 1, step_years);
        let mut named: Vec<NamedSettlement> = snap
            .places
            .iter()
            .filter_map(|p| named_settlement_from_collapse_place(live_settlements, p))
            .collect();
        if req.mode == SimulateMode::Recovery {
            if let Some(f) = found.as_mut() {
                let mut standing = named.clone();
                standing.extend(founded.iter().cloned());
                let new = f(year, &standing, &ways0);
                founded.extend(new);
            }
            named.extend(founded.iter().cloned());
        }
        report.final_settlement_count = named.len();
        match snap.stats {
            TimelineStepStats::Collapse(s) => {
                report.died += s.died;
                report.migrated += s.migrated;
                report.unplaced += s.unplaced;
                report.failed += s.failed;
            }
            TimelineStepStats::Recovery(s) => {
                report.grew += s.grew;
            }
        }
        // Through `civ_snapshot_save` since owner ruling 27, replacing an overwrite-or-push pair
        // that did the same thing by hand. It is the only encoder of a `TerritoryFrame`, and this
        // is the loop the ruling is most about: territory is carried forward *unchanged* here
        // ("collapse doesn't redraw political borders"), so every step used to store another
        // whole copy of `terr0` -- 10.24 MiB apiece at the shipped default world, measured. Each
        // now stores an empty delta against the step before it.
        civ_snapshot_save(timeline, year, terr0.clone(), named, ways0.clone());
        // SP-3: the step's `fortified`/`ruins`, keyed by tid, beside the list just stored
        // (`TimelineSnapshot::collapse_flags`; `CollapseFlags` records why a side table). After
        // the save, because the save empties the map on overwrite. Only tids that survived
        // into `named` -- the same `originals` lookup -- so no flag names an absent settlement.
        if let Some(entry) = timeline.iter_mut().find(|s| s.year == year) {
            entry.collapse_flags = snap
                .places
                .iter()
                .filter(|p| live_settlements.iter().any(|s| s.tid == p.tid))
                .map(|p| (p.tid, CollapseFlags { fortified: p.fortified, ruins: p.ruins }))
                .collect();
        }
    }
    timeline.sort_by_key(|s| s.year);
    report.end_year = step_year(req, i64::from(steps), step_years);
    CollapseSimOutcome::Ran(report)
}

// ===================== the ghost pass's data =====================

/// The settlements [`civ_year_diff`]`(timeline, year).removed` names, as the
/// **previous** recorded year's snapshot holds them -- the Timeline's *Ghost
/// removed* toggle draws each one faded at the place it last stood
/// (`GUI_GAP_REGISTER.md` CV-03, `TIMELINE_SCOPE.md` success criterion 5).
///
/// **Why this exists.** The reference draws its ghosts from
/// `_tlDiff.prevEntry.places` (v2.11 lines 16274-16284) -- a removed place may
/// not exist in the live array at all, so the snapshot is the only record of
/// where it was. [`civ_year_diff`] returns tid sets only, deliberately (its
/// [`cartalith_civ::timeline::YearDiff`] doc comment explains dropping
/// `prevEntry`), so this is the read that recovers the positions.
///
/// **Read-only and stateless.** It borrows the timeline and returns borrows into
/// it; it must never write, cache, or sort the caller's vec. "Previous" is
/// chosen exactly as [`civ_year_diff`] chooses it -- the chronologically
/// preceding recorded year, found on a sorted copy of references -- and the
/// tid filter IS `civ_year_diff`'s own `removed` set, so the two can never
/// disagree about which settlements were removed.
///
/// Returns them in the previous snapshot's own order. Empty (not an error) for
/// an unrecorded `year`, for the first recorded year (nothing precedes it), and
/// when nothing was removed. Way tids in `removed` match no settlement and so
/// contribute nothing: a way is not a pin.
pub fn civ_year_diff_removed_settlements(timeline: &[TimelineSnapshot], year: i64) -> Vec<&NamedSettlement> {
    let Some((prev, removed)) = removed_against_previous(timeline, year) else { return Vec::new() };
    prev.settlements.iter().filter(|s| removed.contains(&s.tid)).collect()
}

/// The ways [`civ_year_diff`]`(timeline, year).removed` names, as the previous
/// recorded year's snapshot holds them -- *Ghost removed*'s way half, the
/// reference's `_tlDiff.prevEntry.ways` loop (v2.11 lines 16022-16033). Same
/// contract as [`civ_year_diff_removed_settlements`] in every respect: read-only,
/// stateless, "previous" chosen as `civ_year_diff` chooses it, empty when there
/// is nothing to ghost, and in the previous snapshot's own order.
///
/// **One deliberate divergence: a `hidden` way is never returned.** The
/// reference's ghost loop tests only `tid` and `pts`, so it would ghost a way
/// that consolidation had folded into a busier neighbour. Nothing ever drew
/// such a way -- `get_roads()` omits it, as the reference's own live loop skips
/// `rt.hidden` (v2.11 line 15979) -- so a ghost of it would show history the
/// map never showed. Must never be relaxed without that argument being
/// revisited.
pub fn civ_year_diff_removed_ways(timeline: &[TimelineSnapshot], year: i64) -> Vec<&Way> {
    let Some((prev, removed)) = removed_against_previous(timeline, year) else { return Vec::new() };
    prev.ways.iter().filter(|w| !w.hidden && removed.contains(&w.tid)).collect()
}

/// The shared half of both ghost reads: the snapshot chronologically before
/// `year`, and `civ_year_diff`'s `removed` set -- or `None` when that set is
/// empty, which is also every case with no predecessor (an unrecorded year, the
/// first year). One lookup so the settlement and way ghosts can never disagree
/// about which year is "previous". Never sorts or writes the caller's vec.
fn removed_against_previous(
    timeline: &[TimelineSnapshot],
    year: i64,
) -> Option<(&TimelineSnapshot, std::collections::BTreeSet<u64>)> {
    let removed = civ_year_diff(timeline, year).removed;
    if removed.is_empty() {
        return None;
    }
    let mut sorted: Vec<&TimelineSnapshot> = timeline.iter().collect();
    sorted.sort_by_key(|s| s.year);
    // `removed` is non-empty only when `year` is recorded AND has a predecessor
    // (`civ_year_diff`'s own contract), so this lookup succeeds whenever it is
    // reached; returning `None` rather than indexing keeps a future change to
    // that contract from panicking across the gdext boundary.
    let prev = sorted.iter().position(|s| s.year == year).and_then(|i| i.checked_sub(1)).map(|i| sorted[i])?;
    Some((prev, removed))
}

/// Unit tests for this module. They run under plain `cargo test -p cartalith-godot` with no
/// Godot runtime, covering the form parser, the run wiring (years, clamps, confirmation,
/// carry-forward, flags) and the two ghost reads.
#[cfg(test)]
mod tests {
    use cartalith_civ::timeline::TerritoryFrame;
    use super::*;
    use cartalith_civ::SettlementKind;

    // Fixture grid: 10 x 10 cells, 100 km wide. A small judgement-sized world, large enough
    // for settlements at (2,2)/(8,8) to sit apart and small enough to read; no measurement
    // or reference value is implied.
    const GW: usize = 10;
    // Fixture grid height: 10 cells, same judgement as `GW`.
    const GH: usize = 10;
    // Fixture map width in km: a judgement round number, not a reference value.
    const MAP_WIDTH_KM: f64 = 100.0;
    // Fixture sea level: a judgement value below the fixtures' 0.6 field, so those cells read
    // as land; the 0.42 is arbitrary, not a reference default.
    const SEA: f64 = 0.42;

    /// Test fixture: a [`NamedSettlement`] at `(x, y)` with fixed suitability 0.5, faction 1,
    /// non-capital, non-coastal; only the arguments vary.
    fn settlement(tid: u64, x: usize, y: usize, kind: SettlementKind, pop: u32, name: &str) -> NamedSettlement {
        NamedSettlement {
            tid,
            placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital: false, kind, coastal: false },
            name: name.to_string(),
            pop,
        }
    }

    /// Test fixture: [`SimulateWorldParams`] over the module's 10 x 10 grid with the given
    /// density and field slices, unwrapped, at the fixture sea level and width.
    fn world_params<'a>(dens: &'a [f32], field: &'a [f32]) -> SimulateWorldParams<'a> {
        SimulateWorldParams { dens, field, gw: GW, gh: GH, sea: SEA, world_wrap: false, map_width_km: MAP_WIDTH_KM }
    }

    // ---------- request parsing ----------

    /// Protects: an empty form yields exactly the reference's `||`-fallback defaults
    /// (collapse, mixed, severity 0.5, rate 0.01, 100 years in 10-year steps, no overwrite
    /// confirmation) and rejects nothing -- a changed default moves every un-set sim panel.
    #[test]
    fn an_empty_form_is_the_reference_default_request() {
        let (req, rejected) = collapse_sim_request_from_pairs(&[]);
        assert!(rejected.is_empty());
        assert_eq!(req, CollapseSimRequest::default());
        assert_eq!(req.mode, SimulateMode::Collapse);
        assert_eq!(req.character, CollapseCharacter::Mixed);
        assert_eq!(req.severity, 0.5);
        assert_eq!(req.rate, 0.01);
        assert_eq!(req.duration, 100);
        assert_eq!(req.step_years, 10);
        assert!(!req.confirm_overwrite);
    }

    /// Protects: each of the eight form keys is wired to its own request field with its own
    /// type (including a negative start year); a swapped or dropped arm in the parser goes red.
    #[test]
    fn every_form_field_reaches_its_request_field() {
        let form = vec![
            ("mode".to_string(), SimValue::Str("recovery".into())),
            ("character".to_string(), SimValue::Str("conflict".into())),
            ("severity".to_string(), SimValue::Num(0.8)),
            ("rate".to_string(), SimValue::Num(0.02)),
            ("start_year".to_string(), SimValue::Int(-500)),
            ("duration".to_string(), SimValue::Int(300)),
            ("step_years".to_string(), SimValue::Int(50)),
            ("confirm_overwrite".to_string(), SimValue::Bool(true)),
        ];
        let (req, rejected) = collapse_sim_request_from_pairs(&form);
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!(req.mode, SimulateMode::Recovery);
        assert_eq!(req.character, CollapseCharacter::Conflict);
        assert_eq!(req.severity, 0.8);
        assert_eq!(req.rate, 0.02);
        assert_eq!(req.start_year, -500);
        assert_eq!(req.duration, 300);
        assert_eq!(req.step_years, 50);
        assert!(req.confirm_overwrite);
    }

    /// Protects: unknown keys, an unknown `mode` string and wrong-typed values are all reported
    /// in `rejected` in input order, and a rejected key leaves the default request untouched
    /// (the "a typo'd key is a bug worth seeing" policy).
    #[test]
    fn an_unknown_key_or_bad_mode_string_is_rejected_and_changes_nothing() {
        let form = vec![
            ("mode".to_string(), SimValue::Str("apocalypse".into())), // not a real mode
            ("character".to_string(), SimValue::Num(3.0)),            // wrong type
            ("severity".to_string(), SimValue::Str("high".into())),   // wrong type
            ("letter_spacing".to_string(), SimValue::Num(1.0)),       // not a request field at all
        ];
        let (req, rejected) = collapse_sim_request_from_pairs(&form);
        assert_eq!(rejected, vec!["mode", "character", "severity", "letter_spacing"]);
        assert_eq!(req, CollapseSimRequest::default(), "a rejected key must leave the default untouched");
    }

    /// Protects: found-bug sweep R3. A year sent as a float is accepted only when it is a
    /// whole, finite number in `i64` range: `1200.0` and `-500.0` land as 1200 and -500,
    /// while `1200.7`, NaN, +/-infinity and `1e30` are each rejected by key and leave the
    /// default (0 / 100 / 10) untouched. Before the fix `as i64` truncated them to 1200, 0,
    /// `i64::MAX`/`MIN` and `i64::MAX`.
    #[test]
    fn a_fractional_nan_or_out_of_range_year_is_rejected_not_truncated() {
        let whole = vec![
            ("start_year".to_string(), SimValue::Num(1200.0)),
            ("duration".to_string(), SimValue::Num(-500.0)),
        ];
        let (req, rejected) = collapse_sim_request_from_pairs(&whole);
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!((req.start_year, req.duration), (1200, -500));

        for bad in [1200.7, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e30, -1e30, 9_223_372_036_854_775_808.0] {
            let form = vec![
                ("start_year".to_string(), SimValue::Num(bad)),
                ("duration".to_string(), SimValue::Num(bad)),
                ("step_years".to_string(), SimValue::Num(bad)),
            ];
            let (req, rejected) = collapse_sim_request_from_pairs(&form);
            assert_eq!(rejected, vec!["start_year", "duration", "step_years"], "{bad} must be rejected");
            assert_eq!((req.start_year, req.duration, req.step_years), (0, 100, 10), "{bad} must not be truncated into a year");
        }
        // -2^63 is `i64::MIN` exactly, so the lower bound is inclusive.
        let edge = vec![("start_year".to_string(), SimValue::Num(-9_223_372_036_854_775_808.0))];
        assert_eq!(collapse_sim_request_from_pairs(&edge).0.start_year, i64::MIN);
    }

    // ---------- run_collapse_simulation ----------

    /// Protects: an empty live settlement list returns `NoSettlements` (the reference's alert
    /// guard) without panicking and without writing anything to the timeline.
    #[test]
    fn no_settlements_is_reported_rather_than_panicking() {
        let mut timeline = Vec::new();
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let req = CollapseSimRequest::default();
        let outcome = run_collapse_simulation(&mut timeline, 0, &[], &[], &[], &world, &req);
        assert_eq!(outcome, CollapseSimOutcome::NoSettlements);
        assert!(timeline.is_empty(), "a rejected run must not write anything");
    }

    /// Protects: F11 (2026-11-21: start 4200 / end 4700 overflowed to 8064): with `end_year` set the
    /// run ends exactly on it. 4200 -> 4700 in 10-year steps writes 50 steps and its last year is
    /// 4700 (literal); 4200 -> 4700 in 30-year steps writes 17 steps, the last one short, and its last
    /// year is still 4700, not 4710; without `end_year` the reference rule is unchanged (duration 500
    /// from 4200 is also 4700, and duration 4700 is 8900, the overflow the owner saw).
    #[test]
    fn end_year_is_where_the_run_ends() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let run = |req: CollapseSimRequest| {
            let mut timeline = Vec::new();
            let CollapseSimOutcome::Ran(r) = run_collapse_simulation(&mut timeline, 4200, &settlements, &[], &[0; GW * GH], &world, &req) else { panic!("expected Ran") };
            (r, timeline.iter().map(|s| s.year).max().unwrap())
        };
        let base = CollapseSimRequest { severity: 0.0, start_year: 4200, ..CollapseSimRequest::default() };
        let (r, last) = run(CollapseSimRequest { end_year: Some(4700), step_years: 10, ..base });
        assert_eq!((r.steps, r.end_year, last), (50, 4700, 4700));
        let (r, last) = run(CollapseSimRequest { end_year: Some(4700), step_years: 30, ..base });
        assert_eq!((r.steps, r.end_year, last), (17, 4700, 4700));
        let (r, last) = run(CollapseSimRequest { duration: 500, step_years: 10, ..base });
        assert_eq!((r.steps, r.end_year, last), (50, 4700, 4700));
        let (r, last) = run(CollapseSimRequest { duration: 4700, step_years: 10, ..base });
        assert_eq!((r.steps, r.end_year, last), (470, 8900, 8900));
    }

    /// Protects: the wiring's own bookkeeping -- 30 years in 10-year steps writes snapshots at
    /// years 10/20/30 plus the year-0 anchor, reports 3 steps and end year 30, and carries pop
    /// and name through the `CollapsePlace` round trip. Severity 0 keeps the stress model out.
    #[test]
    fn a_zero_stress_run_writes_one_snapshot_per_step_at_the_right_years() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut timeline = Vec::new();
        // severity=0 -> zero mortality/migration -> population and tier are stable,
        // which makes the wiring's own bookkeeping (years, counts, totals) the only
        // thing under test here, not the stress model milestone 3 already covers.
        let req = CollapseSimRequest { severity: 0.0, start_year: 0, duration: 30, step_years: 10, ..CollapseSimRequest::default() };
        let outcome = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req);
        let CollapseSimOutcome::Ran(report) = outcome else { panic!("expected Ran, got {outcome:?}") };
        assert_eq!(report.steps, 3);
        assert_eq!(report.end_year, 30);
        assert_eq!(report.died, 0);
        assert_eq!(report.migrated, 0);
        assert_eq!(report.final_settlement_count, 1);

        let years: Vec<i64> = timeline.iter().map(|s| s.year).collect();
        // Year 0 is anchored as the "before" frame (reference lines 24915-24919);
        // years 10/20/30 are the three steps.
        assert_eq!(years, vec![0, 10, 20, 30]);
        for y in [10, 20, 30] {
            let snap = timeline.iter().find(|s| s.year == y).unwrap();
            assert_eq!(snap.settlements.len(), 1, "year {y}");
            assert_eq!(snap.settlements[0].pop, 500, "zero severity must not change population, year {y}");
            assert_eq!(snap.settlements[0].name, "Alpha", "name must survive the round trip, year {y}");
        }
    }

    /// Protects: owner finding F27 / Ruling GL's timeline half: in recovery mode the `found` hook is
    /// called once per step with that step's year and what founds there appears in that step's
    /// snapshot AND every later one (never an earlier one); collapse mode never calls it; `None` is
    /// the plain run.
    #[test]
    fn recovery_steps_found_settlements_that_stay_and_collapse_steps_do_not() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut calls: Vec<i64> = Vec::new();
        let mut found = |year: i64, standing: &[NamedSettlement], _: &[Way]| {
            calls.push(year);
            if year == 20 { vec![settlement(99, 9, 9, SettlementKind::Hamlet, 0, "Junction")] } else { assert!(standing.len() <= 2); Vec::new() }
        };
        let mut timeline = Vec::new();
        let req = CollapseSimRequest { mode: SimulateMode::Recovery, rate: 0.0, start_year: 0, duration: 30, step_years: 10, ..CollapseSimRequest::default() };
        let CollapseSimOutcome::Ran(r) = run_collapse_simulation_with(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req, Some(&mut found)) else { panic!("ran") };
        assert_eq!(calls, vec![10, 20, 30]);
        assert_eq!(r.final_settlement_count, 2);
        let n = |y: i64| timeline.iter().find(|s| s.year == y).unwrap().settlements.len();
        assert_eq!((n(10), n(20), n(30)), (1, 2, 2));
        let mut none = Vec::new();
        run_collapse_simulation_with(&mut none, 0, &settlements, &[], &[0; GW * GH], &world, &req, None);
        assert_eq!(none.iter().map(|s| s.settlements.len()).max(), Some(1), "no hook, no founding");
        let mut calls2 = 0;
        let mut counting = |_: i64, _: &[NamedSettlement], _: &[Way]| { calls2 += 1; Vec::new() };
        let col = CollapseSimRequest { severity: 0.0, ..CollapseSimRequest { start_year: 0, duration: 30, step_years: 10, ..CollapseSimRequest::default() } };
        run_collapse_simulation_with(&mut Vec::new(), 0, &settlements, &[], &[0; GW * GH], &world, &col, Some(&mut counting));
        assert_eq!(calls2, 0, "collapse mode founds nothing");
    }

    /// Protects: a run that would overwrite a recorded year returns `NeedsConfirmation` listing
    /// it and touches nothing; re-sending with `confirm_overwrite` then overwrites that year in
    /// place rather than duplicating it.
    #[test]
    fn clobbering_existing_years_needs_confirmation_and_writes_nothing_until_confirmed() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut timeline = vec![TimelineSnapshot { year: 20, territory: TerritoryFrame::Key(vec![7; GW * GH]), settlements: settlements.clone(), ways: Vec::new(), collapse_flags: Default::default(), record: Default::default() }];
        let req = CollapseSimRequest { severity: 0.0, start_year: 0, duration: 30, step_years: 10, ..CollapseSimRequest::default() };

        let outcome = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req);
        assert_eq!(outcome, CollapseSimOutcome::NeedsConfirmation { clobber_years: vec![20] });
        assert_eq!(timeline.len(), 1, "an unconfirmed run must not touch the timeline at all");
        assert_eq!(civ_territory_at(&timeline, 20).unwrap(), vec![7; GW * GH], "the pre-existing year 20 entry must be untouched");

        let confirmed = CollapseSimRequest { confirm_overwrite: true, ..req };
        let outcome2 = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &confirmed);
        let CollapseSimOutcome::Ran(_) = outcome2 else { panic!("expected Ran after confirming, got {outcome2:?}") };
        let years: Vec<i64> = timeline.iter().map(|s| s.year).collect();
        assert_eq!(years, vec![0, 10, 20, 30], "year 20 is overwritten in place, not duplicated");
    }

    /// Protects: territory carried through a run comes from the pre-existing recorded entry at
    /// the start year, not the (different) live grid, and that entry is not overwritten. Read
    /// through `civ_territory_at` because ruling 27 stores the carried raster as an empty delta.
    #[test]
    fn territory_and_ways_carry_forward_unchanged_from_the_nearest_prior_entry() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        // Reference lines 24918-24919 always guarantee a recorded entry sits at
        // exactly `startYear` by the time the anchor search runs -- either because
        // one was already there, or (if not) because a fresh one is captured from
        // LIVE state right before the search. So the one case where "carry forward
        // from the anchor" is actually distinguishable from "carry forward from live
        // state" is when `start_year` ALREADY has a recorded entry: the guard
        // (`!civTimeline.find(...)`) then skips overwriting it, and that pre-existing
        // entry -- not the live grid -- is what the whole run carries forward
        // (reference: "collapse doesn't redraw political borders", i.e. a manually
        // painted territory at the simulation's own start year must survive a run
        // that starts from it, even if the live grid has since been edited further).
        let anchor_territory = vec![9i32; GW * GH];
        let mut timeline = vec![TimelineSnapshot { year: 0, territory: TerritoryFrame::Key(anchor_territory.clone()), settlements: settlements.clone(), ways: Vec::new(), collapse_flags: Default::default(), record: Default::default() }];
        let live_territory = vec![3i32; GW * GH]; // deliberately different from the anchor
        let req = CollapseSimRequest { severity: 0.0, start_year: 0, duration: 10, step_years: 10, ..CollapseSimRequest::default() };

        // `active_year` (500) is deliberately NOT `start_year` (0) -- the "preserve
        // the currently-active year" step below writes/updates a snapshot at
        // `active_year` from `live_territory`, which must not be confused with (or
        // clobber) the pre-existing year-0 anchor entry this test is really checking.
        let outcome = run_collapse_simulation(&mut timeline, 500, &settlements, &[], &live_territory, &world, &req);
        let CollapseSimOutcome::Ran(_) = outcome else { panic!("expected Ran, got {outcome:?}") };
        // Read through `civ_territory_at`, not off the field: since owner ruling 27 the carried-
        // forward raster is stored as an EMPTY delta against the year before it, which is the
        // whole point of the ruling -- and reading the field directly would now assert the
        // encoding rather than the value.
        assert_eq!(civ_territory_at(&timeline, 10).unwrap(), anchor_territory, "territory must carry forward from the recorded start-year entry, not the live grid");
        // And the pre-existing year-0 entry itself must be untouched (not
        // overwritten with live state) -- the guard's whole point.
        assert_eq!(civ_territory_at(&timeline, 0).unwrap(), anchor_territory);
    }

    /// Protects: the active year's recorded snapshot is refreshed from live settlements before
    /// the run, so a stale recorded value is not left behind (`TIMELINE_SCOPE.md` §7 criterion
    /// 2, the same rule `civ_add_year` follows).
    #[test]
    fn the_currently_active_years_live_state_is_snapshotted_before_the_run() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut timeline = vec![TimelineSnapshot { year: 0, territory: TerritoryFrame::Key(vec![0; GW * GH]), settlements: vec![settlement(1, 3, 3, SettlementKind::Village, 111, "Stale")], ways: Vec::new(), collapse_flags: Default::default(), record: Default::default() }];
        let req = CollapseSimRequest { severity: 0.0, start_year: 50, duration: 10, step_years: 10, ..CollapseSimRequest::default() };

        // active_year=0 must be re-snapshotted from the LIVE settlements (pop 500,
        // name "Alpha") before the run starts, not left at the stale recorded value --
        // `TIMELINE_SCOPE.md` §7 success criterion 2, same rule `civ_add_year` follows.
        let outcome = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req);
        let CollapseSimOutcome::Ran(_) = outcome else { panic!("expected Ran, got {outcome:?}") };
        let y0 = timeline.iter().find(|s| s.year == 0).unwrap();
        assert_eq!(y0.settlements[0].name, "Alpha");
        assert_eq!(y0.settlements[0].pop, 500);
    }

    /// Protects: zero, negative and oversized duration/step values clamp to exactly one step
    /// (the reference's `Math.max(1, ...)`) instead of panicking or running zero steps.
    #[test]
    fn malformed_duration_and_step_years_clamp_to_one_step_and_never_panic() {
        let settlements = vec![settlement(1, 3, 3, SettlementKind::Village, 500, "Alpha")];
        let dens = vec![5.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        for (duration, step_years) in [(0, 0), (-5, -5), (1, 1_000_000)] {
            let mut timeline = Vec::new();
            let req = CollapseSimRequest { severity: 0.0, start_year: 0, duration, step_years, ..CollapseSimRequest::default() };
            let outcome = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req);
            let CollapseSimOutcome::Ran(report) = outcome else { panic!("expected Ran for ({duration},{step_years}), got {outcome:?}") };
            assert_eq!(report.steps, 1, "({duration},{step_years}) must clamp to exactly one step");
        }
    }

    /// Protects: recovery mode routes its stats to `grew` and leaves the four collapse counters
    /// at 0 (the mode routing, not the regrowth maths, which milestone 3's goldens cover).
    #[test]
    fn recovery_mode_reports_grew_not_died_migrated_unplaced_failed() {
        // A settlement well under its catchment ceiling (dens is generous) so
        // logistic regrowth actually promotes it -- proves `grew`/mode routing, not
        // milestone 3's own regrowth math again (already golden-verified there).
        let settlements = vec![settlement(1, 5, 5, SettlementKind::Hamlet, 50, "Reborn")];
        let dens = vec![300.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut timeline = Vec::new();
        let req = CollapseSimRequest {
            mode: SimulateMode::Recovery,
            rate: 0.1,
            start_year: 0,
            duration: 20,
            step_years: 10,
            ..CollapseSimRequest::default()
        };
        let outcome = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req);
        let CollapseSimOutcome::Ran(report) = outcome else { panic!("expected Ran, got {outcome:?}") };
        assert_eq!(report.died, 0);
        assert_eq!(report.migrated, 0);
        assert_eq!(report.unplaced, 0);
        assert_eq!(report.failed, 0);
        assert!(report.grew > 0, "a settlement under its ceiling must grow");
    }

    // ---------- SP-3: collapse flags reach the stored snapshot ----------

    /// Protects: SP-3 -- each stored step carries exactly one `collapse_flags` entry per stored
    /// settlement (no flag for an absent tid), the anchor year carries none, and the stressed
    /// fixture really sets ruins+fortified somewhere (else the test would be vacuous).
    #[test]
    fn a_collapse_run_stores_each_steps_fortified_and_ruins_per_surviving_tid() {
        // Same stressed fixture as the round-trip test below: a city under severe conflict
        // demotes out of an exchange tier, which is what sets ruins+fortified.
        let settlements = vec![
            settlement(1, 2, 2, SettlementKind::City, 6000, "Hub"),
            settlement(2, 8, 8, SettlementKind::Hamlet, 80, "Edge"),
        ];
        let dens = vec![8.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut timeline = Vec::new();
        let req = CollapseSimRequest {
            character: CollapseCharacter::Conflict,
            severity: 0.9,
            duration: 30,
            step_years: 10,
            ..CollapseSimRequest::default()
        };
        let CollapseSimOutcome::Ran(_) = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req) else {
            panic!("expected Ran")
        };
        // The anchor year was written from live state: nothing recorded.
        assert!(timeline.iter().find(|s| s.year == 0).unwrap().collapse_flags.is_empty());
        let mut any_ruined = false;
        for y in [10, 20, 30] {
            let snap = timeline.iter().find(|s| s.year == y).unwrap();
            let mut tids: Vec<u64> = snap.settlements.iter().map(|s| s.tid).collect();
            tids.sort_unstable();
            let flagged: Vec<u64> = snap.collapse_flags.keys().copied().collect();
            assert_eq!(flagged, tids, "year {y}: one flag entry per stored settlement, no more");
            any_ruined |= snap.collapse_flags.values().any(|f| f.ruins && f.fortified);
        }
        assert!(any_ruined, "the fixture must actually demote something, or this test proves nothing");
    }

    // ---------- round trip: simulate then scrub, TIMELINE_SCOPE.md §7 criterion 4 ----------

    /// Protects: `TIMELINE_SCOPE.md` §7 criterion 4 -- after a full run, `civ_year_diff` over
    /// every recorded year reports that year's own tids as present, and loading a year that was
    /// never recorded clears territory to 0 instead of leaving a stale value.
    #[test]
    fn a_full_simulate_then_scrub_sequence_round_trips_with_no_panic() {
        let settlements = vec![
            settlement(1, 2, 2, SettlementKind::City, 6000, "Hub"),
            settlement(2, 8, 8, SettlementKind::Hamlet, 80, "Edge"),
        ];
        let dens = vec![8.0f32; GW * GH];
        let field = vec![0.6f32; GW * GH];
        let world = world_params(&dens, &field);
        let mut timeline = Vec::new();
        let req = CollapseSimRequest {
            mode: SimulateMode::Collapse,
            character: CollapseCharacter::Conflict,
            severity: 0.9,
            start_year: 0,
            duration: 30,
            step_years: 10,
            ..CollapseSimRequest::default()
        };
        let outcome = run_collapse_simulation(&mut timeline, 0, &settlements, &[], &[0; GW * GH], &world, &req);
        let CollapseSimOutcome::Ran(report) = outcome else { panic!("expected Ran, got {outcome:?}") };
        assert_eq!(report.steps, 3);

        // Scrub: `civ_year_diff` (milestone 4) over the freshly written timeline must
        // not panic on any recorded year, including the anchored year 0.
        for &y in &[0, 10, 20, 30] {
            let diff = cartalith_civ::timeline::civ_year_diff(&timeline, y);
            // Every tid in `present` really is present in that year's own snapshot.
            let snap = timeline.iter().find(|s| s.year == y).unwrap();
            let real_tids: std::collections::BTreeSet<u64> = snap.settlements.iter().map(|s| s.tid).collect();
            assert_eq!(diff.present, real_tids, "year {y}");
        }
        // Scrub: `civ_snapshot_load` (milestone 4) for a year that was never
        // recorded must not panic either -- it degrades to "no snapshot found".
        let mut territory = vec![-1i32; GW * GH];
        cartalith_civ::timeline::civ_snapshot_load(&timeline, 9999, &mut territory);
        assert_eq!(territory, vec![0; GW * GH], "an unrecorded year clears territory to 0, not a stale value");
    }

    // ---------- civ_year_diff_removed_settlements ----------

    /// A recorded year holding exactly `settlements` and `ways`, with no
    /// territory -- the ghost read never looks at territory or collapse flags.
    fn snap(year: i64, settlements: Vec<NamedSettlement>, ways: Vec<Way>) -> TimelineSnapshot {
        TimelineSnapshot {
            year,
            territory: TerritoryFrame::empty(),
            settlements,
            ways,
            collapse_flags: std::collections::BTreeMap::new(),
            record: Default::default(),
        }
    }

    /// Test fixture: a minimal visible two-point road way with the given `tid`.
    fn way(tid: u64) -> Way {
        Way {
            tid,
            pts: vec![(0.0, 0.0), (1.0, 1.0)],
            brks: Vec::new(),
            km: 1.0,
            name: String::new(),
            way_type: cartalith_civ::WayType::Road,
            a_idx: 0,
            b_idx: 1,
            hidden: false,
        }
    }

    /// Test helper: [`civ_year_diff_removed_settlements`] flattened to `(tid, x, y)` rows.
    fn ghost_rows(timeline: &[TimelineSnapshot], year: i64) -> Vec<(u64, usize, usize)> {
        civ_year_diff_removed_settlements(timeline, year)
            .iter()
            .map(|s| (s.tid, s.placement.x, s.placement.y))
            .collect()
    }

    /// Protects: the ghost is drawn where the settlement stood in the year
    /// BEFORE the cursor -- not in the cursor's year (it is absent there), not
    /// in the first year, and not at a position from any other snapshot. Year
    /// 20's ghost of tid 3 must sit at (8, 8), where year 10 had moved it, not
    /// (7, 7) where year 0 had it. The timeline is deliberately stored out of
    /// order, so a lookup by array position instead of by year goes red.
    #[test]
    fn a_ghost_stands_where_the_previous_recorded_year_left_it() {
        let v = SettlementKind::Village;
        let timeline = vec![
            snap(20, vec![settlement(1, 3, 3, v, 100, "A")], vec![]),
            snap(
                0,
                vec![
                    settlement(1, 3, 3, v, 100, "A"),
                    settlement(2, 5, 5, v, 100, "B"),
                    settlement(3, 7, 7, v, 100, "C"),
                ],
                vec![],
            ),
            snap(
                10,
                vec![settlement(1, 3, 3, v, 100, "A"), settlement(3, 8, 8, v, 100, "C"), settlement(4, 2, 6, v, 100, "D")],
                vec![],
            ),
        ];
        assert_eq!(ghost_rows(&timeline, 10), vec![(2, 5, 5)], "year 10 dropped B only; D is new, not removed");
        assert_eq!(ghost_rows(&timeline, 20), vec![(3, 8, 8), (4, 2, 6)], "year 20 dropped C (at year 10's spot) and D");
        // The caller's vec is untouched: the read sorts a copy of references.
        assert_eq!(timeline.iter().map(|s| s.year).collect::<Vec<_>>(), vec![20, 0, 10]);
    }

    /// Protects: every "nothing to ghost" case answers empty rather than
    /// guessing -- the first recorded year (no predecessor), a year that was
    /// never recorded, and a year that removed nothing -- and none panics.
    #[test]
    fn no_predecessor_no_record_or_no_removal_means_no_ghosts() {
        let v = SettlementKind::Village;
        let timeline = vec![
            snap(0, vec![settlement(1, 3, 3, v, 100, "A")], vec![]),
            snap(10, vec![settlement(1, 3, 3, v, 100, "A"), settlement(2, 4, 4, v, 100, "B")], vec![]),
        ];
        assert!(ghost_rows(&timeline, 0).is_empty(), "the first recorded year has nothing before it");
        assert!(ghost_rows(&timeline, 5).is_empty(), "an unrecorded year has no diff");
        assert!(ghost_rows(&timeline, 10).is_empty(), "year 10 only added; nothing was removed");
        assert!(ghost_rows(&[], 10).is_empty(), "an empty timeline");
    }

    /// Protects: a removed WAY is not a ghost settlement. `civ_year_diff`'s
    /// `removed` mixes way and settlement tids; only settlements are pins, and
    /// a way tid that happens to equal no settlement tid must yield nothing.
    #[test]
    fn a_removed_way_is_not_a_ghost_settlement() {
        let v = SettlementKind::Village;
        let timeline = vec![
            snap(0, vec![settlement(1, 3, 3, v, 100, "A")], vec![way(9)]),
            snap(10, vec![settlement(1, 3, 3, v, 100, "A")], vec![]),
        ];
        assert_eq!(cartalith_civ::timeline::civ_year_diff(&timeline, 10).removed.len(), 1, "fixture: the way IS removed");
        assert!(ghost_rows(&timeline, 10).is_empty());
    }

    /// Test helper: [`civ_year_diff_removed_ways`] flattened to its `tid`s.
    fn ghost_way_tids(timeline: &[TimelineSnapshot], year: i64) -> Vec<u64> {
        civ_year_diff_removed_ways(timeline, year).iter().map(|w| w.tid).collect()
    }

    /// Protects: *Ghost removed*'s way half returns the removed ways from the
    /// year BEFORE the cursor, with that year's own geometry, and never a way
    /// that is still present, a settlement, or a way from any other year. The
    /// timeline is stored out of order so a positional lookup goes red, and way
    /// 20's geometry differs between years 0 and 10 so the wrong "previous"
    /// snapshot is visible in the points, not only in the tids.
    #[test]
    fn a_ghost_way_is_the_previous_years_copy_of_a_removed_way() {
        let v = SettlementKind::Village;
        let mut w20_at_10 = way(20);
        w20_at_10.pts = vec![(5.0, 5.0), (6.0, 6.0)];
        let timeline = vec![
            snap(20, vec![settlement(1, 3, 3, v, 100, "A")], vec![way(21)]),
            snap(0, vec![settlement(1, 3, 3, v, 100, "A")], vec![way(20), way(21), way(22)]),
            snap(10, vec![settlement(1, 3, 3, v, 100, "A")], vec![w20_at_10.clone(), way(21), way(23)]),
        ];
        assert_eq!(ghost_way_tids(&timeline, 10), vec![22], "year 10 dropped 22; 23 is new, not removed");
        let at20 = civ_year_diff_removed_ways(&timeline, 20);
        assert_eq!(at20.iter().map(|w| w.tid).collect::<Vec<_>>(), vec![20, 23]);
        assert_eq!(at20[0].pts, vec![(5.0, 5.0), (6.0, 6.0)], "way 20 ghosts at year 10's geometry, not year 0's");
        assert!(ghost_way_tids(&timeline, 0).is_empty(), "the first recorded year has nothing before it");
        assert!(ghost_way_tids(&timeline, 5).is_empty(), "an unrecorded year has no diff");
    }

    /// Protects: the one deliberate divergence from the reference -- a removed
    /// way that was `hidden` (consolidated away, never drawn) is not ghosted --
    /// and that a removed SETTLEMENT is never returned as a ghost way.
    #[test]
    fn a_hidden_way_and_a_removed_settlement_are_not_ghost_ways() {
        let v = SettlementKind::Village;
        let mut hidden = way(30);
        hidden.hidden = true;
        let timeline = vec![
            snap(0, vec![settlement(1, 3, 3, v, 100, "A"), settlement(2, 4, 4, v, 100, "B")], vec![hidden, way(31)]),
            snap(10, vec![settlement(1, 3, 3, v, 100, "A")], vec![]),
        ];
        assert_eq!(
            cartalith_civ::timeline::civ_year_diff(&timeline, 10).removed.into_iter().collect::<Vec<_>>(),
            vec![2, 30, 31],
            "fixture: settlement 2 and both ways ARE removed"
        );
        assert_eq!(ghost_way_tids(&timeline, 10), vec![31]);
    }
}
