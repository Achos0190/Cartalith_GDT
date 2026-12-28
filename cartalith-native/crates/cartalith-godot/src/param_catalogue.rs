//! The generation-parameter catalogue for the language-model assistant
//! (`LLM_ASSISTANT_SCOPE.md` s.5b.1, milestone LLM-6a; owner Ruling DI).
//!
//! WHY a side table and not a new `ParamSpec` field: the registry rows in
//! `params.rs` are the single source of truth for ranges and labels, and editing
//! 120 rows to add prose would bury them. This file follows `JS_PATHS`' precedent
//! (scope s.5b.1): `DESCS` is a side table keyed by the registry key, with a test
//! (`tests/params_it/param_catalogue.rs`) that fails when an offered key has no row, so a
//! new parameter cannot reach a model undescribed. [`build`] joins the live
//! registry (`params::PARAMS`), the app defaults (`params::defaults()`), the
//! world's current values (from `WorldGen.get_params()`, passed in), `DESCS`,
//! `INERT_WHEN`, `BLURBS` and `params::invalidates` into a
//! `cartalith_llm::catalogue::Catalogue` on **every request**; nothing about a
//! parameter's type, range or label is written a second time here.
//!
//! Godot-free on purpose, like the engine's `params.rs`, so the test target can include
//! it by `#[path]` and check the REAL rows under a plain `cargo test`.
//!
//! **How the descriptions were written.** Each is one sentence pair, at most 160
//! characters: `Raise: <what raising does>. Lower: <what lowering does>.` for a
//! number, `On: ... Off: ...` for a switch, written from the "what it does" column
//! of `GENERATION_PARAMETERS.md` (read 2026-10-26) and reviewed against it. The
//! direction is the point: the LLM-6c stage-1 run saw labels only. The one the
//! scope singles out, `climate.rain_dep` ("Dryness"), says what the document
//! says: raising it makes air rain out sooner, so land past the first ridge is
//! drier and wet/dry edges sharper; it is not a global dryness dial, and "drier"
//! overall lives in `climate.ocean`, `climate.evap` and `climate.ocean_hum` (all
//! in the `weather` group). A test pins the direction words for the keys the
//! stage-1 report scored. Tests cannot prove a description TRUE (scope s.5b.7
//! item 6); a change to a parameter's behaviour must re-read its row here.
//!
//! MUST NEVER: offer an excluded key; invent a value for an absent current
//! (it is omitted); write a parameter (this file only describes them).

use cartalith_engine::WorldParams;
use cartalith_engine::staleness::PipelineStage;
use cartalith_llm::catalogue::{Catalogue, Group, Kind, PValue, Regen, Row};

use crate::params;

/// Keys never offered to a model (scope s.5b.1, a labelled judgement): `use_gpu`
/// is a machine setting, not a property of the world, the five geology-first
/// switches have no GUI control by their own row comments in `params.rs`, and
/// neither has `rough_routing` (Ruling ER: a row so a save records how its world
/// was routed, not a setting to offer) or `basin_routing` (Ruling EV, the same
/// reason). `lake_balance` (Ruling ET) is deliberately
/// **offered**, the opposite call: it has a New World and Hydrology control and an
/// effect a user names ("why is this lake dry?"), so the assistant can read it
/// and set it like the other world switches. `urban_parallel_streets` and
/// `urban_burgage` are internal switches with no user control anywhere (owner,
/// Ruling IB, 2026-11-28: "On should be the default and not have a visible
/// switch"; `params::NOT_OFFERED`): rows so a save records how its towns were
/// laid out, not settings to offer. `peak_earth` (Ruling IE, 2026-11-29) likewise:
/// a row so a save records which peak law and cone cap made its world. `hypsometry_earth` (Ruling IH,
/// 2026-11-29) too: which height distribution made it; `hypsometry_ii` (Ruling II, 2026-11-29): which remap; and
/// `hypsometry_climate` (Ruling IJ, 2026-11-29): which climate base; `hypsometry_il` (Ruling IL, 2026-11-29): how gentle
/// the remap; `hypsometry_ki` (Ruling KI, 2026-12-13): whether that remap's lift was bounded; `hypsometry_kq` (Ruling KQ (d), 2026-12-15): which land that remap was fitted on where belts protect most of it; `improved_agrarian_levy` (Ruling IN item 3, 2026-11-30): which levy rule read its armies; `civ.jp_river_current_im` (Ruling IM, 2026-11-30): how new journeys read a river's current; `civ.jp_hull_table_io` (Ruling IP, 2026-11-30): which hull table new journeys use; `passes.glacial_ela` and `tect.orogen_gully_irregular` (Ruling IQ, 2026-12-01): which snowline and gully lattice made the world. `volc.gully_by_kind` (Ruling CO item 2, 2026-12-01): which volcano gully law made it. `labels_follow_lines` (Ruling IT item 2, 2026-12-05): whether its map lays river names along their rivers. `landmark_cultural_kinds` (Ruling IW, 2026-12-05): whether its landmark pass raises temples, tombs, monuments and pilgrimage sites. `landmark_pilgrim_belief` (Ruling IW Q7, 2026-12-07): whether that pass counts a pilgrimage site's towns by belief. `lake_inflow_fill` (Ruling JN, 2026-12-07): which rule decided how much of a basin the inflow fills (the owner's "hidden switch"; `lake_balance` itself stays offered). `glacier_ela_draw` (Ruling JQ item 4, 2026-12-08): which snowline its drawn glaciers and glacial-feature landmarks read. `tect.boundary_crossing_number` (the multi-ridge port, 2026-12-13): which junction predicate traced its plate margins. `tect.planet_window` (BR-1, Ruling KC D1, 2026-12-13): whether a region's plates came from a planet it is a window onto. `tect.belt_zones` (BR-2, Rulings KC D2 and KE, 2026-12-13): whether its belts were drawn as zones in km. `tect.belt_folds` (BR-3 and LB-3, 2026-12-14): whether those belts were folded. `tect.belt_causal` (Rulings KK and KM, 2026-12-14): whether they were built by the causal pipeline. `tect.belt_causal` (Rulings KK and KM; offered as an early version from Ruling KV until CB-9 hid it, Ruling LA (ap), 2026-12-21): which belt pipeline made the world. `tect.belt_sheets` (Ruling LA (e), 2026-12-20): whether that pipeline stood thrust sheets on its wide bare flanks. `tect.belt_rock` (CB-7, Ruling LA (r), 2026-12-20): whether its rock drove the belts' relief.
pub const EXCLUDED: &[&str] = &[
    "use_gpu",
    "geology_model",
    "geology_processes",
    "relief_model",
    "geology_karst",
    "geology_carve",
    "rough_routing",
    "basin_routing",
    "ws_tect_editable",
    "urban_burgage",
    "urban_parallel_streets",
    "peak_earth",
    "hypsometry_earth",
    "hypsometry_ii",
    "hypsometry_climate",
    "hypsometry_il",
    "hypsometry_ki",
    "hypsometry_kq",
    "urban_snap_inputs",
    "urban_landing",
    "urban_coarse_terrace",
    "urban_sheltered_surge",
    "urban_coast_any_sea",
    "urban_harbour_reach", "urban_water_cuts", "urban_water_edges", "urban_sea_quay", "urban_port_near_market", "urban_junction_nearest",
    "improved_agrarian_levy",
    "civ.jp_river_current_im",
    "civ.jp_hull_table_io",
    "civ.jp_hull_pax_io",
    "civ.jp_river_reading_ki",
    "civ.river_ports",
    "passes.glacial_ela",
    "tect.orogen_gully_irregular",
    "tect.boundary_crossing_number",
    "tect.planet_window",
    "tect.belt_zones",
    "tect.belt_folds",
    "tect.belt_causal",
    "tect.belt_sheets",
    "tect.belt_rock",
    "volc.gully_by_kind",
    "labels_follow_lines",
    "landmark_cultural_kinds",
    "landmark_pilgrim_belief",
    "volc.cinder_floor_cull",
    "lake_inflow_fill",
    "glacier_ela_draw",
    "volc.super_scalloped_rim",
    "volc.maar_water_sites",
    // R1.5: the order of the surface processes, how craters and volcanoes wear, the date line, the largest sea, the rock, the sunken calderas, the hills that follow the rock, the young volcanoes after the ice, their height, the lava, the towns at craters and the depth of the sea; on in every world of the app (`params::R15_FIXES`).
    "gen.causal_tail",
    "crater.own_age",
    "volc.age_weathering",
    "gen.seam_fit",
    "gen.largest_sea_open",
    "gen.geology_cover",
    "gen.rebound_lifts_beds",
    "gen.collapse_below_sea",
    "civ.rock_column",
    "gen.relief_reads_rock",
    "volc.young_after_ice",
    "volc.height_limit",
    "volc.lava_course",
    "civ.crater_keep_out",
    "gen.sea_floor_earth",
];

/// One line per registry group: what a user means by it, in their words (scope
/// s.5b.1's table and s.5b.6's prompt, as the stage-1 prototype measured them).
/// A group of `params::groups()` with no row here makes `Catalogue::problems()`
/// report it, which fails the tests and stops the bridge sending the catalogue.
pub const BLURBS: &[(&str, &str)] = &[
    ("world", "sea level, peak altitude, river density, whole-world wrap"),
    ("planet", "gravity, day length, axial tilt"),
    ("world_structure", "continent-scale steering (continentality, fragmentation, ...)"),
    ("tectonics", "plates, drift, mountain-building weights, rock resistance"),
    ("volcanism", "volcano and crater counts, ages, kinds"),
    ("erosion", "geological age, rivers, glaciers, coast, sediment"),
    ("climate", "latitude span, temperatures, lapse rate, ice, ocean currents"),
    ("weather", "RAINFALL: orographic rain, evaporation, dryness, ocean moisture"),
    ("civ", "factions and settlement counts"),
];

/// When a valid change does nothing: `(key, gate key, gate value the key needs,
/// reason shown)`. A change to `key` while the gate key's CURRENT value is not
/// the needed one is still valid (the user may flip the gate next), but the card
/// and the schema say it will have no effect. Each row is from
/// `GENERATION_PARAMETERS.md`'s own "ignored when" / "only read when" text.
pub const INERT_WHEN: &[(&str, &str, bool, &str)] = &[
    ("sea_level", "world_structure.enabled", false, "continental steering is on, and it sets sea level from continentality"),
    ("tect.plates", "world_structure.enabled", false, "continental steering is on, and it derives the plate count"),
    ("tect.vel", "world_structure.enabled", false, "continental steering is on, and it derives the drift"),
    ("volc.count", "world_structure.enabled", false, "continental steering is on, and hotspot density sets the count"),
    ("world_structure.continentality", "world_structure.enabled", true, "continental steering is off"),
    ("world_structure.fragmentation", "world_structure.enabled", true, "continental steering is off"),
    ("world_structure.tectonic_energy", "world_structure.enabled", true, "continental steering is off"),
    ("world_structure.ocean_depth", "world_structure.enabled", true, "continental steering is off"),
    ("world_structure.hotspot_density", "world_structure.enabled", true, "continental steering is off"),
    ("tect.high_ceiling", "tect.orogen_relief", true, "orogen relief is off"),
    ("volc.fill_edifice_pits", "volc.edifice_model", true, "shaped edifices are off"),
    ("volc.morphometry", "volc.edifice_model", true, "shaped edifices are off"),
    ("volc.cinder_grid_law", "volc.morphometry", true, "volcano morphometry is off"),
    ("crater.count", "crater.physical_model", false, "the physical crater model is on and sets the count"),
    ("crater.surface_age_myr", "crater.physical_model", true, "the physical crater model is off"),
    ("geo.age", "geology_processes", true, "the landform processes this setting belongs to are off"),
    ("passes.velo_iters", "passes.velocity", true, "velocity erosion is off"),
    ("passes.velo_strength", "passes.velocity", true, "velocity erosion is off"),
    ("passes.velo_meander", "passes.velocity", true, "velocity erosion is off"),
    ("passes.glacial_snowline", "passes.glacial", true, "glacial erosion is off"),
    ("passes.glacial_kg", "passes.glacial", true, "glacial erosion is off"),
    ("passes.glacial_mg", "passes.glacial", true, "glacial erosion is off"),
    ("passes.glacial_u_factor", "passes.glacial", true, "glacial erosion is off"),
    ("passes.glacial_passes", "passes.glacial", true, "glacial erosion is off"),
    ("passes.wave_str", "passes.coastal", true, "coastal processes are off"),
    ("passes.estuary_depth", "passes.coastal", true, "coastal processes are off"),
    ("passes.marsh_band", "passes.coastal", true, "coastal processes are off"),
    ("passes.coastal_passes", "passes.coastal", true, "coastal processes are off"),
    ("passes.diffuse_passes", "passes.hillslope", true, "hillslope diffuse is off"),
    ("passes.sediment_capacity", "passes.sediment_fill", true, "sediment fill is off"),
    ("passes.tidal_k", "passes.tidal_flats", true, "tidal flats are off"),
    ("climate.lat_n", "world", false, "the map is a whole world, pole to pole"),
    ("climate.lat_s", "world", false, "the map is a whole world, pole to pole"),
    ("climate.current_k", "climate.currents", true, "ocean currents are off"),
    ("climate.wind_dir_deg", "climate.wind_manual", true, "the wind is planetary, not manual"),
    ("civ.seed_thresh", "civ.fixed_counts", false, "fixed settlement counts are on"),
    ("civ.seed_suppress_div", "civ.fixed_counts", false, "fixed settlement counts are on"),
    ("civ.n_capital", "civ.fixed_counts", true, "fixed settlement counts are off"),
    ("civ.n_city", "civ.fixed_counts", true, "fixed settlement counts are off"),
    ("civ.n_town", "civ.fixed_counts", true, "fixed settlement counts are off"),
    ("civ.n_village", "civ.fixed_counts", true, "fixed settlement counts are off"),
    ("civ.n_hamlet", "civ.fixed_counts", true, "fixed settlement counts are off"),
];

/// What each offered key does, in the user's words: `Raise: .. Lower: ..` or
/// `On: .. Off: ..`, at most 160 characters. See the module docs for the source.
/// "(current)" marks the value the shipped app ships for a ruled switch.
pub const DESCS: &[(&str, &str)] = &[
    // ---- world
    ("world", "On: the map is a whole planet that wraps east-west, pole to pole. Off: a framed region between two latitudes."),
    ("sea_level", "Raise: more of the map is sea, less land. Lower: more land; 0 leaves the least sea. A height threshold, not metres."),
    ("peak_auto", "On: the highest summit comes from plate collision speed and map size (current). Off: Peak override below is used as typed."),
    ("peak_m", "Raise: taller mountains and colder, snowier peaks (it scales all heights). Lower: lower relief, lower mountains, milder heights."),
    ("carve_rivers", "On: rivers cut real valleys into the terrain while generating. Off: no river channels are carved at all."),
    ("river_density", "Raise: more, smaller river channels. Lower: fewer, larger rivers."),
    ("integrate_drainage", "On: water reaching a hollow carries on to the sea, so rivers connect (current). Off: rivers end in local pits (older)."),
    ("urban_wall_hug", "On: town walls hug the built-up area in straight runs between towers (current). Off: the wall keeps the wide growth-reserve gap. Read when a town is drawn."),
    ("urban_river_kind_map", "On: a town is a river town only where the map's own river runs near it (current). Off: nearby high flow is enough, as older worlds did."),
    ("urban_riverbank", "On: river towns build to the bank, quays and houses on the water; big ones bridge and grow both banks (current). Off: one bank, set back. Read when drawn."),
    ("urban_street_village", "On: villages are rows of houses along their roads, the green at the landing or crossroads (current). Off: villages grow as small towns. Read when drawn."),
    ("urban_market_scale", "On: a town's market square, or a village green, is sized with its population (current). Off: one square size for every place. Read when drawn."),
    ("urban_harbour_front", "On: harbour towns are built to their water and their river runs on to the sea (current). Off: centred on the map pin. Read when drawn."),
    ("urban_river_stretch", "On: river towns of about 5 000 and up stretch along their river where the banks allow (current). Off: one square-ish box. Read when drawn."),
    ("urban_market_road_bank", "On: a river town whose map point falls in the river puts its market on the bank its roads reach (current). Off: the first dry point found. Read when drawn."),
    ("urban_growth_water_widen", "On: a town whose ground is mostly water grows over a wider disc, up to 1.6 times (current). Off: every town keeps the normal disc. Read when drawn."),
    ("urban_river_smooth", "On: a river town's river is the same smooth curve the map draws (current). Off: the raw traced bends. Read when drawn."),
    ("urban_town_bridge_search", "On: a big river town whose bridge point fails tries other crossings so its far bank grows (current). Off: that one point only. Read when drawn."),
    ("urban_coastal_setback", "On: on a detailed map a coastal market comes to the water, set back up to 600 m only for surge, a cliff or marsh (current). Off: as before. Read when drawn."),
    ("urban_floodplain_setback", "On: a river town on floodplain stands on the first ground above flood level, up to 500 m back, where one is in reach (current). Off: as before. Read when drawn."),
    ("name_unnamed_kinds", "On: rivers get names and landmarks a style name, from the world's name style. Off: they stay unnamed. Read when asked."),
    ("lake_balance", "On: a lake holds water only where inflow covers evaporation; dry basins shrink or become playas. Off: every wet-enough basin is a full lake."),
    // ---- planet
    ("planet.g", "Raise: stronger gravity, lower mountains, smaller craters, colder heights. Lower: taller mountains and bigger craters."),
    ("planet.rotation_hours", "Raise: a longer day, fewer broader wind belts, a milder pole-equator contrast. Lower: a fast spin with many wind belts."),
    ("planet.axial_tilt_deg", "Raise: a flatter temperature contrast between equator and poles. Lower: a sharper one, hot tropics and cold poles."),
    // ---- world_structure
    ("world_structure.enabled", "On: continents follow the five steering knobs and sea level is set from continentality. Off: plain random plates."),
    ("world_structure.continentality", "Raise: more land and less ocean. Lower: more ocean, less land. Works only with continental steering on."),
    ("world_structure.fragmentation", "Raise: many smaller landmasses and island chains. Lower: one big landmass. Works only with continental steering on."),
    ("world_structure.tectonic_energy", "Raise: stronger relief and faster drift, bigger mountains. Lower: calmer, lower relief. Works only with steering on."),
    ("world_structure.ocean_depth", "Raise: deeper ocean basins. Lower: shallower seas and wider shelves. Works only with continental steering on."),
    ("world_structure.hotspot_density", "Raise: more hotspots, so more volcanoes. Lower: fewer volcanoes. Works only with continental steering on."),
    // ---- tectonics
    ("tect.plates", "Raise: more plates, fragmented land, busier coasts. Lower: fewer plates and large continents. Ignored with steering on."),
    ("tect.vel", "Raise: faster drift, more stress at plate edges, taller ranges. Lower: calmer plate edges. Ignored with steering on."),
    ("tect.warp", "Raise: more organic, twisted coasts and ridgelines. Lower: geometric, blobby shapes."),
    ("tect.blur_r", "Raise: broad smooth swells instead of sharp ranges. Lower: sharp, narrow mountain belts."),
    ("tect.alpha", "Raise: plate tectonics dominates heights, stronger mountain belts. Lower: weaker tectonics, lower mountains, noise dominates."),
    ("tect.beta", "Raise: more rough fractal detail near plate boundaries. Lower: smoother terrain."),
    ("tect.age_inf", "Raise: sharp young arcs against flat old plate interiors. Lower: roughness spread more evenly."),
    ("tect.ridged", "On: sharp, crested mountain detail. Off: rolling, rounded hills."),
    ("tect.flexure", "Raise: broader arches around ranges, deeper rift basins, wider continental shelves. Lower: less of each."),
    ("tect.hetero", "Raise: more varied plate interiors, with basins and uplands. Lower: more uniform interiors."),
    ("tect.resist", "Raise: a wider spread of rock hardness; old shields resist river erosion more. Lower: rock erodes more evenly."),
    ("tect.dynamic_lithology", "On: crust stripped by erosion exposes harder rock. Off: rock hardness stays as first built."),
    ("tect.lloyd", "Raise: more evenly sized plates. Lower: more clustered, irregular plate sizes."),
    ("tect.narrow_plate_base_blur", "On: coastlines wander off the plate outlines (current). Off: coasts follow plate polygons more closely (older)."),
    ("tect.orogen_relief", "On: ridged, gullied ranges in the mountain belts (current). Off: the older, smoother mountain belts."),
    ("tect.high_ceiling", "On: tall volcanoes on high ground keep their summits (current). Off: the highest ground is clipped flat (older)."),
    // ---- volcanism
    ("volc.count", "Raise: more volcanoes. Lower: fewer volcanoes; 0 gives none. Ignored with continental steering on."),
    ("volc.age", "Raise: older, lower, softer volcanoes, more of them extinct. Lower: young, tall, sharp, more active volcanoes."),
    ("volc.provinces", "On: volcanoes cluster on arcs, rifts and hotspots with varied sizes. Off: a simple scatter along plate edges."),
    ("volc.exclude_transform", "On: no volcanoes on sliding (transform) plate edges (current). Off: older placement that puts some there."),
    ("volc.edifice_model", "On: shaped shield, strato and cinder volcanoes (current). Off: one plain cone shape at every size (older)."),
    ("volc.fill_edifice_pits", "On: small hollows on volcano flanks drain instead of holding tiny lakes (current). Off: older pitted flanks."),
    ("volc.morphometry", "On: cinder cones and summit craters sized from real volcano shapes (current). Off: the older sizes."),
    ("volc.cinder_grid_law", "On: cinder cones sized to keep their shape on the grid (current). Off: older, flatter cinder cones."),
    ("volc.dry_active_craters", "On: active volcanoes keep dry craters (current). Off: active craters can fill with water."),
    ("volc.lava_bench", "On: young lava flows reaching the sea build small new land (current). Off: no new land."),
    ("volc.kind_dome", "On: lava domes on the upper flanks of young stratovolcanoes (current). Off: no domes."),
    ("volc.kind_maar", "On: maar craters beside cinder cones on wet ground (current). Off: no maars."),
    ("volc.kind_caldera", "On: old arc stratovolcanoes collapse into calderas (current). Off: they keep summit craters."),
    ("volc.kind_supervolcano", "On: at most one supervolcano caldera where a hotspot sits under a continent (current). Off: none."),
    ("volc.kind_flood_basalt", "On: one dark flood-basalt plateau drawn at an old continental hotspot, no height moves (current). Off: none."),
    ("crater.count", "Raise: more impact craters. Lower: fewer; 0 gives none. Ignored while the physical crater model is on."),
    ("crater.age", "Raise: craters wear down faster, so fewer stand out. Lower: slower, so old ones stay clearer. 0.5 is normal; 0 still wears."),
    ("crater.physical_model", "On: crater numbers and sizes follow surface age and map area (current). Off: a fixed crater count (older)."),
    ("crater.surface_age_myr", "Raise: an older surface with more, more worn craters. Lower: a young surface with few. Physical crater model only."),
    // ---- erosion
    ("geo.age", "Raise: more geological time for rock-aware processes. Lower: less. Read only when landform processes read rock."),
    ("stream.uplift", "Raise: ongoing uplift fights river incision, growing active ranges. Lower: rivers only carve; 0 is the default."),
    ("stream.k", "Raise: deeper, denser river valley networks. Lower: shallower, sparser valleys."),
    ("stream.iters", "Raise: more mature, graded river profiles. Lower: younger, less worn river profiles."),
    ("stream.deposit", "Raise: more floodplains and fans in low, flat reaches. Lower: less sediment laid down."),
    ("stream.climate_k", "Raise: wet regions erode much faster than dry ones. Lower: erosion depends less on rainfall."),
    ("passes.velocity", "On: a slow shallow-water erosion pass that makes meanders and oxbows. Off: skipped."),
    ("passes.velo_iters", "Raise: a longer meander simulation, more developed channels. Lower: a shorter one. Velocity erosion only."),
    ("passes.velo_strength", "Raise: the velocity pass erodes and carries more. Lower: gentler. Velocity erosion only."),
    ("passes.velo_meander", "Raise: more strongly meandering channels. Lower: straighter channels; 0 keeps them straight. Velocity erosion only."),
    ("passes.glacial", "On: glaciers carve U-shaped valleys and cirques where it is high and freezing (current). Off: no glacial carving."),
    ("passes.glacial_snowline", "Raise: a higher snowline, less ground glaciated. Lower: ice reaches lower ground. New worlds use it only for the glacier layer on the map."),
    ("passes.glacial_kg", "Raise: glaciers carve deeper. Lower: lighter glacial carving. Glacial erosion only."),
    ("passes.glacial_mg", "Raise: big glaciers carve far more than small ones. Lower: carving is more even across sizes. Glacial erosion only."),
    ("passes.glacial_u_factor", "Raise: wider U-shaped glacial valleys. Lower: narrower, more V-shaped valleys. Glacial erosion only."),
    ("passes.glacial_passes", "Raise: more glacial passes, deeper troughs. Lower: fewer passes. Glacial erosion only."),
    ("passes.coastal", "On: sea cliffs retreat, river mouths widen into estuaries, marshes build. Off: coasts stay as generated."),
    ("passes.wave_str", "Raise: stronger surf and faster cliff retreat. Lower: calmer coasts. Coastal processes only."),
    ("passes.estuary_depth", "Raise: river mouths widen into estuaries further inland. Lower: narrower mouths. Coastal processes only."),
    ("passes.marsh_band", "Raise: a wider band of tidal marsh above sea level. Lower: a narrower band. Coastal processes only."),
    ("passes.coastal_passes", "Raise: more wave and estuary passes, more coastal change. Lower: fewer passes. Coastal processes only."),
    ("passes.hillslope", "On: hillslopes soften, rounding ridges and smoothing relief everywhere. Off: skipped."),
    ("passes.diffuse_d", "Raise: softer hillslopes and more worn craters. Lower: crisper relief. Wears craters even with hillslope diffuse off."),
    ("passes.diffuse_passes", "Raise: more smoothing steps, softer relief. Lower: fewer steps. Hillslope diffuse only."),
    ("passes.sediment_fill", "On: eroded sediment is carried downstream and laid down as deltas, shelves and floodplains. Off: skipped."),
    ("passes.sediment_capacity", "Raise: rivers carry more sediment before dropping it. Lower: they drop it sooner. Sediment fill only."),
    ("passes.evolve_cycles", "Raise: more coupled climate and erosion cycles, so rain shapes valleys more. Lower: fewer; 0 is off."),
    ("passes.tidal_flats", "On: shallow sea inside the tidal range builds up into mudflats. Off: skipped."),
    ("passes.tidal_k", "Raise: faster mudflat build-up. Lower: slower build-up. Tidal flats only."),
    // ---- climate
    ("climate.lat_n", "Raise: the map's top edge lies further north. Lower: further south. Ignored for a whole world."),
    ("climate.lat_s", "Raise: the map's bottom edge lies further north. Lower: further south. Ignored for a whole world."),
    ("climate.equator_temp", "Raise: hotter tropics, a warmer world. Lower: colder tropics, a colder world."),
    ("climate.pole_temp", "Raise: milder poles, a warmer world. Lower: colder poles, a colder world with more ice."),
    ("climate.lapse_rate", "Raise: colder peaks and a lower snowline, a colder world at height. Lower: milder high ground."),
    ("climate.albedo_k", "Raise: snow and ice cool their surroundings, so icy regions grow colder and wider. Lower: weaker; 0 is off."),
    ("climate.currents", "On: warm and cold ocean currents shift coastal temperature and rain. Off: no current effect."),
    ("climate.current_k", "Raise: stronger ocean-current warming and cooling of coasts. Lower: weaker. Ocean currents only."),
    ("climate.terrain_wind_deflection", "On: winds bend around mountains and coasts. Off: winds ignore terrain (for comparison only)."),
    // ---- weather (rainfall)
    ("climate.w_iters", "Raise: moisture travels deeper inland, wetter interiors. Lower: wetness stays near coasts, drier interiors."),
    ("climate.rain_k", "Raise: wetter windward slopes and starker rain shadows. Lower: less rain from air rising over mountains."),
    ("climate.evap", "Raise: more moisture picked up over the sea, a wetter world. Lower: less moisture, a drier world."),
    ("climate.rain_dep", "Raise: air rains out sooner; land past the first ridge drier, wet/dry edges sharper. Lower: rain reaches further inland."),
    ("climate.ocean", "Raise: more moisture from the sea, a wetter world (the global rain budget). Lower: less moisture, a drier world."),
    ("climate.wind_manual", "On: one fixed prevailing wind direction, Region maps only. Off: planetary wind belts by latitude."),
    ("climate.wind_dir_deg", "Raise: turns the manual wind direction clockwise, in degrees. Lower: anticlockwise. Manual wind on a Region map only."),
    ("climate.press_k", "Raise: monsoon-like winds bent toward hot land. Lower: plain latitude wind belts; 0 ignores pressure."),
    ("climate.zonal_k", "Raise: a wetter equator and drier subtropical belts. Lower: weaker latitude rain bands."),
    ("climate.ocean_hum", "Raise: moister air over the sea, a wetter world. Lower: drier sea air, a drier world."),
    ("climate.bulk_evap", "On: evaporation follows wind speed and air dryness. Off: one flat evaporation rate everywhere."),
    ("climate.rain_bspline", "On: smooth rain with no square crease pattern (current). Off: the older bilinear rain with faint grid creases."),
    // ---- civ
    ("civ.villages", "On: an extra pass seeds villages between settlements. Off: no seeded villages."),
    ("civ.metropolis", "On: the most central cities become imperial seats. Off: no metropolis tier."),
    ("civ.recovery_phase", "Raise: a later stage of recovery after a collapse (1 survival to 4 mature). Lower: an earlier stage; 0 is a stable world."),
    ("civ.biome_k", "On: biome carrying capacity adjusts where people settle. Off: it does not."),
    ("civ.factions", "Raise: more factions share the land. Lower: fewer factions; 0 leaves every settlement to the city-state spheres (with City-states on)."),
    ("civ.seed_thresh", "Raise: only the best sites are settled, fewer settlements. Lower: more settlements. Ignored with fixed counts on."),
    ("civ.seed_suppress_div", "Raise: settlements pack closer, more of them. Lower: they spread further apart. Ignored with fixed counts on."),
    ("civ.fixed_counts", "On: the five settlement counts set exact numbers. Off: settlements are placed by site suitability."),
    ("civ.n_capital", "Raise: more capitals. Lower: fewer capitals. Read only with fixed settlement counts on."),
    ("civ.n_city", "Raise: more cities. Lower: fewer cities. Read only with fixed settlement counts on."),
    ("civ.n_town", "Raise: more towns. Lower: fewer towns. Read only with fixed settlement counts on."),
    ("civ.n_village", "Raise: more villages. Lower: fewer villages. Read only with fixed settlement counts on."),
    ("civ.n_hamlet", "Raise: more hamlets. Lower: fewer hamlets. Read only with fixed settlement counts on."),
    ("civ.garrison_exposure_scale", "Raise: garrisons grow more on exposed borders. Lower: border exposure matters less; 0 ignores it."),
    ("civ.loose_garrisons", "On: a settlement of no faction keeps its own garrison (current). Off: it has none while any faction exists, as older worlds were read."),
    ("civ.city_states", "On: a large place of no faction is a city-state whose sphere aligns nearby loose places (current). Off: no city-states, as older worlds were read."),
    ("civ.merge_ways", "On: roads heading the same way share one trunk (current). Off: each road keeps its own line, as older worlds were built."),
    ("civ.river_front", "On: a town near a river is placed on it, the river through the town (current). Off: a town may sit a little off its river, as older worlds did."),
    ("civ.map_rivers", "On: towns are sited and roads priced on the rivers the map draws (current). Off: both use a rebuilt river network, as older worlds did."),
    ("civ.harbour_box", "On: a town is a harbour and port only with sea in its own town map (current). Off: any town within 12.5 km of the sea is a harbour, as older worlds did."),
    ("civ.border_friction", "Raise: nation and province borders hold to ridges, canyons and rivers, drawn as lines (0.6 current). Lower: straighter; 0 is the old split, as old worlds load."),
    ("civ.sea_lanes", "On: sea lanes call at ports they pass, stop running side by side and share trunks (current). Off: each lane is its own route, as older worlds had."),
    ("civ.junction_settlements", "On: a hamlet may be founded where roads meet, likelier near a river and midway between larger settlements (current). Off: no such hamlets, as older worlds had."),
    ("civ.bank_sites", "On: a river settlement's marker and town stand on the bank; river, lake and sea as the map draws them (current). Off: at the cell, as older worlds load."),
    ("civ.site_map_terms", "On: sites beside a river confluence or the coast rank higher (current). Off: ranked without those terms, as older worlds were."),
    ("civ.port_shore", "On: a coastal town whose town map has no sea moves up to 4 km to the shore and becomes a harbour (current). Off: it stays put, as older worlds did."),
    ("civ.map_crossings", "On: roads pay a ford or bridge wherever they cross a river the map draws (current). Off: only bigger rivers cost to cross, as older worlds did."),
    ("civ.planner_dominant_biome", "On: the planner names a stage for the biome over most of its km (current). Off: a short stage merged into a neighbour keeps the neighbour's biome name."),
    ("civ.port_reach", "On: a town is a port candidate only with the sea within about 4 km (current). Off: up to about 12.5 km, as older worlds did."),
    ("civ.founding_year", "On: each new settlement is given a founding year, shown when you inspect it (current). Off: places have no founding year, as older worlds did."),
    ("civ.base_ag_tech", "Raise: every faction starts with more advanced farming, 0 hoe to 5 industrial. Lower: simpler farming. Applies to a newly generated world."),
];

/// The description of `key`, or `None` (a test names every offered key without one).
pub fn desc(key: &str) -> Option<&'static str> {
    DESCS.iter().find(|(k, _)| *k == key).map(|(_, d)| *d)
}

/// The blurb of `group`, or `None`.
pub fn blurb(group: &str) -> Option<&'static str> {
    BLURBS.iter().find(|(g, _)| *g == group).map(|(_, b)| *b)
}

/// The catalogue's [`PValue`] for a parameter value of the engine table: a bool stays a bool and every number is an `f64`.
fn to_pvalue(v: params::Value) -> PValue {
    match v {
        params::Value::Bool(b) => PValue::Bool(b),
        params::Value::Num(n) => PValue::Num(n),
    }
}

/// What showing a change to `key` needs, from `params::invalidates` (the
/// staleness map the Recompute button already runs on). The one key whose
/// `None` means "read fresh" rather than "needs a Generate" is named by that
/// function's own carve-out comment.
pub fn regen(key: &str) -> Regen {
    // `civ.base_ag_tech` is read only where a generation SEEDS the faction roster (`compute_civilisation`), and the roster
    // survives every recompute and `civ_populate` by design, so the `civ.*` wildcard's "refresh settlements" would be
    // false for it: only a new Generate re-seeds it. Named here rather than folded into `invalidates`, whose `civ.*`
    // arm is pinned by `every_civ_row_marks_civ_stale_and_nothing_else` and is still right about the staleness.
    if key == "civ.base_ag_tech" {
        return Regen::FullGenerate;
    }
    match params::invalidates(key) {
        Some(PipelineStage::Hydrology) => Regen::RefreshClimate,
        Some(PipelineStage::Climate) => Regen::RefreshSettlements,
        Some(_) => Regen::FullGenerate,
        None if key == "civ.garrison_exposure_scale" || key == "labels_follow_lines" || key == "landmark_cultural_kinds" || key == "landmark_pilgrim_belief" || key == "civ.loose_garrisons" || key == "civ.city_states" || key == "urban_wall_hug" || key == "urban_river_kind_map" || key == "urban_riverbank" || key == "urban_street_village" || key == "urban_market_scale" || key == "urban_harbour_front" || key == "urban_river_stretch" || key == "urban_burgage" || key == "urban_market_road_bank" || key == "urban_growth_water_widen" || key == "urban_town_bridge_search" || key == "urban_coastal_setback" || key == "urban_floodplain_setback" || key == "urban_river_smooth" || key == "urban_parallel_streets" || key == "urban_snap_inputs" || key == "urban_landing" || key == "urban_coarse_terrace" || key == "urban_sheltered_surge" || key == "urban_coast_any_sea" || key == "urban_harbour_reach" || key == "urban_water_cuts" || key == "urban_water_edges" || key == "urban_junction_nearest" || key == "urban_sea_quay" || key == "urban_port_near_market" || key == "improved_agrarian_levy" || key == "name_unnamed_kinds" || key == "glacier_ela_draw" => Regen::Live,
        None => Regen::FullGenerate,
    }
}

/// A ruled-divergence switch (scope s.5b.1): a bool whose shipped app default
/// (`params::defaults()`) differs from the parity baseline
/// (`WorldParams::defaults`). DERIVED, not listed, so a new ruled flag is tagged
/// without an edit here.
pub fn is_ruled_divergence(key: &str) -> bool {
    let app = params::defaults();
    let parity = WorldParams::defaults(0, 0, 0);
    matches!(
        (params::get(&app, key), params::get(&parity, key)),
        (Some(params::Value::Bool(a)), Some(params::Value::Bool(b))) if a != b
    )
}

/// The catalogue for one request. `current(key)` is the world's current value
/// (the shell's `get_params()` snapshot); a key it does not answer is sent with
/// no `current` (omitted, never 0), and its `INERT_WHEN` gate is not evaluated.
pub fn build(current: &dyn Fn(&str) -> Option<PValue>) -> Catalogue {
    let defaults = params::defaults();
    let rows = params::PARAMS
        .iter()
        .filter(|s| !EXCLUDED.contains(&s.key))
        .map(|s| {
            let inert = INERT_WHEN.iter().find(|(k, _, _, _)| *k == s.key).and_then(|(_, gate, needed, why)| {
                match current(gate) {
                    Some(PValue::Bool(b)) if b != *needed => Some(format!("Will have no effect while {why}.")),
                    _ => None,
                }
            });
            Row {
                key: s.key.to_owned(),
                group: s.group.to_owned(),
                kind: match s.kind {
                    params::Kind::Bool => Kind::Bool,
                    params::Kind::Int => Kind::Int,
                    params::Kind::Float => Kind::Float,
                },
                min: s.min,
                max: s.max,
                step: s.step,
                label: s.label.to_owned(),
                unit: s.unit.to_owned(),
                desc: desc(s.key).unwrap_or("").to_owned(),
                default: params::get(&defaults, s.key).map(to_pvalue),
                current: current(s.key),
                advanced: is_ruled_divergence(s.key),
                inert,
                regen: regen(s.key),
                from_reference: !s.reference_control.is_empty(),
            }
        })
        .collect();
    let groups = params::groups()
        .into_iter()
        .map(|g| Group { name: g.to_owned(), blurb: blurb(g).unwrap_or("").to_owned() })
        .collect();
    Catalogue { rows, excluded: EXCLUDED.iter().map(|k| (*k).to_owned()).collect(), groups }
}
