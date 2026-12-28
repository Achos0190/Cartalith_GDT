//! The civ-side adapter between this port's world state and
//! `cartalith-urban` — the reference's block-2 `_um*` functions
//! (`reference/FUNCTION_INDEX.md`, "Urban-morphology adapter", HTML lines
//! 22040-22940), restricted to a subset of `URBAN_MORPHOLOGY_SCOPE.md`'s
//! stages.
//!
//! **That restriction was written as "the subset milestones 1-7 can actually
//! consume and produce", and it is no longer a subset of the *pipeline* at
//! all.** Milestones 8-16 have all landed and [`run_layout`] is now a thin
//! caller of [`cartalith_urban::generate`] — the reference's own `generate()`,
//! its 29 stages in its own order plus the three this port adds (wall lots,
//! citadel, courtyard rings; `generate.rs`'s module doc), golden-verified
//! whole against `hashModel` with each moved case disclosed.
//! What is still a subset is the `_um*` **adapter** surface: the table below
//! marks what is ported, what is deliberately absent, and why. Read
//! `cartalith-native/docs/STATUS.md` for what is built — not this header, which
//! is exactly the second source that rule exists to prevent.
//!
//! `URBAN_MORPHOLOGY_SCOPE.md` milestone 17 is where this module eventually
//! lands in full, and that document already names this crate as its home
//! ("it should live **outside** `cartalith-urban` (in `cartalith-civ`, ...)
//! so the engine crate stays dependency-light"). This is that module,
//! started early and deliberately partial, because the alternative — the
//! standing "don't wire in what nothing calls" rule the scope document
//! states — had left 4,516 lines of golden-tested engine with **zero**
//! consumers (`PARITY_AUDIT.md` §3.4, `GUI_GAP_REGISTER.md` §6.16,
//! `FUNCTIONAL_CONTRACT.md` §13).
//!
//! # What this module does NOT do, and why each is absent rather than faked
//!
//! | Reference function | Status here |
//! |---|---|
//! | `_umSiteBoxKm`, `_umWaterNearKm`, `_umWaterReachKm` | **ported** |
//! | `_umSiteKindFromTerrain` | **ported** |
//! | `_umInferAge` | **ported** — feeds `GrowOpts::settlement_age`, which `grow` really reads |
//! | `_umRayBoxExit`, `_umWayBearingFrom`, `_umRouteEnds` | **ported** — `site.route_ends` is a real milestone-6 input |
//! | `_umPrimaryPaths` | **ported** — `build_primaries_from_paths` is milestone 6 |
//! | `_umTerrainOrient` | **ported** — only reached on the synthetic-water path, as in the reference |
//! | `_umWaterCtx` | **ported** — `WaterCtx` is a milestone-5 `build_site` input |
//! | `_umTerrainCtx` | **ported** — `TerrainCtx` likewise |
//! | `_umPlaceContext` | **ported, minus four fields** — see below |
//! | `_umWallSpec`, `_umInferWalls` | **ported, and not here**: they live in [`crate::military`], because their first real consumer was `_civFactionAggregates`' `fortifiedFraction` (`GUI_GAP_REGISTER.md` CV-25), not this adapter. [`um_place_context`] now calls `um_wall_spec` too, exactly as `_umPlaceContext` line 22638 does, and [`UrbanContext::wall_style`]/[`UrbanContext::walls`] are its answer. The `walls: false` this adapter passed until 2026-09-02 is gone — a settlement's circuit is now the ladder's verdict on its tier, function, threat, wealth, age and command of ground |
//! | `_umHarbourScale` | **ported** ([`um_harbour_scale`]) and **fed**: [`UrbanContext::harbour_scale`] reaches [`cartalith_urban::GenOpts::harbour_scale`], and `generate()` calls `build_harbour` on both branches |
//! | `_umSiteProfile` | **ported** ([`um_site_profile`]) — it was skipped because "its consumers are the wall spec (m10), harbour/bridge validity (m9), economic districts (m13) and the Settlement Inspector — none of which exist", and three of those four now do. Its one input this port lacks, `_civPlaceDefensibility`'s wall test, is caller-resolved: see [`SiteProfileWorld::walled`] |
//! | `_umOreBearing` | **ported and reachable** ([`um_ore_bearing`]) — [`um_place_context_with`] computes it on the reference's own `specialisation === 'mining'` branch and [`run_layout`] passes it as [`cartalith_urban::GenOpts::ore_bearing`], whose reader (`assign_districts`' ore-yard rule) exists. Its sibling district input, `site.economy.specialisation`, travels the same way — see [`PlaceOverrides`], and the caller note below. Note that `cartalith_urban::site::Economy::ore_bearing` is a `bool` and the reference's `oreBearing` is a nullable **angle**; `generate`/`assign_districts` take the bearing as a separate parameter until that is corrected, so [`UrbanContext::economy`] carries presence and [`UrbanContext::ore_bearing`] carries the angle |
//! | `_umPt` | **not applicable**: a JS `[x,y]`-vs-`{x,y}` normaliser. [`Way::pts`] is typed |
//! | `_umCacheKey`, `_umCacheEvict`, `_umScheduleGenStep`, `_umModelFor`, `_umModelForNow` | **explicitly out of scope for every milestone** (scope document, "Out of scope"): an LRU plus a `setTimeout(…,0)` queue working around the browser's single thread. Caching is the caller's business; `cartalith-godot`'s GDScript side keys one layout per settlement and drops the lot on world change |
//! | `_umDrawLayout`, `_umDrawLayoutPreview`, `_umLayoutAlpha` | **out of scope for every milestone** likewise — canvas rendering, Godot's job |
//!
//! # `fortified` and `economy` are parameters now, not absences
//!
//! Both were hardcoded here until 2026-09-03 — `fortified: false`,
//! `economy: None` — with the reason given as *"this port's settlements carry
//! no traits and no specialisation"*. **That reason was true for six
//! minutes.** The hardcode landed in `be2d5f7` at 2026-08-23 19:31 and
//! `cartalith-godot`'s `civ_roster_bridge::PlaceExtrasTable` landed in
//! `e63d5d9` at 19:37 the same evening (`git log -S`, measured 2026-09-03), so
//! it stood eleven days after it stopped being true. That table carries
//! `specialisation`, `traits`, `umAge` and `umWalls` per settlement, keyed by
//! `tid`; the ED-03 place editor writes them, `project_bridge` persists them
//! across a save, and `civ_military_bridge::defences` and
//! `urban_bridge::settlement_diagnostics` both already read them into a
//! [`WallPlace`]. What was missing was not the data but a **parameter** — this
//! adapter had no way to accept it.
//!
//! [`PlaceOverrides`] is that parameter, and [`um_place_context_with`] /
//! [`settlement_layout_with`] are the entry points that take it. The
//! no-argument [`um_place_context`] and [`settlement_layout`] pass
//! `PlaceOverrides::default()`, which is every field absent — the value every
//! settlement holds in the reference before anything sets one — so their output
//! is unchanged and no golden moved.
//!
//! One `_umPlaceContext` field is still genuinely absent, because its input is:
//!
//! - **`culture`** — the reference's expression (v2.11 `_umPlaceContext`) is
//!   `culture:(typeof civFactionCulture!=='undefined'&&civFactionCulture[p.faction])||'medieval'`,
//!   and its only reader is `const profile=resolveProfile(opts.culture);` in
//!   `generate()`, where `resolveProfile(id)` is
//!   `CULTURE_PROFILES[id]||CULTURE_PROFILES.medieval`. The faction's value is
//!   a **naming** culture key (`CIV_CULTURES`: `common`, `imperial`,
//!   `highland`, `desert`, `riverlands`, `sylvan`, `maritime`), and none of
//!   those is a `CULTURE_PROFILES` key (`medieval`, `venus`) — so in the
//!   reference too, a faction's culture always resolves to `medieval`. There
//!   is no naming-culture → town-plan mapping to port (checked 2026-09-24).
//!   This port passes `None`, which `resolve_profile` also resolves to
//!   `medieval`: identical output for every culture the roster can hold,
//!   because `FactionRoster::set_field` refuses anything outside
//!   `CIV_CULTURES`. (The one input that could differ is a hand-edited save
//!   whose faction culture is literally `venus`: the reference would lay that
//!   faction out radially, and this port would not.) Since Ruling J
//!   (2026-09-23) the host picks a profile per settlement instead:
//!   `PlaceOverrides::culture`, set from the City Viewer's Town plan.
//!
//! **`harbourScale` is no longer on that list.** [`um_harbour_scale`] is
//! ported, [`UrbanContext`] carries it, and `generate()` calls `buildHarbour`.
//!
//! # Golden status — stated plainly
//!
//! The engine underneath this module ([`cartalith_urban`]) is golden-verified
//! milestone by milestone against the reference, and **as of milestone 17a so
//! is this module's core**: `tests/civ_it/golden_parity_urban_adapter.rs`, generated
//! by `cartalith-native/tools/um_block2_capture.js`, holds bit-exact captures
//! of [`um_site_box_km`], [`um_water_near_km`], [`um_water_reach_km`],
//! [`um_infer_age`], [`um_harbour_scale`], [`um_ray_box_exit`],
//! [`um_site_kind_from_terrain`], [`um_ore_bearing`] and every field of
//! [`um_site_profile`], over two synthetic worlds.
//!
//! **The blocker recorded here until 2026-09-02 was wrong, and is quoted
//! rather than quietly deleted** — it read: *"The block-2 `_um*` functions run
//! inside the host app's full civ scope (`field`, `flowField`, `civWays`,
//! `state`, `_riverNet`, `currentWaterBodies`), and the capture harness slices
//! block 4 (reference lines 28167-31103) as one contiguous unit — it has no
//! block-2 fixture, and building one is a real harness effort."* The effort is
//! real; the impossibility was not. All four of the reference's `<script>`
//! blocks evaluate in a bare `vm` context in the browser's own order given one
//! self-similar `Proxy` standing in for the DOM, and the harness's own header
//! carries the measurement.
//!
//! Two real port defects were found the moment it ran, both invisible to the
//! unit tests in [`tests`]: [`crate::slope_at`] used `f64::hypot` where the
//! reference uses `Math.hypot` (1 ulp, and `slope_n` is `f64`), and this
//! module handed [`civ_place_resource_context`] a *clamped* centre where the
//! reference passes the raw `p`. Both are documented at their fix sites.
//!
//! What is still **not** golden-verified here: [`um_place_context`],
//! [`run_layout`], [`settlement_layout`], [`um_terrain_orient`],
//! [`um_route_ends`], [`um_primary_paths`], [`um_water_ctx`] and
//! [`um_terrain_ctx`] — covered by the ordinary unit tests in [`tests`] only.
//!
//! **A divergence recorded here until 2026-09-02 is gone, by deletion rather
//! than by correction.** `run_layout` used to transliterate `generate()`'s
//! real-water market pin itself and computed its ring offsets with Rust's
//! native `ang.cos()`/`ang.sin()` where [`cartalith_urban::generate`] uses
//! `js_cos`/`js_sin` — so the two could put a market on two different points
//! from identical inputs (milestone 6 measured 1 942 and 2 160 disagreements
//! with V8 over 80 214 arguments). There is now one copy of that block, inside
//! `generate()`, and it is the `js_*` one. The block-2 rotation helpers
//! ([`um_terrain_orient`], [`um_route_ends`], [`um_primary_paths_reach`]) and the
//! pin in [`layout_from_town`] follow since 2026-12-22 (Ruling LE), held by
//! `the_town_rotation_answers_as_v8_does`.
//!
//! # `run_layout` **is** `generate()`
//!
//! [`run_layout`] builds a [`cartalith_urban::GenOpts`] out of an
//! [`UrbanContext`] and calls [`cartalith_urban::generate`]. It runs no
//! generation stage of its own, in no order of its own: every stage, and the
//! order they run in, is milestone 16's, which is golden-verified whole against
//! the reference's own `hashModel` over 29 scenarios.
//!
//! That is a deliberate reversal, and the reason is recorded because the old
//! shape looked harmless. Until 2026-09-02 this function ran a hand-ordered
//! *subset* — `buildSite`, `placeAnchors`, the market pin,
//! `buildPrimaries`/`buildPrimariesFromPaths`, `buildPlaza`, `grow`,
//! `buildBlocks`, `buildParcels` — and skipped `buildHarbour`,
//! `addRiverBridges`, `lanePass` and `removeWaterCrossings`, which the
//! reference runs *between* `buildPlaza` and `buildBlocks`. The blocks it
//! platted therefore came off a graph the reference would never have handed
//! `buildBlocks`: coarser (no lane pass) and still crossing water. Every stage
//! it skipped had existed and been golden-tested for days. A second pipeline
//! beside a verified one does not stay equivalent to it, and this one already
//! was not.
//!
//! Two consequences follow, and both are visible in [`UrbanLayout`]:
//!
//! - **`primaries` and `placed_len` are gone.** They were `buildPrimaries`' and
//!   `grow`'s own return values, and `generate()` discards both (reference
//!   lines 31021 and 31029). Recovering them would mean calling those stages a
//!   second time — and both mutate the graph, so a second call is a second
//!   town, not a second reading. [`UrbanLayout::street_len`] is
//!   `computeMetrics`' `totalLen` instead, which is the live network measured
//!   *after* the cleanup passes rather than the metres `grow` laid before them.
//! - **Nine layers arrived at once**: the wall circuit and its gates, buildings,
//!   per-parcel districts, markets, farmland, the harbour, the crossings, the
//!   civic hall and the head count. Seven are surfaced whole through this type
//!   today — walls, buildings, districts, markets, farmland, the head count
//!   ([`UrbanLayout::pop`]) and, since 2026-09-05, the crossings
//!   ([`UrbanLayout::bridges`] / [`UrbanLayout::ford`]). The harbour is
//!   surfaced as its point ([`UrbanLayout::harbour_pt`]) and, since 2026-11-14
//!   (CL-9), whole as [`UrbanLayout::harbour`] (quay, piers, mole, defence: a
//!   copy of [`cartalith_urban::HarbourWorks`], no generated value moved). The
//!   civic hall ([`cartalith_urban::Town::civic`], and the games buildings
//!   beside it) is the one layer with no field here at all, and it is still one
//!   field away on the [`cartalith_urban::Town`] this function projects from.

pub use cartalith_urban::riverbank::{RIVER_MIN_W_M, STREAM_WIDTH_M};
/// Ruling IB: the shore the City Viewer draws for a town's water raster, for `cartalith-godot`'s census dump.
pub use cartalith_urban::wallhug::drawn_town_shore;
use cartalith_urban::{
    Economy, GenOpts, TerrainCtx, WaterCtx, generate, js_hypot, js_max, js_min, js_round,
};

/// Re-exported so a caller can name the types this module's output is
/// expressed in without taking its own dependency on `cartalith-urban` —
/// `cartalith-godot` is exactly that caller (`ARCHITECTURE.md`: the boundary
/// crate depends on what it must and no more).
///
/// The list grew on 2026-09-02 with [`UrbanLayout`]'s five new layers: a
/// consumer that reads `buildings`, `wall`, `markets` or `farmland` has to be
/// able to spell their types. It grew again on 2026-09-05 with [`Bridge`] and
/// [`Ford`], for [`UrbanLayout::bridges`] / [`UrbanLayout::ford`].
pub use cartalith_urban::{
    Bridge, Building, CULTURE_PROFILES, DEFAULT_RULES, Detail, DetailGeom, Ford, Gate, Market,
    Plaza, RULES_PRESETS, Rules, Vec2, WallState, apply_plot_chaos, apply_wildness,
    resolve_profile, rules_preset,
};
/// Ruling EW's wall-gap measurement (`cartalith_urban::wallgap`), spelled here for the
/// `cartalith-godot` census, which has no direct dependency on the urban crate.
pub use cartalith_urban::wallgap;
/// What the wall hug did to a town (Ruling EW), for the same census.
pub use cartalith_urban::wallhug::HugOutcome;
/// The chartered-town line (`cartalith_urban::plaza::PLAZA_MARKET_POP`) and the
/// polygon centroid, spelled here for the same census's size classes and
/// bank sides (2026-11-15, Ruling FB's both-banks audit).
pub use cartalith_urban::{geom::poly_centroid, plaza::PLAZA_MARKET_POP};
/// PS-0's block-shape measures (`cartalith_urban::field`), for the census's
/// block audits: one definition with PS-2's closed-block test.
pub use cartalith_urban::field::{block_mabr, block_outline_corners};
/// Ruling FK item 1's "built to its water" line (`cartalith_urban::generate::HARBOUR_REACH_M`),
/// re-exported so the census counts harbours against the line the layout itself uses.
pub use cartalith_urban::generate::HARBOUR_REACH_M;
/// `PARALLEL_STREETS_SCOPE.md` PS-1's module (`cartalith_urban::field`), re-exported so
/// the census reads section 9.3's two footprint requirements from the module that
/// defines them rather than restating them.
pub use cartalith_urban::field as parallel_field;
/// The deep-plot prototype's unbuilt-ground reach (Ruling FW item 4), for the
/// census's reaches of a town laid out with `GenOpts::burgage`.
pub use cartalith_urban::burgage::UNBUILT_REACH_M as BURGAGE_UNBUILT_REACH_M;

/// `Math.atan2` and `x||0`; neither is re-exported by `cartalith-urban`, and
/// `military.rs` already takes them from `cartalith-jsmath` directly.
// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::{js_atan2, js_cos, js_log10, js_num_or_zero, js_pow, js_sin};

use std::collections::HashMap;

use crate::{
    BIOME_KEYS, CIV_RESOURCE_KEYS, NamedSettlement, ResourcePotentials, Way, WayType,
    civ_place_resource_context,
    military::{WallPlace, civ_place_defensibility, civ_relative_elevation, um_wall_spec},
};

/// `UME.SITE_WM`/`UME.SITE_HM` — the site box, in metres (reference
/// `generate()` line 30969: `const Wm=1700,Hm=1250`).
pub const SITE_WM: f64 = 1700.0;
/// The site box's height, metres: `Hm=1250` in the reference's `generate()` (see [`SITE_WM`] for
/// the line). A town is laid out in this box unless a river stretch or a bank origin grows it
/// ([`um_keep_river_box`]); it must stay equal to the reference's, since golden fixtures are built
/// on it.
pub const SITE_HM: f64 = 1250.0;

/// Where `cartalith_hydrology::trace_river_polylines` puts a cell's point inside
/// the cell: its documented output is `(col + 0.5, row + 0.5)`, the centre.
///
/// Everything else this adapter reads puts cell `c` at coordinate `c`: the
/// settlement's `placement` (the `(px, py)` every function here takes),
/// `bilin_field`'s taps, the flow/order rasters, the ways' points. So a traced
/// point must lose this half cell before it is compared with `(px, py)` or
/// carried into the town's frame; [`traced_to_cell`] does that.
const TRACED_CELL_CENTRE: f64 = 0.5;

/// A traced river point in this adapter's frame (cell `c` at `c`); see
/// [`TRACED_CELL_CENTRE`].
///
/// **Why, and the divergence it is.** The reference's `_umWaterCtx` compared
/// the traced points with `p.x`/`p.y` as they came (`_umSiteProfile` still
/// does, golden-pinned; see [`um_site_profile`]), so
/// every real river reached the town half a cell east and half a cell south of
/// where the map draws it: 1.04 km each way at 384 cells over 800 km, which put
/// seed 483920's settlement #6, whose marker the river passes through, beside
/// its river instead of on it (owner report, 2026-11-14; measured by
/// `town_river_census`). It also read the river's Strahler order one cell to the
/// south-east (`Math.round(c + 0.5)` is `c + 1`). A coordinate fix, not a
/// behaviour choice, so it carries no switch (`DECISIONS.md` section 7p); no
/// golden reaches `um_water_ctx`.
///
/// Must never be applied twice, nor to a point that is not a traced river
/// point (a way's points are already in this frame).
fn traced_to_cell(q: (f64, f64)) -> (f64, f64) {
    (q.0 - TRACED_CELL_CENTRE, q.1 - TRACED_CELL_CENTRE)
}

/// The mask/heightfield raster cell used by `_umWaterCtx`/`_umTerrainCtx`
/// (reference: `const cellM=22`), metres.
const CTX_CELL_M: f64 = 22.0;

/// `_umSiteBoxKm` (reference line 22040): the longer side of the site box in km (`1.7`). The unit the
/// water-reach thresholds are written in ([`um_water_near_km`], [`um_water_reach_km`]), so changing
/// the box moves them too.
pub fn um_site_box_km() -> f64 {
    js_max(SITE_WM, SITE_HM) / 1000.0
}

/// `_umWaterNearKm` (line 22044): how far from the settlement a water body counts as "near" for the
/// town's context, `1.25` site boxes. The `1.25` is the reference's own factor; the reference gives
/// no source for it (source not recorded). See [`um_water_reach_km`] for the grid-aware version.
pub fn um_water_near_km() -> f64 {
    um_site_box_km() * 1.25
}

/// `_umWaterReachKm` (line 22050) — the same reach, never finer than the grid
/// can express. The reference's own comment is the reason this exists at all:
/// a hardcoded km threshold below one cell "is not strict, it is
/// unsatisfiable", which is how v1.34 reported "water access: none" for
/// harbour towns.
pub fn um_water_reach_km(gw: usize, map_width_km: f64) -> f64 {
    let cell_km = map_width_km / js_max(1.0, gw as f64);
    js_max(um_water_near_km(), cell_km * 1.5)
}

/// The already-computed world state one settlement's layout is derived from.
///
/// Every field is state the pipeline already produced — this adapter derives
/// no new full-grid pass, exactly the discipline `journey_bridge.rs` records
/// for [`crate::JpWorld`]. `order`/`recv` are `Option` because
/// `WorldState::stream_order`/`channels` are: a world generated without river
/// extraction has neither, and the reference's own `_umWaterCtx` handles
/// exactly that case (`if(typeof _riverNet==='undefined'||!_riverNet)`) by
/// producing a mask with no river stem in it rather than failing.
pub struct UrbanWorld<'a> {
    pub field: &'a [f32],
    /// `flowField` — the reference tests `flow[i] > riverFlowThresh(GW,GH)`.
    pub flow: &'a [f32],
    /// `currentWaterBodies()` — 0 land, 1 ocean, 2 lake. Empty is accepted
    /// (the reference's `lakeWB` is `null` when the function is absent).
    pub water_bodies: &'a [u8],
    /// `_riverNet.order` — Strahler order. Read at one cell, for the river
    /// stem's width; `None` on a world generated without river extraction.
    pub order: Option<&'a [i16]>,
    /// `traceRiverPolylines(_riverNet.order, _riverNet.recv, GW, GH, 1)`,
    /// **hoisted out of the per-settlement path**. The reference calls it
    /// inside `_umWaterCtx`, once per settlement, and pays for that with its
    /// LRU model cache; it is a full-grid walk, and laying out a map's worth
    /// of towns would repeat it once per town for an identical answer. The
    /// call is unchanged and so is its result — only where it is made.
    /// Empty is the reference's own "no river network" case.
    pub river_polys: &'a [Vec<(f64, f64)>],
    pub gw: usize,
    pub gh: usize,
    pub sea_level: f64,
    pub map_width_km: f64,
    /// `riverFlowThresh(GW,GH)`, computed once by the caller — the same
    /// value `compute_civilisation` already computes.
    pub flow_thresh: f64,
    /// `state.tect.seed`, for `_umPlaceContext`'s per-settlement seed hash.
    pub world_seed: i32,
    /// Whether [`um_site_kind_from_terrain`] counts the **map's** river cells
    /// (`order`, the network the map draws, Ruling EX's constraint moves towns
    /// onto and [`box_water_kind`] binds a town's drawn river to) instead of
    /// the reference's flow cells (`flow > flow_thresh`) when it decides
    /// whether a town is a river town (item (c) of Ruling EX's follow-ups,
    /// 2026-11-15).
    ///
    /// **`false` is the reference** and what every golden passes; the app
    /// passes `WorldParams::urban_river_kind_map` (`true` in
    /// `cartalith-engine`'s `params::defaults`, `false` in
    /// `WorldParams::defaults`, the `DECISIONS.md` §7p split). With `order`
    /// `None` the flag changes nothing: there is no map river to read.
    pub river_kind_from_map: bool,
    /// **Ruling HN (owner, 2026-11-23): whether the map draws lake or sea at
    /// a grid point** (this adapter's frame: cell `c`'s value at `c`), so a
    /// town's lake and sea edges are the map's. The host's test, because the
    /// map's shoreline is the renderer's (the bilinear of its shore field,
    /// `cartalith-godot`'s `town_water::DrawnWater`), which this crate cannot
    /// see; the reference stamps a lake by the nearest cell, a square up to
    /// half a cell (1 km at 384 cells over 800 km) off the smooth shore the
    /// map draws.
    ///
    /// Read by `finish_water_ctx` for the town's water raster and nothing
    /// else: the sea share that names a town seaside ([`UmWater::sea_frac`],
    /// [`um_box_has_sea`]) keeps the reference's test, so no site kind, port
    /// or badge moves. **`None` is the reference** and what every golden and
    /// every world with `WorldParams::civ.bank_sites` off passes.
    pub map_water: Option<&'a (dyn Fn(f64, f64) -> bool + Sync)>,
}

/// The lowest Strahler order that counts as **the map's river** for
/// [`um_site_kind_from_terrain`] under [`UrbanWorld::river_kind_from_map`]:
/// `1`, the `min_order` every caller of
/// `cartalith_hydrology::trace_river_polylines` that builds the drawn and the
/// placement networks passes (`urban_bridge.rs`, `compute_civilisation`'s
/// river constraint, the placement audit), and which that tracer treats as
/// "every order-1 cell and up". Not a new tunable: a brook the map draws is a
/// river a town can sit on (`crate::build_river_on`'s doc says the same).
///
/// The one cell this counts and the tracer does not draw is a lone order-1
/// cell whose receiver is not a river (a one-point trace is dropped). It can
/// add one hit, which cannot make a town `river` (three hits) on its own; it
/// can turn a `coast` into `riverthrough`, which navigability treats alike
/// (`trade::place_navigability`) and [`box_water_kind`] redraws from the box.
pub const MAP_RIVER_MIN_ORDER: i16 = 1;

impl UrbanWorld<'_> {
    /// Row-major cell index into any of the grid-sized field slices.
    fn idx(&self, x: usize, y: usize) -> usize {
        y * self.gw + x
    }

    /// `bilinField` (reference, inside `_umWaterCtx`/`_umTerrainCtx`) —
    /// bilinear height at a fractional grid position, clamping each of the
    /// four taps into the grid independently, exactly as the reference does.
    pub(crate) fn bilin_field(&self, gx: f64, gy: f64) -> f64 {
        let x0 = gx.floor();
        let y0 = gy.floor();
        let fx = gx - x0;
        let fy = gy - y0;
        let clamp = |v: f64, hi: usize| -> usize {
            if v < 0.0 {
                0
            } else if v > (hi - 1) as f64 {
                hi - 1
            } else {
                v as usize
            }
        };
        let cx0 = clamp(x0, self.gw);
        let cy0 = clamp(y0, self.gh);
        let cx1 = clamp(x0 + 1.0, self.gw);
        let cy1 = clamp(y0 + 1.0, self.gh);
        let a = self.field[self.idx(cx0, cy0)] as f64;
        let b = self.field[self.idx(cx1, cy0)] as f64;
        let c = self.field[self.idx(cx0, cy1)] as f64;
        let d = self.field[self.idx(cx1, cy1)] as f64;
        a * (1.0 - fx) * (1.0 - fy) + b * fx * (1.0 - fy) + c * (1.0 - fx) * fy + d * fx * fy
    }

    /// Grid units per metre — `GW/((state.mapWidthKm||800)*1000)`.
    fn grid_per_meter(&self) -> f64 {
        self.gw as f64 / (self.map_width_km * 1000.0)
    }
}

// ------------------------------------------------------------ site kind --

/// The half-side, in grid cells, of the square [`um_site_kind_from_terrain`]
/// looks for sea and river cells in: [`um_water_reach_km`] in cells, rounded,
/// at least one (reference `_umSiteKindFromTerrain`, line 22055, the same two
/// lines). 2 at 384 cells over 800 km, 5 at 2 048.
///
/// Split out (2026-11-14) so the river constraint
/// (`crate::civ_settle_on_river`, Ruling EX) searches exactly the square the
/// proxy calls a town a river town from: the towns it moves are the ones the
/// layout would otherwise call river towns from a river beside them. The
/// arithmetic is the reference's, unchanged.
pub fn um_site_kind_radius_cells(gw: usize, map_width_km: f64) -> i64 {
    let cell_km = js_max(1e-6, map_width_km / gw as f64);
    js_max(1.0, js_round(um_water_reach_km(gw, map_width_km) / cell_km)) as i64
}

/// `_umSiteKindFromTerrain` (line 22055) — `river` | `riverthrough` | `bay` |
/// `coast` | `landlocked`.
///
/// The v1.32/v1.37 fixes are carried, not just the final expression: the
/// radius is derived from real km (so it means the same thing at every
/// resolution), and it goes through [`um_water_reach_km`], not
/// [`um_water_near_km`] — the reference's own note records that leaving this
/// one on the near-radius is why its reference world produced **zero**
/// `coast` or `bay` settlements.
///
/// **Which cells are river** (Ruling EX's follow-up (c), 2026-11-15). The
/// reference counts flow cells (`flow > flow_thresh`). With
/// [`UrbanWorld::river_kind_from_map`] set and a river network present, it
/// counts the map's river cells instead (`order >=` [`MAP_RIVER_MIN_ORDER`]),
/// so the towns this calls river towns are the towns the map draws a river
/// beside, the ones the river constraint moves onto it and the layout draws it
/// through. Measured before the change (three seeds, 2 048 cells): 8 towns
/// were `river`/`riverthrough` here from flow cells with no map river cell in
/// the square, and 15 disagreed with the drawn kind; after, 0 and 2
/// (`docs/evidence/town-river-2026-11-14/placement_audit.txt`). The sea test,
/// the three-hit rule and every other threshold are the reference's,
/// unchanged; only the river cells' source moves. Must never call a cell
/// river from flow when the switch is on and the map has a network.
pub fn um_site_kind_from_terrain(w: &UrbanWorld, px: f64, py: f64) -> &'static str {
    let r = um_site_kind_radius_cells(w.gw, w.map_width_km);
    // `Some` only when the switch is on and the world has a network; `None`
    // is the reference's flow test by control flow.
    let map_order = if w.river_kind_from_map { w.order } else { None };
    let px0 = js_round(px) as i64;
    let py0 = js_round(py) as i64;
    let mut sea_hits = 0u64;
    let mut river_hits = 0u64;
    let mut n = 0u64;
    for dy in -r..=r {
        let yy = py0 + dy;
        if yy < 0 || yy >= w.gh as i64 {
            continue;
        }
        for dx in -r..=r {
            let xx = px0 + dx;
            if xx < 0 || xx >= w.gw as i64 {
                continue;
            }
            let i = yy as usize * w.gw + xx as usize;
            n += 1;
            if (w.field[i] as f64) < w.sea_level {
                sea_hits += 1;
            } else if let Some(order) = map_order {
                // The map's river (see the doc above); `get` so a short slice
                // reads as no river rather than panicking.
                if order.get(i).is_some_and(|&o| o >= MAP_RIVER_MIN_ORDER) {
                    river_hits += 1;
                }
            } else if !w.flow.is_empty() && (w.flow[i] as f64) > w.flow_thresh {
                river_hits += 1;
            }
        }
    }
    if n == 0 {
        return "river";
    }
    let sea_frac = sea_hits as f64 / n as f64;
    if sea_frac > 0.02 {
        return if river_hits > 0 {
            "riverthrough"
        } else if sea_frac > 0.15 {
            "bay"
        } else {
            "coast"
        };
    }
    if river_hits >= 3 {
        return "river";
    }
    "landlocked"
}

/// `_umInferAge` (line 22096) — settlement age in years from population, a
/// monotone log mapping clamped to UME's accepted 30-1000 domain.
pub fn um_infer_age(pop: f64) -> f64 {
    let p = js_max(1.0, if pop.is_nan() { 0.0 } else { pop });
    js_max(30.0, js_min(1000.0, js_round(60.0 + 240.0 * js_log10(js_max(1.0, p / 100.0)))))
}

/// `_umHarbourScale` (reference lines 22146-22150) — the multiplier on the
/// harbour's built extent (quay length, pier count, mole), from the port's
/// population.
///
/// The reference's own reasoning is the reason for the exponent and is
/// carried verbatim rather than rounded off: waterfront is a ~1D measure of
/// throughput, so quay length tracks trade ~ population but **sub-linearly**
/// (a city ten times larger does not need a ten-times-longer quay), hence
/// `pow(…, 0.4)` and not a linear scale. `3000` souls is the reference point
/// that maps to `buildHarbour`'s own ~120-150 m base quay, and the `0.6..3`
/// clamp keeps a hamlet-port from being a pinprick and a metropolis-port from
/// being unbounded.
///
/// `site_kind` is [`um_site_kind_from_terrain`]'s answer; `landlocked`
/// returns `1` because no harbour is built there at all (the reference marks
/// that return "unused").
///
/// [`cartalith_urban::GenOpts::harbour_scale`] is the consumer this feeds —
/// an `Option<f64>` there, so a caller with no port passes `Some(1.0)` or
/// `None` alike. **It is wired**: [`um_place_context`] writes this value onto
/// [`UrbanContext::harbour_scale`], [`run_layout`] hands it to
/// `GenOpts::harbour_scale`, and `generate()` calls `build_harbour` on both of
/// its branches.
///
/// The note that stood here until 2026-09-03 — *"`run_layout` does not call
/// `build_harbour` at all … a wiring gap in `run_layout`"* — described the
/// hand-ordered stage subset this adapter ran before 2026-09-02, and this
/// file's own module header had said the opposite ever since. It is quoted
/// rather than quietly deleted, because a reader who acted on it would have
/// gone looking for work that was already done.
pub fn um_harbour_scale(pop: f64, site_kind: &str) -> f64 {
    if site_kind == "landlocked" {
        return 1.0;
    }
    let s = js_pow(js_max(1.0, pop) / 3000.0, 0.4);
    js_max(0.6, js_min(3.0, s))
}

// ----------------------------------------------------- routes and roads --

/// `_umRayBoxExit` (line 22156) — where a ray from the box centre in
/// direction `(dx,dy)` exits the `Wm × Hm` rectangle.
pub fn um_ray_box_exit(dx: f64, dy: f64, wm: f64, hm: f64) -> Vec2 {
    let cx = wm / 2.0;
    let cy = hm / 2.0;
    let mut t = f64::INFINITY;
    if dx > 1e-9 {
        t = js_min(t, (wm - cx) / dx);
    } else if dx < -1e-9 {
        t = js_min(t, (0.0 - cx) / dx);
    }
    if dy > 1e-9 {
        t = js_min(t, (hm - cy) / dy);
    } else if dy < -1e-9 {
        t = js_min(t, (0.0 - cy) / dy);
    }
    if !t.is_finite() || t <= 0.0 {
        t = js_min(wm, hm) / 2.0;
    }
    Vec2::new(cx + dx * t, cy + dy * t)
}

/// `_umWayBearingFrom` (line 22208) — the stable outward unit bearing of a
/// way at the end nearest the settlement, walked out until `min_dist` is
/// covered so a tiny first segment cannot give a wrong direction.
pub fn um_way_bearing_from(
    pts: &[(f64, f64)],
    from_start: bool,
    min_dist: f64,
) -> Option<(f64, f64)> {
    let n = pts.len();
    if n == 0 {
        return None;
    }
    let p0 = if from_start { pts[0] } else { pts[n - 1] };
    let mut acc = 0.0;
    let mut far: Option<(f64, f64)> = None;
    if from_start {
        for i in 1..n {
            let q = pts[i];
            acc += js_hypot(q.0 - pts[i - 1].0, q.1 - pts[i - 1].1);
            far = Some(q);
            if acc >= min_dist {
                break;
            }
        }
    } else {
        for i in (0..n - 1).rev() {
            let q = pts[i];
            acc += js_hypot(q.0 - pts[i + 1].0, q.1 - pts[i + 1].1);
            far = Some(q);
            if acc >= min_dist {
                break;
            }
        }
    }
    let far = far?;
    let dx = far.0 - p0.0;
    let dy = far.1 - p0.1;
    let len = js_hypot(dx, dy);
    if len > 1e-6 {
        Some((dx / len, dy / len))
    } else {
        None
    }
}

/// `_umRouteEnds` (line 22227) — the real approach-road directions for this
/// settlement, projected onto the site-box edge as UME `routeEnds` points.
///
/// The v0.96 fix is the load-bearing part and is carried: a way matches on
/// its **endpoint coordinate** being at the settlement, not on `aIdx`/`bIdx`,
/// because one road edge is split into several runs that all inherit the same
/// indices while only the run that truly reaches the settlement has its
/// endpoint snapped there. Matching on the indices pulled bearings from
/// interior junctions and the town's roads pointed the wrong way.
///
/// `None` when nothing connects — `build_site`'s own synthetic endpoints then
/// stand, which is the reference's behaviour, not a fallback invented here.
pub fn um_route_ends(
    ways: &[Way],
    px: f64,
    py: f64,
    gw: usize,
    wm: f64,
    hm: f64,
    orient: f64,
) -> Option<Vec<Vec2>> {
    if ways.is_empty() {
        return None;
    }
    let eps = js_max(1.0, gw as f64 / 250.0);
    let min_dist = js_max(3.0, gw as f64 / 60.0);
    let mut bearings: Vec<(f64, f64)> = Vec::new();
    for w in ways {
        // The reference also skips `w.sea`; this port keeps sea lanes in a
        // separate `SeaRoute` type that never reaches this function, so the
        // test has nothing to apply to here.
        if w.hidden || w.pts.len() < 2 {
            continue;
        }
        let a = w.pts[0];
        let b = w.pts[w.pts.len() - 1];
        if js_hypot(a.0 - px, a.1 - py) < eps
            && let Some(br) = um_way_bearing_from(&w.pts, true, min_dist)
        {
            bearings.push(br);
        }
        if js_hypot(b.0 - px, b.1 - py) < eps
            && let Some(br) = um_way_bearing_from(&w.pts, false, min_dist)
        {
            bearings.push(br);
        }
    }
    if bearings.is_empty() {
        return None;
    }
    let c = js_cos(-orient);
    let s = js_sin(-orient);
    Some(
        bearings
            .iter()
            .take(6)
            .map(|&(bdx, bdy)| {
                um_ray_box_exit(bdx * c - bdy * s, bdx * s + bdy * c, wm, hm)
            })
            .collect(),
    )
}

/// `_umPrimaryPaths` (line 22253) — the real inter-settlement roads reaching
/// this settlement, as polylines of metre **offsets** from it in the layout's
/// local frame, fed to `build_primaries_from_paths` so the town grows *around*
/// them. The transform is the exact inverse of the drawing transform, so an
/// injected road drawn back overlays the map road pixel for pixel.
///
/// The arc-length resample (every ~55 m) is the point of the function: civ way
/// vertices are kilometres apart, so a raw vertex list would give the 1.7 km
/// town box almost no points.
pub fn um_primary_paths(
    ways: &[Way],
    px: f64,
    py: f64,
    gw: usize,
    map_width_km: f64,
    orient: f64,
) -> Option<Vec<Vec<Vec2>>> {
    um_primary_paths_reach(ways, px, py, gw, map_width_km, orient, js_max(SITE_WM, SITE_HM))
}

/// [`um_primary_paths`], following each road out to `max_off_m` metres of
/// path instead of the reference box's long side: **not the reference**
/// (Ruling FN; a stretched river town's box is larger, so its roads run on to
/// its edge). With `max(SITE_WM, SITE_HM)` it is [`um_primary_paths`]
/// exactly.
pub fn um_primary_paths_reach(
    ways: &[Way],
    px: f64,
    py: f64,
    gw: usize,
    map_width_km: f64,
    orient: f64,
    max_off_m: f64,
) -> Option<Vec<Vec<Vec2>>> {
    if ways.is_empty() {
        return None;
    }
    let eps = js_max(1.0, gw as f64 / 250.0);
    let grid_per_meter = gw as f64 / (map_width_km * 1000.0);
    let step_g = js_max(1e-4, 55.0 * grid_per_meter);
    let max_g = max_off_m * grid_per_meter;
    let c = js_cos(-orient);
    let s = js_sin(-orient);
    let to_local = |gx: f64, gy: f64| -> Vec2 {
        let ox = (gx - px) / grid_per_meter;
        let oy = (gy - py) / grid_per_meter;
        Vec2::new(ox * c - oy * s, ox * s + oy * c)
    };

    let mut paths: Vec<Vec<Vec2>> = Vec::new();
    for w in ways {
        if w.hidden || w.pts.len() < 2 {
            continue;
        }
        let a = w.pts[0];
        let b = w.pts[w.pts.len() - 1];
        let seq: Vec<(f64, f64)> = if js_hypot(a.0 - px, a.1 - py) < eps {
            w.pts.clone()
        } else if js_hypot(b.0 - px, b.1 - py) < eps {
            w.pts.iter().rev().copied().collect()
        } else {
            continue;
        };

        let mut local = vec![to_local(seq[0].0, seq[0].1)];
        let mut acc = 0.0;
        let mut next_at = step_g;
        let mut stop = false;
        for i in 1..seq.len() {
            if stop {
                break;
            }
            let (ax, ay) = seq[i - 1];
            let (bx, by) = seq[i];
            let seg_len = js_hypot(bx - ax, by - ay);
            if seg_len < 1e-12 {
                continue;
            }
            while acc + seg_len >= next_at {
                let f = (next_at - acc) / seg_len;
                local.push(to_local(ax + (bx - ax) * f, ay + (by - ay) * f));
                next_at += step_g;
                if next_at > max_g {
                    stop = true;
                    break;
                }
            }
            acc += seg_len;
            if acc >= max_g {
                break;
            }
        }
        if local.len() >= 2 {
            paths.push(local);
        }
    }
    if paths.is_empty() {
        None
    } else {
        Some(paths)
    }
}

// ------------------------------------------------------------- orientation --

/// `_umTerrainOrient` (line 22170) — the rotation that lines the layout's own
/// local frame (river always west→east, sea to local +y) up with the real
/// terrain.
///
/// Only reached when [`um_water_ctx`] returns `None`: with real water present
/// the geometry is already in position and the reference bypasses this
/// entirely (`const orient = water ? 0 : _umTerrainOrient(p, site)`).
pub fn um_terrain_orient(w: &UrbanWorld, px: f64, py: f64, kind: &str) -> f64 {
    if kind == "landlocked" || w.field.is_empty() {
        return 0.0;
    }
    let r = js_max(5.0, js_round(w.gw as f64 / 96.0)) as i64;
    let px0 = js_round(px) as i64;
    let py0 = js_round(py) as i64;

    if kind == "bay" || kind == "coast" {
        let (mut sx, mut sy, mut m) = (0.0f64, 0.0f64, 0u64);
        for dy in -r..=r {
            let yy = py0 + dy;
            if yy < 0 || yy >= w.gh as i64 {
                continue;
            }
            for dx in -r..=r {
                let xx = px0 + dx;
                if xx < 0 || xx >= w.gw as i64 {
                    continue;
                }
                if (w.field[yy as usize * w.gw + xx as usize] as f64) < w.sea_level {
                    let l = {
                        let h = js_hypot(dx as f64, dy as f64);
                        if h == 0.0 { 1.0 } else { h }
                    };
                    sx += dx as f64 / l;
                    sy += dy as f64 / l;
                    m += 1;
                }
            }
        }
        if m == 0 {
            return 0.0;
        }
        let l = {
            let h = js_hypot(sx, sy);
            if h == 0.0 { 1.0 } else { h }
        };
        // R(theta) . (0,1) = the sea direction
        return js_atan2(-sx / l, sy / l);
    }

    if !w.flow.is_empty() {
        let mut cells: Vec<(f64, f64)> = Vec::new();
        let (mut mx, mut my) = (0.0f64, 0.0f64);
        for dy in -r..=r {
            let yy = py0 + dy;
            if yy < 0 || yy >= w.gh as i64 {
                continue;
            }
            for dx in -r..=r {
                let xx = px0 + dx;
                if xx < 0 || xx >= w.gw as i64 {
                    continue;
                }
                let i = yy as usize * w.gw + xx as usize;
                if (w.field[i] as f64) >= w.sea_level && (w.flow[i] as f64) > w.flow_thresh {
                    cells.push((dx as f64, dy as f64));
                    mx += dx as f64;
                    my += dy as f64;
                }
            }
        }
        let m = cells.len();
        if m >= 3 {
            mx /= m as f64;
            my /= m as f64;
            let (mut sxx, mut sxy, mut syy) = (0.0f64, 0.0f64, 0.0f64);
            for &(cx, cy) in &cells {
                let ax = cx - mx;
                let ay = cy - my;
                sxx += ax * ax;
                sxy += ax * ay;
                syy += ay * ay;
            }
            let tr = sxx + syy;
            let det = sxx * syy - sxy * sxy;
            let l1 = tr / 2.0 + js_max(0.0, tr * tr / 4.0 - det).sqrt();
            let mut vx = sxy;
            let mut vy = l1 - sxx;
            if js_hypot(vx, vy) < 1e-9 {
                vx = l1 - syy;
                vy = sxy;
            }
            if js_hypot(vx, vy) < 1e-9 {
                return 0.0;
            }
            // R(theta) . (1,0) = the river axis
            return js_atan2(vy, vx);
        }
    }
    0.0
}

// ------------------------------------------------------------ site rasters --

/// [`um_water_ctx`]'s return: the engine's own [`WaterCtx`] plus the one
/// adapter-side verdict `_umModelFor` reads off it (`ctx.water.mostlyWater`). `Clone` for [`UrbanContext`]'s.
#[derive(Clone)]
pub struct UmWater {
    pub ctx: WaterCtx,
    /// v1.00/v1.03: the settlement itself sits in open water — a mid-lake or
    /// mid-sea pin, which gets no town at all. Measured over a ~260 m disc
    /// centred on the settlement, **not** the whole box, because the box-wide
    /// test wrongly suppressed small-island towns whose surrounding sea fills
    /// the box even though the settlement is on land.
    pub mostly_water: bool,
    /// **Not the reference** (Ruling JB Q3, owner 2026-12-06): the raster cell under the box centre (the
    /// settlement's own point) is land. With [`Self::mostly_water`] it marks a settlement standing on an islet too
    /// small to clear the 90 % disc test, which [`water_refuses`] lets a layout be laid on under
    /// `UrbanContext::water_edges`; read nowhere else.
    pub centre_dry: bool,
    /// The share of the box's 22 m raster that is sea: the bilinear
    /// `field < sea_level` test this function's mask uses, minus the lake
    /// cells. Not a reference field; [`box_water_kind`] reads it, so the site
    /// kind follows the water the box really holds (Ruling EX, owner
    /// 2026-11-14).
    pub sea_frac: f64,
    /// **Not the reference** -- Ruling FK item 1 ([`um_water_ctx_with`]'s
    /// `to_sea`): the same water with the river carried on down the trunk it
    /// stopped on and to the sea, when that changes the river; `None` with
    /// `to_sea` off and wherever the river already ends at its water. A
    /// second context rather than a replacement, so the town is laid out from
    /// the river as traced first and from this one only where the harbour
    /// front's second layout is kept (`cartalith_urban::generate`).
    pub to_sea: Option<WaterCtx>,
    /// **Ruling HN**: every drawn river segment that can reach the box, as `(a, b, width)` in the town's local
    /// metres, at the width the map draws it (no margin). Empty with no drawn widths (`civ.bank_sites` off). Read by
    /// `layout_from_town`, which takes the wall's vertices off the map's own strokes: the generator tests its
    /// water (one width for the town's river, a 22 m raster for the rest), and the wall of a town at a confluence
    /// kept a spike several hundred metres into a stroke the generator's water did not cover.
    pub strokes: Vec<(Vec2, Vec2, f64)>,
    /// **Ruling IB** (owner 2026-11-28, `OUTSTANDING_WORK.md` 1a, the shore-wall staircase): the map's drawn lake and
    /// sea shore through the box, as segments in the town's local metres ([`drawn_shore`]). Empty with no host test
    /// of the map's water (`UrbanWorld::map_water`, which is `civ.bank_sites`). Read by
    /// `cartalith_urban::wallhug::settle_on_shore` (through `GenOpts::drawn_shore`), which lays a shore wall along the
    /// shore the City Viewer draws and never past this one, onto the map's water.
    pub shore: Vec<(Vec2, Vec2)>,
}

/// `_umWaterCtx` (line 22300) — the real water near the settlement, packaged
/// for `build_site` so the town's water **is** the map's water.
///
/// Two parts, both in the layout's local box frame referenced to box centre:
/// the real river centreline clipped to the town footprint, and a coarse 22 m
/// raster of all real water (sea + below-sea lakes, with the river band
/// stamped in) plus its chamfer distance transform.
///
/// The v0.99 bilinear sea test is carried and matters: at a coarse grid ~70
/// mask cells collapse onto one grid cell, so nearest-cell classification made
/// the whole town box read as one blocky land/water value. Discrete labelled
/// lakes are not interpolable and keep the nearest-cell test, exactly as the
/// reference splits it.
///
/// `None` when the settlement is effectively dry — `build_site` then keeps its
/// synthetic path.
///
/// The traced river is read through [`traced_to_cell`], unlike the reference,
/// so the town's river is the river the map draws through its cell rather than
/// one half a cell south-east of it (owner report, 2026-11-14).
///
/// **And only a river that enters the box is the town's river**, also unlike
/// the reference (Ruling EX's follow-up, owner 2026-11-14: *"per town placement
/// is critical"*). The stem search reaches `max(1.8 cells, 0.75 x the box's
/// long side)`, which at 384 cells over 800 km is 3.75 km, more than twice the
/// 1.7 km box; the reference then drew a stem lying wholly outside the town
/// as its river, with its bridge point on it. A stem that touches no part of
/// the box ([`path_touches_box`]) is dropped, so the town is laid out from the
/// water it really has, and [`box_water_kind`] calls it what it is. No golden
/// reaches this function, so no switch (`DECISIONS.md` section 7p), as for the
/// transform fix above.
pub fn um_water_ctx(w: &UrbanWorld, px: f64, py: f64) -> Option<UmWater> {
    um_water_ctx_with(w, px, py, false)
}

/// [`um_water_ctx`], and with `to_sea` (Ruling FK item 1, owner 2026-11-16:
/// *"a river-mouth town's river runs through the town to the sea"*;
/// `WorldParams::urban_harbour_front`) also [`UmWater::to_sea`]: the same
/// water with a river whose downstream end stops inside the box carried down
/// the trunk it stopped on ([`river_downstream`]) and on to a sea in the box
/// ([`river_to_sea`]), so the layout's river, its stamped band and every stage
/// that walks it reach the water the map draws the river into. `ctx` is
/// [`um_water_ctx`]'s either way; `false` is [`um_water_ctx`] by control flow,
/// the reference boundary (`DECISIONS.md` section 7p).
pub fn um_water_ctx_with(w: &UrbanWorld, px: f64, py: f64, to_sea: bool) -> Option<UmWater> {
    um_water_ctx_box(w, px, py, to_sea, SITE_WM, SITE_HM)
}

/// [`um_water_ctx_with`] over a town box of `wm` by `hm` metres centred on
/// `(px, py)` instead of the reference's [`SITE_WM`] by [`SITE_HM`]: **not the
/// reference** (Ruling FN, owner 2026-11-16: a river town stretched along its
/// river is laid out in a larger box, `cartalith_urban::stretch`). With the
/// reference's box it is [`um_water_ctx_with`] exactly; every box-sized step
/// (the stem search radius, the river clip, the raster) reads the box given.
pub fn um_water_ctx_box(w: &UrbanWorld, px: f64, py: f64, to_sea: bool, wm: f64, hm: f64) -> Option<UmWater> {
    um_water_ctx_box_smooth(w, px, py, to_sea, wm, hm, None)
}

/// How near, in grid cells, a drawn river run must pass the traced vertex the
/// town binds to for the town to follow it ([`um_water_ctx_box_smooth`]). **A
/// labelled judgement**: the drawn curve stays inside the traced cells
/// (`river_meander`'s clamp, `river_render_polyline`'s 0.5-cell tolerance), so
/// the run for the same river passes within about 0.7 of a bound vertex; a
/// second river is at least a cell away.
pub const DRAWN_BIND_CELLS: f64 = 0.75;

/// **Ruling HC item 3 / OUTSTANDING 2(c)**: how near, in grid cells, a drawn run *with a drawn
/// width* must pass for a town whose own water the map merged (`parallel_of`) to bind to it as
/// its parent. Measured on seed 483920: the 20 merged-run towns sit 1 to 2 cells from the parent's
/// drawn curve; 2.5 is the labelled ceiling above that. Only runs carrying a width qualify, so a
/// run the map does not draw at all is never taken for a parent.
pub const PARENT_BIND_CELLS: f64 = 2.5;

/// ...and never farther than this in metres, **a labelled judgement: half the town box** (`SITE_WM`
/// 1 700 m, so a parent that does not pass through the box is not the town's water). Measured: at 384
/// cells (2 083 m a cell) a one-cell bind put the river wholly outside the box and 19 river towns
/// housed under a quarter of their switch-off count (a bar of the census, over 6 allowed); at 2 048
/// cells (391 m) the same cells are inside the box. The effective bound is
/// `min(PARENT_BIND_CELLS, PARENT_BIND_M * grid_per_meter)`.
pub const PARENT_BIND_M: f64 = 850.0;

/// **Ruling HN: how much wider than the map draws it a town lays its river**,
/// metres over the whole width (half on each bank). The town measures its
/// channel from its own centreline, the drawn curve clipped to the box and
/// resampled every 8 m (`cartalith_urban::generate`'s `fine_river_path`),
/// which cuts the curve's corners by up to a metre or two, and its quay
/// stands on the waterline by design; with no margin a quay, a street's end
/// or a house's corner stood 1 to 4 m inside the map's stroke in 5 towns of
/// about 1 230 (the mid-run census of 2026-11-23). **A labelled judgement**:
/// 8 m, twice the deepest of those.
pub const DRAWN_WIDTH_MARGIN_M: f64 = 8.0;

/// **Ruling HN: how near its box centre a town's river's edge may come by the
/// river's own width**, metres. A town the host stood beside its river
/// ([`PlaceOverrides::origin`]) is 30 m off the edge the map draws there
/// (`cartalith-godot`'s `bank_site::ORIGIN_BANK_GAP_M`). The town lays its
/// river at one width, the widest the map draws it through the box, and
/// where the map draws it much wider a little way along, that one width
/// covered the town's own market and the town was not laid out at all (seed
/// 483920 #4, a capital, at 2 048 x 1 536). **A labelled judgement**: 20 m,
/// so a town at its 30 m with the 4 m margin a side
/// ([`DRAWN_WIDTH_MARGIN_M`]) is never narrowed (narrowed, its river's own
/// width goes into the 22 m raster and the bank loses its frontage: measured
/// at 30 m, the fronted share fell 6 points).
pub const BANK_CENTRE_CLEAR_M: f64 = 20.0;

/// **Ruling HN: how much wider than the map draws it a second river is
/// stamped into a town's water raster**, metres over the whole width:
/// [`DRAWN_WIDTH_MARGIN_M`], the town's own river's margin, for the same
/// reason (a street's end or a house's corner 1 to 4 m inside the stroke).
/// **Not more**: the host stands a town 30 m off every drawn river's edge
/// (`PlaceOverrides::origin`), the stamp already reaches half a 22 m cell
/// past the width, and a pad of a whole cell (tried, 2026-11-23) put the
/// town's own centre in the water on a strip between two rivers, so a
/// capital was not laid out at all (seed 483920 #4 at 2 048 x 1 536).
pub const DRAWN_STAMP_PAD_M: f64 = DRAWN_WIDTH_MARGIN_M;

/// One run of the map's drawn rivers as the town reads it (RR-T1, RR-T2).
///
/// Exists so a town's river is the river the map draws (same course, rank and width), not a
/// second, differently-drawn one. The three vectors are parallel by point; a missing `ranks` or
/// `widths` means "not supplied" and must never be filled with a plausible value (an unranked run
/// reads as a river, an unwidthed one keeps the town's own channel).
#[derive(Clone, Debug, Default)]
pub struct DrawnRiver {
    /// The run's points, grid cells, the traced frame (a cell's centre is `x + 0.5`).
    pub pts: Vec<(f64, f64)>,
    /// The map's visibility rank `u` at each point (`river_stroke::visibility_ranks`: `0` the
    /// largest river, `1` the least). Empty reads "unranked": a river, never a stream.
    pub ranks: Vec<f32>,
    /// **Ruling HM (the width half, owner 2026-11-23):** the width the map
    /// draws the run with at each point, grid cells on the ground
    /// (`river_stroke::DrawnRun::widths`, RR-1's discharge law, before a
    /// look's multiplier or a zoom's pixel floor). With it the town's river
    /// is as wide as the map's and every other drawn river in its box is
    /// water to it ([`um_water_ctx_box_smooth`]). Empty reads "no drawn
    /// width": the town's own channel, 12 to 46 m, as before the ruling.
    /// The app fills it under `WorldParams::civ.bank_sites`.
    pub widths: Vec<f32>,
}

/// The rank from which the map itself calls a river a headwater: `river_stroke::HEADWATER_U_LO`
/// (the lower half of the network by length keeps full width and tint; above it the map draws the
/// narrower headwater look). **Must equal** that constant; a test in `cartalith-godot` asserts it.
pub const STREAM_RANK_U: f32 = 0.5;

/// How far drawn run `r`'s centreline passes from `at`, grid cells, this adapter's frame (each point
/// through [`traced_to_cell`]). [`drawn_stretch`]'s junction key with [`PlaceOverrides::junction_nearest`].
/// `INFINITY` for a run of fewer than two points; must never read a width.
fn run_dist_cells(r: &DrawnRiver, at: (f64, f64)) -> f64 {
    let c = Vec2::new(at.0, at.1);
    let v = |q: (f64, f64)| {
        let p = traced_to_cell(q);
        Vec2::new(p.0, p.1)
    };
    r.pts.windows(2).map(|s| cartalith_urban::geom::dist_pt_seg(c, v(s[0]), v(s[1]))).fold(f64::INFINITY, f64::min)
}

/// The part of the drawn river that belongs to the town's bound river, clipped
/// to the box as the raw path is and in the town's local metres, or `None`
/// when no run qualifies ([`um_water_ctx_box_smooth`]). `bound` is the traced
/// vertex the town binds to (traced frame), `at` the settlement's cell. With
/// it: the map's rank at the bound point, the run's index in `runs`, and the
/// widest [`DrawnRiver::widths`] entry along the stretch, cells. `nearest`
/// ([`PlaceOverrides::junction_nearest`]) picks, among the runs that pass the
/// bound vertex, the one whose centreline runs nearest `at` before the widest
/// ([`run_dist_cells`]).
/// It must never bind a run that comes no nearer the bound vertex than
/// `bind_cells`, nor, with `need_widths`, one whose widths do not pair with its
/// points.
fn drawn_stretch(
    runs: &[DrawnRiver],
    bound: (f64, f64),
    at: (f64, f64),
    box_rad_g: f64,
    grid_to_local: &impl Fn(f64, f64) -> Vec2,
    bind_cells: f64,
    need_widths: bool,
    nearest: bool,
) -> Option<(Vec<Vec2>, f32, usize, f32)> {
    let near = |run: &[(f64, f64)]| run.iter().map(|&q| js_hypot(q.0 - bound.0, q.1 - bound.1)).enumerate().fold((0usize, f64::INFINITY), |b, (i, d)| if d < b.1 { (i, d) } else { b });
    // Ruling HN: where two drawn runs pass the bound vertex (a junction: the tributary's trace ends on
    // the trunk's own vertex), the town's river is the one the map draws wider through the box, the
    // river whose bank the town was stood on (`PlaceOverrides::origin`), not whichever is a hair
    // nearer. Bound to the tributary, a town on the trunk's bank had "its river" end in mid-trunk,
    // and the layout read the line carried on past that end as a river with two banks: capitals at
    // confluences housed 29 to 35 % of their target (seed 83744 #11 and #15 at 384 cells). The width
    // is the mean over the run's points in the box, not the width at the junction itself, where the
    // map tapers the tributary's stroke into the trunk's and the two read alike (seed 532187 #2 and
    // #9 at 2 048 cells). Runs with no drawn width (the switch off) all read `0` wide, so the
    // nearest is chosen, as before the ruling.
    let far_from = |q: (f64, f64)| {
        let c = traced_to_cell(q);
        js_hypot(c.0 - at.0, c.1 - at.1) >= box_rad_g
    };
    let mean_width = |r: &DrawnRiver| {
        let (n, sum) = r.pts.iter().zip(&r.widths).filter(|(q, _)| !far_from(**q)).fold((0usize, 0.0f64), |a, (_, w)| (a.0 + 1, a.1 + f64::from(*w)));
        if n == 0 { 0.0 } else { sum / n as f64 }
    };
    let (ri, dr, bi) = runs
        .iter()
        .enumerate()
        .filter(|(_, r)| r.pts.len() >= 2 && (!need_widths || r.widths.len() == r.pts.len()))
        .map(|(ri, r)| (ri, r, near(&r.pts)))
        .filter(|(_, _, (_, d))| *d <= bind_cells)
        // `nearest` (Ruling HN's junction rule as the host reads it, 2026-12-07): the run whose
        // centreline runs nearest the box centre first, and only then the widest. The host stood the
        // box centre off the drawn centreline nearest it (`cartalith-godot`'s `bank_site::origin_point`,
        // `StrokeIndex::nearest`, its `river_m`), so that is the river whose bank the town is on. The
        // mean width alone fails on a coarse grid, where the map draws every river at about the same
        // width in cells: the owner's 532187 #4 at 384 x 288 stood 890 m off the trunk's centreline was
        // bound to a tributary ending on the trunk (935 m away; the trunk's run carries a narrower
        // upstream branch, so its mean was the lower), laid its port and quay inside the trunk's drawn
        // water and housed 26 of 2 564. Equal distances (both runs nearest at the junction vertex itself)
        // fall through to the width, as before.
        .min_by(|a, b| {
            let near_first = if nearest { run_dist_cells(a.1, at).total_cmp(&run_dist_cells(b.1, at)) } else { std::cmp::Ordering::Equal };
            near_first.then(mean_width(b.1).total_cmp(&mean_width(a.1))).then(a.2.1.total_cmp(&b.2.1))
        })
        .map(|(ri, r, (i, _))| (ri, r, i))?;
    let rank = dr.ranks.get(bi).copied().unwrap_or(0.0);
    let run = &dr.pts;
    let pl: Vec<(f64, f64)> = run.iter().map(|&q| traced_to_cell(q)).collect();
    let far = |q: (f64, f64)| js_hypot(q.0 - at.0, q.1 - at.1) >= box_rad_g;
    let (mut lo, mut hi) = (bi, bi);
    while lo > 0 && !far(pl[lo - 1]) {
        lo -= 1;
    }
    while hi < pl.len() - 1 && !far(pl[hi + 1]) {
        hi += 1;
    }
    if hi <= lo {
        return None;
    }
    // Ruling HM: the widest the map draws this stretch, cells (`0` with no drawn width).
    let wide = dr.widths.get(lo..=hi).map_or(0.0, |w| w.iter().copied().fold(0.0f32, f32::max));
    Some((pl[lo..=hi].iter().map(|&(gx, gy)| grid_to_local(gx, gy)).collect(), rank, ri, wide))
}

/// [`um_water_ctx_box`], and with `drawn` (RR-T1, `urban_river_smooth`: the
/// polylines the map draws the rivers with, grid cells, the traced frame) the
/// real river's centreline is the stretch of the drawn run that belongs to the
/// bound river, so the town's river, its stamped band and every stage that
/// walks it share the map's one curve. Falls back to the raw traced path where
/// no run passes within [`DRAWN_BIND_CELLS`] of the bound vertex. The river
/// carried on to the sea (`to_sea`'s [`UmWater::to_sea`] context, built only
/// where the river ends in the box) keeps the raw path and its extension. `None` is [`um_water_ctx_box`] exactly.
pub fn um_water_ctx_box_smooth(w: &UrbanWorld, px: f64, py: f64, to_sea: bool, wm: f64, hm: f64, drawn: Option<&[DrawnRiver]>) -> Option<UmWater> {
    um_water_ctx_box_bind(w, px, py, to_sea, wm, hm, drawn, false)
}

/// [`um_water_ctx_box_smooth`] with `nearest` ([`PlaceOverrides::junction_nearest`]): at a junction of drawn
/// runs the town binds to the run whose centreline runs nearest its box centre before the widest
/// ([`drawn_stretch`]). `false` is [`um_water_ctx_box_smooth`] exactly; with `drawn` `None` it changes nothing.
#[allow(clippy::too_many_arguments)]
pub fn um_water_ctx_box_bind(w: &UrbanWorld, px: f64, py: f64, to_sea: bool, wm: f64, hm: f64, drawn: Option<&[DrawnRiver]>, nearest: bool) -> Option<UmWater> {
    // OUTSTANDING 2(c): a town whose box holds map sea or drawn lake or sea keeps the raw path even where a parent run could be bound
    // (measured: seed 83744's capital #6 at 384 cells, bound to a 398 m parent beside the sea, got an ungated wall run
    // over the drawn sea; the shore, not the river, decides there).
    let (u, used_parent) = um_water_ctx_box_smooth_in(w, px, py, to_sea, wm, hm, drawn, true, nearest);
    // `map_water` is the map's own drawn lake or sea (`civ.bank_sites`); sampled on a 25 x 19 lattice over the box.
    let drawn_water_in_box = || {
        w.map_water.is_some_and(|drawn| {
            let (cx, cy, gpm) = (wm / 2.0, hm / 2.0, w.grid_per_meter());
            (0..=24).any(|i| (0..=18).any(|j| drawn(px + (wm * i as f64 / 24.0 - cx) * gpm, py + (hm * j as f64 / 18.0 - cy) * gpm)))
        })
    };
    if used_parent && u.as_ref().is_some_and(|u| u.sea_frac > 0.0 || drawn_water_in_box()) {
        return um_water_ctx_box_smooth_in(w, px, py, to_sea, wm, hm, drawn, false, nearest).0;
    }
    u
}

/// [`um_water_ctx_box_smooth`]'s body; `parent_bind` allows the merged-run fallback ([`PARENT_BIND_M`]), and the second
/// value is whether that fallback was the run taken.
#[allow(clippy::too_many_arguments)]
fn um_water_ctx_box_smooth_in(w: &UrbanWorld, px: f64, py: f64, to_sea: bool, wm: f64, hm: f64, drawn: Option<&[DrawnRiver]>, parent_bind: bool, nearest: bool) -> (Option<UmWater>, bool) {
    let mut used_parent = false;
    if w.field.is_empty() {
        return (None, false);
    }
    let cx = wm / 2.0;
    let cy = hm / 2.0;
    let gpm = w.grid_per_meter();
    let local_to_grid = |lx: f64, ly: f64| (px + (lx - cx) * gpm, py + (ly - cy) * gpm);
    let grid_to_local = |gx: f64, gy: f64| Vec2::new(cx + (gx - px) / gpm, cy + (gy - py) / gpm);

    // (a) the nearest real river stem within the box. The search radius is
    // resolution-aware: at a coarse grid the whole 1.7 km box is barely one
    // cell, so a river in the adjacent cell must still be caught.
    let box_rad_g = js_max(1.8, js_max(wm, hm) * 0.75 * gpm);
    let mut river_path: Option<Vec<Vec2>> = None;
    // Ruling FK item 1: the river carried on to its sea (`UmWater::to_sea`).
    let mut river_ext: Option<Vec<Vec2>> = None;
    let mut river_width_m = 0.0f64;
    let mut river_order = 0.0f64;
    // Ruling HM: the drawn run the town's river is, so it is not also stamped as other water below.
    let mut bound_run: Option<usize> = None;
    if let Some(order) = w.order {
        let mut best: Option<(&Vec<(f64, f64)>, usize)> = None;
        let mut best_d = f64::INFINITY;
        // Every traced point goes through `traced_to_cell` first, so the search,
        // the clip, the order lookup and the town-frame path all read it in the
        // frame `(px, py)` is in (the 2026-11-14 fix; see that function).
        for pl in w.river_polys {
            for (i, &q) in pl.iter().enumerate() {
                let (qx, qy) = traced_to_cell(q);
                let d = js_hypot(qx - px, qy - py);
                if d < best_d {
                    best_d = d;
                    best = Some((pl, i));
                }
            }
        }
        if let Some((pl, bi)) = best
            && best_d < box_rad_g
        {
            // The traced polyline itself, for the junction test below.
            let traced: &Vec<(f64, f64)> = pl;
            {
                let pl: Vec<(f64, f64)> = pl.iter().map(|&q| traced_to_cell(q)).collect();
                let mut lo = bi;
                let mut hi = bi;
                while lo > 0 && js_hypot(pl[lo - 1].0 - px, pl[lo - 1].1 - py) < box_rad_g {
                    lo -= 1;
                }
                while hi < pl.len() - 1 && js_hypot(pl[hi + 1].0 - px, pl[hi + 1].1 - py) < box_rad_g
                {
                    hi += 1;
                }
                if hi - lo + 1 >= 2 {
                    let ox = js_round(pl[bi].0) as i64;
                    let oy = js_round(pl[bi].1) as i64;
                    let raw = if ox >= 0 && oy >= 0 && ox < w.gw as i64 && oy < w.gh as i64 {
                        order[oy as usize * w.gw + ox as usize] as f64
                    } else {
                        0.0
                    };
                    // `|| 1` — order 0 (or a lookup off the grid) reads as 1.
                    let local: Vec<Vec2> = pl[lo..=hi].iter().map(|&(gx, gy)| grid_to_local(gx, gy)).collect();
                    // Ruling FK item 1 (`to_sea`): a river whose traced end
                    // (`hi` is the polyline's last point: the trace runs
                    // downstream) stops in the box is carried on: down the
                    // trunk it joins where it stopped on one
                    // ([`river_downstream`]), and to the sea where it ends
                    // short of it ([`river_to_sea`]).
                    let mut ext = local.clone();
                    if to_sea && hi == pl.len() - 1 {
                        let chain = river_downstream(w, traced, &mut ext, &grid_to_local, |q| js_hypot(q.0 - px, q.1 - py) < box_rad_g);
                        // Only from the river's real end: not a junction, and not
                        // where the search radius cut the trunk (on a fine grid
                        // the last point inside the radius can stand inside the
                        // box, and the river runs on past it).
                        let own = chain[chain.len() - 1];
                        let (ex, ey) = traced_to_cell(own[own.len() - 1]);
                        let at_end = ext.last().is_some_and(|e| e.dist(grid_to_local(ex, ey)) < 1e-6);
                        if at_end && junction_trunk(w, &chain, (ex, ey)).is_none() {
                            river_to_sea(w, &local_to_grid, &mut ext, wm, hm);
                        }
                    }
                    // Not the reference: a river that never enters the town box
                    // is not the town's river (see this function's doc).
                    if path_touches_box(&local, wm, hm) {
                        river_order = if raw == 0.0 { 1.0 } else { raw };
                        river_width_m = js_max(12.0, js_min(46.0, 10.0 + river_order * 7.0));
                        let raw_len = local.len();
                        if ext.len() != raw_len {
                            river_ext = Some(ext);
                        }
                        // RR-T1: the map's own drawn curve in place of the raw trace.
                        // RR-T2 (Ruling HE): where the map draws the run in the headwater class (rank at or
                        // above `STREAM_RANK_U`), the watercourse is a stream: laid at `STREAM_WIDTH_M`,
                        // never at a river's width.
                        let local = match drawn {
                            Some(runs) => match drawn_stretch(runs, traced[bi], (px, py), box_rad_g, &grid_to_local, DRAWN_BIND_CELLS, false, nearest)
                                // The map merged this water into a heavier neighbour (`parallel_of`): bind to the
                                // parent's drawn run, which is where the water is drawn (OUTSTANDING 2(c)).
                                .or_else(|| {
                                    let p = if parent_bind { drawn_stretch(runs, traced[bi], (px, py), box_rad_g, &grid_to_local, js_min(PARENT_BIND_CELLS, PARENT_BIND_M * gpm), true, nearest) } else { None };
                                    used_parent = p.is_some();
                                    p
                                })
                            {
                                Some((l, rank, ri, wide)) => {
                                    // OUTSTANDING 2(a): the river carried on to its sea starts on the same curve.
                                    // Only where the drawn stretch ends where the raw trace ended: a parent run
                                    // that runs on past the raw end (a merged tributary met on its trunk) already
                                    // carries the water downstream, and the raw tail spliced on would double back
                                    // along it (measured: 178 degree turns at seed 483920 towns #22, #24, #74).
                                    if let Some(e) = river_ext.take() {
                                        let gap = l.last().zip(e.get(raw_len - 1)).map_or(f64::INFINITY, |(a, b)| a.dist(*b));
                                        if gap <= DRAWN_BIND_CELLS / gpm {
                                            let mut e = e;
                                            let mut tail = e.split_off(raw_len);
                                            // OUTSTANDING 2 (2026-12-05): the drawn curve can run on past the raw
                                            // end by less than the gap (the map draws the mouth into the sea), and
                                            // the tail starts at the raw end, so its first points lie behind the
                                            // curve's end and the river doubled back on itself (measured: 180 degree
                                            // turns at seed 483920 towns #61 and #223 at 384 cells). The tail joins
                                            // at its first point that runs on forward from the curve's last step and
                                            // at least a raster cell past its end (the reach's own step,
                                            // `river_to_sea`): a point 2 m ahead left a 2 m jog read as two 40 degree
                                            // corners at #223.
                                            if let [.., p, q] = l.as_slice() {
                                                let lead = tail.iter().take_while(|t| (t.x - q.x) * (q.x - p.x) + (t.y - q.y) * (q.y - p.y) <= 0.0 || t.dist(*q) < CTX_CELL_M).count();
                                                tail.drain(..lead);
                                            }
                                            river_ext = Some(l.iter().copied().chain(tail).collect());
                                        } else if !used_parent {
                                            // As before this change: the raw reach to the sea beside the drawn curve (a
                                            // measured regression at seed 83744's capital #6 when it was dropped here).
                                            river_ext = Some(e);
                                        }
                                        // A parent-bound town's water is the parent's: no raw reach to the sea beside it.
                                    }
                                    // `!(rank < ..)`: a NaN rank (a run with no discharge reading) is a stream too.
                                    if !(rank < STREAM_RANK_U) {
                                        river_width_m = STREAM_WIDTH_M;
                                    }
                                    // Ruling HM (the width half): never narrower than the map draws
                                    // it, so no house stands on the map's water. `wide` is `0` with
                                    // no drawn width, which leaves the channel above.
                                    // Ruling HN: and [`DRAWN_WIDTH_MARGIN_M`] wider, where the map
                                    // draws it at all.
                                    river_width_m = js_max(river_width_m, if wide > 0.0 { f64::from(wide) / gpm + DRAWN_WIDTH_MARGIN_M } else { 0.0 });
                                    // Ruling HN: but never so wide that the box centre, stood beside
                                    // the river by the host, is in it ([`BANK_CENTRE_CLEAR_M`]); the
                                    // stretches the map draws wider than that are stamped below.
                                    let d0 = l.windows(2).map(|s| cartalith_urban::geom::dist_pt_seg(Vec2::new(cx, cy), s[0], s[1])).fold(f64::INFINITY, f64::min);
                                    if wide > 0.0 && d0 > TOWN_CHANNEL_MAX_M / 2.0 + BANK_CENTRE_CLEAR_M && river_width_m / 2.0 > d0 - BANK_CENTRE_CLEAR_M {
                                        river_width_m = 2.0 * (d0 - BANK_CENTRE_CLEAR_M);
                                    }
                                    bound_run = Some(ri);
                                    l
                                }
                                // No run near, not even a parent: raw path, river width (the map does not draw
                                // this water at all; measured 4 towns of the census worlds).
                                None => local,
                            },
                            None => local,
                        };
                        river_path = Some(local);
                    }
                }
            }
        }
    }
    // Ruling HM (the width half): every other river the map draws through the box, at its
    // drawn width, as water the town cannot build on (a tributary, a second river, the trunk
    // of a stream the map merged). Only runs that carry a width. The town's own river is its
    // channel above and is left out of `other`; it is kept in `all` for the river carried to
    // the sea, whose channel follows the raw trace and can lie off the drawn curve.
    let (mut other, mut all): (Vec<(Vec<Vec2>, f64)>, Vec<(Vec<Vec2>, f64)>) = (Vec::new(), Vec::new());
    // Ruling HN: the same segments at the width the map draws them, for `UmWater::strokes`.
    let mut strokes: Vec<(Vec2, Vec2, f64)> = Vec::new();
    for (ri, r) in drawn.unwrap_or(&[]).iter().enumerate() {
        if r.widths.len() != r.pts.len() {
            continue;
        }
        for (k, seg) in r.pts.windows(2).enumerate() {
            let (a, b) = (traced_to_cell(seg[0]), traced_to_cell(seg[1]));
            let (la, lb) = (grid_to_local(a.0, a.1), grid_to_local(b.0, b.1));
            // Ruling HN: padded by [`DRAWN_STAMP_PAD_M`], so no dry raster cell reaches into the stroke.
            let wd = f64::from(r.widths[k].max(r.widths[k + 1])) / gpm + DRAWN_STAMP_PAD_M;
            // Kept when the segment's band can reach the box.
            let out = |lo: f64, hi: f64, top: f64| hi < -wd || lo > top + wd;
            if !out(la.x.min(lb.x), la.x.max(lb.x), wm) && !out(la.y.min(lb.y), la.y.max(lb.y), hm) {
                all.push((vec![la, lb], wd));
                strokes.push((la, lb, wd - DRAWN_STAMP_PAD_M));
                // The town's own river is its channel, except a stretch the map draws wider than
                // that channel (Ruling HN: the channel is held off the box centre, above).
                if Some(ri) != bound_run || wd - DRAWN_STAMP_PAD_M + DRAWN_WIDTH_MARGIN_M > river_width_m {
                    other.push((vec![la, lb], wd));
                }
            }
        }
    }
    // Ruling FK item 1: the river carried on, as a second context.
    let to_sea = river_ext.and_then(|ext| finish_water_ctx(w, &local_to_grid, Some(ext), river_width_m, river_order, wm, hm, &all)).map(|u| u.ctx);
    (finish_water_ctx(w, &local_to_grid, river_path, river_width_m, river_order, wm, hm, &other).map(|u| UmWater { to_sea, strokes, ..u }), used_parent)
}

/// **Not the reference** -- Ruling FK item 1: carries a river `local` (local
/// box metres, downstream last) whose traced polyline `traced` stops on a
/// trunk ([`junction_trunk`]) on down that trunk: the trunk's points from the
/// junction onward, while `inside` (the caller's search radius, in the cell
/// frame) accepts them, appended through `to_local`. Repeated at the trunk's
/// own end when that is a junction too, at most [`RIVER_DOWNSTREAM_HOPS`]
/// times. Returns every polyline followed, `traced` first, so the caller can
/// tell whether the last one's end is the river's real end.
///
/// Why: a coarse trace stops a tributary on the trunk it joins, and the
/// river-stem search gives a town at a confluence the tributary, whose last
/// point is the town's own cell: the town drew a river ending at its market
/// with the trunk, the larger river, missing (912345 #144 and 246371 #92 at
/// 384 x 288 in this change's census). Must never reorder or drop a traced
/// point, nor follow a trunk past `inside`.
fn river_downstream<'a>(
    w: &UrbanWorld<'a>,
    traced: &'a Vec<(f64, f64)>,
    local: &mut Vec<Vec2>,
    to_local: &impl Fn(f64, f64) -> Vec2,
    inside: impl Fn((f64, f64)) -> bool,
) -> Vec<&'a Vec<(f64, f64)>> {
    let mut chain: Vec<&'a Vec<(f64, f64)>> = vec![traced];
    for _ in 0..RIVER_DOWNSTREAM_HOPS {
        let own = chain[chain.len() - 1];
        let end = traced_to_cell(own[own.len() - 1]);
        if !inside(end) {
            break;
        }
        let Some((d, trunk, k)) = junction_trunk(w, &chain, end) else { break };
        // The junction point itself, when it is the end's own cell, is already drawn.
        let from = if d < 1e-9 { k + 1 } else { k };
        let mut took = false;
        for &q in &trunk[from..] {
            let c = traced_to_cell(q);
            if !inside(c) {
                break;
            }
            local.push(to_local(c.0, c.1));
            took = true;
        }
        chain.push(trunk);
        if !took || !inside(traced_to_cell(trunk[trunk.len() - 1])) {
            break;
        }
    }
    chain
}

/// How many junctions [`river_downstream`] follows a river through, at most:
/// a labelled judgement, enough for a tributary that meets a trunk that meets
/// another inside one town's search radius (a few cells), and a bound on the
/// walk.
const RIVER_DOWNSTREAM_HOPS: usize = 3;

/// The trunk a traced river ending at `end` (cell frame) stopped on, as
/// `(distance in cells, polyline, index)`, or `None` when the end is the
/// river's own end (a mouth). The trunk point is another polyline's point
/// (not one in `skip`, the rivers already followed, and not that polyline's
/// own last point, so two rivers reaching the sea side by side are both
/// mouths) within [`RIVER_JUNCTION_CELLS`] of the end and no higher than it
/// (`field` at the two cells: water runs down to its receiver, and a parallel
/// tributary's upstream cell beside the end is higher). Nearest first; ties go
/// to the earlier polyline and point. Why it is a junction:
/// `trace_river_polylines` walks downstream until it leaves the channel
/// network or meets a cell already traced, so a stem that stops on, or one
/// cell short of, a lower traced cell stopped on a trunk.
fn junction_trunk<'a>(w: &UrbanWorld<'a>, skip: &[&Vec<(f64, f64)>], end: (f64, f64)) -> Option<(f64, &'a Vec<(f64, f64)>, usize)> {
    let height = |c: (f64, f64)| {
        let (x, y) = (js_round(c.0), js_round(c.1));
        if x < 0.0 || y < 0.0 || x >= w.gw as f64 || y >= w.gh as f64 {
            return f64::INFINITY;
        }
        w.field.get(y as usize * w.gw + x as usize).map_or(f64::INFINITY, |&h| h as f64)
    };
    let h_end = height(end);
    let mut best: Option<(f64, &'a Vec<(f64, f64)>, usize)> = None;
    for pl in w.river_polys {
        if skip.iter().any(|s| std::ptr::eq(*s, pl)) {
            continue;
        }
        for (k, &q) in pl.iter().enumerate().take(pl.len().saturating_sub(1)) {
            let c = traced_to_cell(q);
            let d = js_hypot(c.0 - end.0, c.1 - end.1);
            if d <= RIVER_JUNCTION_CELLS && best.is_none_or(|(bd, _, _)| d < bd) && height(c) <= h_end {
                best = Some((d, pl, k));
            }
        }
    }
    best
}

/// Whether a river ending at cell `end` stopped on a trunk ([`junction_trunk`],
/// skipping every traced river whose own last point is that cell), for the
/// census (`town_river_census.rs::harbour_front_audit`), so it classifies a
/// layout river's end by the adapter's own rule. Reads nothing else.
pub fn um_river_ends_on_trunk(w: &UrbanWorld, end: (f64, f64)) -> bool {
    let own: Vec<&Vec<(f64, f64)>> = w
        .river_polys
        .iter()
        .filter(|pl| pl.last().is_some_and(|&q| {
            let c = traced_to_cell(q);
            js_hypot(c.0 - end.0, c.1 - end.1) < 1e-6
        }))
        .collect();
    junction_trunk(w, &own, end).is_some()
}

/// How near, in grid cells, another traced river's point must lie to a
/// river's last point for [`junction_trunk`] to call it a junction: an
/// 8-connected neighbour (a diagonal is 1.414 cells) or the same cell, which
/// is what a downstream trace that stops on, or beside, a trunk leaves.
const RIVER_JUNCTION_CELLS: f64 = 1.5;

/// **Not the reference** -- Ruling FK item 1 (owner, 2026-11-16): carries the
/// river `path` (local box metres, downstream last) on to the sea when its
/// last point stands inside the town box, the box holds sea (more than
/// [`BOX_SEA_FRAC`] of its 22 m raster, the harbour badge's test), no open
/// water (sea or lake) lies within half a raster cell of that point, and no
/// lake cell is nearer to it than the nearest sea cell.
///
/// The river is extended in a straight line from its last point to the centre
/// of the nearest sea cell of the box's raster (sea as `finish_water_ctx`
/// counts it: the bilinear `field < sea_level` test, lakes excluded), a point
/// every raster cell, plus one more cell beyond it so the channel opens into
/// the sea rather than ending at its edge. The line is dry up to the sea cell:
/// no sea cell is nearer to the river's end. Why: at a coarse map grid a river
/// traced cell to cell ends at the last land cell's centre, up to a cell
/// (2 km at 384 x 288) short of the coast the map paints it into, so a town
/// laid out at a river mouth drew a river that stopped at its market with dry
/// land between it and the sea (`cfa1cf0d`'s frames, 483920 154:136).
///
/// Leaves `path` unchanged in every other case. Must never shorten or reorder
/// the traced river, and never extend it toward a lake.
fn river_to_sea(w: &UrbanWorld, local_to_grid: &impl Fn(f64, f64) -> (f64, f64), path: &mut Vec<Vec2>, wm: f64, hm: f64) {
    let Some(&end) = path.last() else { return };
    if end.x < 0.0 || end.y < 0.0 || end.x > wm || end.y > hm {
        return;
    }
    let cell_m = CTX_CELL_M;
    let mw = js_max(8.0, js_round(wm / cell_m)) as usize;
    let mh = js_max(8.0, js_round(hm / cell_m)) as usize;
    let mut sea_cells = 0usize;
    let mut nearest_sea: Option<(f64, Vec2)> = None;
    let mut nearest_open = f64::INFINITY;
    for j in 0..mh {
        for i in 0..mw {
            let c = Vec2::new((i as f64 + 0.5) * cell_m, (j as f64 + 0.5) * cell_m);
            let (gx, gy) = local_to_grid(c.x, c.y);
            if gx < 0.0 || gx >= w.gw as f64 || gy < 0.0 || gy >= w.gh as f64 {
                continue;
            }
            let lake = !w.water_bodies.is_empty() && w.water_bodies.get(js_round(gy) as usize * w.gw + js_round(gx) as usize).copied() == Some(2);
            let sea = !lake && w.bilin_field(gx, gy) < w.sea_level;
            if !(sea || lake) {
                continue;
            }
            let d = js_hypot(c.x - end.x, c.y - end.y);
            nearest_open = nearest_open.min(d);
            if sea {
                sea_cells += 1;
                if nearest_sea.is_none_or(|(bd, _)| d < bd) {
                    nearest_sea = Some((d, c));
                }
            }
        }
    }
    let Some((d, target)) = nearest_sea else { return };
    // No seaside box, the river already at its water, or a lake nearer than
    // the sea (the river feeds the lake; never carried through it).
    if sea_cells as f64 / (mw * mh) as f64 <= BOX_SEA_FRAC || nearest_open <= cell_m / 2.0 || nearest_open < d {
        return;
    }
    let (dx, dy) = ((target.x - end.x) / d, (target.y - end.y) / d);
    let steps = (d / cell_m).ceil().max(1.0) as usize;
    for k in 1..=steps {
        let t = d * k as f64 / steps as f64;
        path.push(Vec2::new(end.x + dx * t, end.y + dy * t));
    }
    path.push(Vec2::new(target.x + dx * cell_m, target.y + dy * cell_m));
}

/// Whether polyline `path` (local box metres) touches the town box
/// `[0, wm] x [0, hm]`: any segment with a point inside it (Liang-Barsky
/// clipping per segment). A one-point path is tested as its point. Used by
/// [`um_water_ctx`] to keep a river stem only when it enters the town.
fn path_touches_box(path: &[Vec2], wm: f64, hm: f64) -> bool {
    let hits = |a: Vec2, b: Vec2| -> bool {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        for (p, q) in [(-dx, a.x), (dx, wm - a.x), (-dy, a.y), (dy, hm - a.y)] {
            if p == 0.0 {
                if q < 0.0 {
                    return false;
                }
            } else {
                let r = q / p;
                if p < 0.0 {
                    t0 = t0.max(r);
                } else {
                    t1 = t1.min(r);
                }
                if t0 > t1 {
                    return false;
                }
            }
        }
        true
    };
    match path.len() {
        0 => false,
        1 => hits(path[0], path[0]),
        _ => path.windows(2).any(|s| hits(s[0], s[1])),
    }
}

/// The share of the box raster that must be sea before the box counts as
/// holding sea, for [`box_water_kind`]: the reference's own `sea_frac > 0.02`
/// in [`um_site_kind_from_terrain`] (the line between `landlocked` and
/// `coast`), applied to the box instead of the proxy's wider square. Keeps a
/// one-pixel sliver of sea in a corner from turning an inland town coastal.
const BOX_SEA_FRAC: f64 = 0.02;

/// Whether the town box centred on grid point `(px, py)` holds sea: the share
/// of its 22 m raster that is sea is above [`BOX_SEA_FRAC`], counted exactly
/// as [`um_water_ctx`] counts [`UmWater::sea_frac`] (the bilinear
/// `field < sea_level` test, minus the nearest-cell lake cells, cells off the
/// grid skipped), so a town this calls seaside is one the layout draws a coast
/// for. `water_bodies` is the `0 land / 1 ocean / 2 lake` classification;
/// empty reads as no lakes, as there.
///
/// What it is for (Ruling FF item 6, owner 2026-11-15): the harbour badge
/// (`SettlementPlacement::coastal`, also port and sea-lane eligibility) only
/// with sea in the town box. `civ_is_coastal`'s 12.5 km reach badged river
/// towns a cell or two up from the sea whose box has none (9 of 699 at 384 and
/// 7 of 720 at 2 048, `town_river_census.rs::town_placement_audit`). Must never
/// disagree with [`um_water_ctx`]'s own count; its unit test compares the two.
#[allow(clippy::too_many_arguments)]
pub fn um_box_has_sea(field: &[f32], water_bodies: &[u8], gw: usize, gh: usize, sea_level: f64, map_width_km: f64, px: f64, py: f64) -> bool {
    if field.is_empty() || gw == 0 || gh == 0 {
        return false;
    }
    // Only the fields `bilin_field` and the frame read; the rest is inert.
    let w = UrbanWorld {
        field,
        flow: &[],
        water_bodies,
        order: None,
        river_polys: &[],
        gw,
        gh,
        sea_level,
        map_width_km,
        flow_thresh: 0.0,
        world_seed: 0,
        river_kind_from_map: false,
        map_water: None,
    };
    let (wm, hm) = (SITE_WM, SITE_HM);
    let (cx, cy) = (wm / 2.0, hm / 2.0);
    let gpm = w.grid_per_meter();
    let cell_m = CTX_CELL_M;
    let mw = js_max(8.0, js_round(wm / cell_m)) as usize;
    let mh = js_max(8.0, js_round(hm / cell_m)) as usize;
    let mut sea_cells = 0u64;
    for j in 0..mh {
        for i in 0..mw {
            let gx = px + ((i as f64 + 0.5) * cell_m - cx) * gpm;
            let gy = py + ((j as f64 + 0.5) * cell_m - cy) * gpm;
            if gx < 0.0 || gx >= gw as f64 || gy < 0.0 || gy >= gh as f64 {
                continue;
            }
            let lake = !water_bodies.is_empty() && water_bodies.get(js_round(gy) as usize * gw + js_round(gx) as usize).copied() == Some(2);
            if !lake && w.bilin_field(gx, gy) < sea_level {
                sea_cells += 1;
            }
        }
    }
    sea_cells as f64 / (mw * mh) as f64 > BOX_SEA_FRAC
}

/// The site kind a town is laid out as: the proxy's verdict `kind`
/// ([`um_site_kind_from_terrain`]) where the town box's real water agrees with
/// it, and the box's water where it does not (Ruling EX and its follow-up,
/// owner 2026-11-14).
///
/// **Why.** The proxy calls a town `river`/`riverthrough`/`coast`/`bay` from
/// river cells (flow cells in the reference, the map's river cells with
/// [`UrbanWorld::river_kind_from_map`]) and sea cells up to [`um_site_kind_radius_cells`] away (two cells,
/// 4 km, at 384 cells over 800 km; five, 2 km, at 2 048), while the box is
/// 1.7 x 1.25 km. When the box holds none of that water, `build_site`
/// (reference `buildSite`) **invents** it: a synthetic river through the
/// middle, or a synthetic shoreline. That was the owner's report of 2026-11-14
/// (*"The river passes below it. It's not on the river."*): seed 483920's
/// settlement #6 at 384 x 288 was laid out `riverthrough` with a 60-point
/// invented river. The follow-up asked that the kind and the box agree both
/// ways, so a town is never `river` unless its own box holds the map's river:
///
/// | box holds (`water`) | proxy `river`/`riverthrough` | proxy `coast`/`bay` | proxy `landlocked` |
/// |---|---|---|---|
/// | river and sea | kept | `riverthrough` | `riverthrough` |
/// | river only | kept | `river` | `river` |
/// | sea only | `coast` | kept | `coast` |
/// | neither (dry, or a lake) | `landlocked` | `landlocked` | kept |
///
/// "River" is [`UmWater`]'s real river path, which [`um_water_ctx`] keeps only
/// when it enters the box; "sea" is [`UmWater::sea_frac`] above
/// [`BOX_SEA_FRAC`]. A lake is not sea: a lakeside town keeps `landlocked`,
/// and its shore is still drawn from the mask.
///
/// Unchanged: a world with no river network (`order` `None`) or no field,
/// where the reference's synthetic water is the only water there is. No golden
/// reaches this function (`um_place_context` is unit-tested only;
/// `cartalith-urban`'s goldens pass their own kinds), so no switch
/// (`DECISIONS.md` section 7p). Must never call a town `river` without the
/// map's river in its box, nor `coast` or `bay` without sea in it.
fn box_water_kind(w: &UrbanWorld, kind: &'static str, water: Option<&UmWater>) -> &'static str {
    if w.order.is_none() || w.field.is_empty() {
        return kind;
    }
    let river = water.is_some_and(|u| u.ctx.has_real_river_path());
    let sea = water.is_some_and(|u| u.sea_frac > BOX_SEA_FRAC);
    let river_kind = kind == "river" || kind == "riverthrough";
    match (river, sea) {
        (true, _) if river_kind => kind,
        (true, true) => "riverthrough",
        (true, false) => "river",
        (false, true) if kind == "coast" || kind == "bay" => kind,
        (false, true) => "coast",
        (false, false) => "landlocked",
    }
}

/// **Ruling HN: where in a water-raster cell the map's drawn water is asked
/// for** ([`UrbanWorld::map_water`]), as fractions of the cell: the centre
/// and the four corners. A cell is water when any of them is, so every point
/// of a cell the raster calls dry lies between dry taps at most a cell
/// (22 m) apart, while the map's shoreline is the zero line of a bilinear
/// over grid cells hundreds of metres wide and cannot wriggle between them.
/// **A labelled judgement** for the corners (the centre is the reference's
/// own sample).
pub const MAP_WATER_TAPS: [(f64, f64); 5] = [(0.5, 0.5), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

/// **The reference's river-band stamp**: marks in `mask` (`mw` x `mh` cells of `cell_m` metres, row-major) every cell
/// whose centre lies within half `width_m` plus half a cell of a cell walked along the polyline `rp` (local metres),
/// adding each newly marked cell to `water_cells`, and returns how many window cells it visited (a cost measure for
/// the test, not a result). Must never walk a window cell outside the raster: the window is clipped before it is
/// walked, which changes no mask cell (an outside cell was always skipped) and bounds a step's cost by `mw * mh`
/// however wide the band is (the 004 hang report, 2026-11-30: at 40 075 km a drawn river is kilometres wide and an
/// unclipped window cost (width / cell)^2 a step, 28 to 40 s for one town on seed 123).
fn stamp_band(mask: &mut [u8], water_cells: &mut u64, mw: usize, mh: usize, cell_m: f64, rp: &[Vec2], width_m: f64) -> u64 {
    let mut visited = 0u64;
    let rw = width_m / 2.0 + cell_m * 0.5;
    let rr = (rw / cell_m).ceil() as i64;
    for k in 0..rp.len().saturating_sub(1) {
        let a = rp[k];
        let b = rp[k + 1];
        let steps = js_max(1.0, (js_hypot(b.x - a.x, b.y - a.y) / cell_m).ceil()) as i64;
        for s in 0..=steps {
            let t = s as f64 / steps as f64;
            let ci = ((a.x + (b.x - a.x) * t) / cell_m).floor() as i64;
            let cj = ((a.y + (b.y - a.y) * t) / cell_m).floor() as i64;
            // The window is clipped to the raster before it is walked (the 004 hang report, 2026-11-30): a cell
            // outside `0..mw` x `0..mh` is skipped by the test below, so clipping drops only iterations that
            // changed nothing. Unclipped, a stroke of width W metres cost (W / 22 m)^2 a step wherever the box
            // is a few dozen cells wide: at 40 075 km a drawn river is kilometres wide, and one town's context
            // took 28 to 40 s (seed 123, town 26).
            for dj in (-rr).max(-cj)..=rr.min(mh as i64 - 1 - cj) {
                for di in (-rr).max(-ci)..=rr.min(mw as i64 - 1 - ci) {
                    visited += 1;
                    let ii = ci + di;
                    let jj = cj + dj;
                    if ii >= 0
                        && ii < mw as i64
                        && jj >= 0
                        && jj < mh as i64
                        && ((di * di + dj * dj) as f64) * cell_m * cell_m <= rw * rw
                        && mask[jj as usize * mw + ii as usize] == 0
                    {
                        mask[jj as usize * mw + ii as usize] = 1;
                        *water_cells += 1;
                    }
                }
            }
        }
    }
    visited
}

/// Part (b) of `_umWaterCtx`: the local sea/lake mask, the river-band stamp,
/// the chamfer distance transform, and the open-water verdict. Split out only
/// so the river-stem search above can return through one path.
/// `1.41421` below is the reference's own five-digit literal, not `SQRT_2`:
/// this raster is `build_site`'s `riverDist` input, and silently improving the
/// diagonal chamfer cost would change every distance the engine reads off it.
/// `cartalith-urban`'s own `site/tests/golden.rs` carries the same `allow` for
/// the same reason.
#[allow(clippy::approx_constant)]
fn finish_water_ctx(
    w: &UrbanWorld,
    local_to_grid: impl Fn(f64, f64) -> (f64, f64),
    river_path: Option<Vec<Vec2>>,
    river_width_m: f64,
    river_order: f64,
    wm: f64,
    hm: f64,
    other: &[(Vec<Vec2>, f64)],
) -> Option<UmWater> {
    let cell_m = CTX_CELL_M;
    let mw = js_max(8.0, js_round(wm / cell_m)) as usize;
    let mh = js_max(8.0, js_round(hm / cell_m)) as usize;
    let mut mask = vec![0u8; mw * mh];
    let mut water_cells = 0u64;
    // Sea only, for `UmWater::sea_frac`.
    let mut sea_cells = 0u64;

    for j in 0..mh {
        for i in 0..mw {
            let (gx, gy) = local_to_grid((i as f64 + 0.5) * cell_m, (j as f64 + 0.5) * cell_m);
            if gx < 0.0 || gx >= w.gw as f64 || gy < 0.0 || gy >= w.gh as f64 {
                continue;
            }
            let lake = if w.water_bodies.is_empty() {
                false
            } else {
                let gi = js_round(gy) as usize * w.gw + js_round(gx) as usize;
                w.water_bodies.get(gi).copied() == Some(2)
            };
            let sea_here = w.bilin_field(gx, gy) < w.sea_level;
            // Ruling HN: with the host's test of the map's drawn water the
            // cell is water where the map draws lake or sea at its centre or
            // at any of its four corners, so the 22 m raster never calls
            // ground dry that the map draws wet in part ([`MAP_WATER_TAPS`]).
            // `None`: the reference's test, by control flow.
            let wet = match w.map_water {
                Some(drawn) => MAP_WATER_TAPS.iter().any(|&(u, v)| {
                    let (x, y) = local_to_grid((i as f64 + u) * cell_m, (j as f64 + v) * cell_m);
                    drawn(x, y)
                }),
                None => sea_here || lake,
            };
            if wet {
                mask[j * mw + i] = 1;
                water_cells += 1;
            }
            if sea_here && !lake {
                sea_cells += 1;
            }
        }
    }
    // The reference's river-band stamp ([`stamp_band`]), as a closure since Ruling HM stamps
    // more than one band: every mask cell whose centre offset from a walked
    // centreline cell is within half `width_m` plus half a cell.
    let stamp = |mask: &mut [u8], water_cells: &mut u64, rp: &[Vec2], width_m: f64| {
        stamp_band(mask, water_cells, mw, mh, cell_m, rp, width_m);
    };
    // Ruling HM (the width half): the other rivers the map draws through the
    // box are open water to the town, like a lake: stamped before the copy
    // below, so the riverbank geometry keeps buildings off them too. Empty
    // (the reference, and every town before the ruling): nothing is stamped.
    for (path, width_m) in other {
        stamp(&mut mask, &mut water_cells, path, *width_m);
    }
    // v1.17 (S5): sea/lake cells BEFORE the river band is stamped in.
    let sea_lake_cells = water_cells as f64;
    // Not the reference (2026-11-15): the same cells as a raster, for the
    // riverbank geometry (`cartalith_urban::Site::use_riverbank`), which
    // measures the river from its centreline and only open water from here.
    // Carried always (one byte a cell); read only when `GenOpts::riverbank`
    // is on, so the reference's layouts never see it.
    let open_water = mask.clone();

    if let Some(rp) = &river_path {
        stamp(&mut mask, &mut water_cells, rp, river_width_m);
    }

    if river_path.is_none() && water_cells < 2 {
        return None;
    }

    // Two-pass chamfer distance transform, in cells.
    const INF: f64 = 1e9;
    let mut dt = vec![0.0f64; mw * mh];
    for k in 0..mw * mh {
        dt[k] = if mask[k] != 0 { 0.0 } else { INF };
    }
    for j in 0..mh {
        for i in 0..mw {
            let mut d = dt[j * mw + i];
            if i > 0 {
                d = js_min(d, dt[j * mw + i - 1] + 1.0);
            }
            if j > 0 {
                d = js_min(d, dt[(j - 1) * mw + i] + 1.0);
            }
            if i > 0 && j > 0 {
                d = js_min(d, dt[(j - 1) * mw + i - 1] + 1.41421);
            }
            if i < mw - 1 && j > 0 {
                d = js_min(d, dt[(j - 1) * mw + i + 1] + 1.41421);
            }
            dt[j * mw + i] = d;
        }
    }
    for j in (0..mh).rev() {
        for i in (0..mw).rev() {
            let mut d = dt[j * mw + i];
            if i < mw - 1 {
                d = js_min(d, dt[j * mw + i + 1] + 1.0);
            }
            if j < mh - 1 {
                d = js_min(d, dt[(j + 1) * mw + i] + 1.0);
            }
            if i < mw - 1 && j < mh - 1 {
                d = js_min(d, dt[(j + 1) * mw + i + 1] + 1.41421);
            }
            if i > 0 && j < mh - 1 {
                d = js_min(d, dt[(j + 1) * mw + i - 1] + 1.41421);
            }
            dt[j * mw + i] = d;
        }
    }

    // v1.00/v1.03: is there buildable land right AROUND the settlement?
    let dcx = mw as f64 / 2.0;
    let dcy = mh as f64 / 2.0;
    let d_r = js_max(3.0, js_round(260.0 / cell_m));
    let d_r2 = d_r * d_r;
    let mut disc_wet = 0u64;
    let mut disc_tot = 0u64;
    let j0 = js_max(0.0, (dcy - d_r).floor()) as usize;
    let j1 = js_min(mh as f64, (dcy + d_r).ceil()) as usize;
    let i0 = js_max(0.0, (dcx - d_r).floor()) as usize;
    let i1 = js_min(mw as f64, (dcx + d_r).ceil()) as usize;
    for j in j0..j1 {
        for i in i0..i1 {
            let ddx = i as f64 - dcx;
            let ddy = j as f64 - dcy;
            if ddx * ddx + ddy * ddy > d_r2 {
                continue;
            }
            disc_tot += 1;
            if mask[j * mw + i] != 0 {
                disc_wet += 1;
            }
        }
    }
    let mostly_water = disc_tot > 0 && disc_wet as f64 / disc_tot as f64 > 0.9;
    // Ruling JB Q3: is the settlement's own point land (`UmWater::centre_dry`)?
    let centre_dry = mask.get(dcy.floor() as usize * mw + dcx.floor() as usize).is_some_and(|&m| m == 0);

    Some(UmWater {
        ctx: WaterCtx {
            mask,
            dt,
            mw,
            mh,
            cell_m,
            river_path,
            river_width_m: Some(river_width_m),
            river_order,
            sea_lake_cells,
            open_water: Some(open_water),
        },
        mostly_water,
        centre_dry,
        sea_frac: sea_cells as f64 / (mw * mh) as f64,
        to_sea: None,
        strokes: Vec::new(),
        shore: w.map_water.map(|drawn| drawn_shore(&|x, y| {
            let (gx, gy) = local_to_grid(x, y);
            drawn(gx, gy)
        }, mw, mh, cell_m)).unwrap_or_default(),
    })
}

/// How far, metres, the map's shore may bow off a [`drawn_shore`] segment before the segment is split there. **A
/// labelled judgement**: a tenth of a metre, a tenth of the wall's inset (`cartalith_urban::wallhug::SETTLE_INSET_M`),
/// so a wall a metre inland of the segments stands at least 0.9 m inland of the map's shore.
pub const SHORE_REFINE_M: f64 = 0.1;

/// The most times [`drawn_shore`] splits one lattice segment. **A labelled judgement**: six halvings take a 22 m
/// segment to pieces of a third of a metre, past any bend the map's shore can make within a cell.
pub const SHORE_REFINE_DEPTH: usize = 6;

/// How many halvings [`drawn_shore`] spends finding where the map's shore crosses a lattice edge: 16 put the point
/// within 22 m / 2^16 (a third of a millimetre) of the map's own test. **A labelled judgement**: far below any
/// drawn width, and 16 tests per crossing edge.
pub const SHORE_BISECT_STEPS: usize = 16;

/// **Ruling IB** (owner 2026-11-28, `OUTSTANDING_WORK.md` 1a): the map's drawn lake and sea shore through a
/// `mw` x `mh` box of `cell_m` cells, as segments in local metres, where `drawn(x, y)` is the map's own test at a
/// local point ([`UrbanWorld::map_water`]). Marching squares over the cells' corners: each cell edge whose two
/// corners disagree gets the point where the map's water starts, found by halving the edge
/// [`SHORE_BISECT_STEPS`] times, and a cell with two such edges gets the segment between them; a cell with four
/// (a saddle) is split by its centre's answer, the reference's own centre tap. Each segment `(a, b)` is turned so the
/// map's water lies along `(-(b - a).y, (b - a).x)` from it (its left, with `y` up). So every vertex lies on the drawn
/// shore to a third of a millimetre, and between vertices the line strays from the map's smooth shore (the zero
/// line of a bilinear over map cells hundreds of metres wide) by the sagitta of a 22 m chord, millimetres.
///
/// Why: the town's water is a 22 m raster that calls a cell wet where the map draws water at any of five taps
/// (`MAP_WATER_TAPS`), and the City Viewer draws that raster smoothed; a wall laid along the viewer's shore
/// (`cartalith_urban::wallhug::settle_on_shore`, the shore-wall staircase of PS-6 and PS-7) must still never stand on
/// the map's own water, which this line bounds. Each segment is then split
/// where the map's shore bows more than [`SHORE_REFINE_M`] off it. Water narrower than a cell
/// between two corners is missed here and stays in the raster, which keeps every wall and house off it. Must never
/// return a point off the map's shore by more than the halving's precision.
pub fn drawn_shore(drawn: &dyn Fn(f64, f64) -> bool, mw: usize, mh: usize, cell_m: f64) -> Vec<(Vec2, Vec2)> {
    let at = |i: usize, j: usize| Vec2::new(i as f64 * cell_m, j as f64 * cell_m);
    let wet: Vec<bool> = (0..=mh).flat_map(|j| (0..=mw).map(move |i| (i, j))).map(|(i, j)| { let p = at(i, j); drawn(p.x, p.y) }).collect();
    let corner = |i: usize, j: usize| wet[j * (mw + 1) + i];
    // The shore on the edge from `a` (wet `wa`) to `b`: halved until the step is spent.
    let cross = |a: Vec2, wa: bool, b: Vec2| {
        let (mut lo, mut hi) = (a, b);
        for _ in 0..SHORE_BISECT_STEPS {
            let m = lo.lerp(hi, 0.5);
            if drawn(m.x, m.y) == wa { lo = m } else { hi = m }
        }
        lo.lerp(hi, 0.5)
    };
    // Each segment is turned so the map's water lies on its left, by the cell corner farthest from its line (on
    // the side of the corner or corners it cuts off, whose answer is known): no further question to the map, whose
    // shore can bow off a 22 m chord by centimetres.
    let water_left = |a: Vec2, b: Vec2, corners: [(Vec2, bool); 4]| {
        let d = b - a;
        let (c, wet) = corners.into_iter().max_by(|x, y| d.cross(x.0 - a).abs().total_cmp(&d.cross(y.0 - a).abs())).expect("four corners");
        if (d.cross(c - a) > 0.0) == wet { (a, b) } else { (b, a) }
    };
    let mut out = Vec::new();
    for j in 0..mh {
        for i in 0..mw {
            let (c00, c10, c01, c11) = (corner(i, j), corner(i + 1, j), corner(i, j + 1), corner(i + 1, j + 1));
            let (p00, p10, p01, p11) = (at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1));
            // Top, right, bottom, left: the crossing on each edge whose corners disagree.
            let e = [
                (c00 != c10).then(|| cross(p00, c00, p10)),
                (c10 != c11).then(|| cross(p10, c10, p11)),
                (c01 != c11).then(|| cross(p01, c01, p11)),
                (c00 != c01).then(|| cross(p00, c00, p01)),
            ];
            let hits: Vec<Vec2> = e.iter().flatten().copied().collect();
            let k = [(p00, c00), (p10, c10), (p01, c01), (p11, c11)];
            match hits.len() {
                2 => out.push(water_left(hits[0], hits[1], k)),
                4 => {
                    let c = p00.lerp(p11, 0.5);
                    let (t, r, b, l) = (hits[0], hits[1], hits[2], hits[3]);
                    if drawn(c.x, c.y) == c00 {
                        // The centre joins c00 and c11: the segments cut off c10 and c01.
                        out.push(water_left(t, r, k));
                        out.push(water_left(l, b, k));
                    } else {
                        out.push(water_left(t, l, k));
                        out.push(water_left(r, b, k));
                    }
                }
                _ => {}
            }
        }
    }
    // Each segment bisected where the map's shore bows off it: across its midpoint (along its normal, half its length
    // each way) the shore is found by halving, and where it stands over [`SHORE_REFINE_M`] off the chord the segment
    // is split there, [`SHORE_REFINE_DEPTH`] times at most. A map shore bends sharply where its bilinear crosses a
    // map cell's edge, between two lattice corners (912345 #31 at 384 x 288: a 3 m notch of sea the chord cut off).
    let mut fine = Vec::with_capacity(out.len());
    let mut stack: Vec<(Vec2, Vec2, usize)> = out.into_iter().rev().map(|(a, b)| (a, b, 0)).collect();
    while let Some((a, b, depth)) = stack.pop() {
        let d = b - a;
        let l = js_hypot(d.x, d.y);
        if depth >= SHORE_REFINE_DEPTH || l <= 2.0 * SHORE_REFINE_M {
            fine.push((a, b));
            continue;
        }
        // Along `n` from the midpoint lies the water (the segment's left).
        let (m, n) = (a.lerp(b, 0.5), Vec2::new(-d.y / l, d.x / l));
        let (lo, hi) = (m - n * (l / 2.0), m + n * (l / 2.0));
        if drawn(lo.x, lo.y) || !drawn(hi.x, hi.y) {
            fine.push((a, b));
            continue;
        }
        let c = cross(lo, false, hi);
        if c.dist(m) <= SHORE_REFINE_M {
            fine.push((a, b));
        } else {
            stack.push((c, b, depth + 1));
            stack.push((a, c, depth + 1));
        }
    }
    fine
}

/// `_umTerrainCtx` (line 22403) — the land twin of [`um_water_ctx`]: a coarse
/// 22 m local heightfield over the town box, bilinearly sampled from the real
/// map relief, which `build_site` sources `height()`/`slope()` from instead of
/// inventing three seeded Gaussian hills.
///
/// Values stay in raw field units `[0,1]` — the same numeric range as the
/// synthetic proxy — so the engine's `slope × 900` scaling and its `0.34`
/// street-rejection threshold keep their calibrated meaning.
pub fn um_terrain_ctx(w: &UrbanWorld, px: f64, py: f64) -> Option<TerrainCtx> {
    um_terrain_ctx_box(w, px, py, SITE_WM, SITE_HM)
}

/// [`um_terrain_ctx`] over a `wm` by `hm` box centred on `(px, py)`: **not
/// the reference** (Ruling FN; see [`um_water_ctx_box`]). With the
/// reference's box it is [`um_terrain_ctx`] exactly.
pub fn um_terrain_ctx_box(w: &UrbanWorld, px: f64, py: f64, wm: f64, hm: f64) -> Option<TerrainCtx> {
    if w.field.is_empty() {
        return None;
    }
    let cx = wm / 2.0;
    let cy = hm / 2.0;
    let gpm = w.grid_per_meter();
    let cell_m = CTX_CELL_M;
    let mw = js_max(8.0, js_round(wm / cell_m)) as usize;
    let mh = js_max(8.0, js_round(hm / cell_m)) as usize;
    let mut grid = vec![0.0f64; mw * mh];
    let mut h_min = f64::INFINITY;
    let mut h_max = f64::NEG_INFINITY;
    for j in 0..mh {
        for i in 0..mw {
            let gx = px + ((i as f64 + 0.5) * cell_m - cx) * gpm;
            let gy = py + ((j as f64 + 0.5) * cell_m - cy) * gpm;
            let h = w.bilin_field(gx, gy);
            grid[j * mw + i] = h;
            if h < h_min {
                h_min = h;
            }
            if h > h_max {
                h_max = h;
            }
        }
    }
    Some(TerrainCtx { grid, mw, mh, cell_m, h_min, h_max })
}

// ------------------------------------------------------------ site profile --

/// `UM_RIVER_CONTEXT_KM` (reference line 22054) — how far out a river is
/// still worth *reporting* as this settlement's context. Beyond it
/// [`SiteProfile::river_dist_km`] is `Infinity`, i.e. "no river at all",
/// which is the reference's own way of refusing to claim a river a
/// settlement does not have.
pub const UM_RIVER_CONTEXT_KM: f64 = 25.0;

/// `gradAt` (reference line 7586) — `∇field`, the central difference this
/// crate's [`crate::slope_at`] already takes the hypot of. Both are ported
/// because [`um_site_profile`] reads both: the magnitude for `slopeN` and the
/// vector for `aspect`.
fn grad_at(field: &[f32], gw: usize, gh: usize, world: bool, x: usize, y: usize) -> (f64, f64) {
    let (xl, xr) = if world {
        ((x + gw - 1) % gw, (x + 1) % gw)
    } else {
        (if x > 0 { x - 1 } else { x }, if x + 1 < gw { x + 1 } else { x })
    };
    let (yu, yd) = (if y > 0 { y - 1 } else { y }, if y + 1 < gh { y + 1 } else { y });
    let l = field[y * gw + xl] as f64;
    let r = field[y * gw + xr] as f64;
    let u = field[yu * gw + x] as f64;
    let d = field[yd * gw + x] as f64;
    ((r - l) * 0.5, (d - u) * 0.5)
}

/// `_civCoastDistField` (reference lines 22435-22443) — chamfer distance in
/// **cells** from every cell to the nearest sub-sea-level one.
///
/// The reference memoises this on `_fieldGen|sea|GWxGH` for exactly the
/// reason it must not be recomputed here: it is one `O(GW·GH)` pass and
/// [`um_site_profile`] is called once *per settlement*. It is therefore a
/// producer the caller runs once and hands in as
/// [`SiteProfileWorld::coast_dt`] — the same hoist [`UrbanWorld::river_polys`]
/// already documents, with the call itself unchanged.
///
/// Returns an empty vector for a wrong-length field, which is the reference's
/// own `null` return. `wrap` (RX-07): the distance runs across the seam of a whole-world map. No app code calls this
/// today (`urban_bridge` hands [`SiteProfileWorld::coast_dt`] an empty slice); a caller that starts to passes `world`.
pub fn civ_coast_dist_field(field: &[f32], gw: usize, gh: usize, sea: f64, wrap: bool) -> Vec<f32> {
    let n = gw * gh;
    if n == 0 || field.len() != n {
        return Vec::new();
    }
    let mut src = vec![0u8; n];
    for i in 0..n {
        if (field[i] as f64) < sea {
            src[i] = 1;
        }
    }
    cartalith_terrain::infer::chamfer_dist(&src, gw, gh, wrap)
}

/// `_civPlaceConnectedRoads` (reference lines 23813-23822, the range read
/// off the file rather than off the index) — the ways whose **endpoint**
/// lands within the same `eps`
/// [`um_route_ends`] and [`um_primary_paths`] already use.
///
/// Private: [`um_site_profile`] is its only consumer, exactly as
/// `_civPlaceConnectedRoads`' `roadCount`/`roadTypes` are the only fields the
/// profile derives from it. The reference also skips `w.sea`; this port keeps
/// sea lanes in a separate type that never reaches here, the same note
/// [`um_route_ends`] carries.
fn civ_place_connected_roads(ways: &[Way], px: f64, py: f64, gw: usize) -> Vec<&Way> {
    if ways.is_empty() {
        return Vec::new();
    }
    let eps = js_max(1.0, gw as f64 / 250.0);
    let mut out = Vec::new();
    for w in ways {
        if w.pts.len() < 2 || w.hidden {
            continue;
        }
        let (ax, ay) = w.pts[0];
        let (bx, by) = w.pts[w.pts.len() - 1];
        if js_hypot(ax - px, ay - py) < eps || js_hypot(bx - px, by - py) < eps {
            out.push(w);
        }
    }
    out
}

/// The `w.type` strings the reference's ways carry (`'highway'` |
/// `'regional'` | `'road'` | `'track'`, reference line 21683) — the vocabulary
/// [`SiteProfile::road_types`] is expressed in.
fn way_type_key(t: WayType) -> &'static str {
    match t {
        WayType::Highway => "highway",
        WayType::Regional => "regional",
        WayType::Road => "road",
        WayType::Track => "track",
        WayType::Ancient => "ancient",
    }
}

/// The grids and caller-resolved inputs [`um_site_profile`] needs on top of
/// [`UrbanWorld`].
///
/// Every field is state the pipeline already produced, hoisted out of the
/// per-settlement path for the reason the reference itself caches each of
/// them (`_civCoastDistField`, `currentFloodField`, `buildBiomeRaster`,
/// `currentCarryingCapacity`, `currentResourcePotentials` are all `current*()`
/// memos there). An **empty** slice is accepted everywhere and means the
/// reference's own missing-source answer, named per field below — never a
/// fabricated value.
pub struct SiteProfileWorld<'a> {
    /// [`civ_coast_dist_field`]'s output, cells. Empty → `coast_dist_km` is
    /// `Infinity`, the reference's `cdt?…:Infinity`.
    pub coast_dt: &'a [f32],
    /// `currentFloodField()`. Empty → `floodplain` is `0`.
    pub flood: &'a [f32],
    /// [`crate::build_biome_raster`]'s output. Empty → `biome` is `None`,
    /// which is precisely the reference's `BIOME_KEYS[undefined-1]` →
    /// `undefined`; see [`SiteProfile::biome`].
    pub biome: &'a [u8],
    /// `tempField`, °C. Empty → `temp_c` is `0`.
    pub temp: &'a [f32],
    /// `rainField`. Empty → `rain` is `0`.
    pub rain: &'a [f32],
    /// `currentCarryingCapacity()`. Empty → `carry_k` is `0`.
    pub carry_k: &'a [f32],
    /// `currentResourcePotentials()`. Short/absent → `resources` is `None`
    /// and `resources_nearby` empty, the reference's own
    /// `{mean:null, nearby:[]}`.
    pub res: &'a ResourcePotentials,
    /// `civWays`.
    pub ways: &'a [Way],
    /// `state.world` — the horizontal wrap `slopeAt`/`gradAt` read.
    pub world_wrap: bool,
    /// **Caller-resolved `_umInferWalls(p)`.**
    ///
    /// The reference's profile calls `_civPlaceDefensibility(p)`, which calls
    /// `_umInferWalls(p)`, which reads `p.traits`, `p.specialisation`,
    /// `p.umWalls` and `p.kind`. This port's [`NamedSettlement`] carries none of
    /// the first three — but `cartalith-godot`'s
    /// `civ_roster_bridge::PlaceExtrasTable` carries all three, so this is a
    /// *plumbing* boundary rather than a data gap. The caller supplies the
    /// answer, the same shape [`crate::trade::civ_salt_access`]'s `nav` and
    /// [`crate::military::civ_place_defensibility`]'s own `walled` already
    /// take.
    ///
    /// **What the caller must supply:**
    /// [`crate::military::um_infer_walls`] over a
    /// [`crate::military::WallPlace`] built from the settlement, and
    /// `relative_elevation` from [`crate::military::civ_relative_elevation`].
    /// `cartalith-godot`'s `urban_bridge::settlement_diagnostics` and
    /// `civ_military_bridge::defences` both do exactly that, filling
    /// `specialisation`/`fortified_trait`/`walls_override`/`age_override` off
    /// the place editor's own overrides; a caller with no source for them
    /// passes `None`/`false`, the value every settlement holds in the reference
    /// before anything sets one. Keeping the two functions one-directional here
    /// also makes the recursion the reference's own `_umWallSpec` comment warns
    /// about impossible to reintroduce.
    pub walled: bool,
}

/// `_umSiteProfile`'s return (reference lines 22559-22571) — every field, in
/// the reference's own order.
///
/// What the site panel and the layout's site classification read about the ground under a
/// settlement. Each field keeps the reference's own convention, including where the reference's
/// value is `Infinity` or `null`, which are carried as `f64::INFINITY` and `None`, never as `0`.
/// It is the half-cell frame (see [`um_site_profile`]), not the layout's.
#[derive(Debug, Clone, PartialEq)]
pub struct SiteProfile {
    pub x: f64,
    pub y: f64,
    /// [`um_site_kind_from_terrain`]'s answer.
    pub site_kind: &'static str,
    /// `field[i]`, raw.
    pub elevation: f64,
    /// `max(0,(elevation-sea)/max(1e-6,1-sea))` — note the `max(0)`, which
    /// [`crate::military::civ_relative_elevation`] does *not* apply.
    pub elev_n: f64,
    /// `slopeAt(xi,yi)*GW`, the resolution-normalised convention used
    /// file-wide.
    pub slope_n: f64,
    /// Downslope direction, radians. `None` = flat, the reference's own
    /// `null`.
    pub aspect: Option<f64>,
    /// Height span of the sampled disc.
    pub local_relief: f64,
    /// Fraction of the sampled disc lying below the site.
    pub visibility: f64,
    /// `Infinity` when there is no coast-distance field.
    pub coast_dist_km: f64,
    /// Always honest, however far — but `Infinity` beyond
    /// [`UM_RIVER_CONTEXT_KM`].
    pub river_dist_km: f64,
    /// Strahler order, and `0` unless a stem is inside
    /// [`um_water_reach_km`]: v1.32's fix, so the profile cannot claim a river
    /// the settlement does not have.
    pub river_order: f64,
    pub river_width_m: f64,
    /// A *second* distinct traced stem within the near radius.
    pub confluence: bool,
    pub floodplain: f64,
    pub road_count: usize,
    /// Distinct `way_type` keys among the connected roads, in first-seen
    /// order — JS `[...new Set(...)]`, which is insertion-ordered.
    pub road_types: Vec<&'static str>,
    /// `_civPlaceResourceContext`'s `mean`. `None` is the reference's own
    /// `mean:null` when there are no potentials.
    pub resources: Option<HashMap<&'static str, f64>>,
    /// Keys with mean `>0.4`, descending by mean.
    pub resources_nearby: Vec<&'static str>,
    /// `'ocean'` | `'lake'` | a [`crate::BIOME_KEYS`] entry. `None` only when
    /// no biome raster was supplied — the reference's `undefined`.
    pub biome: Option<&'static str>,
    pub temp_c: f64,
    pub rain: f64,
    pub carry_k: f64,
    /// [`crate::military::civ_place_defensibility`] with the caller-resolved
    /// [`SiteProfileWorld::walled`].
    pub defensibility: f64,
    /// Fraction of an 11×9 lattice over the town box that is land and
    /// gentle enough to build on.
    pub buildable_frac: f64,
}

/// `_umSiteProfile` (reference lines 22476-22575) — the settlement Site
/// Profile: everything about the *ground* a settlement stands on, assembled
/// from fields the pipeline has already produced.
///
/// The reference's own header (line 22425) is the scope statement: built
/// "ENTIRELY from existing engine primitives … nothing here is a new full-grid
/// pass except the one cached coast distance transform". That holds here —
/// [`civ_coast_dist_field`] is that one pass, and it is the caller's to run
/// once.
///
/// Three v1.32/v1.35 fixes are carried, not just the final expressions, and
/// each exists because dropping it produced a *wrong readout* rather than a
/// crash:
///
/// - river **order and width** are filled in only when a stem is within
///   [`um_water_reach_km`] (the old test was `bestD < GW/8` **cells**, which
///   reported "river ord 1 ~618 km" for a settlement with no river near it);
/// - that reach is floored at one cell, because a km threshold finer than the
///   grid is unsatisfiable by construction and made `river_order` `0` for
///   *every* settlement in the world;
/// - the buildable-fraction samples are clamped into the grid before reading
///   slope, because at a coarse resolution the whole 1.7 km town box is
///   sub-cell and the fraction degenerated to 0 % or 100 %.
///
/// **Not cached here.** The reference keeps a 64-entry LRU
/// (`_umSiteProfileCache`); this module's header already records caching as
/// the caller's business, the same call this port makes for `_umCacheKey` and
/// friends.
///
/// `None` for an absent or wrong-length field — the reference's own
/// `if(typeof field==='undefined'||!field||!field.length) return null`.
///
/// **Still the reference's half-cell frame** (golden-verified field by field in
/// `tests/civ_it/golden_parity_urban_adapter.rs`, `site_profile_matches_reference`):
/// the river distance, order and confluence compare traced points, written at
/// `col + 0.5`, with the settlement's `col`, so a town on its river reads about
/// 0.7 cells from it. The layout's own river does not (`um_water_ctx` reads
/// through [`traced_to_cell`]); bringing the profile across is a re-baseline
/// left open (owner report, 2026-11-14).
pub fn um_site_profile(
    w: &UrbanWorld,
    e: &SiteProfileWorld,
    px: f64,
    py: f64,
) -> Option<SiteProfile> {
    let n = w.gw * w.gh;
    if n == 0 || w.field.len() != n {
        return None;
    }
    let sea = w.sea_level;
    let denom = js_max(1e-6, 1.0 - sea);
    let xi = js_max(0.0, js_min((w.gw - 1) as f64, js_round(px))) as usize;
    let yi = js_max(0.0, js_min((w.gh - 1) as f64, js_round(py))) as usize;
    let i = yi * w.gw + xi;
    let cell_km = w.map_width_km / w.gw as f64;
    let elevation = w.field[i] as f64;
    let elev_n = js_max(0.0, (elevation - sea) / denom);
    let slope_n = crate::slope_at(w.field, w.gw, w.gh, e.world_wrap, xi, yi) * w.gw as f64;
    let (gx, gy) = grad_at(w.field, w.gw, w.gh, e.world_wrap, xi, yi);
    let aspect =
        if gx.abs() + gy.abs() > 1e-9 { Some(js_atan2(-gy, -gx)) } else { None };

    // Local relief + visibility: the sampled-disc idiom the suitability
    // defensibility term uses.
    let def_r = js_max(4.0, js_round(w.gw as f64 / 70.0)) as i64;
    let (mut lower, mut tot) = (0u64, 0u64);
    let (mut h_min, mut h_max) = (elevation, elevation);
    // `dy+=2`/`dx+=2` — the lattice steps by two from `-defR`, so with an odd
    // `defR` the site's own cell is never sampled. That is the reference's
    // behaviour and `visibility` depends on it.
    for dy in (-def_r..=def_r).step_by(2) {
        for dx in (-def_r..=def_r).step_by(2) {
            let xx = xi as i64 + dx;
            let yy = yi as i64 + dy;
            if xx < 0 || yy < 0 || xx >= w.gw as i64 || yy >= w.gh as i64 {
                continue;
            }
            let hv = w.field[yy as usize * w.gw + xx as usize] as f64;
            tot += 1;
            if hv < elevation - 0.004 {
                lower += 1;
            }
            if hv < h_min {
                h_min = hv;
            }
            if hv > h_max {
                h_max = hv;
            }
        }
    }
    let visibility = if tot != 0 { lower as f64 / tot as f64 } else { 0.0 };
    let local_relief = h_max - h_min;

    let coast_dist_km =
        if e.coast_dt.len() == n { e.coast_dt[i] as f64 * cell_km } else { f64::INFINITY };

    // River: nearest traced stem → distance, Strahler order, width;
    // `confluence` = a SECOND distinct stem also within the near radius, which
    // (traced stems being non-overlapping) is a junction of the drainage tree.
    let mut river_dist_km = f64::INFINITY;
    let mut river_order = 0.0f64;
    let mut river_width_m = 0.0f64;
    let mut confluence = false;
    if !w.river_polys.is_empty() {
        let near_r = js_max(1.0, js_round(um_water_near_km() / js_max(1e-6, cell_km)));
        let mut best: Option<&Vec<(f64, f64)>> = None;
        let mut best_d = f64::INFINITY;
        let mut second = f64::INFINITY;
        for pl in w.river_polys {
            let mut pl_best = f64::INFINITY;
            for &(qx, qy) in pl {
                let d = js_hypot(qx - px, qy - py);
                if d < pl_best {
                    pl_best = d;
                }
            }
            if pl_best < best_d {
                second = best_d;
                best_d = pl_best;
                best = Some(pl);
            } else if pl_best < second {
                second = pl_best;
            }
        }
        if let Some(best) = best {
            river_dist_km = best_d * cell_km; // always honest, however far
            if river_dist_km <= um_water_reach_km(w.gw, w.map_width_km) {
                let mut bi = 0usize;
                let mut bd = f64::INFINITY;
                for (k, &(qx, qy)) in best.iter().enumerate() {
                    let d = js_hypot(qx - px, qy - py);
                    if d < bd {
                        bd = d;
                        bi = k;
                    }
                }
                // `(_riverNet && _riverNet.order[…]) || 1` — a missing net, an
                // out-of-range index (the reference does not clamp here, and
                // JS reads `undefined`) and a genuine order `0` all read `1`.
                let raw = w.order.and_then(|ord| {
                    let ox = js_round(best[bi].0) as i64;
                    let oy = js_round(best[bi].1) as i64;
                    if ox < 0 || oy < 0 {
                        return None;
                    }
                    let idx = oy * w.gw as i64 + ox;
                    usize::try_from(idx).ok().and_then(|k| ord.get(k)).map(|&v| v as f64)
                });
                river_order = match raw {
                    Some(v) if v != 0.0 && !v.is_nan() => v,
                    _ => 1.0,
                };
                river_width_m = js_max(12.0, js_min(46.0, 10.0 + river_order * 7.0));
                confluence = second < near_r;
            }
            if river_dist_km > UM_RIVER_CONTEXT_KM {
                river_dist_km = f64::INFINITY; // beyond context: no river at all
            }
        }
    }

    let flood = if e.flood.len() == n { js_num_or_zero(e.flood[i] as f64) } else { 0.0 };
    let roads = civ_place_connected_roads(e.ways, px, py, w.gw);
    let mut road_types: Vec<&'static str> = Vec::new();
    for r in &roads {
        let k = way_type_key(r.way_type);
        if !road_types.contains(&k) {
            road_types.push(k);
        }
    }
    // `_civPlaceResourceContext(p)` with its own default radius,
    // `max(3, round(GW/128))`, and no world wrap — the reference's own
    // `if(xx<0||xx>=GW) continue`.
    //
    // The centre is `Math.round(p.x)`, **not** the clamped `xi`/`yi` this
    // function uses for its own field reads: `_civPlaceResourceContext` takes
    // the raw `p`, and clamping first recentres the window rather than
    // trimming it. The block-2 golden's `pastTheEdge` case is the one that
    // separates the two.
    let has_pots = CIV_RESOURCE_KEYS.iter().all(|&k| crate::resource_field_all(e.res, k).len() == n);
    let (resources, resources_nearby) = if has_pots {
        let radius = js_max(3.0, js_round(w.gw as f64 / 128.0)) as usize;
        let mean = civ_place_resource_context(
            e.res,
            w.field,
            w.gw,
            w.gh,
            sea,
            js_round(px) as i64,
            js_round(py) as i64,
            radius,
            false,
        );
        let mut nearby: Vec<&'static str> =
            CIV_RESOURCE_KEYS.iter().copied().filter(|k| mean[k] > 0.4).collect();
        // `.sort((a,b)=>mean[b]-mean[a])` — descending, and JS's sort is
        // stable, so `CIV_RESOURCE_KEYS`' own order is the tie-break.
        nearby.sort_by(|a, b| mean[b].total_cmp(&mean[a]));
        (Some(mean), nearby)
    } else {
        (None, Vec::new())
    };
    let biome = if e.biome.len() == n {
        let bio = e.biome[i];
        Some(if bio == 0 {
            "ocean"
        } else if bio == 13 {
            "lake"
        } else {
            BIOME_KEYS[bio as usize - 1]
        })
    } else {
        None
    };

    // Buildable-area fraction over the town box: bilinear land test (the v0.99
    // convention — at coarse resolutions the whole box is sub-cell) + nearest-
    // cell slope, on an 11×9 sample lattice.
    let grid_per_meter = w.gw as f64 / (w.map_width_km * 1000.0);
    let bw = SITE_WM * grid_per_meter;
    let bh = SITE_HM * grid_per_meter;
    let (mut buildable, mut b_tot) = (0u64, 0u64);
    for sj in 0..9 {
        for si in 0..11 {
            let sx = px + (si as f64 / 10.0 - 0.5) * bw;
            let sy = py + (sj as f64 / 8.0 - 0.5) * bh;
            if sx < 0.0 || sx >= (w.gw - 1) as f64 || sy < 0.0 || sy >= (w.gh - 1) as f64 {
                continue;
            }
            let x0 = sx.floor();
            let y0 = sy.floor();
            let fx = sx - x0;
            let fy = sy - y0;
            let (x0, y0) = (x0 as usize, y0 as usize);
            let hv = w.field[y0 * w.gw + x0] as f64 * (1.0 - fx) * (1.0 - fy)
                + w.field[y0 * w.gw + x0 + 1] as f64 * fx * (1.0 - fy)
                + w.field[(y0 + 1) * w.gw + x0] as f64 * (1.0 - fx) * fy
                + w.field[(y0 + 1) * w.gw + x0 + 1] as f64 * fx * fy;
            b_tot += 1;
            let bx = js_max(0.0, js_min((w.gw - 1) as f64, js_round(sx))) as usize;
            let by = js_max(0.0, js_min((w.gh - 1) as f64, js_round(sy))) as usize;
            // slopeMax=4, the `buildSettlementSuitability` convention.
            if hv >= sea
                && crate::slope_at(w.field, w.gw, w.gh, e.world_wrap, bx, by) * (w.gw as f64) < 4.0
            {
                buildable += 1;
            }
        }
    }

    Some(SiteProfile {
        x: px,
        y: py,
        site_kind: um_site_kind_from_terrain(w, px, py),
        elevation,
        elev_n,
        slope_n,
        aspect,
        local_relief,
        visibility,
        coast_dist_km,
        river_dist_km,
        river_order,
        river_width_m,
        confluence,
        floodplain: flood,
        road_count: roads.len(),
        road_types,
        resources,
        resources_nearby,
        biome,
        temp_c: if e.temp.len() == n { e.temp[i] as f64 } else { 0.0 },
        rain: if e.rain.len() == n { e.rain[i] as f64 } else { 0.0 },
        carry_k: if e.carry_k.len() == n { js_num_or_zero(e.carry_k[i] as f64) } else { 0.0 },
        defensibility: civ_place_defensibility((elevation - sea) / denom, e.walled),
        buildable_frac: if b_tot != 0 { buildable as f64 / b_tot as f64 } else { 0.0 },
    })
}

/// `_umOreBearing` (reference lines 22613-22627) — the direction of the
/// strongest ore deposit in the settlement's hinterland, as an angle in the
/// layout's **local** frame (map-frame `atan2` minus `orient`; on the
/// real-water path `orient` is `0`, so local = map).
///
/// `None` when there is no meaningful deposit (nothing in the disc beats the
/// `0.25` floor) **or** it sits under the settlement itself — the reference's
/// own `bx===0&&by===0` test. `assign_districts`' ore-yard rule then falls
/// back to plain "periphery, away from the market", so `None` is a real
/// instruction there, not an error.
///
/// The scan is `dy` outer, `dx` inner with a strict `v>best`, so among equal
/// maxima the **first** in that order wins; the order is part of the answer.
///
/// # What the caller supplies
///
/// The reference reads `currentResourcePotentials()`, which this port has
/// ([`crate::ResourcePotentials`]) — so unlike its sibling consumer this
/// function needs no host data the port lacks. The consumer does:
/// [`cartalith_urban::GenOpts::ore_bearing`] takes exactly this
/// `Option<f64>`, but `assign_districts`' *other* ore input,
/// `site.economy.specialisation`, is host data this port's settlements do not
/// carry (`OUTSTANDING_WORK.md` §2.1), so a caller must supply that
/// separately or accept the reference's own no-specialisation path.
pub fn um_ore_bearing(
    res: &ResourcePotentials,
    gw: usize,
    gh: usize,
    px: f64,
    py: f64,
    orient: f64,
) -> Option<f64> {
    let n = gw * gh;
    if n == 0
        || res.copper.len() != n
        || res.tin.len() != n
        || res.iron.len() != n
        || res.gold.len() != n
        || res.salt.len() != n
    {
        return None;
    }
    let r = js_max(2.0, js_round(gw as f64 / 64.0)) as i64;
    let cx = js_round(px) as i64;
    let cy = js_round(py) as i64;
    let mut best = 0.25;
    let (mut bx, mut by) = (0i64, 0i64);
    for dy in -r..=r {
        for dx in -r..=r {
            let xx = cx + dx;
            let yy = cy + dy;
            if xx < 0 || yy < 0 || xx >= gw as i64 || yy >= gh as i64 {
                continue;
            }
            let mi = yy as usize * gw + xx as usize;
            // `pots.k[mi]||0` — JS falsiness, so a NaN potential reads 0
            // rather than poisoning the max.
            let v = js_max(
                js_max(
                    js_max(
                        js_max(
                            js_num_or_zero(res.copper[mi] as f64),
                            js_num_or_zero(res.tin[mi] as f64),
                        ),
                        js_num_or_zero(res.iron[mi] as f64),
                    ),
                    js_num_or_zero(res.gold[mi] as f64),
                ),
                js_num_or_zero(res.salt[mi] as f64),
            );
            if v > best {
                best = v;
                bx = dx;
                by = dy;
            }
        }
    }
    if bx == 0 && by == 0 {
        return None;
    }
    Some(js_atan2(by as f64, bx as f64) - js_num_or_zero(orient))
}

// ------------------------------------------------------------- the context --

/// `_umPlaceContext` (line 22635) — every field the reference returns except
/// the three whose *host inputs* this port does not have. See this module's
/// header for which three, and why each is absent rather than invented.
/// `Clone` (2026-11-30) so a test can lay out a copy nudged by an ulp (`town_freeze`'s TL-5 tests).
#[derive(Clone)]
pub struct UrbanContext {
    /// Per-settlement deterministic seed — `hash(p.x|0, p.y|0, state.tect.seed)`
    /// mapped onto `u32`, the reference's own `pickIconVariant` precedent.
    pub seed: u32,
    /// [`PlaceOverrides::culture`], carried to `GenOpts::culture`.
    pub culture: Option<String>,
    /// `min(20000, max(400, max(20, pop)))`.
    pub pop: f64,
    pub site_kind: &'static str,
    pub orient: f64,
    pub settlement_age: f64,
    /// `_umWallSpec(p)` (line 22638) — `none` | `ditch` | `palisade` | `stone`
    /// ([`crate::military::WALL_SPECS`]). Handed to `generate()` untouched;
    /// `build_wall` writes it onto [`cartalith_urban::WallState::style`]
    /// (mapping `stone` onto the legacy `curtain` tag), and a renderer draws a
    /// timber palisade, an earth ditch-and-bank and a masonry curtain as three
    /// different things.
    pub wall_style: &'static str,
    /// `wallStyle !== 'none'` (line 22639) — whether a circuit is built at all.
    ///
    /// A hamlet on flat ground gets `false`, and that is the ladder's verdict:
    /// it means *this settlement was never walled*, where the `false` this
    /// adapter hardcoded until 2026-09-02 meant *no wall builder is ported*.
    pub walls: bool,
    /// `_umHarbourScale(pop, site)` (line 22667) — the multiplier on the
    /// harbour's built extent. `1.0` on a landlocked site, where no harbour is
    /// built at all.
    pub harbour_scale: f64,
    /// `!!(p.traits&&p.traits.includes('fortified'))` — the *request* for a
    /// bastioned trace-italienne circuit. `generate()` gates `apply_star_fort`
    /// on it, so this is the difference between a town that could never have
    /// one and a town that was never asked for one.
    ///
    /// Supplied by the caller through [`PlaceOverrides::fortified_trait`];
    /// `false` when nothing sets it, which is the value every settlement holds
    /// in the reference before a trait is added.
    pub fortified: bool,
    /// `economy` — `{specialisation, oreBearing}` when `p.specialisation` is a
    /// real key, and `null` when it is absent or `'none'`. The reference's own
    /// truthiness test is carried: an empty string is falsy there and skips the
    /// whole `assign_districts` economy block here.
    ///
    /// [`cartalith_urban::Economy::ore_bearing`] is a `bool` and the
    /// reference's `oreBearing` is a nullable **angle**, so this field carries
    /// only the *presence* of a bearing and the angle itself travels in
    /// [`Self::ore_bearing`] — see this module's header.
    pub economy: Option<Economy>,
    /// [`um_ore_bearing`]'s answer, radians in the layout's local frame.
    /// Computed only for `specialisation == "mining"`, exactly as the reference
    /// computes it only on that branch, and `None` when the caller supplied no
    /// [`ResourcePotentials`] to scan.
    pub ore_bearing: Option<f64>,
    pub water: Option<UmWater>,
    pub terrain: Option<TerrainCtx>,
    pub route_ends: Option<Vec<Vec2>>,
    pub primary_paths: Option<Vec<Vec<Vec2>>>,
    /// [`PlaceOverrides::faith`], carried to `GenOpts::faith` (FH-R2 R2-4).
    /// `None` takes the culture profile's default rite, the reference's path.
    pub faith: Option<String>,
    /// [`PlaceOverrides::wall_hug`], carried to `GenOpts::wall_hug` (Ruling EW).
    pub wall_hug: bool,
    /// [`PlaceOverrides::riverbank`], carried to `GenOpts::riverbank`
    /// (2026-11-15, Ruling EX's follow-ups).
    pub riverbank: bool,
    /// [`PlaceOverrides::street_village`], carried to
    /// `GenOpts::street_village` (Ruling FE item 2).
    pub street_village: bool,
    /// [`PlaceOverrides::market_scale`], carried to `GenOpts::market_scale`
    /// (`TOWN_GENERATOR_JUDGEMENT.md` change 6).
    pub market_scale: bool,
    /// [`PlaceOverrides::burgage`], carried to `GenOpts::burgage` (owner
    /// Ruling FE item 3's deep-plot prototype).
    pub burgage: bool,
    /// [`PlaceOverrides::market_road_bank`], carried to
    /// `GenOpts::market_road_bank` (the 483920 #4 under-build, 2026-11-17).
    pub market_road_bank: bool,
    /// Ruling GB cause A (2026-11-17), carried to `GenOpts::water_widen`:
    /// the growth radius scaled up where the disc is mostly water. **Not a
    /// `_umPlaceContext` field**; `false` is the reference's radius.
    pub water_widen: bool,
    /// Ruling GB cause B (2026-11-17), carried to
    /// `GenOpts::town_bridge_search`: a both-banks town tries other crossings
    /// when the site's own bridge point fails. `false` is the reference.
    pub town_bridge_search: bool,
    /// The town census reds (2026-12-06), carried to `GenOpts::water_cuts`
    /// from `WorldParams::urban_water_cuts`: a town cut by the map's water keeps
    /// its market's streets and a killed street's dry part, a shoreline is
    /// never bridged, and [`layout_from_town`] gives a water gate to each run
    /// of the wall still over a drawn river. `false` is the layout before it.
    pub water_cuts: bool,
    /// **Ruling JB** (owner, 2026-12-06), carried to `GenOpts::water_edges` from `WorldParams::urban_water_edges`:
    /// with `civ.bank_sites`, a long bridge chain whose far bank lies outside the box takes its far ferry landing
    /// from the drawn river's edge (Q2), a settlement whose centre stands on a dry islet lays a small plan there
    /// instead of none (Q3), and a gated wall segment that also runs over the sea has its sea stretch routed along
    /// the shore (Q4). `false` is the layout before it.
    pub water_edges: bool,
    /// [`PlaceOverrides::parallel_streets`], carried to
    /// `GenOpts::parallel_streets` (`PARALLEL_STREETS_SCOPE.md` PS-1).
    pub parallel_streets: bool,
    /// [`PlaceOverrides::harbour_front`] where the town's box holds sea
    /// ([`UmWater::sea_frac`] above [`BOX_SEA_FRAC`], the harbour badge's own
    /// test, `um_box_has_sea`), carried to `GenOpts::harbour_front` (Ruling FK
    /// item 1). `false` for every other town, so a lakeside or river town's
    /// market stays where the reference puts it.
    pub harbour_front: bool,
    /// Ruling FN: the layout box `(width, height)`, metres, of a stretched
    /// river town ([`river_stretch_plan`]), carried to `GenOpts::site_box`.
    /// `None` is the reference's [`SITE_WM`] by [`SITE_HM`].
    pub site_box: Option<(f64, f64)>,
    /// Ruling FN: how the town is stretched along its river, carried to
    /// `GenOpts::river_stretch`. `None` for every town the ruling does not
    /// reach.
    pub river_stretch: Option<cartalith_urban::stretch::StretchPlan>,
    /// Ruling FQ (owner, 2026-11-16): for a stretched town, the same town's
    /// context in the reference's box, which [`run_layout`] lays out instead
    /// when the stretched layout fails
    /// `cartalith_urban::stretch::stretch_holds`. `None` for every town not
    /// stretched (and inside `plain` itself).
    pub plain: Option<Box<UrbanContext>>,
    /// Ruling HM: how far the box centre stands from the settlement's cell,
    /// metres east and south ([`PlaceOverrides::origin`]; zero for a town
    /// that stays round its cell but reads the map's drawn river widths).
    /// `None` for every town before the ruling. With it
    /// [`layout_from_town`] reports [`UrbanLayout::pin`] from the box centre,
    /// so the cell keeps its true place in the box and the town's water lies
    /// on the map's.
    pub origin_m: Option<Vec2>,
    /// Ruling HS: the hazard raster over this context's box
    /// ([`crate::setback::setback_ctx`], from [`PlaceOverrides::setback`]),
    /// carried to `GenOpts::setback`. `None` with both switches off.
    pub setback: Option<cartalith_urban::setback::SetbackCtx>,
}

/// The four things `_umPlaceContext` reads off `p` that this port's
/// [`NamedSettlement`] has no field for, plus the resource grid the mining
/// branch scans.
///
/// **The four are not missing data.** `cartalith-godot` carries all of them in
/// `civ_roster_bridge::PlaceExtrasTable`, a side table keyed by the
/// settlement's stable `tid` — the place editor writes them, `project_bridge`
/// persists them, and both `civ_military_bridge::defences` and
/// `urban_bridge::settlement_diagnostics` already read them into a
/// [`WallPlace`]. What did not exist until 2026-09-03 was a way to get them
/// *here*, into the layout pipeline, and this struct is that parameter.
///
/// [`Default`] is every field absent, which is the value every settlement
/// holds in the reference before anything sets one — so [`um_place_context`]
/// and [`settlement_layout`] produce exactly what they produced before this
/// type existed.
///
/// No `Debug`: [`ResourcePotentials`] is fifteen full-grid `Vec<f32>`s and
/// deriving it here would make a stray `{:?}` print the world.
#[derive(Clone, Copy, Default)]
pub struct PlaceOverrides<'a> {
    /// `p.specialisation`, a `crate::roster::CIV_SPECIALISATIONS` key.
    /// `None`, `Some("")` and `Some("none")` are all the reference's own falsy
    /// no-specialisation case and are treated alike.
    pub specialisation: Option<&'a str>,
    /// `p.traits.includes('fortified')`.
    pub fortified_trait: bool,
    /// `p.umWalls` — the explicit per-settlement circuit override.
    pub walls_override: Option<bool>,
    /// `p.umAge` — the explicit founding-age override, in years.
    pub age_override: Option<f64>,
    /// `currentResourcePotentials()`, for [`um_ore_bearing`]. Read only when
    /// the specialisation is `mining`; `None` means the caller supplied none,
    /// which is `um_ore_bearing`'s own no-potentials answer rather than a
    /// fabricated bearing.
    pub resources: Option<&'a ResourcePotentials>,
    /// Ruling J's per-settlement culture profile id
    /// ([`cartalith_urban::CULTURE_PROFILES`]). `None` is the world-level
    /// `|| 'medieval'` this function has always passed.
    pub culture: Option<&'a str>,
    /// Ruling J's "regenerate this settlement": a non-zero variant re-keys
    /// the position-derived seed. `None` keeps that seed exactly.
    pub variant: Option<u32>,
    /// FH-R2 R2-4 (S3a): the worship-site rite from the ruling faction's
    /// religion (`religion_profile::religion_rite`), carried to
    /// `GenOpts::faith`. **Not a `_umPlaceContext` field**: the reference
    /// passes no faith and every town takes `profile.defaultFaith`
    /// (`RC_ENGINE_CHANGES.md` §6r.4 records that gap as open in both
    /// codebases). `None` is exactly that reference behaviour, so every
    /// JS-captured golden (which never sets it) is unmoved by construction.
    pub faith: Option<&'a str>,
    /// Ruling EW item 1 (2026-11-13): the town wall hugs the built-up area
    /// (`cartalith_urban::wallhug`) instead of standing at the reference's
    /// growth-reserve hull. **Not a `_umPlaceContext` field** and not in the
    /// reference, so `false` (the `Default`) is the reference layout and every
    /// JS-captured golden is unmoved by control flow. The app sets it from
    /// `WorldParams::civ.wall_hug` (`DECISIONS.md` section 7p).
    pub wall_hug: bool,
    /// 2026-11-15, under Ruling EX's follow-ups (owner: *"per town placement
    /// is critical"*): a river town builds to its bank
    /// (`cartalith_urban::GenOpts::riverbank`). **Not a `_umPlaceContext`
    /// field** and not in the reference, so `false` (the `Default`) is the
    /// reference layout and every JS-captured golden is unmoved by control
    /// flow. The app sets it from `WorldParams::urban_riverbank`
    /// (`DECISIONS.md` section 7p), which since Rulings FB and EZ item 1
    /// (2026-11-15) also carries the both-banks town and the mixed riverside.
    pub riverbank: bool,
    /// Ruling FE item 2 (2026-11-15): a village is laid out as a street
    /// village (`cartalith_urban::GenOpts::street_village`). **Not a
    /// `_umPlaceContext` field** and not in the reference, so `false` (the
    /// `Default`) is the reference layout and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::urban_street_village` (`DECISIONS.md` section 7p).
    pub street_village: bool,
    /// `TOWN_GENERATOR_JUDGEMENT.md` change 6 (2026-11-15): the market square
    /// is sized from the town's population (`cartalith_urban::GenOpts::market_scale`).
    /// **Not a `_umPlaceContext` field** and not in the reference, so `false`
    /// (the `Default`) is the reference layout and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::urban_market_scale` (`DECISIONS.md` section 7p).
    pub market_scale: bool,
    /// Ruling FK item 1 (owner 2026-11-16): a harbour town lays out to its
    /// water: a river ending inside its box is carried to the sea
    /// ([`um_water_ctx_with`]) and, for a box that holds sea, the market moves
    /// toward the water (`cartalith_urban::GenOpts::harbour_front`). **Not a
    /// `_umPlaceContext` field** and not in the reference, so `false` (the
    /// `Default`) is the reference layout and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::urban_harbour_front` (`DECISIONS.md` section 7p).
    pub harbour_front: bool,
    /// Ruling FN (owner 2026-11-16): a river town of
    /// `cartalith_urban::stretch::STRETCH_MIN_POP` and up stretches along its
    /// river ([`river_stretch_plan`]). `Some` carries every settlement of the
    /// world as `(x, y, pop)` in grid cells (this town among them; it is
    /// skipped by position), so the stretch stops short of the others.
    /// **Not a `_umPlaceContext` field** and not in the reference, so `None`
    /// (the `Default`) is the reference layout and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::urban_river_stretch` (`DECISIONS.md` section 7p).
    pub river_stretch: Option<&'a [(f64, f64, f64)]>,
    /// Owner Ruling FE item 3 (2026-11-15): deep burgage plots, a prototype
    /// (`cartalith_urban::GenOpts::burgage`, `cartalith_urban::burgage`).
    /// **Not a `_umPlaceContext` field** and not in the reference, so `false`
    /// (the `Default`) is the reference layout and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::urban_burgage`, off in the app until the owner rules
    /// (`DECISIONS.md` section 7p).
    pub burgage: bool,
    /// The 483920 #4 under-build (2026-11-17): a river town whose box centre
    /// is in the channel takes its market on a bank the host's roads reach
    /// (`cartalith_urban::GenOpts::market_road_bank`). **Not a
    /// `_umPlaceContext` field** and not in the reference, so `false` (the
    /// `Default`) is the reference layout and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::urban_market_road_bank` (`DECISIONS.md` section 7p).
    pub market_road_bank: bool,
    /// Ruling GB cause A (2026-11-17), carried to `GenOpts::water_widen`:
    /// the growth radius scaled up where the disc is mostly water. **Not a
    /// `_umPlaceContext` field**; `false` is the reference's radius.
    pub water_widen: bool,
    /// Ruling GB cause B (2026-11-17), carried to
    /// `GenOpts::town_bridge_search`: a both-banks town tries other crossings
    /// when the site's own bridge point fails. `false` is the reference.
    pub town_bridge_search: bool,
    /// The town census reds (2026-12-06), carried to `GenOpts::water_cuts`
    /// from `WorldParams::urban_water_cuts`: a town cut by the map's water keeps
    /// its market's streets and a killed street's dry part, a shoreline is
    /// never bridged, and [`layout_from_town`] gives a water gate to each run
    /// of the wall still over a drawn river. `false` is the layout before it.
    pub water_cuts: bool,
    /// **Ruling JB** (owner, 2026-12-06), carried to `GenOpts::water_edges` from `WorldParams::urban_water_edges`:
    /// with `civ.bank_sites`, a long bridge chain whose far bank lies outside the box takes its far ferry landing
    /// from the drawn river's edge (Q2), a settlement whose centre stands on a dry islet lays a small plan there
    /// instead of none (Q3), and a gated wall segment that also runs over the sea has its sea stretch routed along
    /// the shore (Q4). `false` is the layout before it.
    pub water_edges: bool,
    /// **Not the reference** (2026-12-07, `WorldParams::urban_junction_nearest`): where two drawn runs pass the
    /// vertex a town binds to (a junction), its river is the run whose centreline runs nearest its box centre,
    /// the river the host stood it beside (`cartalith-godot`'s `bank_site::origin_point`), before Ruling HN's
    /// widest-run rule ([`drawn_stretch`]). Read only with [`PlaceOverrides::river_smooth`] and
    /// [`PlaceOverrides::riverbank`]. `false` is the layout before it.
    pub junction_nearest: bool,
    /// `PARALLEL_STREETS_SCOPE.md` PS-1 (owner Rulings FY, GC, GF): the
    /// town-type rule, the direction field and the ground gate
    /// (`cartalith_urban::field`), reported on [`UrbanLayout::parallel`].
    /// **With it on, a town with a grain grows differently** (PS-2, owner Ruling GM, 2026-11-22:
    /// back streets, cross lanes and a heading bent toward the grain, `cartalith_urban::growth`;
    /// a town with no grain, a village and a radial town are laid out exactly as with it off).
    /// **Not a `_umPlaceContext` field** and not in the reference, so `false` (the `Default`) is no
    /// plan and today's layout. The app sets it
    /// from `WorldParams::urban_parallel_streets`, off in the app until the
    /// owner rules at PS-7 (`DECISIONS.md` section 7p).
    pub parallel_streets: bool,
    /// RR-T1 (Ruling FE item 4, `RIVER_REALISM_SCOPE.md`): the polylines the
    /// map draws the rivers with (grid cells, the traced frame), so a riverbank
    /// town's river is the curve the map draws, not the raw trace
    /// ([`um_water_ctx_box_smooth`]). **Not a `_umPlaceContext` field**; `None`
    /// (the `Default`) is today's raw centreline. The app sets it from
    /// `WorldParams::urban_river_smooth`.
    pub river_smooth: Option<&'a [DrawnRiver]>,
    /// Ruling HM (owner, 2026-11-23): the town is laid around the drawn
    /// river's edge, not around its cell ([`BankOrigin`]). **Not a
    /// `_umPlaceContext` field** and not in the reference, so `None` (the
    /// `Default`) is the town around its cell and every JS-captured golden is
    /// unmoved by control flow. The app sets it from
    /// `WorldParams::civ.bank_sites` for a settlement whose cell centre lies
    /// inside its drawn river (`cartalith-godot`'s `bank_site::town_origin`).
    pub origin: Option<BankOrigin>,
    /// Ruling HS (owner, 2026-11-23): the world's hazard fields and the two
    /// setback switches (`urban_coastal_setback`, `urban_floodplain_setback`),
    /// read over the town's box into [`UrbanContext::setback`]
    /// ([`crate::setback::setback_ctx`]). **Not a `_umPlaceContext` field**
    /// and not in the reference, so `None` (the `Default`) is the reference
    /// layout and every JS-captured golden is unmoved by control flow. The
    /// app sets it where either switch is on.
    pub setback: Option<&'a crate::setback::SetbackFields>,
    /// **TL-5** (`WorldParams::urban_snap_inputs`, 2026-11-30): the context's world-derived reals are snapped to the
    /// precision `site_hash` stores them at ([`crate::town_freeze::snap_world_inputs`]), so a town reopened on
    /// another machine is laid out from the same bits whenever its digest agrees. **Not a `_umPlaceContext`
    /// field** and not in the reference, so `false` (the `Default`) is the unrounded reference context and every
    /// JS-captured golden is unmoved by control flow.
    pub snap_inputs: bool,
}

/// **Ruling HM** (owner, 2026-11-23: *the town plan is laid around the same
/// drawn-edge point as the marker*): where a river settlement's town box is
/// centred instead of on its cell.
///
/// The host computes it from the river the map draws (this crate cannot see
/// the drawn widths); the adapter reads the town's water and relief round
/// [`Self::at`] and reports the cell's place in the box as
/// [`UrbanLayout::pin`], so every renderer that anchors `pin` on the cell
/// draws the town round the edge point with no change of its own.
///
/// **What stays on the cell**: the seed (a town keeps its identity), the site
/// kind, the wall's relative elevation and the host's roads, which are laid
/// from the market as offsets from the cell exactly as before, so a town
/// keeps every road it had (inside the box they are drawn up to
/// [`Self::at`]'s offset from the map's own road).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BankOrigin {
    /// The box centre, grid cells, this adapter's frame (cell `c` at `c`,
    /// like `(px, py)`; **not** the traced frame's `c + 0.5`).
    pub at: (f64, f64),
    /// How far [`Self::at`] stands from the drawn centreline it was moved off,
    /// metres. Sizes the town's box ([`um_keep_river_box`]).
    pub river_m: f64,
}

/// The widest channel a town lays for its own river, metres: the reference's
/// clamp in [`um_water_ctx_box_smooth`] (`min(46, 10 + 7 * order)`, whose
/// literal stays where the reference has it). A river wider than this in a
/// town's water is one the map's drawn width made so (Ruling HM,
/// [`DrawnRiver::widths`]).
pub const TOWN_CHANNEL_MAX_M: f64 = 46.0;

/// **Ruling HM: the box of a town laid round the drawn edge.** `(width,
/// height)`, metres: the reference's [`SITE_WM`] by [`SITE_HM`] grown on
/// every side by `river_m`, how far the box centre stands from its river's
/// centreline. `None` for a town with no [`BankOrigin`]: the reference's box.
///
/// Two reasons, one rule. **The town keeps its river**: the centreline is
/// `river_m` from the centre and each half side is more than that, so the
/// river is inside the box whichever way it lies (`um_water_ctx_box_smooth`
/// keeps only a river that enters the box, and its water raster covers the
/// box alone; on a 384-cell grid over 800 km the widest drawn river is a
/// cell, 2 083 m, wide, so its edge is 1 042 m from its centreline, past the
/// 625 m of `crate::SUIT_RIVER_FRONT_M`). **And the town keeps its land**:
/// a town on the centreline of a narrow channel had half the box on each
/// bank; moved to the edge of a river as wide as the map draws it, the same
/// box is water from just in front of the market to its far side (measured
/// on seed 483920 at 384 cells with the reference box: a capital of 20 000
/// housed 37 % where it had housed 87 %).
pub fn um_keep_river_box(origin: Option<BankOrigin>) -> Option<(f64, f64)> {
    let grow = 2.0 * js_max(0.0, origin?.river_m);
    Some((SITE_WM + grow, SITE_HM + grow))
}

/// How far from the water, in cells of the town's 22 m water raster, a road
/// point [`roads_on_the_bank`] moves is put. **A labelled judgement**, two
/// cells (44 m): the raster's edge is up to a cell off the channel the
/// layout measures exactly (`cartalith_urban::Site::use_riverbank`), and the
/// layout smooths a road's corners (`chaikin`), which cuts them toward the
/// water; at the edge itself the layout struck the pressed road as a water
/// crossing (seed 912345 #53 at 384 cells: one 12 m street).
pub const ROAD_BANK_CLEAR_CELLS: f64 = 2.0;

/// **Ruling HM: a town's roads keep to its market's bank.** The host's roads
/// (`paths`: metre offsets from the box centre, [`um_primary_paths_reach`])
/// with every point that falls in the town's water (`water`'s mask: sea, lake
/// and every drawn river at the width the map draws it) moved to the nearest
/// dry raster cell the market can walk to without crossing water.
///
/// Why: the map routes a road cell by cell, so a valley road runs on the
/// river's own cells and a road that ends at a river settlement ends on the
/// centreline. While a town's river was a 12 to 46 m channel that cost a
/// bridge; at the map's width (hundreds of metres on a coarse grid) the
/// layout strikes every street that touches the water
/// (`cartalith_urban::cleanup::remove_water_crossings`) and a street village
/// is left with no street at all (measured on seed 483920 at 384 cells:
/// hamlets housing 1 to 13 % of their target). A road pressed to the bank is
/// what such a road is on the ground: it follows the river, it does not run
/// in it.
///
/// A moved point goes to a cell at least [`ROAD_BANK_CLEAR_CELLS`] raster
/// cells from the water, not to the water's edge.
///
/// Leaves a path untouched when the box centre itself is in water (no bank to
/// keep to) and points outside the box (the layout drops them). Must never
/// move a dry point.
fn roads_on_the_bank(paths: Vec<Vec<Vec2>>, water: &WaterCtx, wm: f64, hm: f64) -> Vec<Vec<Vec2>> {
    let (mw, mh, cm) = (water.mw, water.mh, water.cell_m);
    let cell = |x: f64, y: f64| -> Option<usize> {
        let (i, j) = ((x / cm).floor(), (y / cm).floor());
        (i >= 0.0 && j >= 0.0 && (i as usize) < mw && (j as usize) < mh).then(|| j as usize * mw + i as usize)
    };
    let Some(start) = cell(wm / 2.0, hm / 2.0).filter(|&k| water.mask[k] == 0) else { return paths };
    // The dry cells joined to the market's (4-neighbours).
    let mut bank = vec![false; mw * mh];
    let mut stack = vec![start];
    bank[start] = true;
    while let Some(k) = stack.pop() {
        let (i, j) = (k % mw, k / mw);
        for (ni, nj) in [(i.wrapping_sub(1), j), (i + 1, j), (i, j.wrapping_sub(1)), (i, j + 1)] {
            if ni < mw && nj < mh && !bank[nj * mw + ni] && water.mask[nj * mw + ni] == 0 {
                bank[nj * mw + ni] = true;
                stack.push(nj * mw + ni);
            }
        }
    }
    let centre = |k: usize| Vec2::new(((k % mw) as f64 + 0.5) * cm, ((k / mw) as f64 + 0.5) * cm);
    paths
        .into_iter()
        .map(|path| {
            path.into_iter()
                .map(|o| {
                    let p = Vec2::new(wm / 2.0 + o.x, hm / 2.0 + o.y);
                    match cell(p.x, p.y) {
                        Some(k) if !bank[k] => {
                            // Nearest cell of the market's bank; the first found on a tie.
                            let near = (0..mw * mh).filter(|&c| bank[c] && water.dt[c] >= ROAD_BANK_CLEAR_CELLS).map(|c| (centre(c), c)).min_by(|a, b| a.0.dist(p).total_cmp(&b.0.dist(p)).then(a.1.cmp(&b.1)));
                            near.map_or(o, |(q, _)| Vec2::new(q.x - wm / 2.0, q.y - hm / 2.0))
                        }
                        _ => o,
                    }
                })
                .collect()
        })
        .collect()
}

/// `_umPlaceContext` with no place-editor overrides — see [`PlaceOverrides`].
///
/// Builds everything the layout needs about one settlement (site, water, terrain, roads, wall,
/// seed) from the world. Equal to [`um_place_context_with`] with `PlaceOverrides::default()`, which
/// is the state every settlement holds in the reference, so golden callers get exactly the
/// reference's town.
pub fn um_place_context(w: &UrbanWorld, s: &NamedSettlement, ways: &[Way]) -> UrbanContext {
    um_place_context_with(w, s, ways, &PlaceOverrides::default())
}

/// `_umPlaceContext`, with the place editor's overrides.
///
/// The seed comes from the cell and the world seed only; a `variant` mixes into it and nothing
/// else, so every other input is the same town's. The §7p switches (harbour front, bank origin,
/// river stretch) each take the reference's expression by control flow when off. It must never
/// read the overrides to change the site kind, the wall or the roads of a town the host has not
/// asked about.
pub fn um_place_context_with(
    w: &UrbanWorld,
    s: &NamedSettlement,
    ways: &[Way],
    o: &PlaceOverrides,
) -> UrbanContext {
    let px = s.placement.x as f64;
    let py = s.placement.y as f64;
    let pop = js_max(20.0, s.pop as f64);
    // `(p.umAge!=null)?p.umAge:_umInferAge(pop)`.
    let age = o.age_override.unwrap_or_else(|| um_infer_age(pop));
    let seed_f = cartalith_noise::hash(px as i32, py as i32, w.world_seed);
    let seed = (seed_f * 4294967295.0).floor() as u32;
    // Not a reference field: a variant mixes into the seed and nothing else,
    // so every other input (site, water, terrain, roads) is the same town's.
    let seed = o.variant.map_or(seed, |v| seed ^ v.wrapping_mul(0x9E37_79B9));
    // Ruling FK item 1: with `harbour_front` a river ending in a seaside box
    // is carried to its sea; off, `um_water_ctx` by control flow.
    // Ruling HM: where the box is centred, `(bx, by)`: the drawn river's edge
    // (`PlaceOverrides::origin`), else the cell. The water and the relief are
    // read round it; the seed above, the site kind, the wall and the roads
    // stay the cell's ([`BankOrigin`]). Such a town is laid out in a box
    // grown by its distance from the river ([`um_keep_river_box`]), so it
    // keeps its river and its land; `None`: the reference's.
    let (bx, by) = o.origin.map_or((px, py), |b| b.at);
    // Whether the host handed over the map's drawn widths (`DrawnRiver::widths`, `civ.bank_sites`).
    let wide_water = o.riverbank && o.river_smooth.is_some_and(|r| r.iter().any(|d| !d.widths.is_empty()));
    let keep_box = um_keep_river_box(o.origin);
    let (kw, kh) = keep_box.unwrap_or((SITE_WM, SITE_HM));
    let water = um_water_ctx_box_bind(w, bx, by, o.harbour_front, kw, kh, o.river_smooth.filter(|_| o.riverbank), o.junction_nearest);
    // Ruling HM: a town that stays round its cell (clear of the drawn river, so no origin) beside a
    // river the map draws wider than a town's own channel loses that width of its box to water; its
    // box grows by the river's width, read again. (`um_keep_river_box` does the same for a town with
    // an origin, from its distance to the river.)
    let wide_m = water.as_ref().and_then(|u| u.ctx.river_width_m).filter(|&rw| wide_water && o.origin.is_none() && rw > TOWN_CHANNEL_MAX_M);
    let (keep_box, (kw, kh)) = match wide_m {
        Some(rw) => (Some((SITE_WM + rw, SITE_HM + rw)), (SITE_WM + rw, SITE_HM + rw)),
        None => (keep_box, (kw, kh)),
    };
    let water = if wide_m.is_some() { um_water_ctx_box_bind(w, bx, by, o.harbour_front, kw, kh, o.river_smooth.filter(|_| o.riverbank), o.junction_nearest) } else { water };
    let harbour_front = o.harbour_front && water.as_ref().is_some_and(|u| u.sea_frac > BOX_SEA_FRAC);
    let site_kind = box_water_kind(w, um_site_kind_from_terrain(w, px, py), water.as_ref());
    let terrain = um_terrain_ctx_box(w, bx, by, kw, kh);
    // Ruling FN: a river town stretched along its river is laid out in a
    // larger box, from the water and relief of that box. The site kind and
    // the harbour front stay the reference box's answers. `None` (the switch
    // off, or a town the ruling does not reach): the reference's box.
    let stretch = o.river_stretch.and_then(|others| {
        let ok = o.riverbank && site_kind_stretches(site_kind) && !harbour_front && water.as_ref().is_some_and(|u| u.sea_frac <= BOX_SEA_FRAC && u.ctx.has_real_river_path());
        if !ok {
            return None;
        }
        river_stretch_plan(w, (bx, by), (px, py), seed, site_kind, pop, others, o.river_smooth.filter(|_| o.riverbank), o.junction_nearest)
    });
    // Ruling FQ (owner, 2026-11-16): the context is built for the
    // reference's box first; a stretched town's context is built for its
    // larger box and carries the reference one as `plain`, which
    // [`run_layout`] lays out instead when the stretched layout fails
    // `cartalith_urban::stretch::stretch_holds`.
    let build = |water: Option<UmWater>, terrain: Option<TerrainCtx>, site_box: Option<(f64, f64)>, river_stretch: Option<cartalith_urban::stretch::StretchPlan>, plain: Option<Box<UrbanContext>>| -> UrbanContext {
        // v0.98: with real water the geometry is already in position, so no
        // rotation is needed and the reference bypasses `_umTerrainOrient`.
        let orient = if water.is_some() { 0.0 } else { um_terrain_orient(w, px, py, site_kind) };
        // `wallStyle=_umWallSpec(p)`. The three inputs this port's
        // [`NamedSettlement`] does not carry (`umWalls`, `traits`,
        // `specialisation`) come from `o`; `PlaceOverrides::default()` supplies the
        // value every settlement holds in the reference before anything sets one,
        // which is what [`SiteProfileWorld::walled`] documents for the other caller
        // of this same ladder.
        let wall_style = um_wall_spec(&WallPlace {
            walls_override: o.walls_override,
            kind: s.placement.kind,
            pop,
            fortified_trait: o.fortified_trait,
            age_override: o.age_override,
            specialisation: o.specialisation,
            relative_elevation: civ_relative_elevation(w.field, w.gw, w.gh, w.sea_level, px, py),
        });
        // `const spec=(p.specialisation&&p.specialisation!=='none')?p.specialisation:null;`
        // then `const economy=spec?{...}:null` — one truthiness test, two uses.
        let spec = o.specialisation.filter(|&k| !k.is_empty() && k != "none");
        // `(spec==='mining')?_umOreBearing(p,orient):null`. Computed after `orient`,
        // as the reference computes it, because the bearing is expressed in the
        // layout's local frame.
        let ore_bearing = spec
            .filter(|&k| k == "mining")
            .and_then(|_| o.resources)
            .and_then(|r| um_ore_bearing(r, w.gw, w.gh, px, py, orient));
        let economy = spec.map(|k| Economy {
            specialisation: Some(k.to_string()),
            // The reference stores the angle in this slot; this port's field is a
            // `bool`, so it carries presence only and `GenOpts::ore_bearing` carries
            // the angle. See this module's header.
            ore_bearing: ore_bearing.is_some(),
        });
        let primary_paths = {
            let paths = um_primary_paths_reach(ways, px, py, w.gw, w.map_width_km, orient, site_box.map_or(js_max(SITE_WM, SITE_HM), |b| js_max(b.0, b.1)));
            // Ruling HM: beside a river as wide as the map draws it, the roads keep to the
            // market's bank. Only where the map's widths reached this town's water.
            match (paths, water.as_ref()) {
                (Some(p), Some(u)) if wide_water => Some(roads_on_the_bank(p, &u.ctx, site_box.map_or(SITE_WM, |b| b.0), site_box.map_or(SITE_HM, |b| b.1))),
                (p, _) => p,
            }
        };
        // Ruling HS: the hazard raster over this box (the box `water` was read for).
        let (sbw, sbh) = site_box.unwrap_or((SITE_WM, SITE_HM));
        let setback = o.setback.zip(water.as_ref()).map(|(f, u)| crate::setback::setback_ctx(w, f, &u.ctx, bx, by, sbw, sbh, u.sea_frac > BOX_SEA_FRAC, u.sea_frac > 0.0));
        let mut ctx = UrbanContext {
            setback,
            seed,
            culture: o.culture.map(str::to_string),
            pop: js_min(20000.0, js_max(400.0, pop)),
            site_kind,
            orient,
            settlement_age: age,
            wall_style,
            walls: wall_style != "none",
            harbour_scale: um_harbour_scale(pop, site_kind),
            fortified: o.fortified_trait,
            economy,
            ore_bearing,
            water,
            terrain,
            route_ends: um_route_ends(ways, px, py, w.gw, site_box.map_or(SITE_WM, |b| b.0), site_box.map_or(SITE_HM, |b| b.1), orient),
            primary_paths,
            faith: o.faith.map(str::to_string),
            wall_hug: o.wall_hug,
            riverbank: o.riverbank,
            street_village: o.street_village,
            market_scale: o.market_scale,
            burgage: o.burgage,
            market_road_bank: o.market_road_bank,
            water_widen: o.water_widen,
            town_bridge_search: o.town_bridge_search,
            water_cuts: o.water_cuts,
            water_edges: o.water_edges,
            parallel_streets: o.parallel_streets,
            harbour_front,
            site_box,
            river_stretch,
            plain,
            // Ruling HM: the box centre's offset from the cell, metres; zero for a town on
            // the map's wide water that stays round its cell.
            origin_m: (wide_water || o.origin.is_some()).then(|| o.origin.map_or(Vec2::new(0.0, 0.0), |b| Vec2::new((b.at.0 - px) / w.grid_per_meter(), (b.at.1 - py) / w.grid_per_meter()))),
        };
        // TL-5 (`PlaceOverrides::snap_inputs`): the reals the layout reads at the digest's precision. `plain`, built
        // by this same closure, was snapped when it was built.
        if o.snap_inputs {
            crate::town_freeze::snap_world_inputs(&mut ctx);
        }
        ctx
    };
    let plain = build(water, terrain, keep_box, None, None);
    match stretch {
        // A stretched box whose water cannot be read (never seen: the plan
        // itself read water over a larger box) keeps the reference's box.
        // Ruling HM: never smaller than the box that keeps the town's river.
        Some((plan, (bw, bh))) => {
            let (bw, bh) = (js_max(bw, kw), js_max(bh, kh));
            match um_water_ctx_box_bind(w, bx, by, false, bw, bh, o.river_smooth.filter(|_| o.riverbank), o.junction_nearest) {
                Some(sw) => build(Some(sw), um_terrain_ctx_box(w, bx, by, bw, bh), Some((bw, bh)), Some(plan), Some(Box::new(plain))),
                None => plain,
            }
        }
        None => plain,
    }
}

/// **Ruling FQ** (owner, 2026-11-16): the box, `(width, height)` metres,
/// settlement `s`'s layout is planned in under the overrides `o`: a
/// stretched river town's [`UrbanContext::site_box`], else the reference's
/// [`SITE_WM`] by [`SITE_HM`]. Centred on the map pin. For a host that must
/// know a town's extent before laying it out (the map's town layer culls and
/// claims pins by it), without `generate`.
///
/// It is the planned box: where [`run_layout`] refuses the stretched layout
/// (`cartalith_urban::stretch::stretch_holds`) the town is laid out in the
/// reference's box, so this is an upper bound on the drawn town, and a
/// finished layout's own `wm` by `hm` is the exact answer.
///
/// Reads only what decides the stretch: a town the plan refuses outright
/// (the switch off, `urban_riverbank` off, or under
/// `cartalith_urban::stretch::STRETCH_MIN_POP` or the
/// `STRETCH_ACROSS_M` reach) answers without reading any water; the rest
/// runs [`um_place_context_with`]'s own gate and plan, so the answer is
/// that function's, never a second copy of its rules.
pub fn um_layout_box(w: &UrbanWorld, s: &NamedSettlement, o: &PlaceOverrides) -> (f64, f64) {
    if !um_stretch_gate(s, o) {
        return (SITE_WM, SITE_HM);
    }
    um_place_context_with(w, s, &[], o).site_box.unwrap_or((SITE_WM, SITE_HM))
}

/// Whether settlement `s` under the overrides `o` can be stretched at all
/// (Ruling FN), read without any water: the switch on
/// (`o.river_stretch`), `urban_riverbank` on, a population of
/// `cartalith_urban::stretch::STRETCH_MIN_POP` and up and a reach over
/// `STRETCH_ACROSS_M`, the two refusals `plan_river_stretch` makes first.
/// `false` means the town is laid out in the reference's box; `true` only
/// that its context must be built to know. Split out of [`um_layout_box`]
/// (2026-11-17) so the app's box call skips every other town cheaply.
pub fn um_stretch_gate(s: &NamedSettlement, o: &PlaceOverrides) -> bool {
    let pop = js_min(20000.0, js_max(400.0, js_max(20.0, s.pop as f64)));
    let reach = cartalith_urban::generate::town_reach_m(pop);
    o.river_stretch.is_some() && o.riverbank && pop >= cartalith_urban::stretch::STRETCH_MIN_POP && reach > cartalith_urban::stretch::STRETCH_ACROSS_M
}

/// The site kinds a Ruling FN stretch reaches: a river through the town box
/// (`river`, or `riverthrough`, a river town the proxy also saw sea near).
fn site_kind_stretches(kind: &str) -> bool {
    kind == "river" || kind == "riverthrough"
}

/// **Not the reference** -- Ruling FN (owner 2026-11-16): how the river town
/// at grid point `(px, py)` (layout seed `seed`, site kind `kind`, population
/// `pop`) is stretched along its river, and the box it is then laid out in,
/// `(width, height)` metres; `None` when it is not stretched.
///
/// The plan is made on a probe box large enough for the longest stretch
/// (`STRETCH_ALONG_MAX_RF` times the town's reach each way, plus its reach
/// and the box margin), built exactly as `cartalith_urban::generate` builds a
/// riverbank site (the centreline resampled by
/// `cartalith_urban::riverbank::fine_river_path`, the riverbank geometry
/// switched on), so its walk reads the same banks the layout will.
/// `others` is every settlement as `(x, y, pop)` in grid cells; the one at
/// `cell` (this town's own cell; `(px, py)` is where its box is centred, the
/// cell itself unless Ruling HM's [`BankOrigin`] moved it) is skipped, and each other one's reach is
/// `cartalith_urban::generate::town_reach_m` of its clamped population.
/// Must never stretch a town under `STRETCH_MIN_POP` (the plan refuses) nor
/// return a box smaller than the reference's.
fn river_stretch_plan(w: &UrbanWorld, (px, py): (f64, f64), cell: (f64, f64), seed: u32, kind: &str, pop: f64, others: &[(f64, f64, f64)], smooth: Option<&[DrawnRiver]>, nearest: bool) -> Option<(cartalith_urban::stretch::StretchPlan, (f64, f64))> {
    use cartalith_urban::stretch::{STRETCH_ALONG_MAX_RF, STRETCH_BOX_MARGIN_M, StretchNeighbour, plan_river_stretch, stretch_half_box};
    let pop_target = js_max(400.0, js_min(20000.0, pop));
    let max_rf = cartalith_urban::generate::town_reach_m(pop_target);
    // Ruling FQ: the plan refuses these two (`plan_river_stretch`'s first
    // test) whatever the site, so refuse them before reading a probe box's
    // water and relief: a speed-up only, the answer is the plan's.
    if pop_target < cartalith_urban::stretch::STRETCH_MIN_POP || !(max_rf > cartalith_urban::stretch::STRETCH_ACROSS_M) {
        return None;
    }
    let half = max_rf * (STRETCH_ALONG_MAX_RF + 1.0) + STRETCH_BOX_MARGIN_M;
    let (pw, ph) = (2.0 * half, 2.0 * half);
    let water = um_water_ctx_box_bind(w, px, py, false, pw, ph, smooth, nearest)?;
    let mut ctx = water.ctx;
    let fine = ctx.river_path.as_deref().filter(|p| p.len() >= 2).and_then(|p| cartalith_urban::riverbank::fine_river_path(p, pw, ph));
    if let Some(f) = fine {
        ctx.river_path = Some(f);
    }
    let terrain = um_terrain_ctx_box(w, px, py, pw, ph);
    let mut site = cartalith_urban::site::build_site(seed, pw, ph, kind, cartalith_urban::site::SiteOpts { water: Some(ctx), terrain, economy: None });
    if !site.use_riverbank() {
        return None;
    }
    let gpm = w.grid_per_meter();
    let market = Vec2::new(half, half);
    let neighbours: Vec<StretchNeighbour> = others
        .iter()
        .filter(|&&(x, y, _)| !(x == cell.0 && y == cell.1))
        .map(|&(x, y, p)| StretchNeighbour {
            at: Vec2::new(half + (x - px) / gpm, half + (y - py) / gpm),
            reach_m: cartalith_urban::generate::town_reach_m(js_max(400.0, js_min(20000.0, p))),
        })
        .collect();
    let plan = plan_river_stretch(&site, market, max_rf, pop_target, &neighbours)?;
    let (hx, hy) = stretch_half_box(&site.river, market, plan);
    Some((plan, (2.0 * hx, 2.0 * hy)))
}

// ------------------------------------------------------------- the layout --

/// One street of the produced skeleton — a straight segment between two graph
/// nodes, in local box metres.
///
/// Flattened for the bridge so the shell draws streets without the layout's graph. A street that
/// bends is several edges; width `w` is the edge's own width in metres as the generator set it (copied from the graph edge),
/// meant for drawing, never as a clearance for buildings (those are placed from the parcels).
pub struct LayoutEdge {
    pub a: Vec2,
    pub b: Vec2,
    /// `primary` | `ringroad` | `quay` | `street` | `lane` — the reference's
    /// own five (`_umDrawLayout`'s `wFill` table, line 22811). `ringroad` comes
    /// from `supersedeWall` demolishing a superseded circuit and `quay` from
    /// `buildHarbour`; both were unreachable while [`run_layout`] ran its own
    /// stage subset, and both are reachable now.
    pub cls: &'static str,
    pub w: f64,
}

/// One buildable lot, flattened for the bridge: the reference's strip parcel,
/// which is the smallest thing this port generates.
///
/// **A parcel is not a building.** [`UrbanLayout::buildings`] is the footprints
/// `buildBuildings` puts *inside* these lots, and a lot with no building on it
/// is a real generated answer (`assignDistricts` leaves some empty, and the
/// terrain-suitability gate empties more).
pub struct LayoutParcel {
    /// The lot quad, in the reference's `[P0, P1, Q1, Q0]` winding —
    /// `poly[0]`/`poly[1]` are the street frontage, `poly[3]`/`poly[2]` the
    /// back.
    pub poly: Vec<Vec2>,
    pub area: f64,
    pub edge_cls: &'static str,
    /// 0..1, stable per lot. See `cartalith_urban::Parcel::tone`.
    pub tone: f64,
    /// `assignDistricts`' tag: `market` | `burgher` | `artisan` | `craftriver`
    /// | `harbour` | `suburb` | `agrarian` | `church` | `faubourg` (this port's
    /// own, `cartalith_urban::wallside`, not the reference's), plus the five economy
    /// overrides no settlement in this port can reach (see the module header on
    /// `economy`). `""` on a lot the pass never tagged.
    pub district: &'static str,
}

/// What [`run_layout`] produces — a projection of [`cartalith_urban::Town`],
/// which is `generate()`'s own return value.
///
/// Every field is engine output, never a placeholder. Where a collection is
/// **empty** that is now a real answer rather than a missing port: a hamlet the
/// wall ladder never walled has no [`WallState::ring`], a Venus profile has no
/// [`Self::farmland`] of the strip kind, a landlocked site has no
/// [`Self::harbour_pt`].
pub struct UrbanLayout {
    pub wm: f64,
    pub hm: f64,
    /// `anchors.market` — the point the whole town is organised around, and,
    /// in the reference, the point the map renderer anchors onto the
    /// settlement's real position (since Ruling FK, [`Self::pin`] is).
    pub market: Vec2,
    /// `cartalith_urban::Town::pin`: where the settlement's real position
    /// falls in this layout, the point a renderer anchors the layout on. The
    /// market, except where Ruling FK's harbour front moved the market toward
    /// the sea (then the box centre, so the layout's water lies on the map's).
    pub pin: Vec2,
    /// Ruling HS: `cartalith_urban::Town::setback`, the market's setback
    /// record (present only where a hazard reason was found).
    pub setback: Option<cartalith_urban::setback::Setback>,
    /// Ruling HS: `cartalith_urban::Town::setback_refused`, the set-back
    /// layout housed too few and the layout without the rule was kept.
    pub setback_refused: bool,
    /// Ruling IX: `cartalith_urban::Town::coast_unread`, a coast the grid is too coarse to read ("no reading").
    pub coast_unread: bool,
    /// CS-3: `cartalith_urban::Town::landing`, where the town's path from its market reaches the water and the walk
    /// there. `None` for a town with no landing (and for a frozen town, whose row does not carry the report).
    pub landing: Option<cartalith_urban::setback::Landing>,
    /// `anchors.prov` — the reference's own derivation string for the market
    /// placement, one of three fixed values.
    pub market_prov: &'static str,
    pub site_kind: String,
    /// Radians; the drawing rotates the layout back by this so a synthetic
    /// river runs the way the real terrain does. `0.0` on the real-water path.
    pub orient: f64,
    /// `site.waterPoly` — the town's water body outline, local metres. Empty
    /// on a landlocked site.
    pub water_poly: Vec<Vec2>,
    /// `site.river` — the centreline (real, when [`um_water_ctx`] supplied
    /// one; the traced shoreline for a purely coastal site).
    pub river: Vec<Vec2>,
    pub river_w: f64,
    /// `site.bridgePt` — the flattest crossing point `buildSite` chose, which
    /// is a *site* fact and a *candidate*: it exists whether or not a road ever
    /// crossed there. It is **not** `site.bridges`, which is
    /// [`Self::bridges`] below.
    pub bridge_pt: Option<Vec2>,
    /// `site.bridges` — `detectRiverCrossings`' answer about where a **live**
    /// road really crosses the **real** river, run on the final graph after
    /// `removeWaterCrossings`, `privatizeAlleys` and `clearFortZone`.
    ///
    /// `None` and `Some` are the reference's own `site.bridges || null`, and
    /// the detector never writes an empty vector: `None` covers both "the site
    /// has no real river to cross" (its two guards, [`Self::uses_real_water`]
    /// being the one this type carries) and "no live non-quay road met the
    /// centreline". Carried whole rather than reduced to a count, because a
    /// [`Bridge`]'s `pt` and `dir` are what a renderer needs to strike the
    /// span across the river — the reference's own three renderers all take
    /// exactly that pair plus [`Self::river_w`].
    pub bridges: Option<Vec<Bridge>>,
    /// `site.ford` — the unbridged fallback, and the *other* branch of the same
    /// three-way: a through-town with a `bridgePt` and no crossing road at all.
    /// Mutually exclusive with [`Self::bridges`] by construction
    /// ([`cartalith_urban::Crossings`] is an enum), so both `None` is "neither",
    /// not "unknown".
    pub ford: Option<Ford>,
    /// `site.routeEnds` — the approach-road endpoints on the box edge, real
    /// (from [`um_route_ends`]) or `build_site`'s synthetic ones.
    pub route_ends: Vec<Vec2>,
    /// `harbour.pt` — `buildHarbour`'s own works, not `buildSite`'s candidate
    /// point. `None` both when the site has no harbour and when `buildHarbour`
    /// refused one (unnavigable water, or a cliff shore).
    pub harbour_pt: Option<Vec2>,
    /// `buildHarbour`'s whole works, carried through untouched (`CITY_MAP_LOOK_SCOPE.md` CL-9,
    /// Q9: cross the pier geometry). The timber piers (`piers`) and the breakwater mole (`mole`)
    /// are what a renderer draws; the quay and the defence ride along because they are the same
    /// value, not because anything reads them yet. `Some` exactly when [`Self::harbour_pt`] is
    /// (it is that value's own `pt`). **Additive**: it is a copy of what `generate()` already
    /// returned, so no generated value moves (the test
    /// `the_harbour_works_cross_additively_and_move_no_generated_value` pins a digest of every
    /// earlier field captured before this one existed).
    pub harbour: Option<cartalith_urban::HarbourWorks>,
    /// **Ruling JA item 1** (`urban_sea_quay`): a river-through town's sea quay beside its river port
    /// (`cartalith_urban::Town::sea_harbour`), carried through untouched. `None` with the switch off and on every
    /// other town; drawn and frozen like [`Self::harbour`].
    pub sea_harbour: Option<cartalith_urban::HarbourWorks>,
    pub edges: Vec<LayoutEdge>,
    /// The town blocks — the faces of the street graph, inset to their
    /// buildable interiors. The polygon only; the face, ids and edge distances
    /// stay engine-side, since nothing draws them.
    pub blocks: Vec<Vec<Vec2>>,
    /// Parallel to [`Self::blocks`]: `true` for the one face holding the market
    /// square, which is kept unbuilt. Empty-parallel rather than folded into a
    /// struct for the same reason the parcels go across as parallel arrays —
    /// a town runs to a few thousand of these and the renderer only ever walks
    /// them in order.
    pub block_plaza: Vec<bool>,
    /// The market place, when the site had a primary to widen. [`Plaza::poly`]
    /// is the square's own outline, which the reference strokes over the block
    /// fill (`_cvDrawCity`, declared at reference line 23021; the plaza stroke
    /// itself is line 23046). `_umDrawLayoutDetailed`, cited here until
    /// 2026-08-31, exists nowhere in the reference -- the line number was right
    /// and the name was invented.
    pub plaza: Option<Plaza>,
    /// The strip parcels, each now carrying its district.
    pub parcels: Vec<LayoutParcel>,
    /// `buildBuildings` plus `buildFaithSites`' inserts — the footprints inside
    /// the lots, with the ridge line the reference strokes over each roof.
    pub buildings: Vec<Building>,
    /// Parallel to [`Self::buildings`]: the `tone` of the lot each footprint
    /// stands on, resolved here from `Building::parcel` so a renderer does not
    /// have to.
    ///
    /// It is resolved **once per layout** rather than once per redraw, which is
    /// the whole reason it exists as a field: `urban_layout_draw.gd` shades
    /// every roof by this scalar and a town runs to a few thousand of them.
    ///
    /// `0.5` — the middle of the weathering range — for a footprint whose lot
    /// id does not resolve. Nothing in the engine produces one today: every
    /// `Building` is constructed with `parcel: par.id.clone()` (four sites in
    /// `districts.rs`, checked one at a time), and the only other thing that
    /// touches the vector is `build_faith_sites`, which *retains* — it removes
    /// buildings and never pushes one. The fallback is there because a missing
    /// key must not panic across the gdext boundary, not because it is expected.
    pub building_tone: Vec<f64>,
    /// Parallel to [`Self::buildings`]: whether each footprint's area centroid
    /// lies inside the wall's containment ring (`wall.ring`), by the
    /// reference's own crossing-number test (`pointInPoly`). `None` on an
    /// unwalled town, where "inside the wall" has no answer.
    ///
    /// **This is geometry, not a district.** `Building::district` was tried as
    /// the proxy on 2026-09-13 and reverted: `assign_districts` hands out
    /// `market`/`craftriver` *before* its in-wall test and `harbour` after it,
    /// and the economy retags ignore the wall entirely, so 906 of 2 097
    /// buildings outside a measured wall carried an intramural district. This
    /// field reads nothing but the footprint and the ring.
    ///
    /// Centroid, not all-vertices: a footprint the ring's polyline cuts through
    /// is classified by where most of its area is. With the curtain's 15 m
    /// field-of-fire sweep (`clear_fort_zone`) such straddlers are rare, and a
    /// faubourg (exempt from that sweep) is built against the *outer* face.
    pub building_intramural: Option<Vec<bool>>,
    /// The whole wall record: the closed containment ring, its gates (land and
    /// water), its spurs, its style tag and its centroid. Carried entire rather
    /// than picked apart because that is one field against six and `WallState`
    /// is what `buildWall` writes — `ring: None` is an unwalled town.
    pub wall: WallState,
    /// [`cartalith_urban::Town::citadel`] carried through — **not the
    /// reference** (Ruling I / AC). `None` for every town under the size tier.
    /// Not part of [`Self::wall`]'s ring, so [`Self::building_intramural`] is
    /// unaffected by it.
    pub citadel: Option<cartalith_urban::Citadel>,
    /// What the wall hug did to this town's circuit (Ruling EW); `None` when the switch was off or there is no wall.
    pub wall_hug: Option<cartalith_urban::wallhug::HugOutcome>,
    /// `wallStyle` as *requested* ([`UrbanContext::wall_style`]), before
    /// `build_wall` maps `stone` onto its legacy `curtain` tag. The two differ
    /// by that one rename, and both are worth having: this one is the ladder's
    /// verdict, `wall.style` is what a renderer draws.
    pub wall_spec: &'static str,
    /// `buildMarkets`' specialised squares — the ones that multiply with rank
    /// (M-AMEN-1), each with a name and an outline. Distinct from
    /// [`Self::plaza`], which is the one chartered square carved out of the
    /// principal street.
    pub markets: Vec<Market>,
    /// `buildFarmland`'s strip or ring fields, split out of the detail list
    /// by kind (`field` / `pasture`, which are the only two kinds
    /// `strip_fields`/`ring_fields` emit).
    pub farmland: Vec<Detail>,
    /// **Every other entry of `Town::details`**, unfiltered: `build_details`'
    /// wells, market cross, crane, bollards, garden and orchard trees, fences,
    /// spoil heaps, drying racks and log booms, plus `build_waterway`'s canal
    /// ring when a culture profile asks for one. `farmland` + `details` is the
    /// whole of `Town::details` — a partition, not a filter.
    ///
    /// Until 2026-09-23 everything here was dropped on the floor with the
    /// comment that "neither of the reference's own map renderers draws them".
    /// That was true of `_umDrawLayout`, but the reference's third renderer,
    /// `_cvDrawCity`'s "max" tier (v2.11 line 23622), has a branch for all nine
    /// `build_details` kinds. It is kept a partition rather than a list of
    /// wanted kinds so a kind added upstream arrives here without an edit
    /// (`RC_ENGINE_CHANGES.md` §8.2's rule: reachability derived from what the
    /// generator emits, not from a hand-list).
    pub details: Vec<Detail>,
    /// `computeMetrics`' `totalLen`: metres of live street, measured after the
    /// lane passes, `removeWaterCrossings`, `privatizeAlleys` and
    /// `clearFortZone`. **Not** `grow`'s return, which `generate()` discards —
    /// see this module's header.
    pub street_len: f64,
    /// The head count `generate()` derives, 5.2 per built non-churchyard lot
    /// accumulated in parcel order. Distinct from [`Self::pop_target`], which
    /// is what was asked for.
    pub pop: f64,
    pub target_len: f64,
    pub max_rf: f64,
    /// `PARALLEL_STREETS_SCOPE.md` PS-1: the town's type, direction field and
    /// ground (`cartalith_urban::Town::parallel`). `None` with
    /// [`PlaceOverrides::parallel_streets`] off, under 1 500, or a street
    /// village; never a default plan.
    pub parallel: Option<cartalith_urban::field::ParallelPlan>,
    pub pop_target: f64,
    pub settlement_age: f64,
    pub uses_real_water: bool,
    pub uses_real_terrain: bool,
    /// v2.71's water clip (`RC_ENGINE_CHANGES.md` §8.2) — the site's real
    /// water mask ([`WaterCtx::water_runs`]), run-length encoded as
    /// `(min, max)` rectangle corners in this layout's own local box frame
    /// (the same `(0, 0)..(wm, hm)` [`Self::water_poly`] and [`Self::river`]
    /// are in).
    ///
    /// **Not** [`Self::water_poly`]: `buildSite` deliberately leaves that
    /// empty on the real-water coastal path (the map already paints the
    /// sea beneath the town, so the town must not paint a second one), and
    /// on a real-water river-like site fills it with an approximate
    /// river-band polygon rather than the mask. A renderer that must keep
    /// the settlement layer off real water needs this field, not that one —
    /// see the row's own trap: a clip keyed on `water_poly` alone passes
    /// every synthetic fixture and does nothing on 7 of 39 real towns.
    ///
    /// Empty on a synthetic site (`uses_real_water` false, no [`WaterCtx`]
    /// at all) or a real-water site whose mask has no wet cell.
    ///
    /// **With the riverbank geometry** (`Town::riverbank`, 2026-11-15) it is
    /// the sea and lake cells only (`WaterCtx::open_water_runs`): the site's
    /// water is then the channel itself, which `water_poly` already is, plus
    /// those cells, so this is still exactly what generation queried.
    pub water_mask_runs: Vec<(Vec2, Vec2)>,
    /// `Town::churches` -- every place of worship `build_faith_sites` sited,
    /// with its rite (FH-R2 R2-4, 2026-10-24). Crossed into
    /// `urban_bridge::layout_dict` as `"worship_sites"` and drawn by
    /// `urban_layout_draw.gd::_draw_worship` since 2026-10-25 (Ruling CY
    /// item 1), so the rite the ruling faction's religion selects is visible
    /// as its own building form. Empty for a hamlet or a `none` rite.
    pub faith_sites: Vec<cartalith_urban::FaithSite>,
    /// **Not the reference** (Ruling JH item 2, owner 2026-12-06; `urban_port_near_market`): the map's drawn river
    /// strokes through the box as `(a, b, width)` in local metres (`UmWater::strokes`), for the City Viewer to draw
    /// the town's river at instead of its own band ([`Self::water_poly`]), where the town's line is wider than every
    /// drawn stroke ([`view_river`]): the owner's 532187 #5 at 2 048 x 1 311 has a 385 m line where the map draws
    /// about 140 m, and Ruling JE's quay at the drawn edge stood inside the band the viewer drew. Drawing only: no
    /// generation stage reads it. Empty (the switch off, a town not on the riverbank geometry, a line no wider than
    /// the map's river, no drawn widths): the viewer draws the town's own water, as before.
    pub drawn_river: Vec<(Vec2, Vec2, f64)>,
}

/// [`UrbanLayout::drawn_river`]: the map's drawn river strokes, where `urban_port_near_market` is on, the town is
/// a river town on the riverbank geometry (so its raster runs, [`UrbanLayout::water_mask_runs`], hold no river band,
/// and the band is [`UrbanLayout::water_poly`] alone), and every drawn stroke through the box is narrower than the
/// town's own river line; else empty. Comparing against every stroke, not only the town's own river's, is a
/// labelled ceiling: a box that also holds a wider river keeps the town's band (the viewer would otherwise draw that
/// wider river from strokes and the town's narrower one too thin). Must never answer strokes the viewer would draw
/// narrower than a river the town's raster or line does not also hold.
fn view_river(ctx: &UrbanContext, t: &cartalith_urban::generate::Town) -> Vec<(Vec2, Vec2, f64)> {
    let on = ctx.setback.as_ref().is_some_and(|s| s.port_near_market);
    let river = t.site.kind == "river" || t.site.kind == "riverthrough";
    match ctx.water.as_ref() {
        Some(w) if on && river && t.riverbank && !w.strokes.is_empty() && w.strokes.iter().all(|s| s.2 < t.site.river_w) => w.strokes.clone(),
        _ => Vec::new(),
    }
}

/// [`cartalith_urban::generate`] — the reference's `generate()` (line 30931),
/// its 29 stages plus this port's three (wall lots, citadel, courtyard
/// rings), called with a [`GenOpts`] built out of `ctx`.
///
/// This function runs no generation stage itself. Everything below the
/// `GenOpts` literal is projection: [`cartalith_urban::Town`] into
/// [`UrbanLayout`].
///
/// `None` when the settlement sits in open water (`ctx.water.mostlyWater`),
/// which is `_umModelFor`'s own refusal: there is no shore to build on, so the
/// bare pin stays.
///
/// `rules`: `None` reproduces `_umPlaceContext`'s own behaviour exactly —
/// `generate()` takes `DEFAULT_RULES` — and is the load-bearing case every
/// existing golden-parity test in this crate and `cartalith-urban` is pinned
/// against. `Some(r)` reaches [`GenOpts::rules`] as `r.to_patch()`
/// ([`Rules::to_patch`]): a fully-populated patch, so it overwrites every
/// group of the `DEFAULT_RULES` clone `resolve_rules` starts from rather than
/// merging onto it — `generate()` then sees exactly `r`, not `r` blended with
/// the defaults.
///
/// **Not the reference** (Ruling FQ, owner 2026-11-16): a stretched town's
/// context (`ctx.river_stretch` and `ctx.plain` both `Some`) may be laid out
/// up to three times: the full stretch, kept if
/// `cartalith_urban::stretch::stretch_holds` passes it on the bars' own
/// bounds; a milder stretch (`StretchPlan::milder`) in the same box, kept
/// likewise; then the town in the reference's box from `ctx.plain`, against
/// which each stretch is judged again ("no worse than unstretched"), and
/// which is the answer when neither holds. Every other context is laid out
/// once, as before. Must never return a stretched layout that fails both
/// tests.
pub fn run_layout(ctx: &UrbanContext, rules: Option<&Rules>) -> Option<UrbanLayout> {
    run_layout_choosing(ctx, rules).map(|(l, _)| l)
}

/// **Not the reference** (2026-11-17, the planned-versus-drawn box row of
/// `OUTSTANDING_WORK.md`): which of [`run_layout`]'s layouts a stretched
/// town's context kept. `Full` is the stretch as planned, `Milder` the
/// retried plan (`StretchPlan::milder`, carried so a replay needs no first
/// layout to derive it), `Plain` the town in the reference's box from
/// `UrbanContext::plain`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StretchChoice {
    Full,
    Milder(cartalith_urban::stretch::StretchPlan),
    Plain,
}

/// Whether a layout of `ctx` is refused for standing in the water: the reference's v1.00/v1.03 rule, a settlement
/// whose ~260 m disc is over 90 % water ([`UmWater::mostly_water`]) gets no town.
///
/// **Not the reference** (Ruling JB Q3, owner 2026-12-06: *"a hamlet on a tiny islet lays a few houses there"*):
/// with `UrbanContext::water_edges`, on a town laid round the map's drawn water (`UrbanContext::origin_m`, the
/// `civ.bank_sites` path) whose own point is land ([`UmWater::centre_dry`]), the layout is laid: the generator keeps
/// its market at the box centre on the islet and the island's shore bounds what it builds. Seed 912345 #200 at
/// 2 048 x 1 311 (an islet of about 0.03 km2) was refused and drew no town at all. No re-siting: the box and the
/// market point are the settlement's own. **Must never** lay a settlement whose own point is in the water.
fn water_refuses(ctx: &UrbanContext) -> bool {
    ctx.water.as_ref().is_some_and(|w| w.mostly_water) && !islet_town(ctx)
}

/// Ruling JB Q3's islet: under `UrbanContext::water_edges`, a settlement laid round the map's drawn water
/// (`UrbanContext::origin_m`) whose ~260 m disc is mostly water ([`UmWater::mostly_water`]) while its own point is
/// land ([`UmWater::centre_dry`]). Read by [`water_refuses`] and [`layout_opts`].
fn islet_town(ctx: &UrbanContext) -> bool {
    ctx.water_edges && ctx.origin_m.is_some() && ctx.water.as_ref().is_some_and(|w| w.mostly_water && w.centre_dry)
}

/// [`run_layout`], also answering which layout a stretched context kept
/// (`None` for a context that is not stretched, which is laid out once).
/// The verdict is what [`run_layout_as`] replays with one `generate()`
/// call, so a host can cache it by [`stretch_choice_key`] instead of
/// laying a town out up to three times per question. Same layouts, in the
/// same order, as `run_layout` has laid out since Ruling FQ, with
/// `urban_parallel_streets` off; with it on, a stretched town takes the
/// switch-off town's choice (fix E, Ruling HB, below).
pub fn run_layout_choosing(ctx: &UrbanContext, rules: Option<&Rules>) -> Option<(UrbanLayout, Option<StretchChoice>)> {
    if water_refuses(ctx) {
        return None;
    }
    // **Not the reference** (fix E, owner Ruling HB Q24, 2026-11-22;
    // `PARALLEL_STREETS_SCOPE.md` sections 16-17): with `urban_parallel_streets`
    // on, a stretched town is stretched exactly where the switch-off town is.
    // The base's choice (full, milder or plain) is made with the switch off and
    // replayed with it on, so the grain never flips a town between its
    // stretched and its square shape (PS-4, at 384 x 288: PS-2 made another
    // choice than the switch-off town for 8 of the census's 38 towns, and 4 of
    // them kept under 70 % of the switch-off footprint), and the towns refused
    // their stretch are the base's. It costs the switch-off layouts once more
    // per stretched town with the switch on (hosts cache the verdict by
    // `stretch_choice_key`, whose hash carries `parallel_streets`). Nothing
    // changes with the switch off. (`plain` is carried only by a stretched
    // context.)
    if ctx.parallel_streets && ctx.plain.is_some() {
        let choice = choose_stretch(ctx, rules, true)?.1?;
        return run_layout_as(ctx, rules, choice).map(|l| (l, Some(choice)));
    }
    choose_stretch(ctx, rules, false)
}

/// [`run_layout_choosing`]'s Ruling FQ choice (the body it had before fix E),
/// with `base` laying every layout out with `parallel_streets` off: the
/// switch-off town's choice, which fix E (Ruling HB) replays with the switch on. With
/// `base` false the layouts are the context's own, as before. Must never lay
/// out a grain with `base` true.
fn choose_stretch(ctx: &UrbanContext, rules: Option<&Rules>, base: bool) -> Option<(UrbanLayout, Option<StretchChoice>)> {
    let layout_opts = |c: &UrbanContext, r: Option<&Rules>| {
        let o = layout_opts(c, r);
        GenOpts { parallel_streets: o.parallel_streets && !base, ..o }
    };
    let opts = layout_opts(ctx, rules);
    let t = generate(ctx.seed, &opts);
    let (Some(plan), Some(plain)) = (ctx.river_stretch, ctx.plain.as_deref()) else {
        return Some((layout_from_town(ctx, t), None));
    };
    // Ruling FQ (owner, 2026-11-16): a stretched town is kept only where its
    // layout holds the ruling's bars (`cartalith_urban::stretch::stretch_holds`):
    // the full stretch, then a milder one (`StretchPlan::milder`), each first
    // against the bars' own bounds; then both against the same town laid out
    // unstretched in the reference's box (`UrbanContext::plain`), which is
    // laid out only now and is the answer when neither holds, as with the
    // switch off.
    use cartalith_urban::stretch::{StretchMeasures, stretch_holds};
    let m = StretchMeasures::of(&t);
    if stretch_holds(&m, None) {
        return Some((layout_from_town(ctx, t), Some(StretchChoice::Full)));
    }
    // The milder try, in the same box (it fits inside the full stretch's).
    let mild = plan.milder(t.max_rf).map(|p| {
        let tm = generate(ctx.seed, &GenOpts { river_stretch: Some(p), ..opts.clone() });
        let mm = StretchMeasures::of(&tm);
        (p, tm, mm)
    });
    if let Some((p, tm, mm)) = mild {
        if stretch_holds(&mm, None) {
            return Some((layout_from_town(ctx, tm), Some(StretchChoice::Milder(p))));
        }
        let tp = generate(plain.seed, &layout_opts(plain, rules));
        let pm = StretchMeasures::of(&tp);
        return Some(if stretch_holds(&m, Some(&pm)) {
            (layout_from_town(ctx, t), Some(StretchChoice::Full))
        } else if stretch_holds(&mm, Some(&pm)) {
            (layout_from_town(ctx, tm), Some(StretchChoice::Milder(p)))
        } else {
            (layout_from_town(plain, tp), Some(StretchChoice::Plain))
        });
    }
    let tp = generate(plain.seed, &layout_opts(plain, rules));
    let pm = StretchMeasures::of(&tp);
    Some(if stretch_holds(&m, Some(&pm)) {
        (layout_from_town(ctx, t), Some(StretchChoice::Full))
    } else {
        (layout_from_town(plain, tp), Some(StretchChoice::Plain))
    })
}

/// **Ruling HN (owner, 2026-11-23): every market the town of `ctx` can be
/// laid out with**, as metre offsets from its box centre (which the host
/// knows on the map: the settlement's cell, or `PlaceOverrides::origin`),
/// without laying the town out. The first is the first layout pass's market;
/// the rest are the markets of the other layouts [`run_layout`] and
/// `cartalith_urban::generate` may keep instead: the reference-box town of a
/// stretched context (`UrbanContext::plain`), the harbour front's market and
/// the layout from the river carried to its sea (Ruling FK), and the
/// reference's market where `market_road_bank` moved it. Which of them is
/// kept is decided by housing, so only a full layout knows; a host needs
/// that only where the candidates stand on different banks.
///
/// Each is `cartalith_urban::market_only`, the generator's own market code.
/// A town with no real water in its box has no drawn river in it either and
/// answers its box centre alone (its market is the site's own choice and is
/// not pinned to the box centre). Offsets are in the map's frame: a town on
/// real water is never rotated ([`um_place_context_with`]'s `orient`).
pub fn um_market_offsets(ctx: &UrbanContext, rules: Option<&Rules>) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::new();
    let mut push = |m: Vec2, wm: f64, hm: f64| {
        let o = Vec2::new(m.x - wm / 2.0, m.y - hm / 2.0);
        if !out.iter().any(|q| q.dist(o) < 0.01) {
            out.push(o);
        }
    };
    for c in [Some(ctx), ctx.plain.as_deref()].into_iter().flatten() {
        if c.water.is_none() {
            push(Vec2::new(0.0, 0.0), 0.0, 0.0);
            continue;
        }
        let opts = layout_opts(c, rules);
        let (wm, hm) = opts.site_box.unwrap_or((SITE_WM, SITE_HM));
        // The waters `generate_front` lays out from, and whether its harbour front may move the market.
        let seas: Vec<GenOpts> = opts.water_to_sea.clone().map(|ws| GenOpts { water: Some(ws), water_to_sea: None, ..opts.clone() }).into_iter().collect();
        // Ruling HS: `generate` keeps the layout without the setback where the rule's houses too few.
        let unset: Vec<GenOpts> = if opts.setback.as_ref().is_some_and(|s| s.fine || s.coarse_walk) { std::iter::once(&opts).chain(&seas).map(|o| GenOpts { setback: None, ..o.clone() }).collect() } else { Vec::new() };
        for o in std::iter::once(&opts).chain(&seas).chain(&unset) {
            for front in [false, true] {
                if front && !o.harbour_front {
                    continue;
                }
                let (m, moved) = cartalith_urban::generate::market_only(c.seed, o, front);
                push(m, wm, hm);
                if moved {
                    push(cartalith_urban::generate::market_only(c.seed, &GenOpts { market_road_bank: false, ..o.clone() }, front).0, wm, hm);
                }
            }
        }
    }
    out
}

/// Replays a verdict of [`run_layout_choosing`] for the same `ctx` and
/// `rules`: the one layout it kept, with one `generate()` call. A context
/// that is not stretched (`choice` then means nothing) is laid out as
/// [`run_layout`] lays it out. **Must only** be given a choice made for this
/// exact context and rules (a host keys it by [`stretch_choice_key`]);
/// handed another town's verdict it lays out that verdict's box, not the
/// bars' answer for this one.
pub fn run_layout_as(ctx: &UrbanContext, rules: Option<&Rules>, choice: StretchChoice) -> Option<UrbanLayout> {
    if water_refuses(ctx) {
        return None;
    }
    let (Some(_), Some(plain)) = (ctx.river_stretch, ctx.plain.as_deref()) else {
        return run_layout(ctx, rules);
    };
    Some(match choice {
        StretchChoice::Full => layout_from_town(ctx, generate(ctx.seed, &layout_opts(ctx, rules))),
        StretchChoice::Milder(p) => layout_from_town(ctx, generate(ctx.seed, &GenOpts { river_stretch: Some(p), ..layout_opts(ctx, rules) })),
        StretchChoice::Plain => layout_from_town(plain, generate(plain.seed, &layout_opts(plain, rules))),
    })
}

/// A content key for [`run_layout_choosing`]'s verdict on `ctx` under
/// `rules`, or `None` for a context that is not stretched (it has no
/// verdict). It hashes the `Debug` text of everything `generate()` is
/// handed on each of the verdict's paths: the stretched context's seed and
/// `GenOpts`, and its `plain` context's seed and `GenOpts` (the milder plan
/// is derived from the first). So any input that can change the verdict
/// (the world's rasters in the water and terrain contexts, the roads, the
/// place editor's fields, the rules, every `urban_*` switch) changes the key,
/// without a list of them to keep in step (`MISTAKES.md`: a cache key is
/// derived from the definition). `Debug` prints an `f64` in its shortest
/// round-trip form, so two keys agree only for the same values. A 64-bit
/// hash: a collision is possible in principle and would replay another
/// town's box; at a few dozen stretched towns a world it is not a practical
/// risk.
pub fn stretch_choice_key(ctx: &UrbanContext, rules: Option<&Rules>) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let (Some(_), Some(plain)) = (ctx.river_stretch, ctx.plain.as_deref()) else {
        return None;
    };
    let mut h = std::collections::hash_map::DefaultHasher::new();
    format!("{}|{:?}|{}|{:?}", ctx.seed, layout_opts(ctx, rules), plain.seed, layout_opts(plain, rules)).hash(&mut h);
    Some(h.finish())
}

/// [`run_layout`]'s `GenOpts` for `ctx`: every field `_umModelFor` hands
/// `generate()`, read off the context. Split out of [`run_layout`]
/// (2026-11-16, Ruling FQ) so a stretched town can be laid out again in the
/// reference's box from its `plain` context.
fn layout_opts(ctx: &UrbanContext, rules: Option<&Rules>) -> GenOpts {
    // Ruling JB Q3: a settlement on an islet [`water_refuses`] lets through keeps its market on the islet, so neither
    // market rule that walks it toward the water's edge or to hazard-free ground (the harbour front, the setback)
    // is asked: either would take it to the mainland, a re-siting the ruling does not make.
    let islet = islet_town(ctx);
    GenOpts {
        // `civFactionCulture[p.faction] || 'medieval'` — a naming-culture key
        // that `resolveProfile` sends to `medieval` for every `CIV_CULTURES`
        // entry (this module's header), so `None` — `resolve_profile`'s own
        // `medieval` — is the same town. Ruling J's per-settlement override
        // (`PlaceOverrides::culture`) is the only thing that picks another.
        culture: ctx.culture.clone(),
        // `_umPlaceContext` itself passes no `rules` — `generate()` takes
        // `DEFAULT_RULES` unless this function's own caller supplies one (the
        // Generation rules window's world-level "active rules", 2026-09-21).
        rules: rules.map(Rules::to_patch),
        site: Some(ctx.site_kind.to_string()),
        // `terrainAware:!!terrain` (line 22663) — real relief in, so let it gate
        // building suitability too.
        terrain_aware: ctx.terrain.is_some(),
        // Not a `_umPlaceContext` field at all: the reference's `opts.ruined`
        // is the settlement-editor's own toggle, which this port has no source
        // for. `false` is `generate()`'s reading of an absent key.
        ruined: false,
        // `wallGenerations:true`, unconditionally (line 22665).
        wall_generations: true,
        settlement_age: Some(ctx.settlement_age),
        // `opts.epochs || 8` — `None` takes that default inside `generate`.
        epochs: None,
        pop: Some(ctx.pop),
        // `_umWallSpec`'s verdict, not a constant. `generate()` tests
        // `!== false`, so this must be an explicit `Some`.
        walls: Some(ctx.walls),
        // `!!(p.traits&&p.traits.includes('fortified'))` — the ctx's answer,
        // which is `PlaceOverrides::fortified_trait`. `false` unless a caller
        // supplies the trait, and then no bastioned trace: `generate()` gates
        // `apply_star_fort` on this.
        fortified: ctx.fortified,
        wall_style: Some(ctx.wall_style.to_string()),
        // Neither is a `_umPlaceContext` field; `generate()` reads
        // `profile.defaultFaith` / `profile.defaultCivic` for a falsy value.
        // Since FH-R2 R2-4 the faith may come from the ruling faction's
        // religion (`PlaceOverrides::faith`); `None` is still the default rite.
        faith: ctx.faith.clone(),
        civic_style: None,
        harbour_defence: None,
        harbour_scale: Some(ctx.harbour_scale),
        water: ctx.water.as_ref().map(|w| w.ctx.clone()),
        terrain: ctx.terrain.clone(),
        // `economy` is `null` whenever `p.specialisation` is absent or
        // `'none'`, which takes the reference's own no-specialisation path
        // through `assign_districts` — and `ore_bearing` with it, which the
        // reference computes only for `specialisation === 'mining'`. Both are
        // [`um_place_context_with`]'s answer, so a caller that supplies no
        // [`PlaceOverrides`] gets exactly the pair that was hardcoded here
        // until 2026-09-03.
        economy: ctx.economy.clone(),
        ore_bearing: ctx.ore_bearing,
        route_ends: ctx.route_ends.clone().unwrap_or_default(),
        primary_paths: ctx.primary_paths.clone().unwrap_or_default(),
        wall_hug: ctx.wall_hug,
        riverbank: ctx.riverbank,
        street_village: ctx.street_village,
        market_scale: ctx.market_scale,
        burgage: ctx.burgage,
        market_road_bank: ctx.market_road_bank,
        water_widen: ctx.water_widen,
        town_bridge_search: ctx.town_bridge_search,
        parallel_streets: ctx.parallel_streets,
        // Ruling HN: the layout rules of a town on the map's wide water, exactly where the host handed
        // that water over (`UrbanContext::origin_m`, `civ.bank_sites`).
        bank_sites: ctx.origin_m.is_some(),
        harbour_front: ctx.harbour_front && !islet,
        // Ruling FK item 1: the river carried to the sea, for the harbour
        // front's second layout only.
        // Ruling IB: the map's drawn lake and sea shore (`UmWater::shore`), empty without `civ.bank_sites`.
        drawn_shore: ctx.water.as_ref().map(|w| w.shore.clone()).unwrap_or_default(),
        // Ruling IB: the map's drawn river strokes (`UmWater::strokes`), empty without `civ.bank_sites`.
        drawn_rivers: ctx.water.as_ref().map(|w| w.strokes.clone()).unwrap_or_default(),
        water_to_sea: if ctx.harbour_front { ctx.water.as_ref().and_then(|w| w.to_sea.clone()) } else { None },
        // Ruling FN: a stretched river town's box and stretch.
        site_box: ctx.site_box,
        river_stretch: ctx.river_stretch,
        // Ruling HS: the setback's hazard raster and switches.
        setback: if islet { None } else { ctx.setback.clone() },
        reseek_crossings: false,
        water_cuts: ctx.water_cuts,
        water_edges: ctx.water_edges,
    }
}

/// [`run_layout`]'s [`UrbanLayout`] from the town `t` generated from `ctx`.
/// Split out of [`run_layout`] (2026-11-16, Ruling FQ) with
/// [`layout_opts`].
fn layout_from_town(ctx: &UrbanContext, mut t: cartalith_urban::generate::Town) -> UrbanLayout {
    // Ruling JH item 2, read before any of `t`'s fields move.
    let drawn_river = view_river(ctx, &t);
    // Ruling HN: the wall's vertices off the map's own river strokes (`UmWater::strokes`), but for a gated river
    // wall, by the generator's own rule (`wallhug::ring_off_water`); the gates stay on the moved ring. Nothing
    // with no drawn widths, for a bastioned trace (its ring is the gorge, not the drawn wall) or an unwalled town.
    if let (Some(w), Some(ring), true) = (ctx.water.as_ref().filter(|w| !w.strokes.is_empty()), t.wall.ring.as_deref(), t.wall.style != "bastioned") {
        let wet = |p: Vec2| w.strokes.iter().any(|&(a, b, width)| cartalith_urban::geom::dist_pt_seg(p, a, b) < width / 2.0);
        let gates: Vec<Vec2> = t.wall.gates.iter().filter(|g| g.water).map(|g| g.pt).collect();
        if let Some(r) = cartalith_urban::wallhug::ring_off_water(ring, &gates, &wet) {
            for g in t.wall.gates.iter_mut() {
                g.pt = cartalith_urban::wallhug::nearest_on_ring(g.pt, &r);
            }
            t.wall.ring = Some(r);
        }
        // `water_cuts` (the town census reds, 2026-12-06): a run of the wall still over a drawn river is where the
        // river passes under the wall, at a water gate (`wallhug::gate_wet_runs`). Routing such a run round the
        // drawn river instead (`wallhug::ring_round_water` against the strokes) was built and measured inert: the
        // census reads the same without it on 483920 at 2 048 x 1 536 and the owner's 532187, so it was taken out.
        if ctx.water_cuts
            && let Some(ring) = t.wall.ring.as_deref()
        {
            let now: Vec<Vec2> = t.wall.gates.iter().filter(|g| g.water).map(|g| g.pt).collect();
            let add = cartalith_urban::wallhug::gate_wet_runs(ring, &now, &wet);
            t.wall.gates.extend(add.into_iter().map(|pt| cartalith_urban::growth::Gate { pt, water: true, prov: cartalith_urban::fortify::GATE_PROV_RIVER.to_string() }));
        }
    }

    let edges = t
        .graph
        .edges
        .iter()
        .map(|e| LayoutEdge {
            // `TownGraph::edges` is already filtered to the live ones and
            // `nodes` is not, so `e.a`/`e.b` are still node ids.
            a: t.graph.nodes[e.a].pt(),
            b: t.graph.nodes[e.b].pt(),
            cls: e.cls,
            w: e.w,
        })
        .collect();
    let block_plaza: Vec<bool> = t.blocks.iter().map(|b| b.plaza).collect();
    let blocks: Vec<Vec<Vec2>> = t.blocks.into_iter().map(|b| b.poly).collect();
    // Lot id -> roof tone, built once so the renderer never has to. See
    // [`UrbanLayout::building_tone`].
    let tone_of: HashMap<&str, f64> =
        t.parcels.iter().map(|p| (p.par.id.as_str(), p.par.tone)).collect();
    let building_tone: Vec<f64> =
        t.buildings.iter().map(|b| tone_of.get(b.parcel.as_str()).copied().unwrap_or(0.5)).collect();
    let parcels: Vec<LayoutParcel> = t
        .parcels
        .into_iter()
        .map(|p| LayoutParcel {
            poly: p.par.poly,
            area: p.par.area,
            edge_cls: p.par.edge_cls,
            tone: p.par.tone,
            district: p.district,
        })
        .collect();
    let (farmland, details): (Vec<Detail>, Vec<Detail>) =
        t.details.into_iter().partition(|d| d.kind == "field" || d.kind == "pasture");
    // A real containment test against the ring, never the district tag -- see
    // [`UrbanLayout::building_intramural`].
    let building_intramural = t.wall.ring.as_ref().map(|ring| {
        t.buildings
            .iter()
            .map(|b| {
                cartalith_urban::geom::point_in_poly(
                    cartalith_urban::geom::poly_centroid(&b.poly),
                    ring,
                )
            })
            .collect()
    });

    UrbanLayout {
        wm: t.wm,
        hm: t.hm,
        market: t.anchors.market,
        // Ruling HM: `pin` is where the settlement's cell falls in the box. A
        // town laid round the drawn edge has its box centre `origin_m` from
        // the cell, so the cell is that far back from the box centre (in the
        // map's frame, which `orient` rotates; a town on real water is never
        // rotated). **From the box centre, not the generator's pin**: that is
        // the market wherever the reference's channel nudge moved it, which
        // beside a river as wide as the map draws it can be hundreds of
        // metres off, and anchoring on it would slide the whole town that far
        // over the map's water. A town with no real water has no box centre
        // on the map and keeps the generator's pin.
        pin: match ctx.origin_m {
            Some(m) => {
                let base = if ctx.water.is_some() { Vec2::new(t.wm / 2.0, t.hm / 2.0) } else { t.pin };
                let (sn, cs) = (js_sin(-ctx.orient), js_cos(-ctx.orient));
                Vec2::new(base.x - (m.x * cs - m.y * sn), base.y - (m.x * sn + m.y * cs))
            }
            None => t.pin,
        },
        setback: t.setback,
        setback_refused: t.setback_refused,
        coast_unread: t.coast_unread,
        landing: t.landing,
        market_prov: t.anchors.prov,
        site_kind: t.site.kind,
        orient: ctx.orient,
        water_poly: t.site.water_poly,
        river: t.site.river,
        river_w: t.site.river_w,
        bridge_pt: t.site.bridge_pt,
        bridges: t.site.bridges,
        ford: t.site.ford,
        route_ends: t.site.route_ends,
        harbour_pt: t.harbour.as_ref().map(|h| h.pt),
        harbour: t.harbour,
        sea_harbour: t.sea_harbour,
        edges,
        blocks,
        block_plaza,
        plaza: t.plaza,
        parcels,
        buildings: t.buildings,
        building_tone,
        building_intramural,
        wall: t.wall,
        citadel: t.citadel,
        wall_hug: t.wall_hug,
        wall_spec: ctx.wall_style,
        markets: t.markets,
        farmland,
        details,
        street_len: t.metrics.total_len,
        pop: t.pop,
        // `generate()`'s own, not restated here. Both are one-line expressions
        // over `pop_target` and both were copied into this file until
        // 2026-09-02 -- which is how two copies of a constant start disagreeing,
        // so `Town` returns them instead.
        target_len: t.target_len,
        max_rf: t.max_rf,
        // PS-1's plan, as `generate` reported it (`None` with the switch off).
        parallel: t.parallel.clone(),
        pop_target: t.pop_target,
        settlement_age: t.settlement_age,
        uses_real_water: ctx.water.is_some(),
        uses_real_terrain: ctx.terrain.is_some(),
        // `t.site` is [`cartalith_urban::TownSite`], the reference's own
        // thirteen-field *projection* of [`cartalith_urban::site::Site`] —
        // it carries no [`WaterCtx`] at all (`hashModel`'s own boundary).
        // The mask this town actually generated against is the one handed
        // in here: `GenOpts.water` above is `ctx.water.as_ref().map(|w|
        // w.ctx.clone())`, and `build_site` stores that `WaterCtx`
        // unmutated onto `Site::water` (`site.rs::build_site`, the
        // `let SiteOpts { water, .. } = opts;` destructure straight into
        // the `Site` literal) — so reading it off `ctx` is the same mask,
        // not a stale copy.
        // With the riverbank geometry (`Town::riverbank`) the river is drawn
        // from `water_poly`, the channel, and only the sea and lake from the
        // raster: the stamped band's 22 m squares would cover the houses that
        // now stand on the bank. Otherwise the reference's whole mask.
        water_mask_runs: ctx
            .water
            .as_ref()
            .map(|w| if t.riverbank { w.ctx.open_water_runs() } else { w.ctx.water_runs() })
            .unwrap_or_default(),
        drawn_river,
        faith_sites: t.churches,
    }
}

/// [`um_place_context`] then [`run_layout`] — the one call a caller needs,
/// with no place-editor overrides.
///
/// Equal to [`settlement_layout_with`] given `PlaceOverrides::default()` and no layout rules, so it
/// gives the reference's town for the settlement. It returns `None` where the layout cannot be
/// built (see [`run_layout`]), never a placeholder layout.
pub fn settlement_layout(
    w: &UrbanWorld,
    s: &NamedSettlement,
    ways: &[Way],
) -> Option<UrbanLayout> {
    settlement_layout_with(w, s, ways, &PlaceOverrides::default(), None)
}

/// [`um_place_context_with`] then [`run_layout`] — the one call a caller with
/// place-editor overrides needs. See [`PlaceOverrides`] for where those live in
/// `cartalith-godot` and what each one reaches, and [`run_layout`] for what
/// `rules` does.
pub fn settlement_layout_with(
    w: &UrbanWorld,
    s: &NamedSettlement,
    ways: &[Way],
    o: &PlaceOverrides,
    rules: Option<&Rules>,
) -> Option<UrbanLayout> {
    run_layout(&um_place_context_with(w, s, ways, o), rules)
}

/// See `urban_adapter/tests.rs`'s own `//!` for what this suite protects.
#[cfg(test)]
mod tests;
