//! The Journey Planner's Godot-facing bridge — `JOURNEY_PLANNER_SCOPE.md`'s
//! own "Closing status" step 2 and step 4 (*"a `JpWorld` assembled from live
//! state"* and *"`#[func]`s over the boundary"*).
//!
//! Deliberately **free of any `godot` dependency**, the same isolation
//! `sculpt_bridge.rs`/`civ_tools_bridge.rs`/`infra_tools_bridge.rs` already
//! establish: `lib.rs` owns the thin `Variant`<->Rust conversion, the
//! `#[func]` surface and the `VarDictionary` flattening; this module owns
//! everything that can be expressed without one — the plan/party form
//! parser, its inverse, the derived-once world buffers a
//! [`cartalith_civ::JpWorld`] borrows, and the option tables a dropdown
//! needs. Its own `#[cfg(test)]` suite below runs under
//! `cargo test -p cartalith-godot` with no Godot runtime involved.
//!
//! ## What this module does *not* do
//!
//! It does not re-derive anything the pipeline already produced. `jp_plan`'s
//! world is a set of borrowed rasters plus three derived tables, and every
//! raster is state `WorldGen` already holds:
//!
//! | `JpWorld` field | where it comes from |
//! |---|---|
//! | `field`/`temp`/`rain`/`flow_field` | `WorldState::field`/`temperature`/`rainfall`/`flow_discharge` |
//! | `water_bodies` | `CivData::water_bodies` (kept past `compute_civilisation` for exactly this kind of reuse) |
//! | `territory` | `CivData::territory` (`assign_territory`'s output) |
//! | `gw`/`gh`/`world`/`map_width_km`/`sea_level`/`peak_m` | `WorldGen`'s own fields / `WorldParams::peak_m` |
//! | `flow_thresh` | `cartalith_hydrology::river_flow_thresh`, the same call `compute_civilisation` makes |
//!
//! The three derived ones are [`JourneyWorld`]'s whole job: `cart_biome`,
//! `cart_terrain` (`build_cart_biome`/`build_cart_terrain` — milestone 5
//! added both and, exactly as `JOURNEY_PLANNER_SCOPE.md` predicted, no
//! pipeline stage calls either, so they are computed here from rasters that
//! already exist rather than bolted onto generation) and `road_cells`
//! (`jp_road_cells`). All three are pure functions of already-computed
//! state; none is a new generation stage.
//!
//! ## Three inputs that used to be honestly absent — corrected below
//!
//! **All three bullets below used to describe a real gap.** Each is
//! corrected in place rather than left as a stale decline nobody
//! re-checked, the same discipline the wildlife paragraph below already
//! modelled.
//!
//! - **`ocean_field`/`wind_field` are now real**, computed at each
//!   `jp_plan`-driving `#[func]` in `lib.rs` and passed `Some(&JpCoarseField)`.
//!   This paragraph used to say this port's climate stage computes the
//!   coarse current field inside `cartalith_climate::ocean_sst_anomaly` and
//!   discards it, with nothing on `WorldState` retaining a `u`/`v` pair —
//!   true of the generation *pipeline*, but beside the point:
//!   `cartalith_climate::current_ocean_field`/`current_wind_field` already
//!   exist as `pub fn`s callable on demand from any already-generated world
//!   (`sea`/`peak_m`/`lat_n`/… generation *parameters*, not pipeline
//!   internals), and are already called exactly this way — deliberately
//!   uncached — by the Wind/Ocean-currents debug views
//!   (`sample_bridge::flow_fx_raster`). No `WorldState` retention was ever
//!   required; `None` remains `jp_sea_condition`'s own supported "no field"
//!   input for a caller that genuinely has neither.
//! - **`road_cells` now reads hand-drawn ways too.** `jp_road_cells` took
//!   `&[Way]` only; hand-drawn ways are `tools::ManualWay`, a different
//!   type whose `Ancient` variant it had no branch for (the reference's
//!   `_jpRoadCells` does — `'ancient' -> ["Dirt Track","Deteriorated"]` —
//!   because its one `civWays` array holds both kinds). `jp_road_cells` now
//!   takes a `manual_ways: &[tools::ManualWay]` parameter and applies that
//!   same mapping (`cartalith-civ`'s own doc comment on the function has
//!   the full split); `JourneyWorld::build` below still passes `&[]` for
//!   it, for the same reason it always has for `road_edges` — see that
//!   bullet.
//! - **`road_edges` is no longer empty.** This paragraph used to say the
//!   reference's second road source (`state.roads.edges`) had no live
//!   equivalent in this port, because `build_road_network`'s `RoadEdge`
//!   list was not retained by `compute_civilisation`. That was true when
//!   written and is stale now: `CivData::road_edges` retains the
//!   auto-populate topology's own edges (`civ_hierarchical_network_
//!   topology`'s output — a **different** producer than the never-called
//!   `build_road_network` the original claim named) precisely so this
//!   function would have a live source to pass. `JourneyWorld::build`
//!   still passes `&[]` for it: widening `build`'s own signature to also
//!   take `road_edges`/`manual_ways` would mean re-deriving `road_cells` a
//!   second time whenever a caller also needs the world's other two
//!   tables, so `lib.rs`'s `jp_plan`-driving `#[func]`s overwrite
//!   `jw.road_cells` right after `build` returns, with the real
//!   `&civ.road_edges` and the real hand-drawn ways — see their own
//!   comment for why that one extra call is cheaper than widening `build`.
//!
//! ## Wildlife
//!
//! `jp_plan` takes `wildlife_forage_mod: &dyn Fn(f64, f64) -> f64`, and it is
//! **live**: `lib.rs`'s `jp_compute` (its `jp_plan_full` call site) builds it as
//! `|mx, my| self.wildlife.as_ref().map_or(1.0, |w| w.forage_mod(mx, my))`
//! over `sample_bridge::WildlifeCache`, which is `cartalith_civ::wildlife` —
//! real, golden-tested, and the same model behind `wildlife_region_at` and the
//! Wildlife debug view. See that call site's own comment (`PARITY_AUDIT.md`
//! §23 F12) for why the missing piece was a cache and never the model.
//!
//! `1.0` survives only as the **fallback**, in exactly the reference's own
//! three positions: no civilisation layer, no region under the
//! stage midpoint, or a world mean of zero.
//!
//! **This paragraph used to say the subsystem was "unported and on no
//! milestone anywhere".** That was true when it was written and was false from
//! F12 onward; it is corrected here rather than left as a decline nobody
//! re-checked.

use std::collections::HashMap;

use cartalith_civ::{
    build_cart_biome, build_cart_terrain, jp_road_cells, JpParty, JpPlace, JpPlan, JpRoadCell, JpStageOverride, NamedSettlement,
    SettlementKind, Way, CART_BIOMES, CART_TERRAINS, JP_ANIMAL_KEYS, JP_DESERT_WATER_KEYS, JP_INFRA_TIERS, JP_LAND_TRANSPORT_KEYS,
    JP_SEASON_ORDER, JP_VESSEL_PREFERENCE, JP_WEATHER_KEYS,
};

// ===================== the Variant-shaped scalar =====================

/// The four `Variant` kinds the Journey Planner's plan/party form actually
/// uses, narrowed to something this `godot`-free module can name. `lib.rs`
/// maps `INT` to [`JpValue::Int`], `FLOAT` to [`JpValue::Num`], `STRING` to
/// [`JpValue::Str`] and `BOOL` to [`JpValue::Bool`]; anything else never
/// reaches this module and is reported `rejected` at the boundary.
///
/// `Int` and `Num` are kept apart in one direction only. *Reading* a form,
/// either is accepted wherever the other is (a party count sent as `8.0` is
/// as legal as `8`, and `hours` sent as `8` is as legal as `8.0`) -- a
/// GDScript `SpinBox` decides that, not the caller. *Writing* one back,
/// [`plan_to_pairs`] emits `Int` for the ten fields that really are
/// integers, so `jp_default_plan()["supply_days"]` is `7` rather than `7.0`
/// on the Godot side.
#[derive(Debug, Clone, PartialEq)]
pub enum JpValue {
    Int(i64),
    Num(f64),
    Str(String),
    Bool(bool),
}

impl JpValue {
    /// `pub(crate)`: `travel_bridge.rs` reuses these four narrowing
    /// accessors for its own field-pair parsers rather than duplicating the
    /// same four match arms a second time.
    pub(crate) fn num(&self) -> Option<f64> {
        match self {
            JpValue::Num(n) => Some(*n),
            JpValue::Int(n) => Some(*n as f64),
            _ => None,
        }
    }

    /// JS's own `|0` on every count the reference reads: truncation toward
    /// zero, not rounding. `plan.supplyDays|0` and `(a.donkey|0)` are the
    /// two shapes this covers.
    ///
    /// Rust's `as i64` saturates and maps NaN to 0, where JS `|0` wraps modulo
    /// 2^32; the difference only shows past +-2^31, far outside any count a
    /// spin box offers, so it is left as-is.
    pub(crate) fn int(&self) -> Option<i64> {
        match self {
            JpValue::Int(n) => Some(*n),
            JpValue::Num(n) => Some(*n as i64),
            _ => None,
        }
    }

    /// The string payload, or `None` for any other kind -- so a wrong-typed form value
    /// is reported `rejected` by the parsers rather than coerced.
    pub(crate) fn text(&self) -> Option<&str> {
        match self {
            JpValue::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    /// The bool payload, or `None` for any other kind; never coerces `0`/`1` or a
    /// string to a flag, so a mistyped toggle is rejected, not guessed.
    pub(crate) fn flag(&self) -> Option<bool> {
        match self {
            JpValue::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

/// The reference's own `!v || v==='auto'` test, shared by every plan field
/// whose `None` means "derive it" (`desertWater`, `weatherOverride`,
/// `routeCond`, `infra`, `restCadence`) — and by `mountAnimal`, whose `None`
/// instead means "the party's own animals decide" (`jp_resolve_mount`).
fn opt_key(s: &str) -> Option<String> {
    if s.is_empty() || s == "auto" {
        None
    } else {
        Some(s.to_string())
    }
}

/// [`opt_key`]'s inverse for output: an absent ("derive it") value is written as
/// the empty string, which [`opt_key`] reads back as `None`, so the round trip
/// through [`plan_to_pairs`] / [`plan_from_pairs`] is lossless.
fn opt_out(v: &Option<String>) -> JpValue {
    JpValue::Str(v.clone().unwrap_or_default())
}

// ===================== plan / party parsing =====================

/// Builds a [`JpPlan`] from a flat key/value form, starting from
/// `JpPlan::default()` (the reference's own `_jpEnsurePlan` default block)
/// so a partial form is legal — a UI that sends only `season` and
/// `group_size` gets the reference's defaults for everything else.
///
/// Returns the plan plus every key that was unrecognised **or** carried the
/// wrong `Variant` type, per this codebase's "a typo'd key is a bug worth
/// seeing" policy (`set_params`' own doc comment). `stage_overrides` is not
/// a key here — it is a nested map, parsed per entry by
/// [`stage_override_from_pairs`] and assigned by the caller.
pub fn plan_from_pairs(pairs: &[(String, JpValue)]) -> (JpPlan, Vec<String>) {
    let mut plan = JpPlan::default();
    let mut rejected: Vec<String> = Vec::new();
    for (k, v) in pairs {
        let applied = match k.as_str() {
            // ---- travel mode ----
            "transport" => v.text().map(|s| plan.transport = s.to_string()).is_some(),
            "mount_animal" => v.text().map(|s| plan.mount_animal = opt_key(s)).is_some(),
            "vessel" => v.text().map(|s| plan.vessel = s.to_string()).is_some(),
            "hours" => v.num().map(|n| plan.hours = n).is_some(),
            "pace" => v.text().map(|s| plan.pace = s.to_string()).is_some(),
            "season" => v.text().map(|s| plan.season = s.to_string()).is_some(),
            // ---- supply ----
            "supply_days" => v.int().map(|n| plan.supply_days = n).is_some(),
            "carry_food" => v.flag().map(|b| plan.carry_food = b).is_some(),
            "grazing" => v.text().map(|s| plan.grazing = s.to_string()).is_some(),
            "foraging" => v.text().map(|s| plan.foraging = s.to_string()).is_some(),
            // ---- auto-with-override ----
            "desert_water" => v.text().map(|s| plan.desert_water = opt_key(s)).is_some(),
            "weather_override" => v.text().map(|s| plan.weather_override = opt_key(s)).is_some(),
            "seasonal_closures" => v.flag().map(|b| plan.seasonal_closures = b).is_some(),
            "route_cond" => v.text().map(|s| plan.route_cond = opt_key(s)).is_some(),
            "infra" => v.text().map(|s| plan.infra = opt_key(s)).is_some(),
            "season_drift" => v.flag().map(|b| plan.season_drift = b).is_some(),
            "rest_cadence" => v.text().map(|s| plan.rest_cadence = opt_key(s)).is_some(),
            "auto_promote" => v.flag().map(|b| plan.auto_promote = b).is_some(),
            // Ruling IM: the journey's own copy of the switch (absent = off, so a
            // journey saved before it replays its figures).
            "river_current_im" => v.flag().map(|b| plan.river_current_im = b).is_some(),
            // Ruling IP: the journey's own copy of the hull-table switch (absent = off).
            "hull_table_io" => v.flag().map(|b| plan.hull_table_io = b).is_some(),
            // Ruling IP follow-up: the journey's own copy of the passengers-in-the-hold switch (absent = off).
            "hull_pax_io" => v.flag().map(|b| plan.hull_pax_io = b).is_some(),
            // Ruling KI: the journey's own copy of the slope-reading switch (absent = off).
            "river_reading_ki" => v.flag().map(|b| plan.river_reading_ki = b).is_some(),
            // ---- party ----
            "group_size" => v.int().map(|n| plan.party.group_size = n).is_some(),
            "cargo_kg" => v.num().map(|n| plan.party.cargo_kg = n).is_some(),
            "donkey" => v.int().map(|n| plan.party.donkey = n).is_some(),
            "mule" => v.int().map(|n| plan.party.mule = n).is_some(),
            "camel" => v.int().map(|n| plan.party.camel = n).is_some(),
            "horse" => v.int().map(|n| plan.party.horse = n).is_some(),
            "carts" => v.int().map(|n| plan.party.carts = n).is_some(),
            "wagons" => v.int().map(|n| plan.party.wagons = n).is_some(),
            "sleds" => v.int().map(|n| plan.party.sleds = n).is_some(),
            "travois" => v.int().map(|n| plan.party.travois = n).is_some(),
            _ => false,
        };
        if !applied {
            rejected.push(k.clone());
        }
    }
    (plan, rejected)
}

/// [`plan_from_pairs`]' inverse: every key it accepts, with this plan's
/// current value (`river_current_im` only when on: absent reads as off, Ruling IM). Used for two real things — `jp_default_plan()`, which
/// seeds a party form with the reference's own defaults, and flattening each
/// `JpLegResult::eff` (a full `JpPlan` that season drift and the per-stage
/// vessel fallback may both have altered from the one sent in).
///
/// `stage_overrides` is deliberately not emitted: `eff` is already the
/// *result* of applying an override, so re-reporting the sparse map on every
/// leg would be noise, not information.
pub fn plan_to_pairs(plan: &JpPlan) -> Vec<(&'static str, JpValue)> {
    let mut pairs = vec![
        ("transport", JpValue::Str(plan.transport.clone())),
        ("mount_animal", opt_out(&plan.mount_animal)),
        ("vessel", JpValue::Str(plan.vessel.clone())),
        ("hours", JpValue::Num(plan.hours)),
        ("pace", JpValue::Str(plan.pace.clone())),
        ("season", JpValue::Str(plan.season.clone())),
        ("supply_days", JpValue::Int(plan.supply_days)),
        ("carry_food", JpValue::Bool(plan.carry_food)),
        ("grazing", JpValue::Str(plan.grazing.clone())),
        ("foraging", JpValue::Str(plan.foraging.clone())),
        ("desert_water", opt_out(&plan.desert_water)),
        ("weather_override", opt_out(&plan.weather_override)),
        ("seasonal_closures", JpValue::Bool(plan.seasonal_closures)),
        ("route_cond", opt_out(&plan.route_cond)),
        ("infra", opt_out(&plan.infra)),
        ("season_drift", JpValue::Bool(plan.season_drift)),
        ("rest_cadence", opt_out(&plan.rest_cadence)),
        ("auto_promote", JpValue::Bool(plan.auto_promote)),
        ("group_size", JpValue::Int(plan.party.group_size)),
        ("cargo_kg", JpValue::Num(plan.party.cargo_kg)),
        ("donkey", JpValue::Int(plan.party.donkey)),
        ("mule", JpValue::Int(plan.party.mule)),
        ("camel", JpValue::Int(plan.party.camel)),
        ("horse", JpValue::Int(plan.party.horse)),
        ("carts", JpValue::Int(plan.party.carts)),
        ("wagons", JpValue::Int(plan.party.wagons)),
        ("sleds", JpValue::Int(plan.party.sleds)),
        ("travois", JpValue::Int(plan.party.travois)),
    ];
    // Ruling IM: written only when on, so a journey saved before the switch (or with
    // it off) re-saves byte-identically; absent reads back as off.
    if plan.river_current_im {
        pairs.push(("river_current_im", JpValue::Bool(true)));
    }
    // Ruling IP: likewise written only when on.
    if plan.hull_table_io {
        pairs.push(("hull_table_io", JpValue::Bool(true)));
    }
    // Ruling IP follow-up: likewise written only when on.
    if plan.hull_pax_io {
        pairs.push(("hull_pax_io", JpValue::Bool(true)));
    }
    // Ruling KI: likewise written only when on.
    if plan.river_reading_ki {
        pairs.push(("river_reading_ki", JpValue::Bool(true)));
    }
    pairs
}

/// One entry of `plan.stage_overrides`, from the same key vocabulary
/// [`plan_from_pairs`] accepts minus the two that are journey-wide rather
/// than per-stage (`season_drift`, `auto_promote`). Every key left out stays
/// `None` and cascades from the shared plan — the reference's own
/// `Object.assign({}, plan, ov)`, animal counts merged per species.
pub fn stage_override_from_pairs(pairs: &[(String, JpValue)]) -> (JpStageOverride, Vec<String>) {
    let mut ov = JpStageOverride::default();
    let mut rejected: Vec<String> = Vec::new();
    for (k, v) in pairs {
        let applied = match k.as_str() {
            "transport" => v.text().map(|s| ov.transport = Some(s.to_string())).is_some(),
            "mount_animal" => v.text().map(|s| ov.mount_animal = opt_key(s)).is_some(),
            "vessel" => v.text().map(|s| ov.vessel = Some(s.to_string())).is_some(),
            "hours" => v.num().map(|n| ov.hours = Some(n)).is_some(),
            "pace" => v.text().map(|s| ov.pace = Some(s.to_string())).is_some(),
            "season" => v.text().map(|s| ov.season = Some(s.to_string())).is_some(),
            "supply_days" => v.int().map(|n| ov.supply_days = Some(n)).is_some(),
            "carry_food" => v.flag().map(|b| ov.carry_food = Some(b)).is_some(),
            "grazing" => v.text().map(|s| ov.grazing = Some(s.to_string())).is_some(),
            "foraging" => v.text().map(|s| ov.foraging = Some(s.to_string())).is_some(),
            "desert_water" => v.text().map(|s| ov.desert_water = opt_key(s)).is_some(),
            "weather_override" => v.text().map(|s| ov.weather_override = opt_key(s)).is_some(),
            "seasonal_closures" => v.flag().map(|b| ov.seasonal_closures = Some(b)).is_some(),
            "route_cond" => v.text().map(|s| ov.route_cond = opt_key(s)).is_some(),
            "infra" => v.text().map(|s| ov.infra = opt_key(s)).is_some(),
            "group_size" => v.int().map(|n| ov.group_size = Some(n)).is_some(),
            "cargo_kg" => v.num().map(|n| ov.cargo_kg = Some(n)).is_some(),
            "donkey" => v.int().map(|n| ov.donkey = Some(n)).is_some(),
            "mule" => v.int().map(|n| ov.mule = Some(n)).is_some(),
            "camel" => v.int().map(|n| ov.camel = Some(n)).is_some(),
            "horse" => v.int().map(|n| ov.horse = Some(n)).is_some(),
            "carts" => v.int().map(|n| ov.carts = Some(n)).is_some(),
            "wagons" => v.int().map(|n| ov.wagons = Some(n)).is_some(),
            "sleds" => v.int().map(|n| ov.sleds = Some(n)).is_some(),
            "travois" => v.int().map(|n| ov.travois = Some(n)).is_some(),
            _ => false,
        };
        if !applied {
            rejected.push(k.clone());
        }
    }
    (ov, rejected)
}

/// [`stage_override_from_pairs`]' inverse: only the fields this override
/// actually sets (`Some`), under the same keys, in that function's own
/// order. A field left `None` is **omitted**, never written as an empty or
/// zero value -- an absent key is how an override says "cascade from the
/// shared plan", and a `0`/`""` would instead say something plausible
/// (`MISTAKES.md`: never encode "no value" as a plausible value).
///
/// Used by Ruling AR's saved plan (`entities/journeys.json`), which must
/// round-trip every per-stage override; `stage_override_from_pairs(
/// &stage_override_to_pairs(o)) == o` is pinned by a test below.
pub fn stage_override_to_pairs(ov: &JpStageOverride) -> Vec<(&'static str, JpValue)> {
    let mut out: Vec<(&'static str, JpValue)> = Vec::new();
    let s = |v: &Option<String>| v.clone().map(JpValue::Str);
    let mut push = |k: &'static str, v: Option<JpValue>| {
        if let Some(v) = v {
            out.push((k, v));
        }
    };
    push("transport", s(&ov.transport));
    push("mount_animal", s(&ov.mount_animal));
    push("vessel", s(&ov.vessel));
    push("hours", ov.hours.map(JpValue::Num));
    push("pace", s(&ov.pace));
    push("season", s(&ov.season));
    push("supply_days", ov.supply_days.map(JpValue::Int));
    push("carry_food", ov.carry_food.map(JpValue::Bool));
    push("grazing", s(&ov.grazing));
    push("foraging", s(&ov.foraging));
    push("desert_water", s(&ov.desert_water));
    push("weather_override", s(&ov.weather_override));
    push("seasonal_closures", ov.seasonal_closures.map(JpValue::Bool));
    push("route_cond", s(&ov.route_cond));
    push("infra", s(&ov.infra));
    push("group_size", ov.group_size.map(JpValue::Int));
    push("cargo_kg", ov.cargo_kg.map(JpValue::Num));
    push("donkey", ov.donkey.map(JpValue::Int));
    push("mule", ov.mule.map(JpValue::Int));
    push("camel", ov.camel.map(JpValue::Int));
    push("horse", ov.horse.map(JpValue::Int));
    push("carts", ov.carts.map(JpValue::Int));
    push("wagons", ov.wagons.map(JpValue::Int));
    push("sleds", ov.sleds.map(JpValue::Int));
    push("travois", ov.travois.map(JpValue::Int));
    out
}

// ===================== the world buffers `JpWorld` borrows =====================

/// The three tables a [`cartalith_civ::JpWorld`] needs that are **not**
/// already sitting in `WorldState`/`CivData`, computed from ones that are.
/// `lib.rs` holds one of these alive for the duration of a `jp_plan` call and
/// hands out borrows of its fields; nothing here is cached between calls,
/// because every input can change under a paint stroke or a manual
/// settlement drop.
pub struct JourneyWorld {
    /// [`build_cart_biome`]'s 15-entry paint grid (`CART_BIOMES`, 1-based).
    pub cart_biome: Vec<u8>,
    /// [`build_cart_terrain`]'s 13-entry paint grid (`CART_TERRAINS`).
    pub cart_terrain: Vec<u8>,
    /// [`jp_road_cells`]' dilated road lookup over the generated network.
    pub road_cells: HashMap<(i64, i64), JpRoadCell>,
    /// The settlements as the planner samples them — `_jpSettlements`'
    /// filter, which this port satisfies by construction (see [`JpPlace`]).
    pub places: Vec<JpPlace>,
}

impl JourneyWorld {
    /// Derives the three tables a `JpWorld` needs from already-computed rasters
    /// (`cart_biome`, `cart_terrain`, `road_cells`) and maps `settlements` to the
    /// planner's `JpPlace` list. Pure and uncached; must never generate or mutate
    /// anything. `road_cells` is built from `ways` only (the empty `manual_ways` /
    /// `road_edges` slices are deliberate -- see the module doc's third bullet):
    /// callers overwrite it with the full set.
    #[allow(clippy::too_many_arguments)]
    pub fn build(
        field: &[f32],
        water_bodies: &[u8],
        temp: &[f32],
        rain: &[f32],
        gw: usize,
        gh: usize,
        world: bool,
        sea: f64,
        ways: &[Way],
        settlements: &[NamedSettlement],
    ) -> Self {
        JourneyWorld {
            cart_biome: build_cart_biome(field, water_bodies, temp, rain, gw, gh, world, sea),
            cart_terrain: build_cart_terrain(field, water_bodies, temp, rain, gw, gh, world, sea),
            // No `manual_ways`/`road_edges`: see the module doc's third bullet.
            road_cells: jp_road_cells(ways, &[], &[], gw),
            places: settlements
                .iter()
                .map(|s| JpPlace {
                    name: s.name.clone(),
                    kind: settlement_kind_key(s.placement.kind).to_string(),
                    x: s.placement.x as f64,
                    y: s.placement.y as f64,
                })
                .collect(),
        }
    }
}

/// The six lowercase tier names `get_settlements()` reports -- one
/// vocabulary rather than two, so a stop's `kind` in a journey result and
/// the same settlement's `kind` in the settlement list always agree.
/// `get_settlements()` calls straight into this function; `map_overlay.gd`'s
/// `SETTLEMENT_CLASS`/`SETTLEMENT_LOD` dicts are keyed on exactly these
/// strings, and `civ_tools_bridge::kind_from_str` is the inverse.
pub fn settlement_kind_key(kind: SettlementKind) -> &'static str {
    match kind {
        SettlementKind::Metropolis => "metropolis",
        SettlementKind::Capital => "capital",
        SettlementKind::City => "city",
        SettlementKind::Town => "town",
        SettlementKind::Village => "village",
        SettlementKind::Hamlet => "hamlet",
    }
}

// ===================== option tables =====================
//
// Every list below is either a real `cartalith-civ` `pub const` re-exported
// verbatim, or -- for the five tables the engine models as `match` arms
// rather than as a const -- a transcription whose every entry is pinned by a
// test below against the engine's OWN lookup. A dropdown that offers a key
// the engine does not recognise is the worst failure available here: the
// planner falls through to `?? 1.0` and the user sees a plausible number
// computed from the wrong row.

/// `JP_PACE` (reference line 17533), fastest to slowest.
pub const PACE_KEYS: [&str; 5] = ["Haste", "Forced March", "Standard Pace", "Cautious / Scouting", "Stealth / Night Travel"];

/// `JP_GRAZING` (reference line 17540).
pub const GRAZING_KEYS: [&str; 3] = ["None — carry all fodder", "Partial — graze at camp", "Full — graze on route"];

/// `JP_FORAGING` (reference line 17541).
pub const FORAGING_KEYS: [&str; 3] = ["None", "Opportunistic", "Active"];

/// `JP_REST_CADENCES` (v1.52). `"auto"` is not listed: it is the *absent*
/// value, which `plan.rest_cadence = None` already expresses.
pub const REST_CADENCE_KEYS: [&str; 4] = ["None — press on", "Light — 1 in 7", "Standard — 1 in 5", "Heavy — 1 in 3"];

/// `JP_ROUTE[cat]` (reference line 17464) — the legal route conditions for
/// one travel category. A "Maintained" road condition cannot describe a sea
/// leg, and `_jpDeriveStages` rejects it when it does
/// (`jp_route_cond_valid`), so a UI must offer per-category lists.
pub fn route_cond_keys(cat: &str) -> &'static [&'static str] {
    match cat {
        "land" => &["Maintained", "Standard", "Deteriorated", "Broken", "None / Wild"],
        "river" => &["Strong Downstream", "Mild Downstream", "Neutral", "Mild Upstream", "Strong Upstream"],
        "sea" => &["Favorable Wind & Current", "Favorable Wind", "Neutral", "Headwind", "Strong Headwind"],
        _ => &[],
    }
}

/// `JP_INFRA_TIERS`' tier names, best to worst (the const itself is
/// `(ratio, name)` pairs, walked in this exact order by `jp_stage_infra`).
pub fn infra_tier_keys() -> Vec<&'static str> {
    JP_INFRA_TIERS.iter().map(|t| t.1).collect()
}

/// `JP_BIOMES`' keys: `CART_BIOMES`' first twelve, which are exactly the
/// biome vocabulary the stage calculators consume (13 `Hills` is
/// climate-classified at sample time, 14/15 are water).
pub fn biome_keys() -> &'static [&'static str] {
    &CART_BIOMES[..12]
}

/// Every dropdown the party/plan form needs, as `(field key, options)`. The
/// field keys are exactly [`plan_from_pairs`]' own, so a form can be built by
/// walking this list rather than by hard-coding a second copy of the
/// vocabulary on the GDScript side.
pub fn option_tables() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("transport", JP_LAND_TRANSPORT_KEYS.to_vec()),
        ("vessel", JP_VESSEL_PREFERENCE.to_vec()),
        ("mount_animal", JP_ANIMAL_KEYS.to_vec()),
        ("season", JP_SEASON_ORDER.to_vec()),
        ("pace", PACE_KEYS.to_vec()),
        ("grazing", GRAZING_KEYS.to_vec()),
        ("foraging", FORAGING_KEYS.to_vec()),
        ("desert_water", JP_DESERT_WATER_KEYS.to_vec()),
        ("weather_override", JP_WEATHER_KEYS.to_vec()),
        ("rest_cadence", REST_CADENCE_KEYS.to_vec()),
        ("infra", infra_tier_keys()),
    ]
}

/// The reference tables a *results* panel needs in order to label what came
/// back, as opposed to what the form offers: the terrain and biome
/// vocabularies every stage reports, the three travel categories, and the
/// four pack species.
pub fn reference_tables() -> Vec<(&'static str, Vec<&'static str>)> {
    vec![
        ("terrain", CART_TERRAINS.to_vec()),
        ("biome", biome_keys().to_vec()),
        ("category", vec!["land", "river", "sea"]),
        ("animal", JP_ANIMAL_KEYS.to_vec()),
    ]
}

/// The party's own numeric fields as `(form key, value)`, in the order a
/// form should show them — the ten spinners of [`JpParty`], named with the
/// exact keys [`plan_from_pairs`] accepts back.
pub fn party_count_pairs(p: &JpParty) -> [(&'static str, f64); 10] {
    [
        ("group_size", p.group_size as f64),
        ("cargo_kg", p.cargo_kg),
        ("donkey", p.donkey as f64),
        ("mule", p.mule as f64),
        ("camel", p.camel as f64),
        ("horse", p.horse as f64),
        ("carts", p.carts as f64),
        ("wagons", p.wagons as f64),
        ("sleds", p.sleds as f64),
        ("travois", p.travois as f64),
    ]
}

/// Tests for the Journey bridge: the form parser and its inverse, the option
/// tables pinned against the engine's own lookups, and the assembled world driving
/// `jp_plan`. Pure Rust, no Godot runtime.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_civ::{
        jp_biome, jp_capacity, jp_desert_tier_for_gap, jp_foraging, jp_infra_mod, jp_land_transport_kmh, jp_pace_mod, jp_rest_days,
        jp_route_cond_valid, jp_season_at, jp_ship_stats, jp_weather_mod,
    };

    /// Test helper: turns a borrowed literal form into the owned pairs the parsers take.
    fn owned(v: &[(&str, JpValue)]) -> Vec<(String, JpValue)> {
        v.iter().map(|(k, x)| ((*k).to_string(), x.clone())).collect()
    }

    /// Test helper: `plan_to_pairs` with owned keys, the shape `plan_from_pairs` reads
    /// back for the round-trip tests.
    fn flattened(plan: &JpPlan) -> Vec<(String, JpValue)> {
        plan_to_pairs(plan).into_iter().map(|(k, v)| (k.to_string(), v)).collect()
    }

    // ---------- plan / party parsing ----------

    /// Protects: an empty form yields `JpPlan::default()` with nothing rejected, and
    /// the default block matches `_jpEnsurePlan` (4 people, Walking, 7 days, drift,
    /// closures and carry-food on, auto-promote off).
    #[test]
    fn an_empty_form_is_the_reference_default_plan() {
        let (plan, rejected) = plan_from_pairs(&[]);
        assert!(rejected.is_empty());
        assert_eq!(plan, JpPlan::default());
        // The default block itself, spot-checked against `_jpEnsurePlan`.
        assert_eq!(plan.party.group_size, 4);
        assert_eq!(plan.transport, "Walking");
        assert_eq!(plan.supply_days, 7);
        assert!(plan.season_drift && plan.seasonal_closures && plan.carry_food);
        assert!(!plan.auto_promote);
    }

    /// Protects: each of the 28 form keys lands in its own `JpPlan` / `JpParty` field
    /// (none swapped or dropped, floats truncated to ints where the field is a
    /// count), and the form and `plan_to_pairs` name the same number of keys.
    #[test]
    fn every_form_field_reaches_its_plan_field() {
        let form = owned(&[
            ("transport", JpValue::Str("Baggage Train".into())),
            ("mount_animal", JpValue::Str("camel".into())),
            ("vessel", JpValue::Str("Cog".into())),
            ("hours", JpValue::Num(10.5)),
            ("pace", JpValue::Str("Forced March".into())),
            ("season", JpValue::Str("Winter".into())),
            ("supply_days", JpValue::Num(21.0)),
            ("carry_food", JpValue::Bool(false)),
            ("grazing", JpValue::Str(GRAZING_KEYS[2].into())),
            ("foraging", JpValue::Str("Active".into())),
            ("desert_water", JpValue::Str("Sparse Wells".into())),
            ("weather_override", JpValue::Str("Storm".into())),
            ("seasonal_closures", JpValue::Bool(false)),
            ("route_cond", JpValue::Str("Maintained".into())),
            ("infra", JpValue::Str("Ruined Region".into())),
            ("season_drift", JpValue::Bool(false)),
            ("rest_cadence", JpValue::Str(REST_CADENCE_KEYS[3].into())),
            ("auto_promote", JpValue::Bool(true)),
            ("group_size", JpValue::Num(30.0)),
            ("cargo_kg", JpValue::Num(1234.5)),
            ("donkey", JpValue::Num(1.0)),
            ("mule", JpValue::Num(2.0)),
            ("camel", JpValue::Num(3.0)),
            ("horse", JpValue::Num(4.0)),
            ("carts", JpValue::Num(5.0)),
            ("wagons", JpValue::Num(6.0)),
            ("sleds", JpValue::Num(7.0)),
            ("travois", JpValue::Num(8.0)),
        ]);
        let (plan, rejected) = plan_from_pairs(&form);
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!(plan.transport, "Baggage Train");
        assert_eq!(plan.mount_animal.as_deref(), Some("camel"));
        assert_eq!(plan.vessel, "Cog");
        assert_eq!(plan.hours, 10.5);
        assert_eq!(plan.pace, "Forced March");
        assert_eq!(plan.season, "Winter");
        assert_eq!(plan.supply_days, 21);
        assert!(!plan.carry_food);
        assert_eq!(plan.grazing, GRAZING_KEYS[2]);
        assert_eq!(plan.foraging, "Active");
        assert_eq!(plan.desert_water.as_deref(), Some("Sparse Wells"));
        assert_eq!(plan.weather_override.as_deref(), Some("Storm"));
        assert!(!plan.seasonal_closures);
        assert_eq!(plan.route_cond.as_deref(), Some("Maintained"));
        assert_eq!(plan.infra.as_deref(), Some("Ruined Region"));
        assert!(!plan.season_drift);
        assert_eq!(plan.rest_cadence.as_deref(), Some(REST_CADENCE_KEYS[3]));
        assert!(plan.auto_promote);
        assert_eq!(
            plan.party,
            JpParty { group_size: 30, cargo_kg: 1234.5, donkey: 1, mule: 2, camel: 3, horse: 4, carts: 5, wagons: 6, sleds: 7, travois: 8 }
        );
        // The form and its inverse name the same 28 keys.
        assert_eq!(form.len(), plan_to_pairs(&plan).len());
    }

    /// Protects: both `"auto"` and `""` read as `None` ("derive it") for the six
    /// optional string fields, so neither sentinel is stored as a real key.
    #[test]
    fn auto_and_empty_both_mean_derive_it() {
        for sentinel in ["auto", ""] {
            let (plan, rejected) = plan_from_pairs(&owned(&[
                ("desert_water", JpValue::Str(sentinel.into())),
                ("weather_override", JpValue::Str(sentinel.into())),
                ("route_cond", JpValue::Str(sentinel.into())),
                ("infra", JpValue::Str(sentinel.into())),
                ("rest_cadence", JpValue::Str(sentinel.into())),
                ("mount_animal", JpValue::Str(sentinel.into())),
            ]));
            assert!(rejected.is_empty());
            assert_eq!(plan.desert_water, None, "{sentinel:?}");
            assert_eq!(plan.weather_override, None, "{sentinel:?}");
            assert_eq!(plan.route_cond, None, "{sentinel:?}");
            assert_eq!(plan.infra, None, "{sentinel:?}");
            assert_eq!(plan.rest_cadence, None, "{sentinel:?}");
            assert_eq!(plan.mount_animal, None, "{sentinel:?}");
        }
    }

    /// Protects: a wrong-typed value or an unknown/camelCase key is listed in
    /// `rejected` and leaves the default plan untouched (a typo is a visible bug).
    #[test]
    fn a_wrong_typed_or_unknown_key_is_rejected_and_changes_nothing() {
        let (plan, rejected) = plan_from_pairs(&owned(&[
            ("season", JpValue::Num(3.0)),                 // wrong type
            ("carry_food", JpValue::Str("yes".into())),    // wrong type
            ("supply_days", JpValue::Bool(true)),          // wrong type
            ("mountAnimal", JpValue::Str("horse".into())), // camelCase typo
            ("letter_spacing", JpValue::Num(1.0)),         // not a plan field at all
        ]));
        assert_eq!(rejected, vec!["season", "carry_food", "supply_days", "mountAnimal", "letter_spacing"]);
        assert_eq!(plan, JpPlan::default(), "a rejected key must leave the default untouched");
    }

    /// Protects: integer fields accept `Int` or `Num` identically, `hours` accepts a
    /// bare int, and `plan_to_pairs` writes exactly ten integer fields as `Int` and
    /// `hours` / `cargo_kg` as `Num`.
    #[test]
    fn an_integer_field_reads_an_int_or_a_float_and_writes_back_an_int() {
        // A GDScript SpinBox may hand over either; the eight genuinely
        // integer fields come back as `Int` regardless.
        let (from_int, r1) = plan_from_pairs(&owned(&[("supply_days", JpValue::Int(21)), ("horse", JpValue::Int(3))]));
        let (from_float, r2) = plan_from_pairs(&owned(&[("supply_days", JpValue::Num(21.0)), ("horse", JpValue::Num(3.0))]));
        assert!(r1.is_empty() && r2.is_empty());
        assert_eq!(from_int, from_float);
        assert_eq!(from_int.supply_days, 21);
        // And `hours`, a real float field, takes a bare int just as happily.
        let (h, r3) = plan_from_pairs(&owned(&[("hours", JpValue::Int(9))]));
        assert!(r3.is_empty());
        assert_eq!(h.hours, 9.0);

        let out = plan_to_pairs(&from_int);
        let ints: Vec<&str> = out.iter().filter(|(_, v)| matches!(v, JpValue::Int(_))).map(|(k, _)| *k).collect();
        assert_eq!(ints, vec!["supply_days", "group_size", "donkey", "mule", "camel", "horse", "carts", "wagons", "sleds", "travois"]);
        assert!(out.iter().any(|(k, v)| *k == "hours" && matches!(v, JpValue::Num(_))));
        assert!(out.iter().any(|(k, v)| *k == "cargo_kg" && matches!(v, JpValue::Num(_))));
    }

    /// Protects: counts truncate toward zero (7.9 -> 7, -3.7 -> -3), matching the
    /// reference's `|0`, not rounding.
    #[test]
    fn counts_truncate_toward_zero_like_js_bitwise_or() {
        let (plan, _) = plan_from_pairs(&owned(&[
            ("group_size", JpValue::Num(7.9)),
            ("horse", JpValue::Num(2.6)),
            ("supply_days", JpValue::Num(-3.7)),
        ]));
        assert_eq!(plan.party.group_size, 7);
        assert_eq!(plan.party.horse, 2);
        assert_eq!(plan.supply_days, -3);
    }

    // ---------- the round trip ----------

    /// Protects: a fully non-default plan round-trips through `plan_to_pairs` and
    /// `plan_from_pairs` unchanged (accepted resupply stops excluded by design).
    #[test]
    fn plan_survives_a_flatten_and_reparse() {
        let original = JpPlan {
            transport: "Mounted Rider".into(),
            mount_animal: Some("mule".into()),
            vessel: "Dhow".into(),
            hours: 12.0,
            pace: "Cautious / Scouting".into(),
            season: "Autumn".into(),
            supply_days: 14,
            carry_food: false,
            grazing: GRAZING_KEYS[1].into(),
            foraging: "Opportunistic".into(),
            desert_water: Some("Deep Desert Crossing".into()),
            weather_override: Some("Snow".into()),
            seasonal_closures: false,
            route_cond: Some("Broken".into()),
            infra: Some("Stable Settlements".into()),
            stage_overrides: HashMap::new(),
            season_drift: false,
            rest_cadence: Some(REST_CADENCE_KEYS[1].into()),
            auto_promote: true,
            // Ruling BS's accepted stops are not a plan-form pair: they travel
            // as `jp_compute`'s own `resupply_accepted` key, so the flat
            // round trip carries none by design.
            accepted_resupply: Vec::new(),
            river_legs: Vec::new(),
            river_current_im: true,
            // Ruling IP: the hull-table switch round-trips too.
            hull_table_io: true,
            // Ruling IP follow-up: so does the passengers-in-the-hold switch.
            hull_pax_io: true,
            // Ruling KI: so does the slope-reading switch.
            river_reading_ki: true,
            party: JpParty { group_size: 12, cargo_kg: 900.0, donkey: 3, mule: 4, camel: 0, horse: 1, carts: 2, wagons: 0, sleds: 1, travois: 5 },
        };
        let (round, rejected) = plan_from_pairs(&flattened(&original));
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!(round, original);
    }

    /// Protects: the default plan round-trips with nothing rejected -- in particular
    /// the empty-string encoding of absent options reads back as `None`.
    #[test]
    fn the_default_plan_survives_the_round_trip_too() {
        let (round, rejected) = plan_from_pairs(&flattened(&JpPlan::default()));
        assert!(rejected.is_empty());
        assert_eq!(round, JpPlan::default());
    }

    // ---------- stage overrides ----------

    /// Protects: an empty pair list gives the default (all-`None`) stage override.
    #[test]
    fn an_empty_stage_override_overrides_nothing() {
        let (ov, rejected) = stage_override_from_pairs(&[]);
        assert!(rejected.is_empty());
        assert_eq!(ov, JpStageOverride::default());
    }

    /// Protects: Ruling AR's saved plan -- every one of a stage override's
    /// 25 fields survives `stage_override_to_pairs` -> `stage_override_from_pairs`
    /// (a field added to `JpStageOverride` but not to the writer fails here),
    /// and an override that sets nothing writes **no** pairs rather than a
    /// block of plausible zeros.
    #[test]
    fn a_stage_override_survives_a_flatten_and_reparse_field_for_field() {
        let full = JpStageOverride {
            transport: Some("Baggage Train".into()),
            mount_animal: Some("mule".into()),
            vessel: Some("Dhow".into()),
            hours: Some(11.5),
            pace: Some("Haste".into()),
            season: Some("Winter".into()),
            supply_days: Some(21),
            carry_food: Some(false),
            grazing: Some(GRAZING_KEYS[2].into()),
            foraging: Some("Active".into()),
            desert_water: Some("Deep Desert Crossing".into()),
            weather_override: Some("Snow".into()),
            seasonal_closures: Some(false),
            route_cond: Some("Broken".into()),
            infra: Some("Stable Settlements".into()),
            group_size: Some(9),
            cargo_kg: Some(650.5),
            donkey: Some(1),
            mule: Some(2),
            camel: Some(3),
            horse: Some(4),
            carts: Some(5),
            wagons: Some(6),
            sleds: Some(7),
            travois: Some(8),
        };
        let pairs: Vec<(String, JpValue)> = stage_override_to_pairs(&full).into_iter().map(|(k, v)| (k.to_string(), v)).collect();
        assert_eq!(pairs.len(), 25, "every field of a full override is written");
        let (round, rejected) = stage_override_from_pairs(&pairs);
        assert!(rejected.is_empty(), "{rejected:?}");
        assert_eq!(round, full);
        assert!(stage_override_to_pairs(&JpStageOverride::default()).is_empty(), "an override that sets nothing writes nothing");
    }

    /// Protects: an override sets only the keys it names; everything else stays
    /// `None` so it cascades from the shared plan.
    #[test]
    fn a_stage_override_sets_only_the_keys_it_names() {
        let (ov, rejected) = stage_override_from_pairs(&owned(&[
            ("camel", JpValue::Num(6.0)),
            ("route_cond", JpValue::Str("Deteriorated".into())),
            ("hours", JpValue::Num(6.0)),
        ]));
        assert!(rejected.is_empty());
        assert_eq!(ov.camel, Some(6));
        assert_eq!(ov.route_cond.as_deref(), Some("Deteriorated"));
        assert_eq!(ov.hours, Some(6.0));
        assert_eq!(ov.mule, None, "a species the override did not name stays None and cascades");
        assert_eq!(ov.season, None);
    }

    /// Protects: `season_drift` and `auto_promote` are rejected in a stage override,
    /// since `JpStageOverride` has no such per-stage field.
    #[test]
    fn a_stage_override_rejects_the_two_journey_wide_keys() {
        let (_, rejected) =
            stage_override_from_pairs(&owned(&[("season_drift", JpValue::Bool(true)), ("auto_promote", JpValue::Bool(true))]));
        assert_eq!(rejected, vec!["season_drift", "auto_promote"], "neither is a per-stage field on JpStageOverride");
    }

    // ---------- option tables: every advertised key must be one the engine knows ----------

    /// Protects: every advertised land transport and vessel key is known to the
    /// engine (an unknown transport would be read as portage).
    #[test]
    fn transport_and_vessel_keys_all_resolve() {
        for t in JP_LAND_TRANSPORT_KEYS {
            assert!(jp_land_transport_kmh(t).is_some(), "{t} would be read as portage");
        }
        for v in JP_VESSEL_PREFERENCE {
            assert!(jp_ship_stats(v).is_some(), "{v} is not a JP_SHIPS key");
        }
    }

    /// Protects: each pace key maps to its own multiplier (1.35 / 1.25 / 1.00 / 0.75 /
    /// 0.60, the engine's table), so a typo cannot silently become Standard Pace.
    #[test]
    fn pace_keys_all_resolve_to_their_own_multiplier() {
        // `jp_pace_mod` answers 1.0 for BOTH "Standard Pace" and an unknown
        // key, so identity is checked against the real table rather than
        // against "not 1.0".
        assert_eq!(PACE_KEYS.map(jp_pace_mod), [1.35, 1.25, 1.00, 0.75, 0.60], "a typo here silently becomes Standard Pace");
    }

    /// Protects: the five infrastructure tier names resolve, in order, to the
    /// engine's multipliers (1.15 / 1.00 / 0.85 / 0.70 / 0.50).
    #[test]
    fn infra_tier_keys_all_resolve_to_their_own_multiplier() {
        let mods: Vec<f64> = infra_tier_keys().into_iter().map(jp_infra_mod).collect();
        assert_eq!(mods, vec![1.15, 1.00, 0.85, 0.70, 0.50]);
    }

    /// Protects: each category's five route conditions validate for that category
    /// only, cross-category pairs are rejected, and an unknown category has none.
    #[test]
    fn route_cond_keys_are_valid_for_their_own_category_and_no_other() {
        for cat in ["land", "river", "sea"] {
            let keys = route_cond_keys(cat);
            assert_eq!(keys.len(), 5, "{cat}");
            for k in keys {
                assert!(jp_route_cond_valid(cat, k), "{k} is not a {cat} condition");
            }
        }
        // The cross-category rejection `_jpDeriveStages` relies on.
        assert!(!jp_route_cond_valid("sea", "Maintained"));
        assert!(!jp_route_cond_valid("land", "Headwind"));
        assert!(route_cond_keys("portage").is_empty());
    }

    /// Protects: every season key is a real `JP_SEASON_ORDER` entry (`jp_season_at`
    /// returns it unchanged at offset 0).
    #[test]
    fn season_keys_all_resolve() {
        for s in JP_SEASON_ORDER {
            assert_eq!(jp_season_at(s, 0.0), s, "{s} is not a JP_SEASON_ORDER entry");
        }
    }

    /// Protects: every weather key is known to the engine, not a fall-through to the
    /// seasonal average.
    #[test]
    fn weather_keys_all_resolve() {
        for w in JP_WEATHER_KEYS {
            assert!(jp_weather_mod(w).is_some(), "{w} would fall through to the seasonal average");
        }
    }

    /// Protects: every advertised desert-water key is reachable from some waterless
    /// gap, in the engine's own key order.
    #[test]
    fn desert_water_keys_all_resolve() {
        // `jp_desert_tier_for_gap` walks JP_DESERT_WATER's own key order and
        // returns an entry of it, so every advertised key must be reachable
        // from some measured waterless gap.
        let reachable: Vec<&str> = [0.5, 2.0, 5.0, 5000.0].into_iter().map(jp_desert_tier_for_gap).collect();
        assert_eq!(reachable, JP_DESERT_WATER_KEYS.to_vec());
    }

    /// Protects: the three foraging modes resolve to their own move modifiers
    /// (1.00 / 0.97 / 0.88), so none is silently the default.
    #[test]
    fn foraging_keys_all_resolve_to_their_own_speed_cost() {
        let mods: Vec<f64> = FORAGING_KEYS
            .iter()
            .map(|m| jp_foraging(m, "Temperate Forest", "Forest Path", "Summer", 6, 1.0).move_mod)
            .collect();
        assert_eq!(mods, vec![1.00, 0.97, 0.88]);
    }

    /// Protects: the three grazing keys give strictly decreasing fodder, full grazing
    /// carries none, and an unknown key collapses onto the first key's load (which
    /// is why distinctness is the test).
    #[test]
    fn grazing_keys_all_resolve_to_distinct_fodder_loads() {
        // `jp_grazing` is private; its fodder fraction is observable through
        // `jp_capacity`. An unrecognised key collapses onto the same 1.0
        // fraction as "None - carry all fodder", so three DISTINCT fodder
        // masses is exactly the proof that all three keys are recognised.
        let base = JpPlan { party: JpParty { group_size: 4, horse: 4, ..JpParty::default() }, ..JpPlan::default() };
        let fodder: Vec<f64> = GRAZING_KEYS
            .iter()
            .map(|g| jp_capacity(&JpPlan { grazing: (*g).to_string(), ..base.clone() }, "Steppe / Grassland", "Summer").fodder)
            .collect();
        assert!(fodder[0] > fodder[1] && fodder[1] > fodder[2], "{fodder:?}");
        assert_eq!(fodder[2], 0.0, "full grazing carries no fodder at all");
        let unknown = jp_capacity(&JpPlan { grazing: "Some Other Thing".to_string(), ..base }, "Steppe / Grassland", "Summer").fodder;
        assert_eq!(unknown, fodder[0], "the fallthrough really is the first key -- which is why distinctness is the test");
    }

    /// Protects: each rest cadence key gives its own interval (0 / 7 / 5 / 3) and
    /// rest-day count (0 / 4 / 6 / 10) over 30 days, and `"auto"` is the automatic
    /// rule rather than a cadence key.
    #[test]
    fn rest_cadence_keys_all_resolve_to_their_own_interval() {
        let every: Vec<i64> = REST_CADENCE_KEYS.iter().map(|k| jp_rest_days(30.0, Some(k), false).every).collect();
        assert_eq!(every, vec![0, 7, 5, 3]);
        // An unrecognised cadence also yields `every == 0`, same as
        // "None - press on"; the rest-day counts separate them.
        let rest: Vec<i64> = REST_CADENCE_KEYS.iter().map(|k| jp_rest_days(30.0, Some(k), false).rest_days).collect();
        assert_eq!(rest, vec![0, 4, 6, 10]);
        assert_eq!(jp_rest_days(30.0, Some("auto"), false).every, 5, "auto is the automatic rule, not a cadence key");
    }

    /// Protects: `biome_keys` is twelve real `JP_BIOMES` keys, excluding the
    /// climate-classified `Hills` and the water classes.
    #[test]
    fn biome_keys_are_exactly_the_jp_biomes_table() {
        assert_eq!(biome_keys().len(), 12);
        for b in biome_keys() {
            assert!(jp_biome(b).is_some(), "{b} is not a JP_BIOMES key");
        }
        assert!(jp_biome("Hills").is_none(), "Hills is climate-classified, not a JP_BIOMES entry");
        assert!(jp_biome("Lake").is_none());
    }

    /// Protects: every option table is keyed by a real form key, non-empty and free
    /// of duplicate options, and every reference table is non-empty.
    #[test]
    fn option_tables_cover_only_real_form_keys_and_are_non_empty() {
        let known: Vec<&str> = plan_to_pairs(&JpPlan::default()).into_iter().map(|(k, _)| k).collect();
        for (field, opts) in option_tables() {
            assert!(known.contains(&field), "{field} is not a key plan_from_pairs accepts");
            assert!(!opts.is_empty(), "{field} has no options");
            let mut sorted = opts.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), opts.len(), "{field} has a duplicate option");
        }
        for (name, opts) in reference_tables() {
            assert!(!opts.is_empty(), "{name} has no entries");
        }
    }

    /// Protects: every key `party_count_pairs` emits is one `plan_from_pairs` accepts.
    #[test]
    fn party_count_pairs_names_only_form_keys() {
        let known: Vec<&str> = plan_to_pairs(&JpPlan::default()).into_iter().map(|(k, _)| k).collect();
        for (k, _) in party_count_pairs(&JpParty::default()) {
            assert!(known.contains(&k), "{k} is not a key plan_from_pairs accepts");
        }
    }

    // ---------- the world buffers ----------

    /// Protects: `JourneyWorld::build` sizes both paint grids to the raster, paints
    /// water as Ocean and leaves it unpainted terrain, classifies land, dilates a
    /// highway's cells by exactly one with its own condition and priority, and maps
    /// settlements to named places with the right kind keys.
    #[test]
    fn journey_world_builds_every_table_from_already_computed_state() {
        let (gw, gh) = (8usize, 6usize);
        let n = gw * gh;
        // A land ramp east of one column of ocean -- enough to make both
        // paint grids emit more than one class.
        let field: Vec<f32> = (0..n).map(|i| 0.30 + 0.09 * (i % gw) as f32).collect();
        let water_bodies: Vec<u8> = (0..n).map(|i| u8::from(i % gw == 0)).collect();
        let temp: Vec<f32> = (0..n).map(|i| -6.0 + 4.0 * (i % gw) as f32).collect();
        let rain: Vec<f32> = (0..n).map(|i| 0.8 - 0.1 * (i % gw) as f32).collect();
        let places = vec![
            NamedSettlement {
                tid: 0,
                placement: cartalith_civ::SettlementPlacement {
                    x: 3,
                    y: 2,
                    suit: 0.9,
                    faction: 1,
                    capital: true,
                    kind: SettlementKind::Capital,
                    coastal: false,
                },
                name: "Aldmoor".to_string(),
                pop: 9000,
            },
            NamedSettlement {
                tid: 0,
                placement: cartalith_civ::SettlementPlacement {
                    x: 6,
                    y: 4,
                    suit: 0.4,
                    faction: 2,
                    capital: false,
                    kind: SettlementKind::Hamlet,
                    coastal: true,
                },
                name: "Pell".to_string(),
                pop: 120,
            },
        ];
        let ways = vec![Way {
            tid: 0,
            pts: vec![(2.0, 1.0), (2.0, 2.0), (2.0, 3.0)],
            brks: vec![],
            km: 30.0,
            name: "The North Road".to_string(),
            way_type: cartalith_civ::WayType::Highway,
            a_idx: 0,
            b_idx: 1,
            hidden: false,
        }];

        let jw = JourneyWorld::build(&field, &water_bodies, &temp, &rain, gw, gh, false, 0.30, &ways, &places);

        assert_eq!(jw.cart_biome.len(), n);
        assert_eq!(jw.cart_terrain.len(), n);
        assert!(jw.cart_biome.contains(&15), "the water column must classify as Ocean / Deep Water");
        assert!(jw.cart_biome.iter().any(|&b| (1..=13).contains(&b)), "the land columns must classify as land");
        assert!(jw.cart_terrain.iter().any(|&t| t != 0), "land must get a surface");
        assert!(
            jw.cart_terrain.iter().enumerate().all(|(i, &t)| water_bodies[i] == 0 || t == 0),
            "water is unpainted terrain -- that is why _jpDeriveStages never consults it for a water stage"
        );

        // The highway's own cells, dilated by one, at its own priority.
        let cell = jw.road_cells.get(&(2, 2)).expect("the way's own cell");
        assert_eq!((cell.terrain, cell.cond, cell.pri), ("Paved Road", "Maintained", 3));
        assert!(jw.road_cells.contains_key(&(1, 2)), "dilated by one cell");
        assert!(!jw.road_cells.contains_key(&(6, 2)), "and no further");

        assert_eq!(jw.places.len(), 2);
        assert_eq!(jw.places[0], JpPlace { name: "Aldmoor".into(), kind: "capital".into(), x: 3.0, y: 2.0 });
        assert_eq!(jw.places[1].kind, "hamlet");
    }

    /// Protects: `settlement_kind_key` returns the lowercase tier names
    /// `get_settlements()` reports (Metropolis is not asserted here).
    #[test]
    fn settlement_kind_keys_match_the_settlement_list_vocabulary() {
        assert_eq!(settlement_kind_key(SettlementKind::Capital), "capital");
        assert_eq!(settlement_kind_key(SettlementKind::City), "city");
        assert_eq!(settlement_kind_key(SettlementKind::Town), "town");
        assert_eq!(settlement_kind_key(SettlementKind::Village), "village");
        assert_eq!(settlement_kind_key(SettlementKind::Hamlet), "hamlet");
    }

    // ---------- end to end ----------

    /// The whole point of this module: that the buffers assembled above are
    /// enough to drive `jp_plan` end to end, not merely non-empty. Everything
    /// here is a synthetic raster of exactly the shapes `WorldGen` holds --
    /// `field`/`temp`/`rain`/`flow_discharge`/`water_bodies`/`territory` --
    /// so a shape or semantics mismatch between what `WorldGen` stores and
    /// what `JpWorld` expects fails here rather than at runtime inside Godot.
    ///
    /// Protects: a `JpWorld` built from `JourneyWorld::build` plus synthetic rasters
    /// drives `jp_plan` to a real journey -- stages, distance, profile, land flag,
    /// biome/terrain fed, nothing claimed on an all-unowned grid, both settlements
    /// threaded -- and the verdict and confidence post-processors run.
    #[test]
    fn the_assembled_world_actually_drives_jp_plan() {
        let (gw, gh) = (24usize, 16usize);
        let n = gw * gh;
        // A gentle west-to-east ramp with one column of ocean at x == 0, so
        // the route is a real land traverse with measurable ascent.
        let field: Vec<f32> = (0..n).map(|i| 0.28 + 0.02 * (i % gw) as f32).collect();
        let water_bodies: Vec<u8> = (0..n).map(|i| u8::from(i % gw == 0)).collect();
        let temp: Vec<f32> = vec![14.0; n];
        let rain: Vec<f32> = vec![0.45; n];
        let flow: Vec<f32> = vec![0.0; n];
        // `assign_territory`'s own convention: 0 = unowned, a faction id
        // otherwise. Passed through unchanged; `jp_claimed_at` tests `> 0`
        // (see its doc for why not the reference's always-true `>= 0`), so
        // this all-unowned grid claims nothing -- asserted below.
        let territory: Vec<i32> = vec![0; n];
        let places = vec![
            NamedSettlement {
                tid: 0,
                placement: cartalith_civ::SettlementPlacement {
                    x: 4,
                    y: 8,
                    suit: 0.8,
                    faction: 1,
                    capital: true,
                    kind: SettlementKind::Capital,
                    coastal: false,
                },
                name: "Harrowgate".to_string(),
                pop: 12000,
            },
            NamedSettlement {
                tid: 0,
                placement: cartalith_civ::SettlementPlacement {
                    x: 18,
                    y: 8,
                    suit: 0.5,
                    faction: 1,
                    capital: false,
                    kind: SettlementKind::Town,
                    coastal: false,
                },
                name: "Estwick".to_string(),
                pop: 3000,
            },
        ];
        let jw = JourneyWorld::build(&field, &water_bodies, &temp, &rain, gw, gh, false, 0.30, &[], &places);
        let world = cartalith_civ::JpWorld {
            gw,
            gh,
            world: false,
            map_width_km: 1200.0,
            sea_level: 0.30,
            peak_m: 4000.0,
            field: &field,
            cart_biome: &jw.cart_biome,
            cart_terrain: &jw.cart_terrain,
            temp: &temp,
            rain: &rain,
            flow_field: Some(&flow),
            flow_thresh: 300.0,
            water_bodies: Some(&water_bodies),
            territory: Some(&territory),
            places: &jw.places,
            road_cells: &jw.road_cells,
            ocean_field: None,
            wind_field: None,
            river_net: None,
            measure_slope: false, dominant_stage_biome: false, // Ruling CD item 2: no slope data, so these plans keep the reference's (slope-free) land time
            drawn_rivers: None,
            carve_mask: None,
            drawn_net: None,
        };
        let pts: Vec<(f64, f64)> = (4..=18).map(|x| (x as f64, 8.0)).collect();
        let (plan, rejected) = plan_from_pairs(&owned(&[
            ("transport", JpValue::Str("Walking".into())),
            ("season", JpValue::Str("Summer".into())),
            ("group_size", JpValue::Num(6.0)),
            ("supply_days", JpValue::Num(10.0)),
        ]));
        assert!(rejected.is_empty());

        let layovers = cartalith_civ::JpLayovers::new();
        let journey = cartalith_civ::jp_plan(&world, &pts, &plan, &layovers, &|_, _| 1.0).expect("a 14-cell land traverse plans");

        assert!(!journey.stages.is_empty(), "the route must derive at least one stage");
        assert_eq!(journey.stages.len(), journey.results.len(), "one result per stage");
        assert!(journey.km > 0.0, "a real distance");
        assert_eq!(journey.profile.len(), pts.len(), "one elevation sample per route point");
        assert!(journey.has_land, "a land traverse");
        assert!(journey.stages.iter().all(|s| !s.biome.is_empty() && !s.terrain.is_empty()), "cart_biome/cart_terrain really fed it");
        // The claim grid WorldGen holds uses 0 for unowned; nothing here is
        // claimed, so no stage may read as claimed land.
        let claimed: Vec<f64> = journey.stages.iter().map(|s| s.claimed_frac).collect();
        assert!(claimed.iter().all(|&c| c == 0.0), "an all-unowned grid claims nothing: {claimed:?}");
        // Both endpoints are settlements the route threads through -- proof
        // that `places` reached `civ_passed_settlements` in the right frame.
        let names: Vec<&str> = journey.stops.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"Harrowgate") && names.contains(&"Estwick"), "{names:?}");

        // The two post-processors this boundary also exposes.
        let verdict = cartalith_civ::jp_verdict(&journey);
        assert!(!verdict.level.is_empty() && !verdict.text.is_empty());
        assert!(cartalith_civ::jp_confidence(&journey).is_some(), "an unblocked, finite journey has a band");
    }

    /// A layover keyed by a stop's own `key` really lands on that stop --
    /// the one part of the request shape a UI cannot guess, since the key
    /// format is `jp_stop_key`'s and only the returned `stops` carry it.
    ///
    /// Protects: a layover stored under `jp_stop_key` reads back under that key, and
    /// the key carries the settlement name the UI reads off `stops`.
    #[test]
    fn a_layover_keyed_by_a_returned_stop_key_lands_on_that_stop() {
        let key = cartalith_civ::jp_stop_key("Harrowgate", "capital", 4.0, 8.0);
        let mut layovers = cartalith_civ::JpLayovers::new();
        layovers.insert(key.clone(), 3);
        assert_eq!(layovers.get(&key).copied(), Some(3));
        assert!(key.contains("Harrowgate"), "the key a UI reads back off `stops` is name-derived: {key}");
    }
}
