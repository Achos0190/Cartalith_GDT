# Cartalith — program outline

> **Describes `main` at commit `8b2fc431`** (2026-12-20). It is a map of what the program is and where each part lives,
> not a status file: how far anything has got is `cartalith-native/docs/STATUS.md`'s answer, and where this outline and
> `STATUS.md` disagree, `STATUS.md` wins.
>
> **Known to move soon.** The causal mountain belts (`tect.belt_causal`, milestones CB-0 to CB-9, Rulings KK and KM) are
> still behind a switch that is off in the shipped app; CB-7 to CB-9 are being built on the working branch after this
> commit. This outline will be updated after CB-9 (`OUTSTANDING_WORK.md` item 4a).
>
> **How it was made.** Readers split by area opened the code at `8b2fc431`, an independent verifier re-opened each claim
> at its symbol, and the writer re-checked the additions. Every claim names the symbol it was checked at
> (`crate::module::function` for Rust, `file.gd::func` for GDScript). A claim that could not be checked at the code is
> marked **UNVERIFIED**; the full list is in the last section. Line numbers are deliberately left out: they drift.

## 1. What Cartalith is, and why it exists

Cartalith is a worldbuilding tool. One **Generate** turns a set of parameters into a whole world: plates and mountain
belts, volcanoes, rock, erosion, rivers and lakes, climate, then factions, towns, routes and landmarks. On top of that
world the user plots stories on a timeline, keeps notes in a Markdown Vault, plans journeys, styles and exports maps, and
can ask an optional assistant about the world.

It began as **Cartalith Gen1**, a single-file HTML app. This repository is its **native port**: a Rust engine inside a
Godot 4 shell, shipping a Windows `.exe` and an Android `.apk`.

- **Why native, not a wrapped web app.** A wrapper would still run the same Canvas2D/WebGL JavaScript inside a webview,
  with Android WebView's known GPU and touch quirks (`DECISIONS.md` §1).
- **Why Rust plus Godot.** Rust for the engine (§2); Godot through `gdext` for windows, input, UI and packaging (§3).
- **Which source line it follows.** The source forked into a mainline and a DCC line; the port follows the DCC line
  (Ruling AP, `LARGE_ITEM_RULINGS.md`). The frozen snapshots are in `reference/`.
- **Parity first, then improvement.** The port was proved against the JS engine by golden values (`DECISIONS.md` §7,
  `PARITY_TESTING.md`); behaviour is the contract, not the implementation (§7d). Since §7p a deliberate improvement over
  the HTML takes priority over it, and is shipped as a switch (section 2.3).

## 2. How it works

### 2.1 Crates and the Godot boundary

The Cargo workspace is `cartalith-native/crates/`; the Godot project is `cartalith-native/godot-project/`. Only
`cartalith-godot` depends on `gdext`; every other crate is plain Rust, testable without Godot (`ARCHITECTURE.md`).

| Crate | Role |
|---|---|
| `cartalith-jsmath`, `cartalith-rng`, `cartalith-noise` | JS-faithful maths, the RNG and noise, so the engine reproduces the JS numbers (`JS_SEMANTICS_AUDIT.md`, `PARITY_TESTING.md`). Crates checked to exist; their function bodies were not re-opened (**UNVERIFIED** at symbol level) |
| `cartalith-terrain` | plates, planet window, belts, orogen relief, volcanoes and craters, hypsometry, geology |
| `cartalith-erosion` | erosion passes, karst, rock-aware construction, river-carve width, tile re-erosion |
| `cartalith-hydrology` | flow routing, the river network, Strahler order, river polylines |
| `cartalith-climate` | temperature, wind and ocean currents, the weather grid, Köppen, tides, geoid, windthrow |
| `cartalith-engine` | `generate_terrain_inner`, the stage driver, plus whole-world ops (erosion, rock paint, export, LOD sources) |
| `cartalith-civ` | factions, territory, city-states, ways and routes, the journey planner, landmarks, lakes, the timeline |
| `cartalith-urban` | the town layout generator, standalone: "no gdext, no civ types" (its `Cargo.toml` description) |
| `cartalith-spatial` | generic tiling, dirty-tracking and geometry pieces (its `lib.rs` header), including colour paint |
| `cartalith-io` | the `.zip` save format (read and write), legacy reading, the atlas tile store, GeoJSON import, slippy tiles |
| `cartalith-gpu` | optional `wgpu` compute (its `lib.rs` header) |
| `cartalith-assets` | asset packs: manifest, import, placement, line-art tools |
| `cartalith-vault` | the Markdown Vault, engine half: "a new feature, not a port" (its `lib.rs` header) |
| `cartalith-knowledge` | retrieval over the Vault and the world's data: BM25, no model, no socket (its `lib.rs` header) |
| `cartalith-llm` | the assistant's protocol half: no Godot types and no network use; the wire is Godot's `HTTPClient` in `shell/llm_wire.gd` (its `lib.rs` header) |
| `cartalith-trace` | opt-in JSON-lines tracing (`cartalith_trace::{NUM_KEYS, is_name}`) |
| `cartalith-godot` | the `gdext` boundary: the `WorldGen` class (`lib.rs`, its `#[func]` surface) and Godot-free modules for render, LOD, export and the bridges |

The shell reaches the engine through **`engine_bridge.gd::EngineBridge`**. Its header says the generate call runs on a
worker thread and that a second direct caller would race it. (Whether every workspace reads only through `EngineBridge`
was not audited file by file: **UNVERIFIED**.)

### 2.2 The shell

`app.gd::DccApp` owns composition (`_ready`, `_mount_app_composition`, `_remount_composition`); `dcc_shell.gd::DccShell`
owns geometry and the menu bar (`add_menu`, `select_domain_mode`, the timeline's `tl_set_year`). Five workspaces live in
`shell/workspaces/` (world, civilization, infrastructure, cartography, render, on a `workspace.gd` base). Long operations
run under `app.gd::busy_run` with `shell/busy_overlay.gd`. `shell/command_index.gd` is the searchable command list
(file opened for existence only).

### 2.3 Two boundaries: the golden baseline and the shipped app

`DECISIONS.md` §7p: a deliberate change is a switch that is **off in `cartalith_engine::WorldParams::defaults`** (the
golden baseline, so JS goldens never move) and **on in `cartalith_godot::params::defaults`** (new worlds in the app).
Each switch in `params::defaults` carries a comment naming its ruling.

- **Hidden switches.** `params::NOT_OFFERED` lists a subset of the keys with no GUI control (for example `peak_earth`,
  the `hypsometry_*` keys, `tect.planet_window`, `tect.belt_zones`, `tect.belt_folds`, `tect.belt_sheets`,
  `volc.gully_by_kind`, `geology_karst`, `geology_carve`, `lake_inflow_fill`, `passes.glacial_ela`). It is not the whole
  hidden set: other keys (`tect.belt_causal`, `geology_model`, `geology_processes`, `relief_model`) have
  `params::ParamSpec` entries instead.
- **Built but off in the app** (`params::defaults`): `tect.belt_causal` (off until CB-9, Ruling KM O4),
  `tect.belt_sheets` (Ruling LA (e)), `geology_processes`, `relief_model`, `hypsometry_climate`; `volc.gully_by_kind`
  is documented there as built, not yet switched on.
- **On in the app:** among them `geology_model`, `geology_karst`, `geology_carve`, `lake_inflow_fill`,
  `passes.glacial_ela`, `climate.rain_bspline`.
- **The tuning surface.** `params::ParamSpec { key, group, kind, min, max, step, get_fn, set_fn }`. The setters of
  `world_structure.enabled` and `ws_tect_editable` also call `cartalith_engine::apply_world_structure_derivation`.
- **GPU off by default.** `WorldParams::defaults` sets `use_gpu` false, and `cartalith-godot`'s `lib.rs` sets
  `use_gpu = false` at boot ("off at boot since Ruling HP"). The full switch list with rulings is in `STATUS.md`
  ("Switches on in the app").

Whether a save without a key reloads it as off was not re-opened here: **UNVERIFIED** (`STATUS.md` states it).

## 3. The generation pipeline, stage by stage

One Generate call is `cartalith_engine::generate_terrain_inner(p: &WorldParams, force_precarve_flow)` → `WorldState`.
It is private; a public entry wraps it, and `force_precarve_flow` is a test flag. It is a port of the reference's
`generate()`.

**Progress.** `cartalith_engine::progress` defines ten stages, `PLANET` = 0 to `RESOURCES_SOILS` = 9, named in
`STAGE_NAMES`. `progress::begin_run` starts at 0 (Planet has no tick of its own), then `advance` ticks `EXTENT_SCALE`,
`WORLD_STRUCTURE`, `TECTONICS`, `VOLCANISM`, `EROSION`, `HYDROLOGY`, `CLIMATE`, and at the end `ECOLOGY_BIOMES` and
`RESOURCES_SOILS` back to back with no work between: biomes and soils are computed by the civ layer after generation.
When river carving is off (`p.carve_rivers` false), `EROSION`, `HYDROLOGY` and `CLIMATE` tick together.

The stages, in the order `generate_terrain_inner` runs them:

1. **Set-up.** `cartalith_engine::ensure_thread_pool` (the CPU worker pool), `progress::begin_run`, then the
   `EXTENT_SCALE` tick. GPU is opened only by `cartalith_engine::open_gpu_set`, which returns `None` unless `p.use_gpu`
   and `cartalith_gpu::gpu_allowed_for_grid(gw, gh)`; `gpu_stages_used` records what ran.

2. **World structure** (optional, `p.world_structure.enabled`, off in the engine defaults). Builds
   `cartalith_terrain::generate_continentality_field(gw, gh, world, seed, continentality, fragmentation)` and passes it
   to the tectonic stage as a `WorldStructure { ocean_depth, continental_field }`. `cartalith_engine::world_structure_derived`
   forces plate count, velocity and volcano count from the archetype unless `ws_tect_editable` (the reference's
   `deriveFromWorldStructure`). Whether the shell turns it on at boot: **UNVERIFIED**.

3. **Tectonics.** `cartalith_engine::tectonic_substrate` (crate-private) builds plates, plate id, stress, age, the base
   height field and, where drawn, the belt rock and belt envelope. Its doc says it must never call `progress::*` or
   record a GPU backend, because the New World preview also calls it (`cartalith_engine::preview::preview_params`, whose
   module doc repeats the rule). Its internal step order was not re-read: **UNVERIFIED**.
   - **Planet window (BR-1, Ruling KC D1).** `cartalith_terrain::planet_window::{window_plates, window_crust}`: a region
     map is a window onto a whole planet's plates (`MOUNTAIN_BELT_REALISM_STUDY.md`).
   - **Belts in kilometres (BR-2, LB-2; Rulings KC D2, KE, KF).** `cartalith_terrain::belt::build_belt(&BeltInputs) -> Belt`.
   - **Foreland rock column and fold field (LB-1, BR-3; Ruling KE).** `cartalith_terrain::foreland::{column_at, beds_at}`
     are pure functions of planet kilometres and seed, so zooming never re-rolls them (Ruling K).
   - **Orogen relief and dissection (Rulings CU item 1, DB item 3, IQ item 2).** `cartalith_engine::orogen_relief_stage`
     drives `cartalith_terrain::orogen::apply_orogen_relief`.
   - **Causal belts (off; Rulings KK, KM).** With `tect.belt_causal` on, belts are rebuilt in causal order through
     `cartalith_engine::{belt_envelope, cb8_relief_zones, late_breach_cells}`,
     `cartalith_terrain::belt::structure::build_structure` and `belt::dissect` (carving only inside drawn zones, never
     below sea, on a `NET_KM` grid). Off in the shipped app; see the note at the top.

4. **Volcanism.** `cartalith_terrain::stamp_volcanoes_provinces_traced` or `stamp_volcanoes_simple_traced` stamp the
   edifices, and `cartalith_terrain::auto_crater_count` sets the crater count, both called from `generate_terrain_inner`
   after the `VOLCANISM` tick (`VOLCANO_APPEARANCE_RESEARCH.md`). The volcano-kind switches are listed in `STATUS.md`.

5. **Earth-like heights** (`p.hypsometry_earth`; Rulings IH, II, IL, KI, KQ). `cartalith_terrain::hypsometry::remap_land_heights`
   is a monotone remap of land heights toward Earth's curve, run before every stage that reads relief
   (`HEIGHT_DISTRIBUTION_SCOPE.md`). Its constants were not re-opened: **UNVERIFIED**.

6. **Geology (Rulings BH, BJ; `GEOLOGY_FIRST_SCOPE.md`).** `cartalith_terrain::geology::build_geology(&GeologyInputs) ->
   GeologyColumn`: a per-cell rock type and column from pre-erosion causes. With `relief_model` on,
   `cartalith_erosion::construction::construct_relief` shapes relief by rock; the geological clock is
   `cartalith-engine/src/geo_clock.rs`. Both are off in the app.

7. **Climate, first pass.** `cartalith_climate::compute_temperature` and `simulate_weather_with` (the weather grid;
   `climate.rain_bspline` on in the app).

8. **Erosion and hydrology** (only with `p.carve_rivers`; the pre-carve flow skip is `DECISIONS.md` §7f). In order:
   karst dissolution on exposed soluble rock (`cartalith_erosion::karst::karst_dissolution`, with `geology_karst`), the
   river network (`cartalith_hydrology::build_channels_routed_with`, on a depression-filled routing surface, §7o), its
   polylines (`cartalith_hydrology::trace_river_polylines`), and one carve over the whole network
   (`cartalith_hydrology::carve_channel_network`, Ruling BD) whose width depends on rock with `geology_carve`
   (`cartalith_erosion::carve_width`, GF-6). Depressions the routing surface fills stay as lakes rather than being
   trenched. The erosion passes themselves are in `cartalith_erosion::passes` (glacial ELA on in the app); their bodies
   were not re-opened: **UNVERIFIED**.

9. **Climate refresh and final flow.** Temperature and rain are recomputed on the carved surface, and discharge comes from
   `cartalith_hydrology::compute_flow_routed_with`.

10. **Ecology and soils.** The last two ticks only; the work is in `cartalith-civ` after generation.

**After generation, in the civ layer.** Lakes are classified by `cartalith_civ::build_water_bodies` and balanced by
`cartalith_civ::lake_balance` (`RIVER_REALISM_SCOPE.md` RR-6), not inside `generate_terrain_inner`. Köppen climate is
computed on demand from the sample path: `cartalith_godot::sample_bridge` imports
`cartalith_climate::koppen::{KOPPEN_KEYS, KoppenParams, compute_seasons_with, koppen_color}`.

**Whole-world and local re-runs.** `cartalith_engine::erode_op::erode_op(ws, p, &ErodeOpts)` is a separate whole-world
erosion op over a `WorldState`. `cartalith_engine::rock_paint` re-erodes a painted area through
`cartalith_erosion::tile::tile_erode_rock` (with `uniform_area_seed`); `cartalith_erosion::tile` also has `tile_erode`.

## 4. Features by domain

The shell groups work into domains (WORLD · CIVIL · CARTO on the touch forms, `MOBILE_SHELL_PROPOSAL.md`); the sections
below follow that grouping, then the Vault, the assistant, export and saves, and devices.

### 4.1 WORLD — making and editing the terrain

- **Generate world.** `menus.gd::ID_WORLD_RUN_PIPELINE` (Ctrl+R), built by `_build_world_band` in File's WORLD band and in
  the tablet's World menu (`menus.gd::_world`). Its comments say it uses the guarded `world_workspace.gd::_regenerate_live`,
  not `app.gd::_run_pipeline` (the tool options' RUN button); owner ruling 9. That `_regenerate_live` prompts before
  discarding hand-authored work comes from comments only: **UNVERIFIED**.
- **New World preview.** `cartalith_engine::preview::preview_params` shares `tectonic_substrate`.
- **Parameters.** `cartalith_godot::params::ParamSpec` (`GENERATION_PARAMETERS.md`).
- **Rock paint and local re-erosion.** `cartalith_engine::rock_paint` (section 3).

### 4.2 CIVIL — civilisation, towns, routes and landmarks

All symbols below were opened at `8b2fc431`; behavioural details beyond what is stated (weights, join rules) are
**UNVERIFIED**.

- **Territory and city-states.** `cartalith_civ::territory_weight` (crate-private) weights a settlement as
  `1 + ln(1 + pop / TERRITORY_POP_REF)`, with `TERRITORY_POP_REF` = 15 000. `cartalith_civ::city_states::is_city_state`
  and `SPHERE_REACH_FRAC` (1/10) set city-states and their spheres. Border generation is cost-distance, strength-weighted
  (`DECISIONS.md` §7b).
- **Governments and religions.** `cartalith_civ::roster::{CIV_GOVERNMENTS, CIV_RELIGIONS}`; the first
  `CIV_GOVERNMENTS_REFERENCE_LEN` (9) governments and `CIV_RELIGIONS_REFERENCE_LEN` (8) religions are the reference's, the
  rest were added.
- **Ways.** `cartalith_civ::way_class::router_discount` classes the road network for both the router and the planner; the
  router's old flat ×0.25 is kept as the anchor for a plain road, and the golden tests keep it.
  `cartalith_civ::way_merge::REUSE_FACTOR` is derived from `way_class::REFERENCE_WAY_DISCOUNT`. `cartalith_civ::way_audit`
  is a further module (not described here). Routes are pass-aware (`DECISIONS.md` §7i).
- **Junction settlements.** `cartalith_civ::junction::civ_junction_settlements`: a way end counts 1 and a way passing
  through counts 2, `degree = 1 + sum(others)`, with `JUNCTION_BASE_CHANCE`, `JUNCTION_RIVER_BOOST` and
  `JUNCTION_MIDWAY_BOOST`.
- **River ports.** `cartalith_civ::river_port` (`RIVER_PORT_MOUTH_KM`; Ruling JZ).
- **Journey planner** (`JOURNEY_PLANNER_SPEC.md`; `DECISIONS.md` §7j). `cartalith_civ::jp_fatigue` returns 1.0 up to
  nine hours a day and then `max(1 - (hours - 9) * 0.05, 0.70)`. Shell: `menus.gd::ID_STORY_JOURNEY_PLANNER`,
  `journey_planner_view.gd::JourneyPlannerView`, with `planner_window.gd` and `journey_crosshair.gd` preloaded. River
  current and hull tables are `RIVER_LEG_CURRENT_SCOPE.md` and `HULL_TABLE_SCOPE.md`.
- **Towns.** `cartalith_urban::generate::generate(seed, &GenOpts) -> Town` lays a town out with no civ types
  (`URBAN_MORPHOLOGY_SCOPE.md`). The civ side adapts and freezes it: `cartalith_civ::urban_adapter` and
  `cartalith_civ::town_freeze` are module directories (`TOWN_LAYOUT_SAVE_SCOPE.md`, Ruling GZ). Coastal setback is split:
  `cartalith_civ::setback` builds the context and `cartalith_urban::setback` consumes it (`COASTAL_SETBACK_RESEARCH.md`).
- **Landmarks** (`LANDMARK_GENERATION_SCOPE.md`; no parity contract, `DECISIONS.md` §7q). `cartalith_civ::landmark::kinds`
  returns the kind specs; each carries `buildable` and, when false, `not_built` with the reason. Sub-modules under
  `cartalith-civ/src/landmark/` include `natural_kinds`, `raised_kinds`, `cultural_kinds`, `temporal_kinds`,
  `karst_view`, `rock_view`, `refined_view` and `place_name`.
- **Timeline.** `dcc_shell.gd::tl_set_year`; the read model is `CHRONOS_TIMELINE_DESIGN.md` (its code was not opened:
  **UNVERIFIED**).

### 4.3 CARTO — the map, deep zoom and the 3D view

- **Colour picture.** `cartalith_godot::render::cell_color` (and `cell_color_river`) colours a cell from
  `material_weights` (a thin wrapper over `material_weights_spread`), `land_color` and `sea_color_core` (both
  crate-private), ported from the reference's material-synthesis renderer; `WorldGen::build_color_texture` builds the
  texture. Guarded by `golden_parity_render.rs::cell_color_matches_js_surface_and_sea`.
- **Look parameters.** `render::TerrainAppearance` (with `js_reference` beside `default`); named looks by
  `TerrainAppearance::with_look`, and the nautical sea ramp `SEA_RAMP_NAUTICAL`, sampled by depth in `sea_color_core`
  (Ruling BI).
- **Painter styles (NPR).** `render::apply_npr`; the Village style uses `render::quantize_flat_palette`.
- **Finishing.** `render::finish_rgb` applies grade, adjustment stacks (`AdjustLayers`) and colour space in one pass;
  `render::SRGB_TO_P3` (Ruling AN, ET-C2; `EDITING_TOOLS_SCOPE.md`).
- **Rivers on the map.** `river_stroke::{rasterize, rasterize_with}` → `render::RiverLayer`, drawn by
  `render::paint_vector_rivers` (Ruling BU).
- **Valley shading.** `valley_shade::valley_shade_field`, a shade-only height field carved along the drawn rivers, behind
  `WorldGen::valley_shade_field` (diagnostics: `WorldGen::valley_shade_stats`; RV-3, Ruling BD).
- **Plate frame.** `render::border_width_cells` (`border_width_frac * gw`, at least 10, capped at a quarter of the height
  on wide maps, 0 when the fraction is 0) and `render::plate_frame_rect`: the atlas border sits outside the world
  (Ruling LA (a)).
- **Quality tiers.** `render::QualityTier`; `render::recommended_quality_tier` caps Android at Balanced (Quality becomes
  Balanced); `lod_worker::budget_for_tier` sets the LOD budget per tier.
- **Deep zoom** (`LOD_DETAIL_SCOPE.md`, Ruling FG). `lod_bridge::{TILE_PX, BASE_MAX_LEVEL, level_for_zoom_to, tile_bounds}`;
  the maximum level follows kilometres per cell (`lod_bridge::{max_level_for_map, tier_max_for_map, DETAIL_FLOOR_KM,
  MAX_LEVEL}`), with a separate render-side floor `render::ZOOM_DETAIL_FLOOR_KM`. Tiles are re-synthesised by
  `lod_bridge::synthesize_tile_rgba_rivers` (and `synthesize_tile_rgba_rivers_conformed`), off the main thread in
  `lod_worker::LodWorker` under a `LodBudget`.
- **EF-9 refinement** (Ruling CL). `LodBudget::ef9_refine` is off on Performance and on elsewhere; the shell override is
  `viewport_host.gd::set_ef9_refine`; the background boost is `ef9_bridge.rs` (`ef9_boost_inputs`, `ef9_boost_poll`).
- **Info-view tiles.** `LodWorker::{request_info, take_ready_info}` and `info_tile.rs` (Ruling AV).
- **Tile cache.** `cartalith_io::atlas::AtlasStore` stores tiles by `world_key`; a deep zoom reads them back with `get`,
  and eviction is coldest first by `last_access`. `project::lod_source_key` keys the source; `LodWorker::seed` loads a
  stored pyramid (`seed_stats` reports it).
- **3D view** (`DECISIONS.md` §4a, Ruling CS, `3D_VIEWPORT_SCOPE.md`). Rust side: `lod_bridge::{view3d_detail_scale,
  synthesize_tile_rgba_and_relief}`. Shell: `menus.gd::ID_WIN_VIEW_3D`; the gate `view3d_gate.gd` times workloads
  (`WORKLOADS`: basic, standard_phone, standard_desktop, full) and `bar_for` gives the 30 Hz bar to basic and phone
  Standard and 60 Hz to the rest; `workload_passes` fails a skipped or aborted run. The rest of the GDScript half
  (`view3d*.gd`) was not opened: **UNVERIFIED**.
- **Layers.** `menus.gd::ID_WIN_LAYERS` emits the map's own `viewport_host.gd::layers_button_pressed`, so the popover
  opens once (`layers_popover.gd`; its layer ids were not opened).
- **Colour paint** (Ruling CN, `COLOUR_PAINT_SCOPE.md`): `colour_paint_bridge.rs` and `cartalith_spatial::colour_paint`
  (detail **UNVERIFIED**).
- **Labels.** `menus.gd::ID_LABEL_MANAGER` → `app.gd::open_label_manager` (Ruling JK, `LABEL_MANAGER_SCOPE.md`).
- **Map interaction.** `app.gd::arm_tool` arms a tool; `app.gd::open_context_card` and `open_cartwheel_at_pointer` open
  the right-click card and the tool ring (`MAP_CONTEXT_SCOPE.md`). Pan, zoom and touch in `viewport_host.gd`, the quick
  bar, stylus and pen files: **UNVERIFIED** (not opened).

### 4.4 Vault and timeline notes

`cartalith-vault` is the Markdown Vault's engine half (a new feature, not a port; scope archived as
`archive/MARKDOWN_VAULT_SCOPE.md`); its modules include links, backlinks, frontmatter, `template`, `chronos` and
`timelines`. The shell's entry is `menus.gd::ID_VAULT` (Ctrl+Shift+V); its window file is `vault_window.gd` (listed, not
opened); the `vault_saf_*.gd` files, named for Android's storage access framework, were listed, not opened. Retrieval over the Vault and the world is `cartalith-knowledge`
(`cartalith_knowledge::search`, BM25; `RAG_KNOWLEDGE_BASE_RESEARCH.md`, Ruling DM). Write-safety details: **UNVERIFIED**.

### 4.5 The assistant

Optional and off by default: `cartalith_llm::settings::LlmSettings::off` sets `enabled: false` ("everything off, nothing
chosen"). Calls are gated by `settings::authorize` (also `authorize_models`, `authorize_spend`); a host is classified by
`cartalith_llm::host::classify_host`. The crate builds requests as bytes; the wire is `shell/llm_wire.gd`
(Rulings DC, DD; `LLM_ASSISTANT_SCOPE.md`). The action catalogue is `ASSISTANT_ACTIONS_PROPOSAL.md` (Ruling DW). Settings
open from `menus.gd::ID_PREF_ASSISTANT`. Consent, gate order, retry and profiles were not opened: **UNVERIFIED**.

### 4.6 Export and saves

- **Export dialog.** File ▸ Export offers Player map, DM map, a map image and a print sheet;
  `menus.gd::ID_EXPORT_PRINT_SHEET` calls `app.gd::open_export_dialog("", "pdf")`, so the dialog takes a kind (image or
  PDF). Output formats in `export_dialog.gd` were not opened: **UNVERIFIED**.
- **Big images.** Banded streaming export: `render::{ExportBandPlan, bake_export_band}` and
  `export_stream::export_banded` (`EXPORT_SCOPE.md`); colour tagging `export_stream::{display_p3_icc, check_format_space}`
  (ET-E1). Overlays are composited in `export_session.rs` (structs **UNVERIFIED**).
- **Print sheet** (Ruling JV): `print_sheet::build(jpeg, sheet) -> SheetOut`; the gamut warning is
  `print_gamut::{check, ciede2000, IN_GAMUT_MAX_DE00}` (ET-E3).
- **Saves** (`SAVEFILE_COMPAT.md`; `DECISIONS.md` §7h, the save is a tree). `cartalith_io::project`:
  `PROJECT_FORMAT_VERSION` = 3, zstd at `RASTER_ZSTD_LEVEL` for raster entries only (JSON and README stay deflate;
  Ruling GX), `coerce_integral_floats`; older saves through `cartalith_io::legacy::read_legacy`. Embedded art comes back
  with `world_art::restore_art` (Ruling GW).
- **GIS.** `cartalith_io::geojson_import::parse_geojson` and `geojson_bridge.rs`; slippy tiles in
  `cartalith_engine::slippy_export` and `cartalith_io::slippy`.
- **Asset packs** (`ASSET_PACK_TOOLS_PROPOSAL.md`). `cartalith_assets::placement::place_map_icons_ruled` places map
  icons; `cartalith_assets::lineart::clean_ink` is one of the authoring tools; `pack.rs` in `cartalith-godot` loads
  packs. Other modules not opened.

### 4.7 Devices and forms

- **One shell, three forms.** `dcc_theme.gd::DccTheme.classify` decides phone, tablet or desktop from the window in dp:
  a touch device is a phone when its shortest side, divided by density, is under the size line (with no known density,
  when its aspect is under `PHONE_ASPECT_MAX`). Hysteresis is `BAND_DP` 16 and `BAND_ASPECT` 0.01 in favour of the
  current class. UI scale is excluded from the phone test (Ruling EM) but used for dp and `width_class`
  (`WIDTH_CLASSES` 0/600/840/1200/1600, from the width). `dcc_shell.gd` classifies at boot and on resize, and
  `_swap_needed` decides on a remount (Ruling EG; `MOBILE_SHELL_MS1_SPEC.md`).
- **Menus per form.** `menus.gd::DccMenus.build`: desktop has File, Edit, Assets, Records, Story, Preferences, Window,
  Help; a narrow tablet gets a short bar (overflow, File, World, Records, Story) when `_tablet_bar_whole` is false, its
  line `dcc_theme.gd::TABLET_WHOLE_BAR_DP` scaled by text size (Rulings IA, IK; `MENU_REORGANISATION_PROPOSAL.md`). The
  phone's MENU sheet is `phone_menu.gd` with the `_phone_omits` table (`PhoneMenu::_fill_root` not opened).
- **Pop-out windows.** `popout_host.gd::PopoutHost.prepare`, with `supported` and `unsupported_reason`
  (`POPOUT_WINDOWS_SCOPE.md`).
- **Android.** Built by the Gradle recipe in `ANDROID_BUILD_SCOPE.md` §3.14 into the drop folders of §3.15; quality is
  capped at Balanced (section 4.3) and the 3D gate picks a tier by timing (section 4.3). Stylus and haptics:
  `STYLO2_PEN_PROPOSAL.md`, `STYLUS_HAPTICS_RESEARCH.md` (shell files `stylus_input.gd`, `pen_link.gd` not opened).

## 5. What this outline did not read

The readers opened symbols, not every function body. Not covered here: the GDScript halves of the 3D view, the quick
bar, stylus input and the right dock; the internal order of `tectonic_substrate`; the erosion passes' bodies; the
assistant's consent and retry flow; the Vault's write safety; `sea_live_bridge` (live sea level, Ruling AQ). For any of
these, open the symbol before relying on a description elsewhere.

## 6. UNVERIFIED claims

Each was asserted by a reader or a document but not checked at the code for this outline:

1. Function-level detail of `cartalith-rng`, `cartalith-noise`, `cartalith-jsmath` (Mulberry32 wrapping, the hash
   rounding, the `js_*` list).
2. Whether every workspace reads world data only through `EngineBridge`.
3. Save back-compatibility: a key missing from a save reloads off.
4. Whether the shell sets `world_structure.enabled` at boot; the sea-level re-solve order after world structure.
5. `tectonic_substrate`'s internal step order (warp, plates, stress, flexure, blur, age, heterogeneity, height).
6. Constants: the planet window's 40 075 km and margin placement; `SECTION_BLUR_KM` and the belt internals; foreland
   `SEGMENT_KM` and wavelength; orogen relief's percentile and ceiling; hypsometry's median and gamma; `ROCK_COUNT`.
7. Causal-belt specifics: thrust sheets, and whether the late breach reaches every zone cell.
8. The erosion passes' behaviour and the "optional manual passes" ordering at the end of generation.
9. Biome classification symbols (`classify_biome`, `build_biome_raster`).
10. `TerrainAppearance`'s replaced-constant count and the `get_appearance`/`set_appearance` names; per-tier feature drops
    other than the Android cap; `LOOK_PRESETS`, `RAMP_PRESETS`, `ElevationRamp::preset`.
11. The 3D view's GDScript half, the gate's warm and timed frame counts and `classify()`.
12. `viewport_host.gd` pan, zoom and touch figures; `LayersPopover` and its layer ids; tool handler registration.
13. Context broker, radial ring, quick bar, stylus, pen link, right dock and settings files.
14. `world_workspace.gd::_regenerate_live` prompting via `_authored_inventory`.
15. `export_dialog.gd` output formats; `export_session.rs` struct names; colour paint internals; other asset modules.
16. `sea_live_bridge`; `cartalith_trace` beyond its two symbols; the Rust label bridge and route maths.
17. The assistant's consent, gate order, retry and profiles; the Vault's write safety; `PhoneMenu::_fill_root`;
    the Chronos read model's code.
