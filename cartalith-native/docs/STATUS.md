# Status

> **The single source of truth for progress** (owner decision, 2026-08-31). **Lean since 2026-11-29 (Ruling IG):**
> this file says what the native app does **now**, one block per area, with a symbol to check each claim at. It is not
> a changelog. Every dated entry written before 2026-11-29, with its measurements, probes, mutants and frames, the old
> milestone ledger and its totals, and the old known-defects list are frozen verbatim in
> `archive/STATUS_2026-11-29.md`; each area below points there for history. What is left is `OUTSTANDING_WORK.md`;
> what was decided is `LARGE_ITEM_RULINGS.md` and `DECISIONS.md`; what goes wrong is `MISTAKES.md`.
>
> **How this file was rewritten.** The area blocks were written on 2026-11-29 from `FEATURES.md` (each feature checked
> at its symbol on 2026-11-23, its appendix names what was opened), from the dated entries of 2026-11-23 to 2026-11-29
> in the frozen copy, and from the code where either was in doubt (the switch list below is read from
> `params::defaults` itself). A claim here is a claim: re-open the symbol before relying on it (`MISTAKES.md`).

## Orientation

- **What it is.** A Rust engine (the Cargo workspace in `cartalith-native/crates/`) inside a Godot 4.8 shell
  (`cartalith-native/godot-project/`), ported from the legacy HTML app (`reference/`) and since improved past it under
  `DECISIONS.md` §7p. It runs on Windows (installer, Ruling HH) and on Android phones and tablets (APK).
- **Phases** (`ROADMAP.md`): 0 to 2, 4 and 5 are complete; phase 3 (rendering) has 2D done and 3D at 3D-5 of 3D-8 (its light, fog and picking; the Full-tier shadow is research only);
  phase 6's story and tracking features are described in the areas below (its held rows are in `OUTSTANDING_WORK.md`). Detail on zoom past the base grid waits on the world-scale
  terrain plan, which waits on the refactor (`OUTSTANDING_WORK.md`).
  **Measured 2026-12-27, kernels only, no tile exists** (`evidence/ws-tile-timing-6t-2026-12-27/`; harness
  `crates/cartalith-godot/examples/ws_tile_timing.rs`): one tile's base, refreshed solve, ice, breach, trace and carve on one
  thread took 3.2 to 5.1 s (512) and 12.4 to 19.5 s (1,024) on the 6T, 2.7 to 3.2 times the busy PC's, with identical stage
  digests on both; a pool of 8 ran a tile 2.4x (6T) and 3.1x (PC) faster.
- **Build.** The latest build is **v.26.12.24-002** (`cartalith-native/godot-project/version.txt`), built 2026-12-24 (09:00 to 09:29) with
  Godot 4.8 in the worktree `C:/cw/c6b` on branch `build-2026-12-24b`: `f3581494b` (the live tree at `merge13`: the tick boxes at Generate, the Religions layer,
  the province lines, the New world repairs and the palette-flip repairs; 7 919 passed by the coordinator's report; not re-run for the build) plus the version commit
  `e8786d338`. It replaces v.26.12.24-001 (`946bc0f02`). Both files are in the drop folder (`ANDROID_BUILD_SCOPE.md` section 3.15), md5-verified there.
  v.26.12.24-001 is kept beside them as `Cartalith Windows v.26.12.24-001\` and `Cartalith v.26.12.24-001.apk` (both copied and md5-compared before the overwrite);
  v.26.12.23-002 and the older ones stay. The two faults that were known in v.26.12.24-001 (New world cut at a tablet's UI 150 %; stuck icon tones after a palette flip
  on tablet and phone) are mended in this tree by `cfe304f72` and `529164c02`; **not re-checked in the exported app**.
  **Windows** (`Cartalith Windows\`): release library built fresh (`cartalith_godot.dll` md5 `980e0f1d03938de12bdf5eeb4ef756a3`, equal to the one in the export),
  `Cartalith.exe` md5 `f6227c4e3e7fad8304545f656ff401a3` (the template; unchanged), `Cartalith.pck` md5 `e031e7c0225011739ccea21e26537243`. The pack's directory was read: 619
  files, none named `_*`, none under `tools/` or `addons/`, `version.txt` inside. `project.godot`, `.import` and `.uid` restored. Tried in the exported exe itself, windowed,
  scratch APPDATA, driven by a scratch `override.cfg` autoload beside a scratch copy of the three files: this time the worlds were made by the New world dialog's own Create
  (its request, then the auto-populate passes): an 800 km world (seed 4242, 512 x 328: 47 settlements, 456 landmarks) and a whole planet (seed 777, 1024 x 512: 43 settlements, 442
  landmarks) generated (2.7 s and 5.6 s) and saved; the app closed, started again twice, both opened with `open_project_busy`: picture md5 (`7dcebf10ec87d73a8bda7052b840bfad`,
  `73e7257528ffbbf800a4bf7a3b138bed`), settlements and landmarks equal before and after, in both runs. (The 244 and 255 places of the earlier builds' trial came from a bare
  `generate` call without the dialog's request keys, so their counts do not compare; the same bare call gave identical results on v.26.12.23-002 and v.26.12.24-001.)
  An old project (`project_384cap_512x328_2026-09-28.zip`, copied) opened: Ctrl+R showed the tick boxes (8, all ticked: borders, towns, roads, states, rivers, land, journeys,
  names), the button `Regenerate` with all ticked ran and finished (240 places before, 41 after, by today's rules). The Religions layer switched on showed its offer
  ("Run it (50 years)", state `no_layer`); pressing it ran, and the layer then held its key (state `ok`, 5 rows, 50 years). Help > About reads
  `Cartalith v.26.12.24-002 (build 14a2234626b0)`; the New world window in the light colours: Seed 12.6 : 1 and Width 8.7 : 1 read off the drawn picture; a real close message
  brings the exit question and `Discard and exit` ends the process with exit 0, both runs. **Android** (`Cartalith.apk`): Gradle route, template 4.8, Godot debug keystore,
  versionCode 261224002, 103 135 518 bytes, md5 `85bfd568a193a43133341534cae8bcbf`; the `.so` was built after every source file (`cargo ndk ... --release`), and the one inside the APK
  (sha256 `5e25050399a8179ebbc7187f5ed7207c94aba62b697eefe5cda5d69741a76bac`) equals the `llvm-strip --strip-unneeded` of the fresh build while v.26.12.24-001's differs;
  `apksigner verify` passes (v2, certificate SHA-256 `16a77ed2...639d`, CN=Godot, equal to the earlier builds'); package `org.cartalith.walkingskeleton`, permissions INTERNET, VIBRATE,
  BLUETOOTH_CONNECT, 737 entries (v.26.12.24-001's 735 plus `religion_wash.gd`'s two), manifest names equal; the only `ERROR` line is 4.8's harmless `shutdown_adb_on_exit`, and the
  export ended by itself. **Not done:** nothing installed or run on any device; no File > Save click in the exported app, no tablet or phone form of it, the Religions layer's
  picture not looked at; no installer (the v.26.12.09-001 installer is still the one in the folder). Builds are made only when the owner asks.
- **Tests.** Latest full run, on the joined tree `9cee3fd61` (T3-a and T2-c in it, 2026-12-29): 7,443 passed, 0 failed, 259 ignored in 64 programs, 1 doctest passed. That is T3-a's 7,439 and T2-c's four new tests. Older totals are in `cartalith-native/docs/evidence/`.
- **The reference.** The port follows the source's DCC line (Ruling AP). `reference/` holds v2.10, v2.11 and v2.71;
  `RC_ENGINE_CHANGES.md` is the porting spec for v2.11 to v2.71; v2.71's function index and drift file do not exist
  yet (held: no HTML work).
- **Two boundaries, one rule** (`DECISIONS.md` §7p). A deliberate change is a switch that is **on in `params::defaults`**
  (new worlds in the app), **off in `WorldParams::defaults`** (the golden baseline) and **off when absent from a save** (except the refactor's R1.5 fix switches, which are on when absent: `DECISIONS.md` §7p amendment of 2026-12-21, Ruling LC item 12).
  Since RR-4 the golden numbers are a record of our own results and move only in a step meant to move them (Ruling LE). Town-look and generation-rule switches are hidden (`params::NOT_OFFERED`).

## Switches on in the app

Read from `cartalith-native/crates/cartalith-engine/src/params.rs` `defaults()` on 2026-11-29. Every key below is **on in
the app and off in `WorldParams::defaults`** unless marked. This is the one list of them; an area block names a switch only where it explains a feature.

- **Terrain and geology:** `crater.physical_model`, `volc.exclude_transform`, `volc.edifice_model`, `peak_auto`,
  `peak_earth` (hidden), `hypsometry_earth` (hidden), `hypsometry_ii` (hidden), `hypsometry_il` (hidden), `hypsometry_ki` (hidden, Ruling KI), `hypsometry_kq` (hidden, Ruling KQ (d)), `ws_tect_editable`, `tect.narrow_plate_base_blur`,
  `tect.orogen_relief`, `tect.orogen_gully_irregular` (hidden, Ruling IQ), `tect.boundary_crossing_number` (hidden, multi-ridge belts MRB-1), `tect.planet_window` (hidden, mountain belts BR-1), `tect.high_ceiling`, `passes.glacial`, `passes.glacial_ela` (hidden, Ruling IQ), `geology_model`, `geology_karst` and `geology_carve` (hidden, Ruling IU item 1), `climate.rain_bspline`,
  `volc.fill_edifice_pits`, `volc.morphometry`, `volc.cinder_grid_law`, `volc.cinder_floor_cull` (hidden, Ruling IU item 4), `volc.dry_active_craters`, `volc.lava_bench`,
  `volc.kind_dome`, `volc.kind_caldera`, `volc.kind_maar`, `volc.kind_supervolcano`, `volc.kind_flood_basalt`,
  `volc.super_scalloped_rim` and `volc.maar_water_sites` (both hidden, the "Volcano leftovers" row, 2026-12-13).
  **Built but off in the app too:** `geology_processes`, `relief_model` (they fail B1′, the only bar since Ruling IY item 5, 2026-12-06; see
  Terrain, geology and volcanoes),
  `volc.gully_by_kind` (hidden, Ruling CO item 2, 2026-12-01; below).
  **On since CB-9 (2026-12-21), hidden:** `tect.belt_causal`, `tect.belt_sheets`, `tect.belt_rock`, written together
  (Ruling LA (ap); "Mountain belts: CB-9" below).
  **On since SW-1 (2026-12-23; the refactor branch only, not `main`), hidden:** `gen.causal_tail`, `crater.own_age`, `volc.age_weathering`,
  since SW-2 (the same day) `gen.seam_fit` and `gen.largest_sea_open`, and since SW-3 (the same day) `gen.geology_cover`, `gen.rebound_lifts_beds`, `gen.collapse_below_sea` and `civ.rock_column`, since 2026-12-26 `gen.relief_reads_rock` (C-4), since 2026-12-27 `volc.young_after_ice` (C-7) and, later that day, `volc.height_limit` (C-11), `gen.sea_floor_earth` (C-13), `volc.lava_course` and `civ.crater_keep_out` (C-12; these four on branch `r1.5-volcano-groups`).
  These fifteen are on after opening any project, whatever its save says (`params::R15_FIXES`), and act at the next regenerate ("Codebase refactor" below). **A project saved before the rock model has no `geology_model`, which loads off, and without it the first of SW-3's four, `gen.relief_reads_rock` and `volc.young_after_ice` have nothing to act on** (`OUTSTANDING_WORK.md`).
- **Water:** `integrate_drainage`, `rough_routing`, `basin_routing`, `lake_balance`, `lake_inflow_fill` (hidden, Ruling JN), `name_unnamed_kinds`.
- **Civilisation and routes:** `civ.merge_ways`, `civ.river_front`, `civ.loose_garrisons`, `civ.border_friction`
  (0.6 in the app, 0 in the baseline), `civ.city_states`, `civ.map_rivers`, `civ.harbour_box`, `civ.port_shore`,
  `civ.sea_lanes`, `civ.site_map_terms`, `civ.junction_settlements`, `civ.bank_sites`, `civ.map_crossings`,
  `civ.port_reach`, `civ.planner_dominant_biome`, `civ.founding_year`, `civ.jp_river_current_im`, `civ.jp_hull_table_io`, `civ.jp_hull_pax_io` and `civ.jp_river_reading_ki` (hidden; the journey planner's switches, Rulings IM and IP, the 2026-12-07 follow-up and Ruling KI), `civ.river_ports` (hidden, Ruling JZ, 2026-12-12).
- **Towns:** `urban_wall_hug`, `urban_river_kind_map`, `urban_riverbank`, `urban_street_village`, `urban_market_scale`,
  `urban_harbour_front`, `urban_market_road_bank`, `urban_growth_water_widen`, `urban_town_bridge_search`,
  `urban_coastal_setback`, `urban_floodplain_setback`, `urban_river_smooth`, `urban_river_stretch`,
  `urban_sheltered_surge`, `urban_coarse_terrace` and `urban_landing` (hidden, Ruling IX),
  `urban_coast_any_sea` (hidden, Ruling IY item 2), `urban_harbour_reach` (hidden, Ruling IZ item 2),
  `urban_water_cuts` (hidden, the town census reds of 2026-12-06), `urban_water_edges` (hidden, Ruling JB),
  `urban_sea_quay` and `urban_port_near_market` (hidden, Ruling JA), `urban_junction_nearest` (hidden, 2026-12-07),
  `urban_parallel_streets` (hidden, Ruling IB), `urban_snap_inputs` (hidden, TL-5), `improved_agrarian_levy` (hidden, Ruling IN item 3). **Off in the app:** `urban_burgage` (hidden; deep plots stay a
  prototype).
- **Map labels:** `labels_follow_lines` (hidden, Ruling IT item 2, 2026-12-05).
- **Landmarks:** `landmark_cultural_kinds` (hidden, Ruling IW, 2026-12-06); `landmark_pilgrim_belief` (hidden, Ruling IW Q7, 2026-12-07); `glacier_ela_draw` (hidden, Ruling JQ item 4, 2026-12-08: also the drawn glacier layer).
- **Also set there:** `streak` (the spike's parameters at their defaults, every variant off).

## What the app does, by area

Each block says what is built and reachable now, with symbols; the last line of each points to its history. Paths are
relative to `cartalith-native/` unless they start with a root document's name. Platform: **all** means desktop, tablet
and phone (the phone's MENU mirrors the desktop menus row for row, `phone_menu.gd`).

### Generation pipeline and parity

- **The pipeline.** `cartalith_engine::generate_terrain` runs the ten stages (tectonics, volcanism, craters, height,
  erosion, hydrology, climate, biomes, ecology, civilisation through `compute_civilisation()` in
  `crates/cartalith-godot/src/lib.rs`); WORLD ▸ Generate groups every parameter by stage (Planet, Geology, Hydrology,
  Climate, Ecology; `workspaces/world_workspace.gd` `STAGES`), with Edit ▸ Reset one stage. All forms.
- **Test records.** The CPU pipeline is held to our own records, at the app's settings too (RR-4, `PARITY_TESTING.md`);
  the golden numbers captured from the JS engine are part of them. GPU and optimised paths are held to principled equivalence, not byte parity (`DECISIONS.md` §7a, §7c);
  landmarks have no parity contract (§7q). V8 float semantics go through `cartalith-jsmath` (`js_hypot`, `js_exp`,
  `js_min`, `js_max`; `JS_SEMANTICS_AUDIT.md`).
- **New world** (File ▸ New world…, `new_world_dialog.gd`): seed, archetype (Earth-like, Supercontinent, Archipelago,
  Volcanic, Rift), size 200 km to 40 075 km (`SIZE_PRESETS`), aspect (`ASPECT_PRESETS`), resolution 512 to 8K
  (`RESOLUTION_PRESETS`), a crude land-and-sea preview with its disclaimer (Ruling CE), a base technology level, and
  auto-populate (`auto_populate.gd` `ORDER`, `DEFAULT_ON`; Settlements and Routes keep the civ layer Generate made rather than re-running it, `REUSE_GENERATED_CIV`, 2026-12-01). A New World is made by the current rules and resets numeric
  rules to the app defaults (Rulings EV, HY; `restore_new_world_rules`). An opened world regenerates with its own seed
  and size.
- **Same world on every form.** Same seed and settings give the same world on desktop, tablet and phone on the default
  CPU path (`tools/form_determinism.py`, drive `godot-project/tools/form_determinism_drive.gd`; see "Form determinism"
  below).
- **Also:** New world from selection (a region of the current world, fidelity A), heightmap import with inferred
  tectonics (`import_heightmap`), Centre the world (`CENTRE_TOOLTIP`), multithreaded stages (Rayon; the big.LITTLE
  thread rule at boot), optional GPU (off by default, Ruling HP).
- **Fill-to-flow precision guard and crate layering check** (2026-12-06, from `RUSTGIS_STUDY.md` §6/§8; tests only, no behaviour change). `crates/cartalith-hydrology/tests/hydrology_it/fill_precision_guard.rs`: RustGIS issue #237 (a filled flat flattened again by a lower-precision store) cannot occur as built, since `build_routing_surface_with` raises by `f32::next_up` and every consumer reads the same `f32` slice; the test fills a wide flat basin and checks every non-seed land cell keeps a strictly lower neighbour through every store, and its negative controls (a `u16` store, 1 mm rounding) go red. `crates/cartalith-rng/tests/rng_it/crate_layering.rs`: the inter-crate normal-dependency graph as an allow-list (`ALLOWED`); a new edge or crate fails with a message pointing at the list (mutant: `cartalith-hydrology` -> `cartalith-rng`).
- History: `archive/STATUS_2026-11-29.md` (Orientation; the "Phase 1" and "Phase 2" ledger groups).

### Terrain, geology and volcanoes

- **Tectonics.** Plates, collision and subduction belts, island arcs, rifts and transforms; plates, drift and volcano
  count stay editable under a World-Structure archetype (`ws_tect_editable`). Mountain belts carry ridged, dissected
  ranges (`tect.orogen_relief`; `cartalith_terrain::orogen::gully_noise`, `breach_belt_pits`; the gully lattice's first
  cell is at least 6 grid cells, `MIN_LATTICE_CELLS`). The world ceiling is higher (`tect.high_ceiling`). Under World
  Structure the plate margins are traced with source v2.35's crossing-number junction test, so each margin is one long
  typed chain (`cartalith_terrain::trace_boundaries`, `tect.boundary_crossing_number`; "Multi-ridge belts MRB-1" below);
  a World Structure region is a window onto a planet's plates, so an 800 km map holds one margin crossing it
  instead of a planet's network (`cartalith_terrain::planet_window`, `tect.planet_window`; "Mountain belts BR-1"
  below), with fractal coasts in Earth's measured range ("BR-1's coasts: detail restored" below); collision belts are the km-based zoned belt with folds (BR-2 and BR-3, on in the app where Ruling KF's gate opens;
  v2.10's single ridge with two satellites remains where it shuts; v2.36's four-sheet belt, MRB-2, was deleted by Ruling
  KC D3), and their causal rebuild is `MOUNTAIN_BELT_REALISM_STUDY.md` §11 (Rulings KK, KM). Classic worlds build no orogeny field.
- **Peak heights.** Peak altitude comes from the tectonics through a fitted law (`cartalith_engine::derived_peak_m`,
  `peak_auto`; Rulings GL F29, GQ, IC item 8), with Earth-summit peaks and volcanic and high-ceiling cones capped near
  1.3x the range peak (`peak_earth`, Ruling IE). Land heights follow Earth's hypsometric curve by a monotone remap that
  keeps coastlines, crests and height order and protects high plateaus in orogen belts (`hypsometry_earth`, Ruling IH,
  `HEIGHT_DISTRIBUTION_SCOPE.md`); plateaus get no special climate handling. Closed basins keep their depth under the
  remap and the belt's edge is softened (`hypsometry_ii`, Ruling II). The remap is gentler: each unprotected land cell
  keeps a quarter of its own height (`hypsometry_il`, Ruling IL), and the climate is the unchanged model at those heights;
  the height that quarter adds is bounded by a knee at 575 m, so foothills stay below the frost line (`hypsometry_ki`,
  Ruling KI; landing "Ruling KI: frozen land held near Ruling II's"). Where km belts protect so much land that no
  curve reaches Earth's median, the remap is fitted on the rest of the land, so those worlds keep their lakes
  (`hypsometry_kq`, Ruling KQ (d); landing "Ruling KQ (d): belt worlds keep their lakes");
  Ruling IJ's lowered sea-level base (`hypsometry_climate`) is off for new worlds and kept for saves made with it.
- **Geology.** A lithology model gives every cell a rock type (`geology_model`), viewable as a map layer. The rock-aware
  processes of `GEOLOGY_FIRST_SCOPE.md` (rock-aware stream power, threshold hillslope, karst, rock-dependent carving) are
  built; **karst and rock-dependent carving run in new worlds without the processes** (`geology_karst`,
  `geology_carve`, Ruling IU item 1, 2026-12-05; landing "GF-9: karst and carve on for new worlds"), the processes are
  **off in the app** (`geology_processes`, `relief_model`). **GF-9's
  re-measurement (Ruling EA item 5, 2026-11-30, on today's `params::defaults()` worlds with the orogen relief and the
  height remap, `GF0_TODAY=1`) switched none on:** the processes alone fail B1, B2 and B4 on 5 of 5 seeds at 800 km
  (B8, B10 and B9 pass); processes plus construction fail G1 on 0 of 5 and G2 on 2 of 5; karst (B5, B8) and carve
  (B8) pass their own bars; glacial rock B6 4 of 5; the coastal flip fails B7 and B8. **Since Ruling IR item 3
  (2026-12-01) karst and carve act on their own switch without the processes** (`RockContext::karst`,
  `RockContext::carve_widths`), and B1/B2 are restated as B1′/B2′ (adopted by Ruling IU item 2): on 2026-12-05 the
  processes fail B1′ on 5 of 5; **since Ruling IY item 5 (2026-12-06) B1′ is the only bar** and B2′ is printed as information (no weak rock off the edifices to read). GF-8's Rock drafts stay unsaved (tied to the switch-on, Ruling EA item 6). Numbers and frames:
  `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 re-measured on today's app worlds"; harness `gf0_geology_harness.rs`.
- **Volcanoes.** A per-volcano table (`WorldState::volcanoes`) with type, age and activity: stratocones, scoria cones
  sized for the grid, lava domes, calderas by age, maars, a possible supervolcano and drawn flood basalts
  (`volc.kind_*`); the supervolcano's caldera has a scalloped, rough rim (`volc.super_scalloped_rim`) and a maar is
  sited by groundwater near a river or the sea (`volc.maar_water_sites`), "Volcano leftovers" below; summit craters from real proportions (`volc.morphometry`), dry active craters, acid crater lakes in
  Satellite relief, terrain-following lava flows and benches at the sea (`volc.lava_bench`), flank pits filled
  (`volc.fill_edifice_pits`). Volcanoes are excluded from transform boundaries (`volc.exclude_transform`).
- **Craters** by an area-density law with a size-frequency law and degradation over geological time
  (`crater.physical_model`; `cartalith_terrain::crater_degradation_tau`; `DECISIONS.md` §7l).
  Under H2's soft top (`tect.orogen_relief`, on in the app) a crater clamps only the cells it changed, and only at
  the bottom, so it no longer flattens volcano ground above 1 to a rectangle (`stamp_one_crater`'s `soft_top`; entry
  "The grey bar on 4242's volcano").
- **Erosion.** Stream-power carving in every world; glacial carving on (`passes.glacial`); hillslope (with the
  extent correction, §7m), momentum, coastal, sediment-fill and tidal-flat passes off by default; droplet erosion and
  fjord carving on demand (`carve_fjords`). Rain is up-sampled with a C2 B-spline (`climate.rain_bspline`).
- History: `archive/STATUS_2026-11-29.md` (orogen, volcano appearance VA-0 to VA-6, geology GF-0 to GF-13, peak law
  entries).

### Rivers, water and lakes

- **Drainage.** Depression-filled routing to the sea (`integrate_drainage`; `cartalith_hydrology::build_routing_surface`;
  §7o); rivers wander on smooth slopes (`rough_routing`, Ruling ER); filled basins route floor-first (`basin_routing`,
  Ruling EV). Water bodies are classified by hydrological topology (Rulings Q, T; `build_water_bodies`).
- **Lakes.** A basin holds a lake only where inflow, including a runoff share of rain, beats evaporation; otherwise a
  dry playa (`lake_balance`, Ruling ET; `apply_lake_balance`). A pool that does not spill fills as far as its inflow
  pays, at the runoff share 0.45 (`lake_inflow_fill`, Ruling JN, 2026-12-07; "Ruling JN: a shallow pool fills as far as
  its inflow pays"). Older worlds keep the basin-area floor (Ruling CC).
- **Rivers on the map.** Rivers are painted into the map as water, not a line on top (Ruling BU, RIM-1 to RIM-7), ranked
  by discharge and drawn by zoom, about half the network at the opening view (Ruling EN, RZ-0 to RZ-7 except RZ-5);
  width from volume, subtle colour, falls from slope and rock (Ruling ES, RR-0 to RR-4, RR-6, RR-8; `channel_disc`);
  deltas readable at x16; short stubs hidden. River towns and the map share one smoothed river curve (RR-T1).
- **Named features.** Rivers and other unnamed features get names in the world's naming style (`name_unnamed_kinds`).
- **Rivers cannot be off** (Ruling KU, owner 2026-12-15: "Rivesr cant be off"). Rivers have drawn in every state since
  F23; the machinery that pretended otherwise is cut: `set_rivers_in_map` / `rivers_in_map` (`river_stroke.rs`,
  `engine_bridge.gd`), the `"rivers"` arms of `ViewportHost.set_layer_visible` / `layer_visible`, `river_geometry`'s
  `None` when off, the `rv{}` cache-key term (`lod_key_with`), and `river_geometry_any` (now `river_geometry`, the
  cached one). Probes: `_riverzoom`, `_riverstroke` and `_mouthstep` deleted (on/off was their subject);
  `_rivlake_probe` asks "is a river drawn across a lake?" by geometry (`get_rivers()` pieces against the traced run,
  `SHORE_SLACK` 1 against a measured 0, control 6 against `DEPTH_CONTROL` 2) plus two pixel checks, and goes red under
  both of its named mutants and under a product mutant (the lake cut bypassed in `stroke_pieces`); `_bankframes`,
  `_rivcolour`, `_rivstyle`, `_shorestep` take their "water off" frame with `river_opacity` 0; `_rv3shade` takes one
  frame per target. Frames at x1, x4 and x16 on seeds 483920 and 9137 (desktop form) are identical inside the map
  area before and after; the shell's bars differ only in timing text. Kept: saved worlds with an old rivers flag (nothing read it).
  The export dialog's Rivers checkbox and eight Rust `#[func]` diagnostics with no caller were left for the owner's
  answer and went with Ruling KW (2026-12-19), next entry.
- **Export always draws rivers; eight idle river diagnostics cut (Ruling KW (a) and (c), 2026-12-19).** The export
  dialog has no Rivers checkbox (`export_dialog.gd` `LAYERS`, `match_screen`) and so sends no `content.rivers`;
  `export_raster.rs` keeps that option, default true, for the engine's own tests and probes. A saved bag that still
  carries a `rivers` key loads (`represent_restore` skips keys with no box), rivers drawn. Cut in `river_stroke.rs`:
  `river_rank_cost`, `river_visibility_stats` (and `visibility_stats` with its test), `river_realism_stats`,
  `river_paint_stats`, `river_straightness`, `river_deltas`, `playa_stats`, `set_river_realism_marks`; and what only
  they used: `LAST_RANK_NS`, `river_rr_counts`, `river_field_build`, the paint cache's build-time term,
  `PaintSource::segment_count`, and the `river_marks_off` switch (never settable again; its `mk` and `rr` cache-key
  terms went too). Kept for test or probe readers, with an `allow(dead_code)` saying so: `RunRealism::counts`,
  `NetworkInputs::has_rock`, `RiverField::scale` and `segments`. One test removed (net 1: only
  `visibility_stats_counts_what_the_law_draws` was theirs). Checked: `_exportdialog_probe` desktop and phone, the 2048
  PNG it exports with default options is byte-identical before and after (md5 `65237ef42dccba89206542a42726e50d`), the
  dialog frames show no Rivers row (desktop 1600x1000 and phone 393x852), and its new check goes red when the row is
  put back; `_storymenus_probe`'s preset leg (the Player and DM presets' switches) passes without `rivers`.
- **Open:** basin capture and the confluence knots (`DELTA_GEOMETRY_RESEARCH.md` §14.8),
  RR milestones not built (`OUTSTANDING_WORK.md`). The shallow-pool cliff measured 2026-12-07 ("Lake balance
  re-measured") is fixed by Ruling JN.
- History: `archive/STATUS_2026-11-29.md` ("River combs resolved (Ruling EV)", "Lake water balance (Ruling ET)",
  "River realism (Ruling ES)", "Zoom-dependent river drawing (Ruling EN …)").
- **Two river probes red on main, read at their symbols (2026-12-19).** Both were the probes, not the app, and no Rust changed. `_shorestep_probe` leg I: the shader paints rivers only while the smoothing is on, so its off capture lost every river (29109 px, frames opened); leg I now holds the river painting out of all three captures and reads 0 off-band px moved at Default and Ink. `_rivstyle_probe`: RR-1's widest drawn river is 1.0 cell, so the 2.4-cell solid core it samples never existed; it now generates with `set_river_width_max_cells(8.0)` and takes up to 400 samples; sections A, B, C, E and S pass. M2 is fixed (next entry); M3 behind that gate is still red and stays in `OUTSTANDING_WORK.md`.
- **`_rivstyle_probe` M2 (the stroke reaches the shoreline pixel at every shore end): fixed, the probe was wrong, no app code changed (2026-12-19).** It judged all 306 traced shore ends, but the visibility rule hides 204 of them at the opening view (`river_visible_near`, the rule a click is refused by), and for the rest the straight-ray walk began on water at 92 of 93 drawn ends (an end is carried 1 to 2 cells into the water) and read land from the screen capture, where the river's own bank shader tints land beside a river (198 down to 105, never 0). M2 now judges only the ends the app's visibility rule says are drawn, walks in along the stroke's own polyline, reads land from the drawn-water mask through the map's fit (never a pixel within 0.15 px of a texel edge, 0.13 px measured), and looks for the stroke in the 3 x 3 around the shore pixel. Its bar is read off the app's drawn count, not a figure of this world: at least a third of the drawn ends must be judged (97 of 102 at 1600 x 1000, 72 of 103 tablet, 46 of 90 phone), so a walk that stops finding land fails it instead of passing at 0 of 0 (the old `>= 20` counted the 26 ends of 302 that happened to qualify). Result: 97 of 97 at desktop, 72 of 72 tablet, 46 of 46 phone, frames opened. The phone's opening view is camera zoom 3.38, past the deep-zoom switch, so `_mouth_fit` zooms out to 1.0 first. Mutant (scratch copy of the DLL): `for_each_span_core` drops the last 3 cells of arc length of every drawn span (a river stopped short of its mouth) turns M2 red, 93 of 97 at the desktop form (re-run 2026-12-20; "91" was a mis-read); dropping its last 2 render points does not (they are about 0.002 cells apart, the mutant survived and was replaced). **Left, found while running the three forms and not touched:** M3 (fixed next entry); on the tablet section C's Woodcut tile check fails (8.3 > 25, 43.3 < 30); on the phone section S fails its "below the deep-zoom switch" check. The probe takes `--vp WxH`, `--force-touch` and `--density D` now.
- **`_rivstyle_probe` M3 (no river pixel on open water at a z16 mouth): the probe, not the app; fixed in the probe, no app code changed (2026-12-20).** Read at the symbols first. Removing a river's water cannot move a lake pixel of the tile itself: `render_biome_tile_rgba_water` returns a lake pixel's colour at its water branch (`tile_water_class` `TILE_LAKE`; `is_lake_pixel` calls four lake corner cells water outright) before the river layer is read, and the river's alpha and post plane are written on land pixels only. So the question was where the flagged pixels sit. All 19 of them (desktop, 4 lake mouths, a scratch copy of the probe printing each) lie within 1 px (one at 2 px) of a pixel the probe's own cell rule calls shore, 0.07 to 0.13 cell inside the edge of the box of four water cell centres, changed by 1 to 37 levels (a mix with the river's ink at the worst, the off value there land-coloured); none further in. That is the one-pixel rim where the picture turns from water to shore, whose river is the land texels' (the tile's linear filter and its half-texel sample offset; which of the two was not separated). M3 now counts a changed pixel as on open water only when every pixel within `OPEN_WATER_MARGIN_PX` (2) of it is open water, and prints the rim pixels it did not count. Running the phone form (`--vp 1080x2340 --force-touch --density 2.8125`) found two harness faults that read as river on open water, both fixed in the probe and neither the app: a first-run coach toast ("Drag this handle..." in one frame, "Tap selects..." in the next) at Default's first visit (control 412, 2 753 pixels), and the status-bar clock's minute turning between the two captures (38 to 57 digit pixels, "00:14" then "00:15"); M3 now waits the coach marks out (`_view3d_probe_util.gd`'s `wait_no_coach`) and hides the clock (`DccShell._phone_clock_label`). Result with `--mouth-only`, frames opened: 0 failures at desktop (M2 97 of 97), tablet 1280 x 800 (M2 72 of 72) and phone (M2 46 of 46), 0 of 8 mouths on open water at both presets. Mutant (scratch copy of the DLL): `is_lake_pixel` returning false where all four corners are lake (the lake interior drawn as land, the carried stroke on it) turns M3 red at 5 of 8 mouths, 2 501 to 20 966 (4 004-20 966 at Default, 2 501-18 898 at Ink; corrected by the 2026-12-20 verifier) pixels each, with the margin in place. **Pitfall:** a 393 x 852 *pixel* window (with or without `--density`) is not a phone: M2 judges 5 of 90 ends there, and the sub-pixel fit leaves no shore pixel on 83 walks; the phone is 1080 x 2340 at density 2.8125. Re-run of commit `919c00b2` (M2 and the quadtree probe's leg F): M2 97 of 97 desktop, 72 of 72 tablet, 46 of 46 phone, as claimed; its mutant (`for_each_span_core` drops the last 3 cells) 93 of 97 red; leg F alone on the desktop 136.4 MB above 2D against a bar of 149.6 MB (136 MB is `3D_VIEWPORT_SCOPE.md` §3.12's budget for 256 layers, +10 %, not a figure read off this probe), and `LAYERS["standard_desktop"]` 256 to 1024 red at 549.1 MB.
- **`_rivstyle_probe` on the tablet and phone forms: both reds were the probe; fixed there, no app code changed (2026-12-20).** Read at the symbols first. **Tablet, section C (Woodcut z16 tile, 8.3 > 25 and 43.3 < 30):** the sample's tile centre was right (the same seed reads 34.0 and 5.0 on the desktop form); what sat on the 5 x 5 centre block in both the on and the off frame was a river name ("The Brenvikkelskalstrand", frame opened: pixel (103, 94, 77) at the centre against the stroke's 7, 3, 0), because the narrower map beside the dock (592 x 555) lays the names differently. `_no_labels` clears only the overlay's own `_labels`, not the river names (the overlay's line labels, `set_line_labels`); the first attempt with `_no_labels` alone read the same 8.3 and 43.3. C now also calls `set_line_labels(false, [])` after each settle (`_no_labels_at_zoom`) and reads 5.0 and 33.0 on the tablet. **Phone, section S ("below the deep-zoom switch"):** `reset_view` fits the phone's sheet-free window at camera zoom 3.38, past `LOD_AUTO_ZOOM` (2.2, `viewport_host.gd`), where the rivers are tiles; S now steps to camera zoom 1.0 first when `lod_active()` (what `_mouth_fit` already did), so its x1.0 and x1.4 are the overlay views they are named for. Full runs (not `--mouth-only`), `--vp` set (the probe's own `--vp` decides the window; `--resolution` is overridden, default 1600 x 1000): desktop 1600 x 1000, tablet `--vp 1280x800 --force-touch`, phone `--vp 1080x2340 --force-touch --density 2.8125`, each `=== 0 failures ===`, frames opened. Mutants (scratch copy of the probe, exact literal, restored in `finally`): C's `_no_labels_at_zoom` body replaced by `pass` turns the tablet red with the same two failures (8.3 > 25, 43.3 < 30); S's `if _vh.lod_active():` made `if false:` turns the phone red on the switch check and on "blue, not white" (b-r 3 and 5) at x1.0 and x1.4.
- **`vnoise` corner memo: the `live` guard is pinned (2026-12-20).** New `vnoise_memo_empty_slot_is_not_cell_zero_at_seed_zero` in `cartalith-noise`: on a thread it spawns itself it asks seed 0 inside cell (0, 0) first (`corner_slot(0, 0, 0)` is slot 0, where an empty slot's key `(0, 0, 0)` would match) and compares the bits with the unmemoised oracle, with a check that the oracle is not zero. Mutant, in isolation: `if e.live && e.key == (xi, yi, s) {` to `if e.key == (xi, yi, s) {` turns exactly this test red (`left == right` at (0.5, 0.5)) and leaves `vnoise_memo_returns_the_unmemoised_bits` green, which is the original gap; restored, `cargo test -p cartalith-noise` 0 failures.

### Climate and ecology

- Temperature with an absolute-metre lapse, rainfall, prevailing winds and ocean currents (`cartalith_climate`,
  `compute_ocean_current`), Köppen classes; animated wind and current views (`wind_fx_layer.gd`).
- 15 biome and 13 terrain classes, soil fertility, plant productivity, wildlife, wind-throw risk and resources (copper,
  tin, iron, gold, salt, timber). The biome colour table is user-editable (Ruling P).
- **Reading the world:** 38 data overlays in six groups (`cartalith-render/src/sample.rs` `LAYER_GROUPS`), the measure tools
  (`cartalith-spatial/src/measure.rs`, `global_tools.gd` `MEASURE_MODES`, `section_strip.gd`) and Records ▸ World data
  tables. All forms.

### Map looks, LOD, deep zoom and 3D

- **Looks.** Style presets with Dark, Light and Pastel variants (`workspaces/render_workspace.gd` `STYLES`,
  `STYLE_PRESETS`, `STYLE_VARIANTS`): Natural Vibrant, Antique, Ink, Watercolor, Print, Village, Atlas, Imhof relief,
  Blueprint, Ink wash, Woodcut, Vintage atlas, Nautical, Night (rivers dimmer, Ruling BL), Cel / Toon, Tanaka relief and
  Satellite relief (Rulings BI, CI, CU; `render.rs::satellite_relief`); forest canopy below stand scale in Natural
  Vibrant and Antique Parchment (`render.rs::canopy_relief`); hand-drawn effects; relief and multi-sun light.
  On the refactor branch Natural Vibrant and the styles built on it have the look of Ruling LC items 46 to 48 ("Codebase refactor" below).
- **Colour.** Editable elevation ramp (`ramp_strength` ships at 0.3, Ruling IC item 6) and biome colours; per-layer
  adjustment stacks (levels, curves, hue/saturation/lightness; `adjust.rs`, `adjust_panel.gd`) with one shared look
  undo history (`look_history.gd`); HDR/wide-gamut finishing in one pass; Display P3 output.
- **Coast and borders.** The coast has its own line, and every border and coast line reads its preset ink (Ruling HV;
  `cartalith_civ::border_terrain::coast_polylines`); the raster province line leaves the coast to the Coastline stroke.
- **Deep zoom.** A tiled LOD pyramid with the ported per-tile renderer (`render::render_biome_tile_rgba`,
  `lod_bridge.rs::lod_synthesize_tile`), EF-9 importance-driven refinement on every tier but Performance (Ruling CL;
  `lod_worker.rs::budget_for_tier`), terrain detail that follows the viewed scale rather than the map's grid (Ruling FG).
  The map does not read baked tiles, so the bake and its cache controls are hidden (Ruling LC item 42; `DccWidgets.bake_offered`). Zoom past the base grid gains no new landforms yet (ZR-0 was a no-go;
  world-scale terrain is parked).
- **3D view** (Window ▸ 3D view): the capability gate measures each device and sets Off, Basic, Standard or Full
  (`shell/view3d_gate.gd` `TIER_NAMES`); Basic draws the terrain with an orbit and top-down camera (3D-2,
  `view3d_camera.gd`, `view3d_terrain.gd`); Standard and Full draw a quadtree streamed from the LOD worker while 2D parks
  (3D-3, `view3d_quadtree.gd`; its CDLOD position morph was removed, Ruling IC item 4). True scale by default, with a
  3D height control (Ruling CT). The drape is lit (3D-4): a LIGHT azimuth relights it; see "3D-4: the lit drape". It is picked (3D-5): a click,
  tap or hold on the terrain finds the map cell, so Measure and the context card work in 3D; see "3D-5: picking and the
  read-only tools". Fog, the Painter rig in the relight, §2.5's detail, Basic picking, a hover read-out and Ctrl+K's
  3D locks are built (see "3D-4's remainder and 3D-5's leftovers"); so are the tiled 3D screenshot and Session mode's
  3D (see "3D-8: the 3D screenshot and Session mode"). The Full-tier shadow (research only), 3D-6, 3D-7 and the device
  legs are open.
- **Snow follows aspect has a control (2026-12-08, ALIGNMENT_AUDIT D29/H).** CARTO ▸ Relief & light ▸ Ice & snow ▸
  *Snow by slope facing*, 0-4 °C (`TerrainAppearance::TUNABLE` row `snow_aspect_c`, `render_workspace.gd`
  `APPEARANCE_GROUPS`); checked by `godot-project/tools/snow_aspect_drive.gd` (desktop, real clicks).
- **Snow follows aspect (Ruling AP's term, LOD-D4 bar 1b; 2026-11-30).** `TerrainAppearance::snow_aspect_c` (2.0 °C)
  shifts the snow temperature by the facing toward the equator times a slope strength whose knee is now a ground
  gradient (`render.rs::SNOW_ASPECT_KNEE_GRADIENT`, 0.1766, the old 0.04-per-cell knee at the 512-wide grid it was
  measured on; grid knee kept without a map scale). A deep-zoom tile takes facing and strength from its own drawn
  gradient (`render_biome_tile_rgba`'s `land_color` call), no longer from the grid's, which barely varies across a
  25 km view. **This reverses one clause of the Ruling CI follow-up (2026-10-18), which had put the snow facing among
  the material decisions read from the grid** (pinned by `canopy_and_mottle.rs`, now
  `km_tile_snow_facing_reads_the_tile_gradient`); the grid-facing variant was measured too and fails at 512 and on one
  seed at 2048 and 1024 (+0.186, +0.065). Kept by the owner (Ruling IR, 2026-12-01). Deep-zoom tile digests of the three shipped looks
  re-baselined in `cel_toon.rs` (old values disclosed there). Bar 1b is read by `tests/render_it/lod_d4_ice_and_snow.rs::measure_the_aletsch_sheet` as the drawn snow
  (`CryoSample::snow_drawn`, jitter included) against pole-facing shade (`CryoSample::facing`, hemisphere-aware), band
  chosen by input temperature, within 0.5 °C strata, off the glacier (bar 2's population); the old reading was biased
  (selected by the outcome, unflipped south of the equator, read the tile slope a km-law tile does not draw).
  Measured 2026-11-30, seeds 1337 / 987654 / 24601, 800 km wide: 2048 x 1311 r = +0.257 / +0.704 / +0.285; 1024 x 768
  +0.440 / +0.234 / +0.209; 512 x 384 +0.357 / +0.219 / +0.014 (seed 24601's band is 2 229 px off the glacier). Bar
  `r >= 0.2`: met at the shipped grid. **Not met at 40 075 km** (2048 x 1024 wrapping world, deepest view 156 km of
  19.6 km cells, ice preference off): -0.197 / +0.067 / +0.006, the term there being about 0.1-0.2 °C on gentle
  ground, so the reading is at the chance floor. Before the fix the same sheet read r <= 0 on all three seeds at 512.
  Tests `the_snow_aspect_knee_is_a_ground_gradient`, `a_km_law_tile_draws_snow_on_its_own_shaded_faces`; JS goldens
  unmoved (`js_reference()` has the term off). Frames: `docs/evidence/snow-aspect-2026-11-30/`.
- **Open:** snow aspect at planet width (the zoom frame-time bar is met since 2026-12-13, "Ruling JY item 1, step 2"), the deep-zoom
  diamond lattice re-check, the render target gap list.
- History: `archive/STATUS_2026-11-29.md` (Phase 3 and LOD ledger groups; "Terrain detail follows the viewed scale";
  3D-0 to 3D-3 entries).

### Civilisation: factions, borders, governments, economy, military, religion

- **Factions** (Records ▸ Factions…, `FactionRoster`): add, remove and rename; colour, currency, culture, government
  form and religion each; relations. **Every faction may be deleted** and a world may have none (Rulings GI, HK;
  `civ.factions` minimum 0).
- **Borders.** Claims spread with terrain friction, so borders follow ridges, canyons and rivers, with a drawn border
  line (`civ.border_friction`, Rulings GN, GO); provinces follow the same logic (Ruling HR; `border_terrain`). Territory
  paint and lasso (T, ⇧T; `civ_territory_paint_at`). Moving a place between factions previews the land that changes
  hands (`civ_polity_reassign`).
- **City-states.** A large settlement of no faction is a city-state with a sphere of influence (`civ.city_states`,
  Ruling GL F26; `city_state_bridge.rs`); a sphere can be promoted to a faction (`civ_promote_sphere`); CIVIL ▸ Factions
  has a city-states section (Ruling HX), and minor city-states no longer read "pop 0".
- **Governments.** Six core and two optional forms with authored manpower rows (G1, Ruling CZ;
  `civ_government_vocabulary`, `civ_default_government`).
- **Economy.** Faction economies with per-faction currencies, scarcity prices and tariffs (Rulings R, AB, AE), trade
  flows, caravans as aggregate shipments per way (Ruling AF), food sheds, salt and iron (`civ_faction_economy`,
  `civ_trade_flows`, `civ_food_shed`); industrial economies are less bound by their own land (Ruling FV).
- **Military.** Standing, field and emergency armies and war duration per faction (`manpower.rs::civ_military_manpower`,
  `civ_military_summary`): the ecological army term (Ruling DE), the industrial levy (Ruling DL), industrial standing
  armies (Ruling FU), garrisons; a settlement of no faction keeps its own garrison at the world's base tech
  (`civ.loose_garrisons`, `garrison::loose_garrison`, Ruling GK). Conflicts and campaigns are drawn with sides and
  manpower (Story ▸ Conflicts…, `conflict_add`, `conflict_campaigns`; Ruling AW).
- **Religion.** Custom religions with attributes, belief coexistence, a diffusion model (`civ_add_religion`,
  `civ_belief_run`; FH-R2 R2-0 to R2-4), and places of worship drawn in every town and following the ruling faction's
  rite (Ruling CY). On the refactor branch a map layer shows the spread ("Codebase refactor" below: the Religions layer).
- **Re-measured 2026-11-30 on Ruling IL's default world** (`ECOLOGICAL_ARMY_TERM_SCOPE.md` §10.15, `FH_R2_PLAN.md`
  §9): Ruling DL Q2 **passes** and is closed. The industrial sweep reads 290 of 290 ordered and 250 / 1 / 39 standing
  verdicts; the one above is the `Modern mechanized` band edge Ruling FU kept. The driver grid reads 0 unordered and
  0 above. FH-R2 M2's cost bar is **re-set** to 2x 0.75 ms per 100-year run on the 1 024-wide world (Ruling EA item 4).
- **DL Q8 built, 2026-11-30 (owner Ruling IN item 3, option D).** The `improvedAgrarian` (bracket 3) levy gains the
  derived `manpower::IMPROVED_AGRARIAN_LEVY_BONUS` (+0.3053, the khanate's rule: a median monarchy lands at its era
  band's centre) inside the 0.60 cap, behind the hidden `improved_agrarian_levy` (on in `params::defaults`, off in
  `WorldParams::defaults` and for a save without the key; read fresh by `MilWorld`/`KnowledgeWorld`, so CIVIL ▸ Military
  and the knowledge base agree; `civ_military_manpower_with`, `civ_military_manpower_world_with`). Measured: the 20-world
  sweep's `improvedAgrarian` levy reads 290 / 0 / 0 (was 43 / 0 / 247); the 284 240-reading grid's logistics-floor class
  is 0 (was 853) with levy verdicts 260 300 / 23 940 / 0; Kingdom B's field army 73 624 (48 538 off), levy 150 000,
  outside the stated 40 000-60 000 (owner-accepted; `kingdom_b_with_the_improved_agrarian_levy`, the switch-off pins stay
  in `worked_example_kingdom_b`). Standing armies, `G1_0` and `fh_r2` do not move (all generated factions are bracket 1);
  the one pin that moved is the `improvedAgrarian` hash in `ea0_`.
- **Open:** the two tests that pass only with `hypsometry_earth` forced off, the G1 draft's last check, context-card
  faction rows (`OUTSTANDING_WORK.md`).
- History: `archive/STATUS_2026-11-29.md` (Phase 2, economy, military and governments groups; "Ruling HR", "Ruling GI",
  "Zero factions, Ruling HK", "F26 under Ruling GL").

### Routes, sea lanes, the journey planner and travel

- **Ways and roads.** Generated road networks routed on a finer grid on large worlds (Ruling BT), pass-aware
  (`civ_pass_relief`, §7i), charging drawn river crossings (`civ.map_crossings`, `civ_river_crossing_cost`); routes that
  come close merge into shared trunks (`civ.merge_ways`, Ruling EU); roads meet their towns at the drawn bank (see "Roads
  meet their towns"). Hand ways (W) and committed routes (⇧R), with way-drag editing and undoable deletion (Ruling BA);
  a hand route ends on its POIs (`WorldGen::snap_point` knows POIs).
- **Sea lanes and ports.** Lanes between coastal settlements keep their own open-sea course and end on their port's
  marker at every zoom (Rulings GR, GS, GU; `civ.sea_lanes`); port candidates move onto the shore (`civ.port_shore`) and
  a port is a town within about 4 km of the ocean (`civ.port_reach`, Ruling FK); a harbour needs sea in the town box
  (`civ.harbour_box`). A town on a navigable river (Strahler 3 or more) whose mouth lies within 110 km along it joins
  the lanes as a port at the mouth (`civ.river_ports`, Ruling JZ; `cartalith_civ::river_port`).
- **Journey planner** (Story ▸ Journey planner, its own window, `JOURNEY_PLANNER_SPEC.md`): traveller, season, carriage,
  route and stops; per-stage auto picks (§7j), river legs and stretches with a hull, vessels, foraging and suggested
  resupply (Ruling BS), Tobler slope asymmetry (Ruling CG), the departure date, per-leg override fingerprints, a V-shaped
  detour guard, journeys saved and a travel library (`TRAVEL_LIBRARY_SPEC.md`, TLS-1 to TLS-5). Measure to Journey says
  where its figures came from.
- **Open:** road crossings on low-flow cells (Ruling FF leftover). The guided way-drag commit cost is fixed: see
  "ET-D4 commit cost: one grid per commit, windowed legs".
- **Ruling IM** (river legs' current and drawn-line km): **built** for new journeys (hidden `civ.jp_river_current_im`,
  copied into each journey as `river_current_im`); see "Ruling IM: river current as a speed, legs on the drawn river".
  Ruling IO (same switch): the current capped at 4 m/s, and River Transport routing, stages, offers and legs all on the
  map's river network; see "Ruling IO: current capped, one river network, hull table scoped". Ruling IP (hidden
  `civ.jp_hull_table_io`, per journey): the rebalanced river hulls, drafts and a depth gate, the Flatboat, Dugout and
  Raft; see "Ruling IP: the river hull table rebalanced". Its follow-up (hidden `civ.jp_hull_pax_io`, per journey): the
  passengers weigh on a hull's hold, and the vessel reference table has a draft column; see "Ruling IP follow-up".
  Ruling JY item 5 (same switch): the Longship is offered only to a party of 6 to 40 (owner, 2026-12-13); see "Ruling JY item 5".
  Ruling KI (hidden `civ.jp_river_reading_ki`, per journey): a carve-levelled channel's slope is read on the valley
  beside it (`JpWorld::channel_slope`, `river_class::BANK_RING_KM`), so almost no navigable km reads the floor slope at
  2048; see "Ruling KI: the river current read round the carved beds".
- History: `archive/STATUS_2026-11-29.md` ("Shared road trunks (Ruling EU item 1)", "The planner joins ways …",
  Journey Planner and Travel Library groups).

### Towns, urban layout and the City Viewer

- **Siting.** Settlements are sited by suitability (water, terrain, crossings, junctions, harbours;
  `civ.site_map_terms`, `civ.junction_settlements`, `civ.map_rivers`, `civ.river_front`) and stand on the drawn river's
  bank, not in it (`civ.bank_sites`, Rulings HG, HM, HN, HQ, HU; `bank_site.rs`); each has a founding year
  (`civ.founding_year`, Ruling FO) and a junction hamlet appears only from its founding year.
- **Layouts.** Every settlement has a generated street plan (`cartalith-urban`, milestones UM-1 to UM-17) with houses,
  market, walls and bridges, seen in the City Viewer with marker cards and notes (`city_viewer_window.gd`). River towns
  use the drawn river's width and curve (`urban_river_smooth`, `urban_river_kind_map`), build to their bank and on both
  banks where the terrain allows (`urban_riverbank`, Ruling FB), stretch along the river (`urban_river_stretch`, Ruling
  FS), widen growth for water and seek other crossings (`urban_growth_water_widen`, `urban_town_bridge_search`, Ruling
  GB); ferries cross wide water. Harbour towns face their sea (`urban_harbour_front`, Ruling FK). Villages grow as
  street villages (`urban_street_village`), markets sit on their roads' bank and scale with the town
  (`urban_market_road_bank`, `urban_market_scale`), walls are taut and hug the built-up area (`urban_wall_hug`, Ruling
  FE), and a shore wall follows the drawn shore with no staircase, also behind a waterfront street (`wallhug::settle_on_shore`,
  `local_offset`; "Straight-shore wall" below). Coastal and floodplain towns keep a setback when the
  ground gives a reason (`urban_coastal_setback`, `urban_floodplain_setback`, Ruling HS, with HZ's crossing guard;
  Ruling IX's changes are under "Ruling IX" below).
  Towns of a grain lay out with parallel streets (`urban_parallel_streets`, hidden; Ruling IB, PS-1, PS-2, PS-7).
  Deep burgage plots stay a prototype (`urban_burgage`, off).
- **The town look.** Teardrop pins at every zoom (Ruling FF), shown inside a town only when the town itself can be seen
  (Ruling FC); while hidden, a town's landmark no longer shadows the generated POI icon at its cell, so that icon's
  glyph is the cell's mark (`map_overlay.gd::_drawn_ring_cells`, 2026-12-07; windowed probe `_fcicon_probe.gd`);
  overlapping pins tilt about their tips into a heart or fan, with rings past four (Ruling FA;
  `PinMarker.fan_layout`); the city map's second style, title and harbour, user-placed POIs (Ruling EW, CL-0 to CL-11).
- **Frozen towns.** A town's plan can be frozen into the save (from the City Viewer, or by placing a POI, label or
  measurement inside it) and is then kept, not regenerated, until re-laid (Rulings GZ, HA; `town_freeze`,
  `URBAN_RULES_VERSION` with a fixture-hash guard, now 20). Records ▸ Check frozen towns… names, for a changed town with
  no cheap reason, where its stored forms first differ (`town_freeze::diff::summary`). A town's world-derived inputs are
  snapped to the precision its `site_hash` stores before it is laid out (`urban_snap_inputs`, `town_freeze::snap_world_inputs`),
  so a frozen town re-lays the same on another machine whenever its digest agrees ("TL-5's arm64 town", below).
- **Also built, by name:** the fuller waterfront and the market square sized with the town; the both-banks town
  reworked after the City Viewer; the town leftovers' three passes (village markets at the landing, landing lanes,
  walls over the sea set on the shore); map pin declutter (CL-12) and declutter in exports and the Circles style; owner
  icon sets as teardrop options; the City Viewer's opening frame takes in the nearest water; a popped-out City Viewer
  opens its marker card inside the pop-out; the town layer's first-zoom smudge fixed.
- **Ruling GB leftovers re-measured 2026-11-30** (measure only; `docs/evidence/gb-remeasure-2026-11-30/`): on today's
  default worlds at 2 048 one app town of 38 houses under 70 % (483920 #0, 63 %), the census world none; wall/hull max
  1.33; the 1.6 widen cap binds on one town and raising it gains nothing; a walled town with an empty ring (912345 #2).
- **Open:** the markers' table versus the laid-out market, the bank-offset zoom cost, the Ruling GB, HU and HS leftovers,
  the TL-5 arm64 town's device re-check (`OUTSTANDING_WORK.md`).
- History: `archive/STATUS_2026-11-29.md` (Phase 5 group; "Towns sit on their river", "River towns build to their bank",
  parallel streets PS-0 to PS-7, "Town layouts in the save: TL-0 to TL-8").

### Landmarks

- Causally placed landmarks of over 40 buildable kinds (`cartalith-civ/src/landmark.rs` `kinds()`, `LandmarkFunnel`):
  peaks with a viewshed term, gorges, waterfalls, passes, fords, harbours, mines, forts, shrines, ruins and more, with a
  temporal state; per-kind glyphs inside class rings, inspectable (Ruling AL); a landmark filter with a zoom law
  (`landmark_filter_panel.gd`); Assets ▸ Landmark types is one window (Ruling EH). An unnamed landmark is linked by its
  type and nearest place; user-given names are saved (Rulings EI, EL). Generated landmarks and hand icons are one layer
  with two origins (ruling 14).
- **Saddle and River crossing are generated (M8, 2026-11-30).** `landmark.rs::pool_saddle`: a col, Peucker-Douglas's
  eight-neighbour pass cell confirmed at the 25 km reach (summits at least 100 m above both ways, valleys 100 m below
  both ways), minus every cell Mountain pass accepts; the corridor field's pinch points were measured first and are
  not cols (0 of 91 passed). `pool_river_crossing`: the lowest routed-way crossing of each navigable river system
  (order >= 3, one per drainage basin), ford or bridge by `FORD_MAX_FLOW_MULT`, declared before Ford and Bridge site so
  cross-type competition keeps them off its spot. On `real_world(256, 192, 24601)`: saddle 461 candidates, 1 placed;
  river crossing 2, 1 placed. Tests `landmark/m8_geo_tests.rs`; shell probe `_lmgeo_probe.gd`. Saved landmark
  settings keep their stored `armed` rows, so an existing world arms the two kinds only when its user does.
- **Cultural kinds (Ruling IW, `CULTURAL_LANDMARKS_DESIGN.md`):** CL-0 built 2026-12-06: the pass's new inputs
  (`landmark::CivSite` via `landmark_bridge::civ_site`, `FactionFaith::culture`/`axes`, `BattleMark::sides` and
  `held_by` via `BattleMark::with_holder`, `Landmark::label`/`figure` saved in `entities/landmarks.json`, `Pool::group`)
  and the hidden switch `landmark_cultural_kinds`; existing kinds' placements unchanged on the three M8 seeds
  (`raised_kinds_tests.rs`). CL-1 Temple built 2026-12-06 (`raised_kinds::pool_temple`): one extra-urban sanctuary per
  patron city (City and above) of a temple-raising faith, 5-30 km out, labelled Temple, Abbey or Monastery by siting mode
  (`TempleMode`, Q11; the first reader of a custom religion's `institution` axis; `revealed_law`/`flame_creed` excluded,
  Q6); 7-8 placed on each M8 seed. CL-2 Tomb built 2026-12-06 (`raised_kinds::pool_tomb`): one per Metropolis, Capital
  and City (Towns too under a faith holding its dead sacred, Q3), 2-8 km out beside a way; the founder's name is
  generated from the city's `tid` in its faction's culture (`founder_name`) and flagged as generated (Q2), named
  `Tomb of {founder}` (`NameSource::Commemorated`) and from the new `Tombs` name-style section (Q8); 7-8 placed on each
  M8 seed. CL-3 Monument built 2026-12-06 (`raised_kinds::pool_monument`): on the cell of a drawn battle that ended
  before the present year, raised by the side that held the field in the territory recorded at its end
  (`BattleMark::held_by`, Q4, Q5); the chain says *held the field*, never *won*; `Conflict::outcome` is never read; named
  `{battle} Monument`. CL-4 Pilgrimage site built 2026-12-06 (`raised_kinds::pool_pilgrimage`): of the sacred landmarks
  already placed (Shrine, Sacred mountain, Sacred grove, Ceremonial site, Temple; `detect` is handed the placements, and
  the row now sits after Ceremonial site), each faith promotes one, as an overlay on its cell, when 3 of its towns lie
  within 250 km (one beyond 25 km) and a way within 5 km, ranked by pilgrim gravity (Q7: faith by territory now); 1-2
  placed on each M8 seed. CL-5 2026-12-06: every `not_built` reason of the four removed (all 49 kinds generated; a world
  saved without the switch lists them unbuilt with `raised_kinds::RAISED_KINDS_OFF_REASON`), Temple and Tomb read the
  viewshed, edge worlds place none and say `no_terrain` (`the_raised_kinds_place_nothing_on_edge_worlds_and_say_why`),
  the landmark card shows the placement's own label; a Precinct needs ground above
  its surroundings (an app world put one 239 m below). Shell drive
  `tools/raised_landmarks_drive.gd`; evidence `cartalith-native/docs/evidence/raised-landmarks-2026-12-06/`. Pilgrimage-site pin icon (Q9): the owner picked option A (a path to a hill shrine), installed
  2026-12-06 as `icons/pins/{glyph,painted}/pilgrimage_site.png` (options, sheets and generator in
  `cartalith-native/docs/evidence/pilgrim-icon-options-2026-12-06/`); the kind is in `poi::KIND_NAMES` (63 names, test
  `kind_names_match_the_icon_folders`) and `PinPalette`'s Sacred & historic row, so a user can drop one; the Icons and
  Painted styles draw it (`raised_landmarks_drive.gd` R7, frames in `cartalith-native/docs/evidence/pilgrim-icon-installed-2026-12-06/`), Pins keeps the spire pictogram.
  **Q7, adherent towns by belief, built 2026-12-07** (`raised_kinds::adheres`, `CivSite::belief_faith` from
  `landmark_bridge::civ_site` over `CivData::belief_current`, hidden switch `landmark_pilgrim_belief`): with a current
  belief layer a town counts for the faith most of its people hold (its plurality key; a town whose faction holds the
  same base key keeps its faction's custom label), with none it counts by faction as CL-4 built. The belief layer is
  saved with the world since 2026-12-07 (Ruling EA item 1, "Saves, files and export" below), so a landmark run on a
  reopened world reads it too; a fresh world places the same pilgrimage sites. Measured on the three M8 seeds (`q7_measure_pilgrimage_sites_moved_by_belief`, 256 x 192, 15
  settlements, belief seeded from faction faiths and run 100 and 1 000 years): 4 to 8 of 15 settlements' plurality left
  their faction's faith, and 0 of 2 pilgrimage sites moved (none appeared or vanished; the third seed places none).
  Tests `belief_moves_a_converted_town_between_faiths`, `belief_without_a_layer_changes_nothing_and_none_counts_for_no_faith`,
  `belief_keeps_custom_variants_of_one_base_apart`; four literal mutants of `adheres` each turn one red. Pins sharing a cell, the
  phone's causal chain and the card's landmark header: landing "Landmark pins on one cell, the phone's chain, the card's name". M9 is built in the form the 2026-11-12 design chose (verified 2026-11-29 at the symbols: `temporal_kinds::landmark_phase`, `LandmarkPhase` and `era_alias_key`, `temporal_kinds::pool_ruin` and `pool_historic_crossing`, `cultural_kinds::pool_interpreted` behind `sacred_mountain`, `sacred_grove`, `shrine` and `ceremonial_site`, `pool_battlefield_historic`; the shell's Phase row in `right_dock.gd` over `EngineBridge.landmark_phase` over `WorldGen.landmark_phase`; user-given names in `entities/landmarks.json`, `LandmarksDoc::user_names`; tests in `landmark/m9_tests.rs`). Research section 25's Discovered, Named and Rediscovered stay un-derived by design, since naming is authored (Ruling EL).
- History: `archive/STATUS_2026-11-29.md` ("Landmarks: the 12 remaining M8 kinds …").

### Timeline and story

- **Timeline.** Record years, a collapse-and-recovery simulation, and stepping the map through time
  (`civ_run_collapse_simulation`); the timeline stores mutations, not snapshots (ruling 27); Go to year makes a recorded
  snapshot the paint base (Ruling AT); the world's timeline range follows the vault (Ruling HF).
- **The year strip and chronos.** One read model (`chronos_items.gd`, `TimelineItem`) feeds the year strip with item,
  kind and faction filters; the ladder has four levels from a minimal bar to a filterable table and a consolidated
  timeline document (Rulings GD, GE, GT; judged against `design/timeline-designs-2026-11-22/`); dated events in vault
  notes appear on it; vault timelines are offered for linking or import from a passive badge (`chronos_prompt.gd`), and
  the prompt says "N duplicates".
- **A vault timeline as the world's own** (2026-12-06, owner report from Android). The prompt's Link and Import list
  "the world (its own timeline)" first (`ChronosPrompt._fill_entities`; the preselected row is unchanged). Import onto
  the world stores `Imported` rows with `entity_kind` `world` and no `entity_id` (`timelines::WORLD_KIND`,
  `ImportedEvent::entity_id: Option`), deduplicated by kind, normalised name, start and end, never against an item's
  rows; Link to the world is a decision with no knowledge link, read live by `timelines::world_linked_events` in
  `ChronosBridge::ct_items`. Both rows carry no entity on the strip (a selected place hides them); one Undo takes back
  decision and rows; re-sync and duplicates accept `world`; the scan reports a decision's target (`decided_kind`), so
  a reopened card names the world. The prompt is now freed when it closes (it was hidden and piled up, the next one
  named `ChronosPrompt2`). Saves: `history/events.json` and `vault.json` `timelines[]` round-trip
  (`SAVEFILE_COMPAT.md` 10.3, 13.3). Checked by `godot-project/tools/world_timeline_drive.gd` through the real shell
  (desktop 1600x900 38 checks, tablet 1280x800 38, phone 393x852 40, phone 1080x2340 at 2.8125 38, 0 failed; the pre-change prompt reproduced the report on the phone: 221 rows, no world; frames and mutants in `cartalith-native/docs/evidence/world-timeline-2026-12-06/`); Rust tests `a_world_import_has_no_entity_dedups_and_round_trips`,
  `an_old_item_row_still_loads_with_its_id`, `a_world_link_shows_live_and_only_as_the_worlds`,
  `world_imports_are_entityless_imported_rows`; mutants listed in the commit.
- **Chronos scan and import over the owner's own vault, PC and 6T (checked 2026-12-20, nothing changed;
  `cartalith-native/docs/evidence/chronos-vault-check-2026-12-20/README.md`).** The bound vault folder holds **one**
  chronos block in one note (`1. World Manifest/Timeline/Timeline Summary.md`: 21 item lines, 16 `-`, 4 `@`, 0 `*`, 1 `=`),
  not several (counted independently in Python; the Obsidian vault above it has the same one). The scan (190 of 190 notes)
  and an Import onto the world matched that count on the desktop, tablet and phone forms of the real shell
  (`tools/chronos_vault_check_drive.gd`, 20 checks each, 0 failed: 21 rows, 4 bands, 17 events, track 3000..4769) and on the
  6T after a relaunch (21 events, 3000 to 4769, "added 21"). **Not working on the 6T: a vault connected in the running
  session raises no badge** (twice; open line in `OUTSTANDING_WORK.md`). Parser edges that miss (`~~~chronos`, an info
  string, a callout, an unclosed block, a BOM) were listed there as misses; none occurs in this vault.
- **Chronos fences, one reader (2026-12-20, `cartalith-vault`).** `chronos::Fence` is the only fence reader of the Chronos path (`chronos::parse`, `chronos::append_line`, `timelines::detect_forms`, `detect_html`), so the strip, the import and the scan find the same blocks. Rules, from Obsidian's syntax page (three or more backticks or tildes, a longer outer fence holds an inner one, mixing allowed) and CommonMark: the closer is the opener's own character and at least as long; an **unclosed block runs to the end of the note** (of its quote, when it opened in one) in both readers; a leading BOM is ignored; the info string's first word decides (` ```chronos title=x ` is a block); a block in a `>` callout is read (the quote markers removed, so `> > ORDERBY` is a flag) and ends at the first line outside the quote; every other fence is tracked, so a ` ```chronos ` line inside a ` ````md ` example is not a block. `append_line` writes into backtick and tilde blocks and never into a quoted one (a plain block is appended after it). **Not read: `Chronos` capitalised** (the Chronos plugin registers its processor for `chronos` and does no fence parsing of its own; whether Obsidian matches the language case-insensitively could not be established from a source that could be read, and nothing was tested in Obsidian). The owner-shaped block (a synthetic note: 16 `-`, 4 `@`, 1 `=`, 2 flags) still reads 21 through both readers. Tests `chronos::tests::a_*`, `the_owner_shaped_block_still_reads_21`, `timelines::tests::the_scan_*`; 12 named mutants killed in isolation (list in the commit). The editor's own fence rule, once listed here as open, is closed (next entry).
- **Preview draws fences by the crate's one rule (2026-12-20; `cartalith-vault` `chronos::fences`, `vault_note_fences`, `markdown_editor.gd` `_fence_spans`).** `_to_bbcode` no longer toggles on any line starting three backticks and lowercases the language: it asks the crate for every fenced block (`chronos::fences`, the same `Fence` rule `chronos::parse` reads with: `FenceSpan {open, close, closed, chronos, quoted, body}`, lines 0-based) through a bridge call (`WorldGen.vault_note_fences` -> `EngineBridge.vault_note_fences` -> the editor's `fence_source` hook, wired in the vault window's editor and in its browse preview) and draws each span whole. A bridge, not a GDScript port, because a second copy of the rule is exactly how the editor and the scan drifted; the Rust side is one loop over `Fence` pinned to `parse` by `chronos::tests::fence_spans_agree_with_parse_on_every_shape`. Effects, each proved in a window: `~~~chronos`, `` ```chronos title=x `` and a `` ```chronos `` in a `>` callout draw as a timeline; a four-backtick block holding a ``` line is one timeline with the ``` listed as unreadable; `Chronos` capitalised is code (as the scan skips it); a `` ```chronos `` inside a ````md example is the example's text; an unclosed block runs to the end of the note; a BOM before a first-line fence draws a timeline; tilde and longer fences of any language are code, indentation kept. The owner's plain lowercase block draws as before. A callout's timeline replaces the callout's `>` lines it covers and the callout's later `>` lines carry on as callout text. `_chronos_bbcode` re-fences the body for the crate with a fence longer than any backtick run in it. **Fallback kept:** a `to_bbcode` with no `fences` hook (no vault, the static probes) keeps the old plain rule; the app's Preview always has the hook. Proof: `_fence_probe.gd` (19 checks) on desktop (1600x1000) and the phone form (1080x2340, `--force-touch`, density 2.8125), frames opened; probe mutants `nohook`, `nochron` and four source mutants of `markdown_editor.gd` red; nine named mutants of `fences` killed in isolation (`cargo test -p cartalith-vault --lib fence_spans`); `python -I cartalith-native/tools/par_test.py` green. **Not done:** a callout's timeline is not coloured as part of the callout box. (The Write tab's own fence reader, listed here as open, is closed: next entry.)
- **Write colours fences by the crate's spans, and an indented inner fence no longer closes a Chronos block (2026-12-20; `markdown_highlighter.gd` `fence_source`, `line_kinds`, `body_start`, `invalidate`; `markdown_editor.gd` `_fences_for_highlight`, `_chronos_bbcode`).** Two things, both found by the verifier on `5603c363` and its builder. **F1:** `_chronos_bbcode` re-fences a block's body with a fence longer than any backtick run in it, but counted runs only on lines starting with a backtick at column 0, so an indented inner fence (`  ```` or a tab) in a ````chronos block closed the re-fenced block and dropped the later events (the repro, ````chronos / `- [100] A` / `  ```` / `- [250] B` / ````: the crate read 2 events with 1 skipped, Preview drew "1 entry"); runs are now counted on the stripped line. **Write tab:** `line_kinds(lines, spans)` takes the crate's `vault_note_fences` spans (the editor's `fence_source`, forwarded by `_fences_for_highlight`; the spans are asked for over the lines from `body_start`, the front matter's end, as Preview reads a note): a span's opener and found closer are fence lines and the lines between (to the last content line of an unclosed block) are code, so a ````md example holding a ``` block, `~~~`, a block behind `>` and an info string colour as Preview draws them. With no hook, or a hook answering `null` (the editor gives `null`, never `[]`, for "no reader": `[]` is the crate saying the note holds no fence), the labelled plain rule stands (`line_kinds(lines)`). **Cost:** one crate call per text version, not per painted line (`_sync_kinds` was already keyed by `get_version()`; the call was 0.64 ms on a 2 979-line note per the builder's measurement, not re-measured here); assigning `fence_source` after the editor is built re-reads the colours (`invalidate`). **Proof:** `_fence_probe.gd`, 32 checks, desktop (1600x1000) and the phone form (1080x2340, `--force-touch`, density 2.8125), a window on a synthetic vault: the new `indent` and `indtab` notes draw ONE timeline of 2 entries; the Write line kinds of owner, tilde, four, indent, callout, unclosed and example are compared with strings written by hand, the example's no-hook reading is the old `NNFFNNFFNNN`, and a counted hook shows one call for three paints of every line and one more after an edit. Mutants, each red alone: the re-fence run counted on the raw line (3 checks, the F1 rule), the highlighter's hook removed (`--mutate hlhook`, 5 checks), the per-version cache removed (2 checks); the owner's plain block colours as before (`NNFCCFNNN`). `_ve7static_probe` (88 checks) and `_ve3_probe` (204 checks, the highlighter's own) green. No Rust changed.
- **Write tab: one front-matter rule, the colour above an edit, and the phone leg of `_ve3_probe` (2026-12-20; `markdown_highlighter.gd` `body_start`, `refresh`, `drop_drawn_colours`; `markdown_editor.gd` `strip_frontmatter`; `vault_window.gd` `_strip_frontmatter`; `_fence_probe.gd`, `_ve3_probe.gd`).** Follow-ups of the verifier of `0a25ca17`. **(1) Stale colour above an edit:** deleting a front matter's closing `---` left the `key: value` lines two or more above the edit in the front-matter colour. The `TextEdit` re-asks the highlighter only from the line before the edit down (measured on 4.8), and `clear_highlighting_cache()` does not reach it at all: it keeps its own copy of what it was served, so after that call and a `queue_redraw()` no line was asked for again and the old colour stayed on screen, which a first fix that read the highlighter's cache called green. `refresh` now notes when `body_start` moved and calls `drop_drawn_colours` (clear plus re-assigning the highlighter to the `TextEdit`, the one cheap thing measured to make it re-ask; also used by `invalidate`, `refresh_palette` and the editor's read-only switch, which had the same dead `clear_highlighting_cache()`); the comment above `_sync_kinds` that said no cache handling was needed is corrected. **(2) One rule:** Preview's `strip_frontmatter` (both sides trimmed, `---` only) and Write's `body_start` (trailing trim, `---` or `...`) disagreed, and `vault_window.gd` held a third copy for the excerpt. All three are now `Highlighter.body_start`: opener `---` on line 0, closer `---` or `...`, trailing whitespace and CR allowed, leading whitespace not. Source: the vault crate's own reader (`cartalith_vault::markdown::frontmatter_end`, `frontmatter.rs`), which every other consumer of a note already follows. Obsidian's Properties help page (read 2026-12-20) says only "Type `---` at the very beginning of a file" and shows a closing `---`; it is silent on `...` and on whitespace, so those two are the crate's, a labelled judgement and not an Obsidian citation. Visible change: a note closed by `...` now draws its block dim in Preview, and a leading-space `---` is no longer taken as a delimiter. **(3) Timing:** the `_sync_kinds` comment now quotes the verifier's median 0.70-1.28 ms (min 0.72-1.25, max 1.10-1.98) on a 3 022-line note under load, with the builder's 0.64 ms on 2 979 lines marked as a quiet-machine reading. **(4) `_ve3_probe` phone leg red, 1 of 78:** the probe's, not the app's. `_mouse` pushed the emulated mouse twin alone on the touch forms; on 4.8 a plain `Button` in a SubViewport with no app gets 0 `button_down` from the twin alone and 1 from twin plus touch, so "Open to edit" never fired and the leg returned at 78 of 145 checks. It now sends twin then touch, as the `MISTAKES.md` row says. **Proof** (Godot 4.8, synthetic vaults, scratch APPDATA, DLL built from this tree): `_fence_probe.gd` 53 checks green on desktop and the phone form (`--vp 1080x2340 --force-touch --density 2.8125`), including the new "fm rule" and "fm cache" checks, the latter reading the DRAWN pixel of line 1 against line 2 before the edit, after deleting the closer and after retyping it; on the parent's shell files it fails on the `...` closer, the leading-space cases, the excerpt reader, Preview and "fm cache" (stale line 1); named literal mutants each red alone (the drop removed, the drop reduced to a clear, `...` not a closer, both-sides trim in `body_start`, Preview's own strip, the excerpt's own copy); `_ve3_probe.gd` 204 checks desktop and 145 phone, green; `_ve7static_probe.gd` and `_mdedit_probe.gd` green.
- **The front-matter delimiter trims exactly as the crate does (2026-12-20; `markdown_highlighter.gd` `trim_end_rust`, `body_start`, `line_roles`; `markdown_editor.gd` `set_read_only`; `_fence_probe.gd` "fm rule").** `body_start` and `line_roles` trimmed a delimiter line with Godot's `strip_edges(false, true)`, which keeps U+00A0, U+0085, U+3000 and U+2003 and strips U+0001, while the crate's `frontmatter_end` uses Rust `str::trim_end` (Unicode White_Space); so `---` plus one of those was front matter to one reader and prose to the other. The helper `trim_end_rust` trims exactly Rust's set. `_fence_probe.gd` checks U+00A0, U+0085, U+3000, U+2003 (front matter) and U+0001, U+200B (not) as opener and as closer, each against a hand-written literal and LIVE against the crate through the editor's `word_counter` (`vault_word_count`, front matter excluded; a vacuity check asserts it is wired). Named literal mutant, `trim_end_rust` returning `strip_edges(false, true)`: 20 checks red (every one of the twelve cases, both halves, except U+200B whose old and new reading agree). `set_read_only`'s `drop_drawn_colours()` was redundant and is removed: measured on 4.8 with a counting highlighter, a font override re-asks every line of the `TextEdit` at its next draw even for the font it already had. `_fence_probe.gd` 78 checks desktop and phone, `_mdedit_probe.gd` and `_ve3_probe.gd` green.
- **Story menu.** Journeys, conflicts, political and faction history, notes for the selection, the assistant, session
  mode (Story menus SM-1 to SM-7, Ruling CK). Name styles from CSV (Records ▸ Name styles…, Ruling FZ).
- **The timeline strip is one slim row above the ladder** (2026-12-12, Ruling KA). The older rows fold into the row and a
  `More` popup, nothing removed; the read-only document hides its formatting chips. Landing "Ruling KA: the timeline strip
  folded into one slim row".
- **The timeline's remaining mockup findings R2 to R11 and the Pad's two timeline findings** (2026-12-13). L2 draws the
  lanes' marks, L3 reads in plain monospace, the prompt fits its list and says its count once, the filter bar opens under
  its button, L0 ticks imported events, a reopened line lights its choice. Landing "Timeline findings R2 to R11".
- **The timeline against its mockup, on all three forms** (2026-12-12). Side-by-side sheets, a findings table and
  eight small layout fixes; one Undo defect found and fixed by a new import drive. Landing "The timeline against the
  owner's mockup; Undo after a duplicate import".
- **L2 and L3 by form:** on the desktop L2 is the Context panel's EVENTS tab beside the live map; the tablet and phone
  keep their sheets; L3 opens in Write, read-only, with Save shown disabled ("Timeline ladder L2 tab and read-only L3").
- History: `archive/STATUS_2026-11-29.md` (Timeline and Story planning groups; "Ruling GD / GE"; "The timeline ladder
  against its mockup …").

### Vault and retrieval

- **Markdown vault** (Records ▸ Markdown vault…, `crates/cartalith-vault`, `vault_bridge.rs`, `vault_window.gd`): connect
  a folder of notes (on Android through the system folder picker, `vault_saf_android.gd`); one vault window with a real
  Markdown editor following Obsidian's conventions (Rulings BE, BF): Write and Preview, `[[` suggestions over notes,
  headings and map items (`vault_suggest`), peek, backlinks and mentions, rename with link rewriting (`vault_rename`),
  folder rename and move, templates, tags and properties, task lists, embedded images, autosave with a conflict banner
  and Compare (`vault_compare.gd`), a folder chooser on Create.
- **Notes tied to the map.** A note for a place, faction, landmark, label, icon or POI, from the context card (one note
  entry, Ruling FJ); private notes (one shared rule, Ruling DP; `vault_privacy.gd`) are never sent to the assistant.
- **Android vault connect.** Fixed off-device: a refused connect shows its reason in the vault window, the SAF write is
  atomic through a hidden sibling and refuses a read-only grant, the vault notices an outside change on focus, and the
  folder is named by its leaf (see "Connecting a vault on Android" and "Vault rows"). The device checks are owed.
  A vault action on a large Android vault no longer lists the vault per note: see "The large-vault freeze on Android".
- **Retrieval.** BM25 over the vault and the world's own data with contextual headers, link and relation expansion,
  source-labelled citations (`knowledge_bridge.rs`; RK-0 to RK-7 built, RK-8 to RK-11's harnesses built, live runs
  owed).
- **Also built, by name:** VE-0 and VE-1 links that follow, return and peek; VE-2 `[[` suggestions with headings,
  aliases and places; VE-3 Write colouring, Split, smart keys, find and replace, word count; VE-4 autosave, the conflict
  banner, session undo and Revert to opened; VE-5 the side panel (backlinks, mentions, outline, properties, tags); VE-6
  rename with link rewriting and create-from-link; VE-7 tables, pictures, embeds, task ticking, chronos rendering and
  callouts in Preview; VE-8 the phone's editing form and keyboard row; VE-9 landmark links, the notes scope in Find and
  the private badge; the 2 000-note caps routed to `LIST_CAP`; quitting flushes a pending note.
- **Open:** VE-0, VE-4, VE-7, VE-8 device passes (`VAULT_EDITOR_PROPOSAL.md`).
- History: `archive/STATUS_2026-11-29.md` (Markdown Vault and Retrieval groups; VE-0 to VE-9 entries).

### The assistant

- **Off by default; nothing is sent while it is off** (`crates/cartalith-llm/src/settings.rs`, `enabled: false`). Local
  or cloud presets (Ollama, LM Studio, llama.cpp, vLLM, OpenRouter, OpenAI, Anthropic, Gemini; `presets.rs`) over a Rust
  protocol crate and Godot transport (Rulings DC, DD; `llm_stream.rs`), with a consent screen (`llm_consent.gd`), keys in
  the system's secure store (`llm_keystore.rs`, `llm_keystore_android.rs`), Local / External profiles per device (Ruling
  DQ; `llm_profiles.gd`), and a GPU warning when a local model shares the machine (Ruling DF).
- **Three permissions**, each turned on separately: answer, run commands, make edits. Parameter proposals that Apply
  and regenerate (Ruling DS), with an Undo-and-regenerate offer; region edits inside a painted area, including the five
  sculpt stamps and colour paint (Rulings DR, FW; LLM-7); an action catalogue with progressive disclosure
  (`list_actions`, `search_actions`, `describe_action`; Ruling DW, AC-0 to AC-5); grounded place prose
  (`place_facts.rs`); the context budget trimmed and the local window raised (Ruling FX); Ask about the selection.
- **Also built, by name:** AC-4's `actions_pre` on and AC-7's action cards worded per kind; the consent card on Refresh
  and Send; live runs against LM Studio through the real panel (2026-11-17).
- **Open:** live runs on tablet and phone, the hosted wire, AC-6, the request builder's own private-note check
  (`OUTSTANDING_WORK.md`, `LLM_ASSISTANT_SCOPE.md`). The small Cartalith model waits until the rest is done (Ruling ID).
- **Live checks expect `qwen3.8-27b`** (owner, 2026-11-29: `qwen3-14b` was removed from LM Studio; local models are now `qwen3.8-27b` with its vision `mmproj` and `qwen3.5-0.8b`). Moved: `tests/params_it/ac2_live.rs` (default `AC2_LIVE_MODEL`, the `#[ignore]` reason, the `lms load` line), the `_popout_windows` probe's `_lms_up` check, and the defaults or usage lines of `_pc6ask`, `_llmedit_live`, `_asstfix`, `_llmprofiles_live`, `_llmplace_live`, `_llmknow_cli`, `_llmknow_eval_cli` and `tools/rk8_live.sh`. Left as recorded: the `models_lmstudio_*_live_2026-10-26.json` wire fixtures and `models_wires.rs`, dated-run comments, Ollama `qwen3:14b` usage lines, mock-only model-name strings in `_llmprofiles`, `_llmmodels`, `_pc6ask` (non-live part) and `ac2_actions.rs`.
- History: `archive/STATUS_2026-11-29.md` (LLM-0 to LLM-11 entries; "Live assistant runs …").

### Editing tools, colour paint, labels, icons and pins

- **Sculpt** (WORLD ▸ Sculpt): raise, lower, smooth, and stamp mountains, hills, ridges, plateaus, cliffs, canyons,
  valleys, rivers, lakes, basins, coastlines and volcanoes, with mirror and radial symmetry and live preview
  (`cartalith-terrain/src/sculpt.rs` `Feature`, `sculpt_bridge.rs`); drainage and climate update after each edit; labels
  do not regenerate after a sculpt (Ruling BB). **Biome & Terrain Paint** (B) with falloff (§7k) and the original raster
  under a painted layer on an opacity slider (Ruling BR). Tablet brush edge sliders (F5b).
- **Generate lock on a sculpted world** (Ruling JR, 2026-12-08; see "Ruling JR" below): once a world holds sculpt
  stamps (a draft, or one committed this session) every regenerate route refuses until the user ticks "I understand
  generating discards my sculpting" under WORLD ▸ Generate world; the next stamp locks it again. The lock and the box
  are session state (`EngineBridge.generate_locked`); since Ruling JT item 2 the save records a committed sculpt
  (`drafts/sculpt.json`'s `committed`), so a reopened sculpted world is locked too.
- **Brush engine and pens.** Pen pressure shapes the brush where a stylus is present (Ruling EE;
  `StylusInput`; the engine does not read tilt yet), with pressure per tool for colour paint (Ruling EQ); a read-only Stylo 2 Bluetooth link with its tester
  (Ruling EK; `android/pen-plugin`). Device passes are owed.
- **Colour paint** (CARTO ▸ Colours, `colour_paint_tool.gd`): non-destructive strokes and filled areas in map
  kilometres, Replace / Colour / Multiply before the light, land-only per mark, materials (lava, embers, ice glow, toxic
  glow), named layers, composited in screen, tiles and export (CP-1 to CP-7, Rulings CN, CS).
- **Labels and icons.** Labels (L) and icons (I) by hand or generated with the world's names; generated labels, and the
  settlement names drawn by their pins, are selected, moved, renamed, resized, hidden and kept through the same label
  store on every form, and survive save, reopen and regeneration (Rulings IF; see "Ruling IF" below); live label
  collision culling at every zoom (see "Label collision culling, the live half"); labels and icons carry notes.
- **River names along their rivers, and landmark names beside their pins (Ruling IT item 2, 2026-12-05; switch
  `labels_follow_lines`, hidden, on for new worlds, off for a save without the key).** A major river's existing name
  (`name_unnamed_kinds`; major = its mouth ranks in the top half of the drawn network, `label_bridge/line.rs`
  `RIVER_LABEL_MAJOR_U` 0.5, Ruling IU item 9's threshold) is laid glyph by glyph along the straightest stretch of its
  run that the zoom shows (`cartalith_civ::labels::line_label_layout`: a smoothed course, 25 degree turn limit, 0.8
  spacing floor, upright; rules learned from RustGIS, `PROVENANCE.md` section 4), above the river, giving way to every
  other label (`map_overlay.gd` `_ensure_river_labels`, `_draw_river_labels`). A generated landmark name tries eight
  places around its point in QGIS's order before the map hides it, with pins and icons as obstacles
  (`_place_with_candidates`). Measured on seed 4242 at 1024 x 640, desktop (`docs/evidence/line-labels-it-2026-12-05/`):
  with the switch off 29 of 30 drawn landmark names at x1 (107 of 107 at x4 and x16) sat on a pin or icon; on, none
  does, 25 / 106 / 107 of them stand at a candidate place, and 9 of 34 are hidden at x1 against 4 off (a name that only
  fitted on top of a pin); 3 river names near the view at x16 (2 on the phone), none at x1, where no name fits a run the
  zoom shows. River names also give way to pins, icons and the pins' settlement names. The live label pass costs a
  median of 6.8 / 6.9 / 9.8 ms at x1 / x4 / x16 on the desktop with the switch on, against 0.9 / 1.7 / 1.7 ms off (five
  forced passes each, ranges in the evidence, other lanes running). With the switch off every label row's text, class,
  hidden flag and box digests equal to the tree before the change (`6c58e9ec`) on desktop and phone at x1, x4 and x16,
  and the map area of the frames is pixel-identical. Lakes' long-axis and ridges' crest labels were built after ("Lake names along their long axis" below). From x4 river names are laid in the view at the form's size (see "Ruling JW" below).
- **River names in their culture's style, and renamed or hidden with the Label tool (the rest of Ruling IT item 2 and
  Ruling IU item 9, 2026-12-06; same switch, `labels_follow_lines`).** With the switch on a river is named in the name
  style of the faction holding the most of its course, the lowest id on a tie, a river no faction holds keeping the
  world's style (`name_style_bridge.rs` `river_owner`, `river_style_names`; most of the course rather than the mouth
  because a run's last cell is the sea or its trunk's); the same name in Inspect, `get_rivers` and on the map. Measured
  on three New World worlds (2048 x 1311): 80 of 134, 88 of 123 and 108 of 139 named rivers change name with the switch.
  Every river name the line labels lay is a row the override store accepts (`LabelBridge::rivers`, keyed by
  `auto_key` at the mouth cell; `river_name_rows` re-read on every annotation refresh): a click on its glyphs selects it
  (`map_overlay.gd` `river_label_key_at`), the form renames it, resizes it and hides it, each one undo step, and it
  is saved with the labels and survives a reopen; it is not dragged (it is laid along its river: moving it along the
  river is not built). A name re-keyed by a culture change keeps its edit (re-filed by head and mouth). Real input on
  desktop and phone (`tools/river_names_drive.gd`, edit and reopen, 30 + 10 / 30 + 11 checks green); with the switch
  off the label digests equal `origin/main` (`60788c1d`) at x1, x4 and x16 on desktop and phone
  (`tools/line_labels_drive.gd`). Seven Rust and five shell mutants killed (`tools/river_names_mutants.py`). Evidence
  `docs/evidence/river-names-2026-12-06/`.
- **Selected labels glow (Ruling JK item 2, 2026-12-07).** Every label the Label tool selects glows on the map while it is
  selected, whatever its kind: a settlement name (drawn by its pin, `_draw_settlement_name`) and a town plan's title
  (`UrbanLayoutLook._draw_map_title`, `title_glow`), a generated region, continent, water or landmark name and a
  hand-placed label (`_draw_labels`), and a river, lake or ridge name laid along its line (`_draw_glyph_run`). One style
  for all, `DccTheme.draw_label_glow`: three stacked outline passes in the accent (lightened where the palette's accent is
  dark) at 0.4 alpha over a faint near-black rim (so it still separates on sand, the accent's own hue), drawn behind the name's own halo and reaching 0.9 em (at least 6 px) past it, sized from the glyph
  size on screen so it follows zoom, UI scale and text size. It replaces the line names' outline of `9cd6b791`. The
  selection is `MapOverlay._sel_label_keys` (a generated name's key, `"hand:<i>"` for a hand-placed label), set through
  `set_selected_labels` (the Label manager's Locate reaches it through `select_label_for_manager`); the
  workspace pushes it (`CartographyWorkspace._push_label_sel`, from `_auto_sel`'s setter, `_on_any_tool_armed`,
  `_update_label_handles_overlay` and a new `on_deselect` for Edit > Deselect), and only while the Label tool is armed.
  It is in the "top" and "settlements" layers' build keys only when non-empty, so with nothing selected every label
  digest is unchanged (`tools/line_labels_drive.gd`, seed 4242, desktop: its eight DIGEST lines equal origin/main
  `652360af`'s, and the map area of its ten frames is pixel-identical); the glow lands with the layer's next build (about a second at x16). Never saved; never
  exported (`prepare_export` clears it). Found on the way: an export copy with `labels_follow_lines` on raised a script
  error per lake or ridge name in every tile (`_lay_follow_line` called `has_method` on the `_river_source` that
  `prepare_export` drops); now guarded, and those names fall back to their points in an export as before. Real input on desktop 1600x900, tablet 1700x1000 and phone 393x852
  (`tools/label_glow_drive.gd`, which replaces `tools/line_select_drive.gd`); five shell mutants killed. Evidence
  `docs/evidence/label-glow-2026-12-07/`.
- **Label manager, LM-0 to LM-2 (Ruling JK, 2026-12-07).** Records ▸ Label manager… (also a button at the top of CARTO's
  Labels category, and the command index) opens one window listing every label on the map, `shell/label_manager_window.gd`
  against the mockup `design/label-manager-2026-12-07/label-manager.html` (desktop form; the style column is LM-3, the
  tablet and phone forms LM-4). **Read model (LM-1):** `WorldGen::label_manager_rows` (`label_bridge/manager.rs`,
  `LabelBridge::manager_rows`) gives columns `keys, kind, text, x, y, flags, faction`: eight categories (`LabelKind`:
  continent, region, settlement, lake, river, range, landmark, hand-placed), one row per settlement (pins and generated rows
  merged by `auto_key`), rivers from the line-label store, hand rows keyed `h:<index>`; the faction is a region's province
  owner, else the plurality of territory along a river's course or under the anchor (`row_faction`), Unclaimed never faction
  0. **Window (LM-2):** grouped by type or faction, search, type and faction chips with whole-world counts, Hidden / Edited /
  Hand-placed filters, click, Ctrl- and Shift-click and group select boxes, a virtualised list (one flat array, fixed 38 px
  rows, a pool of at most 60 nodes, a sticky group header), the verbs Locate / Edit / Hide-Show / Reset (generated) /
  Delete (hand-placed, with a confirm that names any generated rows a mixed selection leaves) and their bulk forms, each one
  undo step (`label_manager_hide` / `_reset` / `_delete` under `anno_scope`). Locate and Edit arm the Label tool, hand it
  the label (`CartographyWorkspace.select_label_for_manager`, which pushes the selection glow), centre the map on it and
  raise the zoom until it is drawn. **New saved field:** a hand label's `hidden` (`MapLabel::hidden`, written to
  `labels.json` only when true, so an old save re-saves unchanged); a hidden hand label leaves the render list, the pick and
  the reserved rectangles, and `labels_render_list` stamps each hand row's `index` (`hand_label_index_at` and the glow's
  `_resolve_selected_label_rows` read it). **Measured** (`tools/lm_drive.gd`, desktop 1600 x 900, real input; evidence
  `cartalith-native/docs/evidence/label-manager-lm0-lm2-2026-12-07/`): 5 000 rows open in 31.06 ms (30.72..31.66), a scroll
  step re-binds in 1.47 ms (1.25..1.57), pool 21 nodes; Delete then one Undo restores the label; Hide and Reset keep
  the generated row; a 200-row bulk Hide is one undo step; Locate leaves the label in view, selected and glowing; every chip
  count equals the read model's; scroll and click select at the 1000 x 460 floor, 1180 x 760 and 1500 x 860; a hidden hand label leaves the map at once (each verb re-pulls the map's labels). LM-0's counts and timings
  are in `LABEL_MANAGER_SCOPE.md` §6.1 (default world 693 rows, 244 settlements; the columnar read at 5 000 rows 2.03 ms).
  Eleven Rust mutants and five probe mutants (bulk as one call per row, no centring, a 760 px floor, the glow counting by rank, no map re-pull) turned red; the line-label digests (desktop and phone, x1/x4/x16) are equal
  before and after. Left: LM-3 to LM-6, and two LM-2 leftovers in `OUTSTANDING_WORK.md`.
  **Independent verification (Ruling JM, 2026-12-07, at `3991c651`): LM-2 is not yet green.** Two High defects: Locate on
  a generated settlement row zooms the full 12 steps (x1.21 to x44) and the name is never drawn (`undrawn_label_keys`
  always holds generated settlement keys), and later Locates inherit that zoom; river Locate centres on the whole river's
  bounding box and never raises the zoom, so the name is not in view. So the claim above that Locate "raises the zoom
  until it is drawn" holds for continent, region, lake, range, landmark and hand rows only. Medium: the window covers the
  Locate target; Edit from the WORLD domain leaves the form off screen; text size 150 % clips each row's second line;
  the Delete confirm's text is clipped at 380 px. Low-Medium: Hide then Show leaves an override that marks the label
  edited. Seven Low, among them no context-card entry (Q1) and no sort choice (Q12). Tablet and phone forms are LM-4, not
  built. Passed: the full workspace tests (10 353, 0 failed), seven adversarial Rust tests, the counts and faction rule,
  every verb's effect on the map, bulk Hide as one undo step, the old save re-saved byte-identical, export without glow or
  hidden labels, the 5 000-row timings, and the line-label and cull digests (equal before and after; the follow-labels
  census picks a random seed per run, so it compares nothing). Defects with frames and steps:
  `docs/evidence/label-manager-verify-2026-12-07/README.md`.
  **Fixes (Ruling JM, 2026-12-07): LM-2 is green on the desktop.** Locate now asks the map whether the name is drawn
  (`map_overlay.gd::label_draw_state`: the settlement pass's own answer for a settlement, the laid run for a river,
  lake or range) and, when it is not, goes to the nearest zoom that draws it: in first, or out first when the map says
  the view is too close, then the other way, to the end of the zoom range; a zoom that already draws the name is never
  changed (the reading taken of Q13). A river is centred on its name's laid run, not the river's bounding box. Measured
  on seed 490060 at 1600 x 900: a settlement hidden at the opening zoom, 4 steps in (x1.21 to x4.01); a continent after
  a deep zoom, 7 steps back out (x32.8 to x4.01); a crowded settlement, 6 steps out; the shortest named river, 14 steps
  (to x80.6). The window docks to the lower or upper half of the map, out of the name's way, and is shortened when the
  name sits under its edge; its own size is what the shell remembers (first open 1180 x 760, docked 1180 x 323). Edit
  switches to CARTO, so the label's form is on screen. The row pitch follows the text size (38 px at 100 %, 52 px at
  150 %). `DccWidgets.confirm` wraps its question (the mixed Delete: three lines in 380 px; a one-line question is
  laid out as before). Show on a label that was only hidden drops its override. Of the Low items: the context card on
  a hand-placed label offers "Label manager…", the footer Undo is disabled with nothing to undo, the type chips flow
  (8 on 5 lines at 100 %), ON A LINE is per label, the three constants name their sources, and the province lookup has
  a test. One cause found on the way: the settlement markers' river-bank offsets for a new zoom step are computed on a
  thread, so a same-frame answer could differ from the drawn frame; Locate now waits for them (`_bank_sync(true)`;
  `MISTAKES.md` entry 29). Checked windowed with real input at UI scale 1.0 (200 checks) and at UI scale 1.5 with text
  size 150 % (181 checks), frames opened; 16 mutants (15 in the shell, 1 in the dll) each turn their named check red,
  and 4 more turn the two new Rust tests red; the line-label (desktop, phone) and cull digests are identical before and
  after with nothing selected; the old save's `annotations/labels.json` re-saves byte-identical (288 bytes); workspace
  tests 10 358 passed, 0 failed. Leftovers are in `OUTSTANDING_WORK.md`. Evidence:
  `docs/evidence/label-manager-fix-2026-12-07/README.md`.
  **LM-3 to LM-6 (Rulings JK and JL, built 2026-12-08).** *Style (LM-3):* global and per-category font (Default, IBM Plex
  Mono, Fira Code, Fira Sans, Cinzel), size, colour, halo, case, spacing and italic in the window's Style column
  (`label_bridge/style.rs` `LabelStyleStore`, `label_bridge/style_api.rs` `label_style_set`/`label_style_reset`);
  precedence own edit, category, global, the range default, class slot; a class category's size, halo and spacing are the
  CARTO dock's typography slots (one source, Q4); a slider drag is one undo step; saved as the `style` member of
  `annotations/labels.json` only when something is set. Ruling JL: mountain ranges draw at 16 px in spaced capitals with
  a halo by default (`style::range_default`). *Forms (LM-4):* Labels and Style tabs on the tablet (not modal), the phone
  and a desktop narrower than the three-column window (UI scale 1.5); on the phone an action line under the list and a
  wrapping list head and bulk bar (a selected row had widened the window off the screen). *Placement (LM-5):* a 3 x 3
  grid plus Automatic for landmark and settlement names (the chosen place first, Automatic's order as the fallback) and
  Lock, which records where each name of the category is drawn and keeps it there. *Lines (LM-6):* an offset in em and
  "Try other places along the line" for river, lake and range names (`cartalith_civ::labels::line_label_layouts`). Also
  A-Z / Weight sorting and keyboard navigation in the list (LM-2's Q12/D9 and D10). **Phone follow-up (2026-12-08):** with one row selected the list had been one row tall on a 393 x 852 phone (the
  filters strip 220 dp, the wrapped bulk bar, the action line). The bulk bar now shows from two selected rows on (one
  row's verbs are the action line), and the phone's filters strip is 140 dp (`PHONE_FILTERS_H`): the list keeps 5 slots
  of 48 px at 100 % text and 4 at 150 % (`lm36_drive.gd` P5; 148 px and 2 slots, and 182 px and 3, with each change
  reverted). **A real bug found on the way:** on the tablet and the phone a tap on a row's select box selected the row
  alone and the box then toggled it off (0 selected), so a second row could not be added; `_on_slot_input` now ignores
  a press the box covers (`lm36_drive.gd` T8, every form; red without the guard). Checks now: desktop 39, UI scale 1.5
  with text 150 % 44, tablet 44, phone 393 x 852 51, all 0 failing; at text 150 % the phone fails F5 only (the window
  ends 3 px past the screen, 396 against 393, the same on origin/main; `OUTSTANDING_WORK.md`). Four mutants (the bulk
  bar back at one row, the strip back at 220, the bar never showing, the box press reaching the row) all turn P5 or T8
  red. Frames: `docs/evidence/card-fit-2026-12-08/` (`before_phone_actions.png`, `after_phone_actions.png`,
  `after_phone_two_selected.png`, `after_phone_t15_actions.png`). Checked windowed with real input by
  `tools/lm36_drive.gd`: desktop 37, UI scale 1.5 with text 150 % 41, tablet 41, phone 450 x 975 46, phone 393 x 852 46
  checks, 0 failing, frames opened; 12 Rust mutants and 37 of 39 shell mutants turn their check red. The two survivors:
  L4 (a regenerate of the same world leaves region names in place, so the shell's use of a lock is not proven; the lock
  records are, by a Rust test) and F3 (the phone verbs reach 44 dp from the theme alone). With no style the line-label and cull digests equal the base once JL's range
  default is off (with it on, only the range names change, as ruled); an old save's `labels.json` re-saves
  byte-identical (288 bytes); workspace tests 10 444 passed, 0 failed. Leftovers are in `OUTSTANDING_WORK.md`. Evidence:
  `docs/evidence/label-manager-lm3-lm6-2026-12-08/README.md`.
- **Lake names along their long axis, ridge names along their crest (the rest of Ruling IT item 2 and Ruling IU item 9,
  2026-12-06; same switch, `labels_follow_lines`).** A generated lake name is laid glyph by glyph along its lake's
  centre line: one-cell slices across the principal axis of the drawn lake's cells (the horizontal for a lake rounder
  than 3:2), each slice's mean averaged over five, kept over the longest run of slices at least half the widest whose
  centre is on the water (`cartalith_civ::labels::lake_axis_line`, `labels/follow.rs`), so a long curving lake's name
  bends with it. A generated ridge name is laid along its crest, walked both ways from its landmark's cell to the
  highest cell ahead, stopping at 60 % of its height above sea or 32 steps (`crest_line`). Both go through
  `line_label_layout` (25 degree turn limit, upright) in the live label pass (`map_overlay.gd` `_lay_follow_line`),
  only near the drawn region, giving way to kept labels, pins and icons (a ridge's own mark excepted); a lake name is
  set `fixed` like a river's and laid only where its em height fits the lake's width, so at the fit view lakes keep
  their point labels and a large lake takes its line at x4/x16. A name that cannot be laid is placed at its point as
  before. The row is the Label tool's: a click on its glyphs selects it, rename, resize, hide and undo act on it, a
  renamed or resized name that was not moved stays on its line, and the edit is saved and survives a reopen
  (`WorldGen::follow_label_lines`, `label_bridge/line.rs`). A ridge on a named major range gives its spine to the
  range's name (Ruling JI, next entry). Real input on desktop and
  phone, New World defaults (2048 x 1311; `tools/follow_labels_drive.gd`, edit and reopen, 49 + 9 / 49 + 10 checks
  green): 6-15 lake lines and 11-17 ridge lines per world; at the fit no lake name fits its lake, one large lake per
  world laid at x4 or x16, 1-4 ridge names laid at x4. With the switch off every label digest equals `69b112cc`'s at
  x1, x4 and x16 on desktop and phone (`tools/line_labels_drive.gd`); on, the live pass costs about 0.5 ms more at x1
  (desktop 3.8 -> 4.4 ms, phone 3.9 -> 4.2, medians of five on a loaded machine) and x4/x16 move within their noise.
  Ten Rust tests; seven Rust and five shell mutants killed (`tools/follow_labels_mutants.py`). Evidence
  `docs/evidence/follow-labels-2026-12-06/`.
- **Major mountain ranges have generated names, laid along their spine (Ruling JI, 2026-12-07; same switch,
  `labels_follow_lines`).** A range is an 8-connected component of land at least 1 500 m above sea, at least 150 km long
  along its principal axis (or 15 % of a narrower map's width) and at least 2:1 elongated
  (`cartalith_civ::labels::range_features`, `labels/range.rs`; from the height field the map draws, not the tectonic
  belts, which mark uplift before erosion and the hypsometry remap). Each is named from the `Mountains` section ("The
  {name} Range", "The {name} Mountains", "{name} Heights") in the culture of the faction holding most of its cells, else
  the world's style, from its own stream (world seed and its first and last cell), unique across ranges
  (`name_style_bridge::range_style_names`, `WorldGen::range_names`). Its row is a generated landmark-class label at the
  middle of its spine, kept past the engine's point-box cull (`LabelBridge::place`; the shell's live pass checks the laid
  glyphs instead), and `follow_label_lines` hands its spine to the shell as kind `range`: the lake slice-and-smooth line
  over the range's cells with each cell weighted by its height above the floor, so it keeps toward the crest
  (`follow::axis_line`). A Ridge landmark standing on a named range no longer offers its "Ridge" descriptor: one spine,
  one name (the ridge pin stays). Rename, resize, hide and undo act on it with the Label tool, saved and reopened, like a
  lake's. Real input, New World defaults (2048 x 1311, 800 km; `tools/range_names_drive.gd`): desktop 41 + 9 checks and
  phone 41 + 10 green; 1-3 ranges per world; at the fit a range name stays at its point (its line crosses the mountain
  pins), laid along its spine at x4 and x16 on desktop and at x16 on the phone. Switch off: every label digest equals
  `origin/main`'s at x1, x4 and x16 on desktop and phone on seed 819252 (`tools/range_off_drive.gd`, which re-runs the
  labelling pass per arm). Cost on that world: the engine's labelling pass 5 -> 19 ms (medians of five), the live pass
  about 0.7 ms more at x4/x16. Thirteen Rust mutants killed (`tools/range_names_mutants.py`). Range names use the
  Landmark class's small ink and read faintly on snow (frames); a range-name type spec is not built. Evidence
  `docs/evidence/range-names-ji-2026-12-07/`.
- **Name-style sections for the new generated names (owner, 2026-12-06).** `name_style::SECTIONS` gains `Temples`,
  `Abbeys`, `Monasteries`, `Pilgrimage sites` (Ruling IW Q11: each label its own kind) and `Memorials` (a battle monument,
  which shared `Monuments` with the rock formations; that key is kept, relabelled "Rock formations and standing
  stones"), each with built-in templates; `Tombs` and `Rivers` were there. With `landmark_cultural_kinds` on a landmark
  takes its section through `section_for_landmark` (an Abbey or a Monastery by its placement label); off, the sections
  it always had. No key renamed, so saved styles import as before; **Export template** lists the new sections
  (`_namestyles_probe.gd`; the exported CSV is in the evidence folder).
- **Pins.** A CARTO pin palette places any pin kind by hand (Ruling FD, PP-1 to PP-7), including custom pins from the
  asset library (Ruling FP); marker style pins, circles, icon pins or painted pins; landmark, POI, sample and icon pins
  size by the same law as settlement pins (see "Pin size law").
- **Also built, by name:** colour paint's per-point pen strength (Ruling EQ item 1); a per-tool choice of what pen
  pressure does (Ruling EM item 3); vault notes on labels and icons (Ruling EQ item 2); Change kind for generated
  landmarks and `PoiKind::Inn` (PP-7); the pin palette's tablet and phone forms (PP-6).
- **Open:** ET-C2/Curves drag cost, ET-D2/D3 pen press point, the icon's resize handle on touch, the IF leftovers
  (`OUTSTANDING_WORK.md`).
- History: `archive/STATUS_2026-11-29.md` (Tool system and Sculpt live groups; "Colour paint CP-4 to CP-7 …";
  "Standard stylus input built …"; "Stylo 2 Pen link built …"; pin palette entries).

### Assets

- The asset library (Assets menu, `asset_library_window.gd`): import packs (`.zip`, keeping their format, Ruling F) or
  folders of art, slice sprite sheets, compare packs, near-duplicate and seamless checks, refinement tools and line-art
  conversion (AP-1 to AP-10, Rulings CQ, CR; `cartalith-assets/src/`), icon families and texture sets, applied to the
  map. The whole library persists per device (Ruling FR), and a save carries the art its world uses (Ruling GW).
- History: `archive/STATUS_2026-11-29.md` (Phase 4 group; "The whole asset library persists per device").

### Saves, files and export

- **Project files** (`.zip`, `cartalith-io/src/project.rs`, `PROJECT_FORMAT_VERSION` 3, `SAVEFILE_COMPAT.md`): a tree
  (§7h) holding the world, civilisation, art, frozen towns, vault links and documents (`DOCUMENT_SLOTS`), rasters in
  Zstandard with a byte-plane shuffle, backwards compatible (Rulings AJ, GX); flat HTML-era saves open with their
  settlements, labels and icons (`legacy_import.rs`). Save, save as, revert, recent worlds, autosave and share; world
  cards with a red trash can and a confirmation.
- **Atomic saves and a refused generate (2026-12-20, the program outline's two findings).** Every Rust write that replaced a user's file in place now goes through `cartalith_io::write_atomic` (`atomic.rs`: sibling `<path>.tmp`, `sync_all`, `rename`, temporary removed on any failure): `project_save*` (`project_bridge.rs`), the flat `save_project` and the saved-look writer (`lib.rs`), the heightmap, image and print-sheet exports (`export_raster.rs`), and the asset library's store (it had the same helper first; `asset_store::write_atomic` is now a re-export). `FsVault::write` (`cartalith-vault/src/provider.rs`) already renamed a temporary; it now also flushes and removes the temporary when the write itself fails. In GDScript `DccSettings.write_text_atomic` carries the settings file (`_save`, `reset_to_defaults`) and the vault's three stores (`vault_store.gd`); on Windows Godot's `rename_absolute` removes the target before moving, so a crash in that instant leaves the complete `.tmp` (labelled limit). `project_save`'s doc said the existing file was untouched, which held only for failures before the write; it now holds. Android: the rename is within one directory on app storage, which is the same call. `generate`/`generate_sized` now answer `false` when the world is finalized (the shell can reach it: Generate and New World do not check `finalize_check` first), and `engine_bridge.gd`'s worker reports `generation_finished(false)` with the refusal as `last_summary`; before, it reported success with a summary naming the unmade seed. Tests: `cartalith-io` `atomic::tests` (a writer failing half way leaves the original byte-identical and no `.tmp`; mutant `File::create(path)` turns two red) and `godot-project/_atomicsave_probe.tscn` (real extension: round trip, the injected failure for `project_save` and `save_project`, the refused generate through the worker, the settings writer; mutants plain `std::fs::write` and an ignored return turn 3 and 2 checks red). Still not atomic: the streamed 16K/32K export writers and the shell's other small writes (`OUTSTANDING_WORK.md`, Discipline).
- **Atomic saves, round 2 (2026-12-20, the verifier of `4c5357cd`).** (1) `DccShell._tl_save_layers` and `_set_coach_mark_seen` (and their two readers) no longer keep a second `ConfigFile` on the settings path: they go through the new allow-listed `DccSettings.shell_flag` / `set_shell_flag` (sections `timeline`, `coach_marks`), the cached config and `write_text_atomic`, so they are atomic and cannot overwrite keys set since the file was read. (2) `DccSettings._ensure_loaded` falls back to a lone `<path>.tmp` (target missing, temporary parses: loaded and promoted), which closes Windows' delete-then-move gap; a failed move now keeps the temporary when the target is gone (`_drop_tmp_unless_sole_copy`). (3) `export_stream.rs` `export_banded` and `BandSink` stream into a temporary beside the image, `sync_all`, and rename at the end; a failure or abort removes only the temporary, so a finished export already at the path survives. (4) `cartalith_io::temp_sibling`: the Rust temporary is `<path>.<pid>.<n>.tmp` (unique across processes; GDScript's stays the fixed `<path>.tmp`, one writer, and the recovery looks for exactly that). (5) `llm_keystore_android.rs` writes the encrypted key through `write_atomic` (adds the missing `sync_all`; Android-only: not compiled here, `cargo check --target aarch64-linux-android` stops at `zstd-sys` without the NDK, so it is read-checked only and the next APK build is its compile; no mutant for it). Tests: `atomic::tests::temporaries_are_unique_per_write`, `export_session` `band_sink_failure_leaves_an_existing_file_and_no_temporary`, `render_it` `export_banded_failure_leaves_the_target_and_no_temporary`, and `_atomicsave_probe.tscn` section 5 (planted `settings.cfg.tmp`, both shell writers keeping other keys, the sole-copy rule); one mutant per fix, each red alone (recorded in the commit message).
- **Atomic saves, round 3 (2026-12-20, the verifier of `5068848d`'s four notes).** (a) `DccSettings._recover_tmp` parses a lone `settings.cfg.tmp` into a scratch `ConfigFile` and copies on success, so a truncated temporary no longer leaves its leading values in the live config for the next `_save` to persist. (b) `cartalith_io::sweep_stale_temporaries`, called first in `temp_sibling` (so every `write_atomic` caller and both streamed exports sweep), deletes regular files named exactly `<target>.<digits>.<digits>.tmp` older than `STALE_TEMPORARY_AGE` (one hour); a fresh one, another target's, the fixed `<path>.tmp`, a `.bak` and a directory stay. (c) `DccSettings.recover_json_tmp` (target missing, temporary valid JSON: promoted) runs at the top of `VaultStore.load_into`, `load_index_into` and `load_prefs_into`. (d) `_plateframe_probe` check 11 also measures `_icon_radius`, `_landmark_radius` and the new `MapOverlay._border_line_gain` (the one definition `_draw_border_lines` draws with) at 16K/32K against 8K (+-1 px), with a control that 8K is larger than 2048; sea lanes read `_way_scale`, already the check's way read. Tests: `atomic::tests::sweeps_only_old_temporaries_of_this_target`; `_atomicsave_probe.tscn` sections 6-8; `_vaultprefs_probe`; `_plateframe_probe` windowed desktop (63 checks pass). Mutants, each red alone: settings temporary loaded into the live config (section 6, 2 fails); each of the three vault recover calls removed (2 fails each); sweep call removed (Rust test red, and the probe's section 7 with a rebuilt DLL, 2 fails); pattern widened to any `*.tmp` and age check dropped (Rust test red); icon, landmark and border reader uncapped one at a time (2 fails each, only its own bar). Not done, still listed in `OUTSTANDING_WORK.md`: the other GDScript `FileAccess.WRITE` sites.
- **Export** (File ▸ Export): player and DM maps, a map image as PNG, BigTIFF or JPEG from 2 048 to 32 768 px
  (`export_options.rs` `FORMAT_NAMES`, `export_raster.rs` `BAKE_WIDTHS`; the 16K/32K banded path equals the monolithic
  one), tile sets (XYZ, TMS, WMTS) and GeoJSON; the export no longer stalls when the window is not presented; GeoJSON
  import creates an unknown faction (Ruling V); the Data manager is one window for import, export and validation
  (`data_manager_window.gd`).
- **Exports past 8K keep 8K's symbol size (Ruling LA (al), 2026-12-20).** `ExportOverlay.symbol_gain` stops at the gain an
  8 192 px export of the same grid gets (`SYMBOL_CAP_EXPORT_W`, `symbol_cap_w`), and `MapOverlay._sym_w` (set by
  `prepare_export`'s `sym_w_cap`) holds the rect width the tier pin size and the "zoom" labels read to the same 8K rect;
  so at 16K and 32K labels, pins, icons, marks and **every stroke** (roads and ways take the gain, `_way_scale`) draw at 8K's
  pixel size (strokes are capped with the rest: at 8K they are ~8x the screen width, so they stay several px wide and cannot
  vanish). Exports at or under 8K are bit-identical (`_plateframe_probe.gd` check 11: boxes and heads equal the uncapped copy's;
  16K/32K equal 8K's within 1 px; mutants `SYMBOL_CAP_EXPORT_W` raised and `_sym_w` uncapped each red). The print sheet keeps its
  own physical-size gain (`symbol_gain_override`, no cap). Real File > Export path, 3 200 km 4242 all layers: the capital pin
  ring is 270 px at 8K and 273 px at 32K, names and the province name the same size. The size estimate does not read the gain.
- **Print sheet (PDF), step one (Ruling JV, 2026-12-08):** `File ▸ Export ▸ Print sheet (PDF)…`, one page (A4, A3, A2,
  Letter) with the map, title, date, scale, scale bar and biome legend, on the `pdf-writer` crate (`print_sheet.rs`);
  "Ruling JV: the print sheet (PDF), step one" below. A vector sheet and SVG are open.
- **A region export carries the world's `params.json` (2026-12-08, ALIGNMENT_AUDIT D29/H).** Data manager ▸ grid +
  index.json (`WorldGen::region_export_tiles`) used to zip its tiles with no `params.json`; it now puts the save's own
  (`cartalith_io::params_json` over `WorldGen::save_params` and `params::save_state`, the builder `save_project` uses)
  first, as the reference's `refineBtn` does (`lib.rs::region_export_zip`, pinned by
  `region_export_params_tests`; mutant `None` turns it red).
- **Export follows its own Coastline flag (2026-11-29).** The province line an export draws is chosen by the export's
  `content.coast`, never by the live Coastline layer (`ExportOverlay.export_province_texture`): coast on, the raster line
  leaves the coast to the stroke as the map does with the layer on; coast off, the plain line. Before, the export copied
  the live `province_view` texture, so coast on with the layer off exported the plain line along every coast (and the
  reverse dropped it). Real shell, desktop, tablet and phone (`godot-project/tools/coast_export_raster_drive.gd`, seed
  483920, 512x328, `civ.border_friction` 0, 2 048 px exports): province-line pixels on coast cells 0 of about 76 200 with
  coast on and the layer off (before: 76 896 of 153 151), 77 116 with coast off (control) and with coast off while the layer
  is on (before: 0). Three literal mutants killed. Evidence `docs/evidence/coast-export-raster-2026-11-29/`.
- **The belief layer is saved with the world (Ruling EA item 1, built 2026-12-07).** `entities/belief.json`
  (`SAVEFILE_COMPAT.md` §9.11; `project_bridge.rs` `SLOT_BELIEF`, `belief_doc`, `belief_from_data`) holds each
  settlement's religion shares, keyed by religion key and settlement `tid`; it is written only when
  `CivData::belief_current` holds (a stale layer is not saved) and read back with its staleness key re-derived from the
  restored roster and settlements. Absent (every older save, every unsimulated world) is no layer, with no warning; a
  document for other settlements, an unknown religion key, a bad row or unparsable text restores no layer and warns
  once. No `format_version` change. Tests `a_belief_run_survives_a_real_archive_round_trip` (bit-for-bit, and the next
  run continues rather than re-seeding), `a_stale_or_mismatched_belief_layer_is_neither_written_nor_restored`,
  `a_project_saved_before_the_belief_slot_opens_with_no_layer_and_saves_one_after_a_run` (the two committed real
  pre-slot archives); mutants (drop the read, drop the re-derived key, write a stale layer) each turn a test red. Real
  shell, desktop 1600 x 900 (`godot-project/tools/belief_save_drive.gd`, seed 483920, 512 x 328, 242 settlements):
  200 years run, saved through `EngineBridge.save_project`, another world generated, reopened through
  `DccApp.open_project_busy`: all 242 settlements' religion and adherents equal, a zero-year run does not re-seed,
  CIVIL ▸ Religion counts faiths, and the re-run landmark pass places the same pilgrimage site (1, "the place 4 towns of
  Old Gods travel to"); the drop-the-read mutant dll turns three checks red (adherents, re-seed, the Religion count;
  the pilgrimage site is the same either way on this world, as Q7 measured, so that check is consistency only). The shell's three "not saved" sentences (Religion,
  the faction Faith tab, the right dock) now say a run is saved. `cargo test --workspace --no-fail-fast -j 4`: 303
  result lines, 10 349 passed, 0 failed, 219 ignored (on `3991c651`).
- **Two shell probes red on main, read at their symbols (2026-12-19): the probes were stale, the app was right, no app file changed.** `_exportdialog_probe` "settlements on at towns": a plainly opened export starts from what the screen shows (`export_dialog.gd::match_screen`, 2026-12-08, `EXPORT_SCOPE.md`), so a world with every settlement class shown reads tier "hamlet"; the check now says so and has a positive control (villages and hamlets hidden on the overlay give "town"). `_exportdialog_probe` "FORMAT": Ruling JV added the Print sheet (PDF) row, so the picker has three rows. `_storymenus_probe`: Records now ends its RECORDS band with Label manager… (Ruling JK) and File ▸ Export ▸ SHARE carries Print sheet (PDF)… (Ruling JV); the two literal row lists gained them. Green on desktop, tablet and phone (`--density 2.8125` for the storymenus phone run), frames opened; four literal mutants (tier ignores the screen, PDF row renamed, Label manager row renamed, Print sheet row renamed) each turn their check red.
- **Open:** Android tile measurement. (`EXPORT_URBAN_MIN_BOX_PX` is 32, Ruling IU item 6: "Ruling IU items 6 to 8" below.)
- History: `archive/STATUS_2026-11-29.md` (Save file and Export groups; "Ruling GX and Ruling GW").

### Desktop, tablet and phone shells

- **One app, three shells**, chosen from the window's size in dp and re-chosen live (`DccTheme.classify`; the 900 dp
  line and the screen deciding the class, Rulings EG, EM; MS-1, `MOBILE_SHELL_MS1_SPEC.md`); open windows are
  re-presented in place on a class change (`window_represent.gd`). Three domains (WORLD, CIVIL, CARTO) from the left
  rail on desktop and tablet and the domain tab on the phone; eight menus (File, Edit, Assets, Records, Story,
  Preferences, Window, Help; `menus.gd`), mirrored by the phone's MENU (`phone_menu.gd`).
- **Desktop** (PC-1 to PC-11, Ruling DY): one selection, one year and one note focus; the Context panel (Inspect, Note,
  Ask and arrangeable modules; `context_modules.gd`); non-blocking context windows; the planner in its own window;
  the tool-options bar holds tool settings only (Ruling DZ); command search with a `.` prefix (`command_index.gd`);
  rebindable shortcuts; the quick bar (Ruling DH, CQ-0 to CQ-8; `quick_bar`); the cartwheel tool ring (Ruling BC);
  pop-out windows for a second monitor (Ruling DK, PW-0 to PW-5; off by default); no map rotation (Ruling FT).
- **Tablet and phone** (`MOBILE_SHELL_PROPOSAL.md` MS-1 to MS-11): the phone's STORY and MENU tabs and domain tab
  (Rulings DT, DU, DX), the tool strip with per-tool option bars (Ruling EJ), the domain tool palette (Ruling FL), the
  context card as a sheet, touch panning and one-handed zoom (Rulings EB, EC), a tap that selects and shows action
  chips (Ruling EO), `-`/`+` slider steppers (Ruling IC item 5), coach tips that keep clear of working UI, the tablet
  landscape dock at 320 dp, the brush edge sliders; touch scrolling with a shared fling (`TouchScroll`), long-press to
  drag.
- **Phone scale bar** (owner, 2026-11-29, twice): one scrim pill at the top of the map band, a round distance (1, 2 or 5
  x 10^n of the displayed unit; Preferences > Units applies) over a four-segment bar of exactly that length, on the edge
  opposite the side drawer. **The bar runs vertically down the edge in portrait and horizontally in landscape** (the
  label is never rotated; the owner's note on the first, all-horizontal cut), and switches live with rotation. The edge
  comes from `DccSettings.drawer_side()`, the same call that places the drawer's grip, so it follows handedness and
  rotation. The km-per-cell figure shows only when the bar is not drawn (a short band or a portrait full-detent sheet: a
  label-only bottom corner). Desktop and tablet keep the canvas's fixed-width plain bar. Read at
  `ViewportHost._apply_safe_insets` (`_scale_vert`) / `_draw_scale_rule` / `_nice_length`; `_phonescale_probe.gd` checks
  orientation, side, label, length, painted segments, clearances, a real drawer open and a live rotation on phone (393 x
  852 and 1080 x 2340 portrait, landscape), plus tablet and desktop unchanged.
- **Every form:** theme, units, text size 90-150 %, UI scale 100-200 %, handedness, saved layouts, session mode, undo history with a memory
  budget, Find on map, a diagnostics overlay, a diagnostic trace (`cartalith-trace`, off by default) and a diagnostic
  report.
- **Also built, by name** (each a dated entry in the frozen copy): PC-1 one selection, PC-2 one year, PC-3 the strip at
  program scope, PC-4 the Context panel with its pin and Inspect, PC-5 the Note tab with one writer, PC-6 the assistant
  as the Ask tab, PC-7 non-blocking context windows that follow until pinned, PC-8 the planner window with Pop out,
  PC-9 the PC menus, keys, Escape and search, PC-10 the ten modules as tabs, PC-11 the tool-options bar; MS-5's control
  row and gestures, tool strip, lead verbs and arming to peek; MS-6 the STORY sheet as four segments; MS-8 New World
  auto-populate; MS-9 search runs every command; the central touch-scroll fix and the scroll fix for MENU, sheets and
  windows; edit any map element from its context, with undo of label, icon and name edits; world cards with a red trash
  can; first-run coach tips; the phone landscape grip, peek detent and docked sheet after rotation; the phone MAP
  sheet's 3D HEIGHT slider and chunk-grid switch; large switches inside phone windows; the top bar memory readout for
  the whole process; marker-card click-through; dialogs a pop-out spawns open on the asking window's monitor (Ruling EA
  item 11); PW-5 Android and tablet gating; CIVIL ▸ Open factions… opens on the current faction; cultures selectable
  and linkable.
- **Phone undo chip clear of the tool strip** (2026-11-29): the floating `↶` chip (`PhoneUndoChip`) and the armed-tool
  strip both sat at the bottom of `_phone_content_gap`, so the chip drew over the strip's leading pill (LABEL) and, with
  a Way draft, over Commit, and took their taps. `DccShell._place_phone_undo_chip` now lifts the chip and its history
  popover by `phone_tool_pill_reserve()` on every `phone_insets_changed`, the navpad's lift; the strip's `UndoChipGap`
  spacer went with it. Drive `godot-project/tools/undo_chip_commit_drive.gd` (phone: Way and Label pills clear, tap
  Commit after a fjord carve and it commits; desktop and tablet: their Commit still commits); mutant
  `tools/undo_chip_commit_mutant.py lift` turns the phone run red (8 checks). Not yet checked on a device.
- **Touch grab and gesture guards** (2026-11-29): on touch the Icon and Pins tools' one-finger drags no longer pan
  when they start on what the tool can drag. `ViewportHost.touch_grab_cb` routes by the armed tool
  (`CartographyWorkspace._touch_grab`): Label as before, Icon on the selected icon's box or handle (`_icon_touch_grab`;
  selected only, so a brushed stand still pans), Pins on any placed pin (`_poi_touch_grab`); a drag on bare map still
  pans. The Icon tool gained a move: a plain press on an icon selects it and a drag carries it through `icon_move`, one
  undo step (`IconDragMode.MOVE`); on touch the icon's box and its finger-sized handle circle split their overlap at the midline between the icon's
  centre and the handle point (2026-12-05; the box used to win outright, so a finger could resize only from the circle's
  rim), the mouse keeps the reference's handle-first order. A moved icon is re-selected so the Context panel does not call it deleted
  (`RightDock._live_icon` keys by position), and on the phone the right sheet the press opened is closed again. Godot
  4.7.2's double delivery of a `parse_input_event` gesture is now dropped for the map's pan gesture
  (`ViewportHost._last_pan_sig`) and the City Viewer's pinch (`CityViewerWindow._last_magnify_sig`), as the map's
  magnify already was. `DccApp._refresh_undo_ui` now refreshes the phone undo chip, so a planner stop press (which has no
  change signal) shows it. Drive `godot-project/tools/touch_grab_drive.gd` on phone (450 x 975 at 1.171875, the 384 x 832
  dp layout of 1080 x 2340 at 2.8125, whose window does not fit this screen), tablet and desktop; mutants
  `tools/touch_grab_mutants.py` (eight, each turns the phone run red on its own check). Not yet checked on a device.
- **GUI replacement stages 3, 5, 6, 7** (re-opened against the shell 2026-11-29; the stage numbers are `00-REPLACEMENT-PLAN.md` section 3's). Stage 3 (menus) is superseded by content: the bar is eight menus (`menus.gd` `add_menu`: File, Edit, Assets, Records, Story, Preferences, Window, Help; Ruling DY renamed World to Records, SM-1 added Story) and its grouping is Ruling IK's restructure (`OUTSTANDING_WORK.md` row 5a, IA-0 to IA-7); `--menuH` 36 is `DccTheme.H_MENU_BAR`. Stage 5 is built in every part but one, each part reshaped by a later ruling: the right dock is the Context panel (`right_dock.gd` `CTX_*`, `show_measure`, `show_region`, `show_stops`, `show_anno`, `show_territory`, `show_way`, `show_journey`; PC-4, PC-10, Ruling DY); the tool-options bar holds tool settings only (Ruling DZ; `tool_bar.gd` and the workspaces' `set_tool_options` rows); `statusMid` is `app.gd::_refresh_status_mid`; the timeline is `dcc_shell.gd::_build_timeline` (`TL_SPEEDS`); the viewport furniture is `viewport_host.gd` (`_layers_btn`, `_readout_label`, `_coords_label`, the scale bar) with `layers_popover.gd` (keys 1-8) and `section_strip.gd`; the tool palette is `global_tools.gd`. The one unbuilt part is the desktop toast stack (a row in `OUTSTANDING_WORK.md`). Stage 6 (phone) is superseded by Rulings DT, DU, DX, DY, EG and EH and MS-1 to MS-11 (`phone_menu.gd`, `phone_domain_fan.gd`; `spec/06-phone.md` stays verbatim, Ruling DT); what is left of it is MS-10's device pass and BUILD_ANSWERS section 4, each its own row. Stage 7 is closed: the plan says the prototypes do not specify the windows, so there is no spec to compare, and each of the eight surviving windows takes its colours from `DccTheme` and `DccWidgets` (the only hex literals are swatches in `asset_library_window.gd`). No pixel-level pass of the superseded `spec/03` and `spec/05` layouts was run, and none is wanted: the rulings above replaced them. Stage 5's desktop toast stack: owner, 2026-11-29, "No, status bar is fine" -- closed, the desktop keeps reporting in the status bar.
- **Open:** Ruling HO's tablet worlds grid, touch scroll in the windows the census cannot drive, GUI replacement
  stage 5's desktop toast, BUILD_ANSWERS §3/§4, `DCC_SHELL_SPEC.md` §11, F5 ring slots (`OUTSTANDING_WORK.md`).
- History: `archive/STATUS_2026-11-29.md` (DCC shell, GUI replacement and Map context groups; MS-1 to MS-11 and PC
  entries; shell batches A and B).
- **Touch scroll in windows** (2026-11-29, closes OUTSTANDING's "Touch scroll, still blocking after shell batch B"; extended 2026-12-01 to the planner, the Context and window tabs and four world-state windows, see "Queue 5a leftovers, touch census coverage and the landscape Stylus tester"): the
  census (`tools/shell_batch_b_census_drive.gd`, tablet 1700x1000 and phone 450x975, real touch drags) now brings each
  control into its scroller before measuring, measures only the Window that takes input (an open embedded dialog is
  modal, so every dock control measured behind it read "blocks" before), reports `ramp_bar.gd` as owning its drag on
  purpose, and drives 21 more windows (faction roster, world data, settlement types, generation info, shortcuts,
  assistant settings, quick bar, places without notes, name styles, saved journeys, conflicts list, export dialog,
  storage locations, undo history, credits, about, vault browse, place editor, city viewer, frozen towns report,
  heightmap import) and nine Data manager pages, plus two bed windows it builds (a plain `LineEdit`, `HSlider` and
  `SpinBox` in a tall scroller). Found and fixed on the tablet: a plain `LineEdit` in a window scrolled nothing and kept
  the focus the drag gave it (faction roster, assistant settings, place editor; 4 of 4 blocked) and an unscripted window
  `HSlider` took the drag as a value edit (bed: 2 edited); `DccShell._touch_scroll_arbitrate` now gives the window hook
  `touch_focus_field` for a `LineEdit` (tablet only: `PgField` parks `focus_mode`, which refused a programmatic
  `grab_focus` on the phone's vault editor) and `touch_slider` for an `HSlider`. The file browser's "New folder" row
  blocked on both touch forms and its file rows on the tablet (`browse_dialog.gd`: PASS, the row acts on the tap's
  release through `TAP_META` and `DccWidgets.is_tap`). Phone `SpinBox`es and sliders in real windows already passed
  (New World, assistant settings, place editor); measured, not changed. Result, both forms: 0 failures; a tap still
  focuses a field (8 of 8), no drag leaves one focused, `LineEdit`/`HSlider`/`SpinBox` measured in 5/3/5 windows.
  Mutants (tablet): LineEdit hook off 6 of 8 blocked, slider hook off 2 edited values, browse row STOP 1 blocked on
  tablet and phone, each red. Desktop control `tools/shell_touch_fields_desktop_drive.gd`: no script on the fields,
  a click focuses at once, a click sets the slider. `_ve5_probe` tablet 84 checks with 1 failure that fails identically
  on origin/main (a 1000-wide panel-placement check), phone 90 of 90.
- **`_ctxpicks` was green in the product, red in the probe** (2026-11-29, closes the row "Context card: faction rows
  only when the click hits no object"): the faction rows are offered on every claimed cell and the faction legs pass;
  the two failing checks were the RV pixel legs (trace ink 0 of 58, catchment 0 of 44). The RT leg's "Open in Journey
  Planner" opens the planner as its own desktop window (PC-8, `planner_in_window`), which stayed over the map for the
  rest of the run; the status bar and the overlay both held the trace. `_ctxpicks_probe.gd` closes the window after RT
  and asserts it opened and closed (145 of 145; without the close, 142 of 145 with those two RV checks red).

- **Two small shell defects closed** (2026-12-01, from the phone bake pass): after a failed bake the phone's Finalize pill
  keeps its upper-case caption (`world_workspace.gd::_on_bake_all` restores the caption it was drawn with, and writes the
  in-progress one through `_bake_caption`), and the vault window's `Map snapshot` group stays open across `_rebuild`
  (`vault_window.gd` `_snap_open`, as `_more_open`), so Regenerate local is on screen right after Generate local.
  `_shelldef_probe.gd`, real input, 26 of 26 on desktop 1600x900, tablet 1280x800, phone 393x852 and the 1080x2340 host;
  four literal mutants each red (caption literal on the phone only, group built closed on two forms, header press not
  recorded, in-progress caption not upper-cased).

- **Two more shell defects closed** (2026-12-05, the rows the phone bake pass left): after a failed bake the Finalize status
  line keeps `Bake failed: <reason>` (`world_workspace.gd::_on_bake_all` refreshes the section first and writes the failure
  after, where `_refresh_finalize` used to overwrite it with the atlas estimate), and on touch a finger drag that starts on
  the selected icon's resize handle now resizes it (`cartography_workspace.gd::_on_icon_click` splits the box/handle overlap
  at the midline between the icon's centre and the handle point; the handle point itself lies inside the icon's pick box,
  so the box-always-wins rule meant the handle could be grabbed only at its circle's rim). The mouse order is unchanged.
  Probes with real input, desktop 1600x900, tablet 1280x800, phone 393x852 and the 1080x2340 host at 2.8125 (`--force-touch`
  off the desktop), frames opened: `_shelldef_probe.gd` 28 of 28 on all four (new check 3, the literal status line);
  new `_icontouchresize_probe.gd` 21 of 21 desktop, 23 of 23 on the three touch forms (H1 handle drag scales, moves and pans
  nothing; H2 centre drag still moves). Literal mutants each red: status refresh put back after the write (check 3, desktop
  and phone), box-always-wins (H1 on tablet and phone). Not yet device-checked; no Rust change (the library is unchanged).

- **Menu visual check, and two visual regressions fixed** (2026-12-05; owner: "do another check of the menus that there were
  no visual bugs introduced" and "on tablet or the Pad 3 I find the texts and symbols quickly unsharp"). `tools/menu_visual_drive.gd`
  opened every bar menu and every submenu one level down, the quick bar's `…` menu and a chip's menu, the context card and the
  ring with a sub-ring in each domain, by real input, on desktop 1600x900 and 1280x720 and the tablet at 1280x800 (whole bar) and
  1100x800 (short bar); `tools/phscale_audit_drive.gd` (`PHS_PASS=menus`) walked the phone's MENU sheet, its eight menus and every
  submenu at 393x852 and on the 1080x2340 host at 2.8125 (0 scaling defects there). Every frame was opened; contact sheets, crops
  and drive logs in `cartalith-native/docs/evidence/menu-visual-check-2026-12-05/`. No menu row clipped, overlapped or lost its
  accelerator; touch popup rows are 44 dp. Fixed:
  1. **The phone's context chip ran into the zoom readout.** `a879e3cc` grew both by the unit, and at 384 and 393 dp
     "WORLD · RESOLVED" beside the Layers button covered "equirect · zoom …" in the corner (`hud_before_after.png`).
     `ViewportHost._apply_safe_insets` now drops the readout below the Layers row when the two would meet, and the phone's
     scale pill under it follows. `menu_visual_drive.gd::_hud_overlap` reads the four corner rects: 0 overlaps on the 393
     phone and the 6T host; the literal mutant that keeps the readout up turns it red.
  2. **Tablet glyphs drew soft** (the Pad report). The tablet's unit is the root window's content scale (2.225 on the Pad 3 at
     356 dpi), which `get_screen_transform()` does not carry (it read 1.000 under a root factor of 1.1 in the real shell), so
     `DccIcons` glyphs, the popups' ● ○ marks, slider dots, switches and the window ✕ were rasterised at layout size and
     magnified. `DccIcons.canvas_unit`, set by `DccShell._apply_unit`, now multiplies their raster (`DccIcons.get_icon`,
     `DccWidgets._raster_px`, `_style_window_chrome`); it is 1 on desktop and phone, so nothing there changes. On the Pad host a
     15 px tool glyph is 33 texels (was 15; `pad_icons_before_after.png`). `tools/tabsharp_probe.gd` at 2.225: the glyph steps
     0.59 against an independent 33-texel reference's 0.54 (before: 15 texels, 0.31), exit 1 on the mutant that drops the
     factor. Text was already sharp: the root, popups and dialogs all oversample at 2.225 (root label 0.68 against 0.70 at 1.0).
  Left (`OUTSTANDING_WORK.md`, shell and device passes): long menus that
  scroll at common sizes (pre-existing), what the next entry leaves of Godot's own theme icons and of the minor findings, and the Pad
  device check. Not covered: the icon card's Show rows and the Data manager window (opened by other probes on 2026-12-01).

- **Menu findings fixed: the eight minor ones and the tablet's built-in arrows** (2026-12-05, from the rows the check above left).
  Each is a literal check in `tools/menu_visual_drive.gd` (`FIX|` lines; `MV_ONLY=fix` runs only them, `MV_MENU=<name>` one bar
  menu) and each has a literal mutant that turns it red (below). (a) The pan coach tip no longer stays over the phone's MENU or
  STORY sheet: `DccShell._pick_phone_tab` dismisses live tips, `_coach_blocked` waits while `PhoneMenu.is_open()`; the tip's
  emoji is gone ("while the Pan button is armed"; `_coachcoldboot_probe.gd`, `_pandraghint_probe.gd` carry the new text).
  (b) An empty Recent worlds reads "0" and "No recent projects", not "1 item" (`PhoneMenu._popup_row` skips `readout` rows
  when it counts). (c) `DccTheme.key_name` prints "Ctrl+[", "Ctrl+=", "Ctrl+-" on the shell's own surfaces (quick-bar hint,
  Keyboard shortcuts dialog, Travel-library suffix); **the engine's own popup rows printed "Ctrl+BracketLeft" until Ruling IY item 6
  (2026-12-06)**, which redraws every popup's accelerator column through `DccTheme.key_name` (`DccWidgets._hook_accel_draw`). (d) "Sprite sheet slicer" no longer carries
  "(▦)" (keyed by id, so pins and the command index are unmoved). (e) Window's band is "SESSION AND LAYOUT", no longer the
  name of its first row. (f) Layouts' tooltips say "this device's settings file", and the CPU thread rungs read "all but four
  cores (default)", "half the cores". (g) A long peek chip reads its verb and kind ("Inspect sea lane", "Delete sea lane";
  `PhoneMenu._chip_verb`) with the full label as its tooltip; `_cardbtn_probe.gd` 41 of 41 (new leg L2). (h) The context
  card's Drop settlement here is disabled with a reason over ocean or lake unless Snap to water is on (`civilization_workspace.gd`
  `context_actions`; `sample_cell`'s `water` word). Separately, `DccShell._BUILTIN_ARROWS` redraws the PopupMenu submenu,
  OptionButton and Tree arrows at `DccIcons.canvas_unit` on a tablet: on the Pad host (2800 x 2040, 2.225) the submenu arrow
  is 22 texels at 10 drawn (was Godot's 8-pixel bitmap; `menu-visual-fix-2026-12-05/arrow_before_after.png`). Proved on
  desktop 1600x900, tablet 1280x800 and the Pad host (2800 x 2040 at 2.225), phone 393x852 and the 1080x2340 host (0 BAD on
  both phones, frames opened); `tabsharp_probe.gd --factor 2.225` passes (33 texels). Not device-checked. **Known and not
  from this change:** `_coachtip_probe.gd` leg L1 "and it dismissed the tip" fails identically on origin/main
  (`coachtip_L1_on_origin_main.txt`); `_pc9menus_probe.gd` run headless fails 13 window-geometry and real-click checks, none
  on a row this change touched (its slicer check passes).
  Mutants, each a literal in one file, all red: `_chip_verb` returning the label whole (`_cardbtn_probe.gd` L2), key_name's `[` mapping, `phone_menu` readout skip, the tab-press dismissal,
  the `_coach_blocked` clause, `"enabled": not on_water`, "(▦)" back, the band back to "WORKSPACE", "DccSettings" back in a
  Layouts tooltip, and the arrows' `if unit > 1.0` gate (tablet check). Evidence: `cartalith-native/docs/evidence/menu-visual-fix-2026-12-05/`.

### Android and devices

- The APK (Gradle route with the Stylo 2 plugin, `ANDROID_BUILD_SCOPE.md` §1, §3.14) runs on the OnePlus 6T (Android 15)
  and the OnePlus Pad 3 (Android 17 as of 2026-12-12, `getprop`); 2048 x 1311 is the Android resolution ceiling (Ruling AH); phones and tablets run
  the CPU path (Ruling HP); file picking goes through SAF (Ruling A); the INTERNET and VIBRATE permissions are in the
  preset; Help ▸ About shows the build version (`tools/bump_version.py`).
- **Device passes owed** are listed in `OUTSTANDING_WORK.md` "Device passes (owner-run)".
- **OnePlus 6T pass, 2026-12-12** (build v.26.12.09-001, shell build `8600a27ef820`, no code changed; `cartalith-native/docs/evidence/device-6t-2026-12-12/README.md`): passed: the VIBRATE permission (granted; a hold reaches the vibrator manager and plays when the device's own haptic settings allow it), the Label tool on a generated name (select, drag, resize, hide, restore), the Labels category reached by real swipes, the hold card, card buttons, scale bar, long-press pin, peek-sheet tap-through, central touch scroll, the Android vault connect through the SAF picker with a scratch vault (leaf name, the `Points of interest` to `Pins` rename, notes read with backlinks, the external-edit conflict banner, save, disconnect), and a 40 075 km world generating through stage 10 (34.8 s, 36 plates) and opening on the 6T. Measured: cold start to the shell-build line 8.2 to 8.74 s (3 runs), seed 483920 `generate finished in` 43.3 s and 43.7 s (not a like-for-like pair), a warm step of 20.4, 40.4 and 34.0 s dominated by one town's layout (13.7, 34.3, 5.6 s), main-thread handlers of 5.7 s (open), 6.4 to 7.6 s (generate) and 11.4 s (planet), a real pinch that moves the zoom about 1.12x for a 1.73x finger ratio (no doubling seen), and a vibrator manager that advertises nine primitives but ignores them. Not run: the pad, the Android vault checks (a)-(c), saving and reopening the planet world, a third benchmark run, the owner-reported search lag on the owner's own world, EF-9. Defects found are routed as one row in `OUTSTANDING_WORK.md` "Device passes".
- **OnePlus 6T pass, 2026-12-13** (build v.26.12.13-001, shell build `3e92eb5fc139`, no code changed; `cartalith-native/docs/evidence/device-6t-2026-12-13/README.md`):
  passed: the warm step (seed 483920, three runs, `warm finished in` 5.3 to 6.1 s against 20.4 and 40.4 s on 2026-12-12; generate
  43.6 to 48.4 s; handlers 7.1 to 7.8 s); a 40 075 km world, seed 123 (32.2 s, warm 6.4 s, no stuck stage); the pinch (the
  2026-12-12 under-response was the burst injection; a paced pinch zooms 1.59 to 1.62x for a 1.73x span; median frame interval
  33.4 ms while pinching, the app idles at 0 frames); the New settlement label's Create above SwiftKey; the Map width popup;
  the dock's seed editable; Ruling KA's fold R1, R2, R4 to R6; L0 ticks and the lit decided choice; the vault's (c), deleted-note
  banner and restore after a full close. Still failing: the hold card on a hand-placed label (no Delete or Label manager item).
  Found: "Discard and exit" crashes (`SIGSEGV` in `GLThread`) every time; spin boxes drawn about 3 dp tall in the dock and the
  planner; the phone planner's crosshair and bar; the vault-timelines prompt desktop-sized; no vault-timelines badge after a
  mid-session connect; the vault window naming the previously known vault; the events panel overflowing. Labels still land
  about 23 s after the handlers. Not run: the Longship (no river route reached), the owner's world, the older-rules card.
- **OnePlus 6T pass, 2026-12-14** (build v.26.12.14-001, shell build `2c7ff808ba2d`, no code changed; `cartalith-native/docs/evidence/device-6t-2026-12-14/README.md`):
  passed: exiting ("Discard and exit" and a Back exit leave no `Fatal signal` and no tombstone; a41cbad9); the label and sea-lane hold
  cards inside the screen's width, titles elided and rows wrapped, Delete label and Label manager on a hand-placed label's card
  (f6d003f7, 12-12 finding 5); the 3D finger hold (the card names the cell); 3D detail rows (Standard, High, Ultra) and the LIGHT
  row on glass. Measured: the planner's first open after a world 6.27 s with no frame between, later opens 0.16 s; the gate picks
  Standard (Full's test 85 ms a frame); the 3D view draws every frame while still, unrelit 19.7 to 22.7 fps (median 33.4 ms, p95
  83.4) and relit 18.2 to 18.4 fps (median 50.0, p95 66.7), interleaved; Ultra 14.0 fps; tiles stream for 35 to 55 s after entry
  or a detail change; the 2D map settles 228 frames (9.2 s) after two zoom notches and 349 frames (14.8 s) after a fit; boot 8.51
  and 8.77 s. Found: two-finger gestures (pinch, twist, tilt) do nothing in the 3D view while the same injection zooms the 2D map;
  the 3D detail page's header keeps the value from before a pick; the MAP sheet's lower part is a blank panel; the black first
  launch again, with the display awake. Not run: the x16 pan's pending tiles (no read-out on glass).
- **OnePlus Pad 3 pass, 2026-12-14** (build v.26.12.14-001, no code changed, the 6T not touched; `cartalith-native/docs/evidence/device-pad-2026-12-14/README.md`):
  passed: exiting (no `Fatal signal`, no new tombstone); the table note's RichTextLabel errors and `get_local_mouse_position` (0 log
  lines); popup rows 42.9 dp; the Create button following the Path; "Open to edit" and "Centre on map" inside the window; "Label
  manager..." on a label's hold card; the 3D finger hold, LIGHT (found 0°, restored), fog by eye and the Standard, High and Ultra rows.
  Measured: the gate picks Standard (test view 23 ms against the 16.7 ms Full needs); the 3D view is vsync-bound, 50.1 fps still and
  60 Hz panning, median 20.0 ms and p95 20.0 relit and unrelit and at all three details (it meets the 33 ms bar and the numbers cannot
  rank them); 3D tiles settle in about 11 s; the planner's first open 2.34 s, later opens 0.6 s; generate 18.6 s. **Not fixed on
  glass:** the ~3 s delay between a tap and its frame (note select 2.7 to 3.1 s, new-note form 3.0 s, Create 3.7 s, ASK tab 3.1 s,
  Assistant chip 5.4 s, against 0.3 to 0.6 s for a tab switch or a planner reopen); the vault header "1. World Manifest"; the import
  prompt's list (a scrollbar with two lines). **Found:** two-finger gestures do nothing in 3D on the Pad either; the left dock
  collapsed during six 3D pans (not reproduced); `Lambda capture at index 1 was freed` three times around a planner reopen; the hold
  ring stays on screen after the Label manager closes. Syncthing: 4 events after the baseline, all inside the test folder.
- **OnePlus 6T pass, 2026-12-19** (build v.26.12.16-001, Godot 4.8 stable, shell build `9620916bc21a`, no code changed; `cartalith-native/docs/evidence/device-6t-2026-12-19/README.md`; the phone also ran a baby monitor the whole pass): passed: Ruling KT's holds on the 6T (the map's hold card, the tool fan through a 3.5 s hold, a MENU row's card pinning once), lists and dropdowns tracking the finger and coasting, the caret and keyboard height; the 2026-12-15 fixes: STORY switches draw in 144 to 176 ms and the domain tab in 241 to 309 ms (was about 2 s), 2D to 3D in 286 to 323 ms, the undo chip and zoom rocker clear of the strip after Delete label, the MAP sheet ending on a row, the hold card rows at the title's margin; two exits with no crash line. Measured (SurfaceFlinger presents after touch-down): the MAP tab 710 to 808 ms (`tab map/detent` about 0.5 s); closing the planner 2.4 s in `mount_dock`; the planner's first open 8.2 s with its busy card up within about 1 s, second open 2.9 s; boot to the shell-build line 7.93 to 9.43 s (median 8.11, five runs). **Found:** a button held past about 0.5 s does not act on release; 4.8's selection handles never drawn; the New World seed field hidden above the keyboard and the keyboard not returning after Back; after a rotation round trip the zoom rocker and scale bar are lost until the sheet header is tapped; releasing a resting finger on the tool chip arms Region; the planner's 8 s first open prints no lag line; injected two-finger gestures under-track. Not run: vault checks (no vault on the 6T), the Pad. Routed in `OUTSTANDING_WORK.md` "Device passes".
- **OnePlus Pad 3 pass, 2026-12-20** (build v.26.12.16-001, Godot 4.8 stable, shell build `9620916bc21a`, no code changed, the 6T not touched; `cartalith-native/docs/evidence/device-pad-2026-12-20/README.md`): passed: Ruling KT's holds on the Pad (the map's hold card, a press-acting button held once), dock lists tracking the finger and coasting, the Vault through the persisted grant (0.27 s, Connected line names the folder) and the picker opening and cancelling; the glass re-checks of the vault header, the import prompt with no scrollbar, the folder list's selected row and "Render quality   Quality"; CQ-5's handedness and hold-slide-lift; the owner's vault timeline scan (Timeline Summary's chronos block 21 of 21, imported onto a test world with periods, moments, points and ranges drawn); an exit with no crash line. Measured: note select median 3.02 s (2.57-3.20, n = 5) with no `[cartalith-lag]` line, so the frames reach the glass late rather than the main thread stalling; Import 2.935 s, Undo 3.00 s, the ring-dock lift 3.00 s, the planner's first open 2.27 s, the strip expand 2.89 s (the scan, provider 2.4 s). **Found:** held release-acting buttons, selection handles and injected two-finger gestures fail as on the 6T; rotation leaves the map blank until fit and fit then gives the wrong zoom, and the map also blanks after the timeline strip resizes it; the hold card's "Centre view here" leaves the ring open, does not centre and falls through to the control beneath; `Lambda capture at index 1 was freed` once after the planner's first open; a vault table row dated `~4285` is dropped (`timelines.rs::year_token`); the Import target pre-selects a settlement. Not run: keyboard height and the hidden field (keyboard cover attached), the Stylo pen. Syncthing: 0 events after the baseline. Routed in `OUTSTANDING_WORK.md` "Device passes".
- **Pad ring-dock repaint fault, shell-side check, 2026-12-13** (no code changed; `cartalith-native/docs/evidence/ringdock-repaint-2026-12-13/README.md`): `tools/ringdock_repaint_drive.gd` (real windowed shell, idle mode on, emulated touch through `Input.parse_input_event`) does **not** reproduce it: on the tablet form the lift closes the ring, opens the Ask tab and draws (1 frame after the lift, 18 after a zoom); a render-stop mutant turns the drive red. The fault needs an Android-only factor (hypothesis: the soft keyboard raised by the Ask field's focus while the card is the focused window); re-check on the Pad is a device row. The drive found a desktop fault instead: a right-button hold-drag cannot reach the ring once the card opens (row in `OUTSTANDING_WORK.md`).
- History: `archive/STATUS_2026-11-29.md` (Android build and device group; the 6T and Pad 3 entries).

### Pad 3 device pass, 2026-12-12 (agent-run over Wi-Fi adb, build 12.09-001 installed)

- **Mostly blocked: the Pad was locked** (`deviceLocked=1`, black screencaps for 65 minutes), so no GUI row ran; they stay
  in `OUTSTANDING_WORK.md` "Device passes". **Ran:** the Pad's `/system/fonts` carry every glyph the shell draws (0 `NONE`,
  `tools/font_coverage.py`); the `RAYON_NUM_THREADS=1` column of `device_stage_bench` (seed 483920, median total 106.13 s
  with one worker against 36.43 s with eight, six runs on one digest `terrain=834e044a4d04f128 civ=81b7d652b963afd3`, so the
  thread count moves no output). Open: the eight-worker run is about twice November's 15.69 s at the same seed 12345 and the
  cause is not attributed (`OUTSTANDING_WORK.md`, Performance). The bench is a test binary of main `f86a8895`, not the APK.
  Evidence `cartalith-native/docs/evidence/device-pad-2026-12-12/`.
- **Second pass, the Pad unlocked (same evening, same build; README "Second pass"):** passed on the tablet: the quick bar's
  `+` and `…` chips (44.0 dp measured), sharpness at 356 dpi and UI scale 100 %, Ruling IF (select, drag, resize, hide a
  settlement name; the hold card on a hand-placed name, with its Label manager item), F5b's edge slider, Records > Label
  manager. Measured: `bridge.last_generate_ms` 24 031 ms (New World, seed 483920, 2048 x 1024, on battery) and 35 901 ms
  (a dock regenerate of it). Found: after a hold, slide and lift onto a ring dock chip the screen stops repainting until a
  key event (the action does run); the card's Label manager item showed nothing once; the Customise lists' selected row is
  unreadable; the WORLD dock's Pipeline status rows wrap into a narrow column. Not run: the vault rows (the Pad is connected
  to the owner's own vault, left as found).
- **Third pass, the owner's vault with a test folder (same evening; README "Third pass"):** passed on the Pad: vault list,
  read and backlinks; create in a new folder; the conflict banner and Keep both (copy beside the note); the deleted-note
  banner and Recreate; the connection kept across a full close; a vault timeline imported onto the world (listed first)
  and an Undo. Syncthing showed 0 changes by the Pad outside the test folder, which was deleted afterwards. Found: each
  vault action on the 203-note vault freezes the screen 1 to 2.5 min (the SAF provider busy); "Save refused: not found"
  after Recreate; the strip leaves out the imported points and ranges; a reopened prompt lights the wrong choice. Not run:
  (a), (b), (f) (they need a fresh connect).
- **Fourth pass, build v.26.12.13-001 on the Pad (2026-12-13, owner's vault with a test folder; `cartalith-native/docs/evidence/device-pad-2026-12-13/README.md`):** the large-vault freeze is gone: every vault action of the third pass returned in seconds (note select 2.96 to 3.44 s over nine notes, Open to edit 0.58 s, New-note form 3.0 s, Create written in 0.1 to 0.2 s, Rebuild of 205 notes about 6 s of provider CPU, a timeline Import 3.2 s), 0 Syncthing events outside the test folder; "Save refused" after Recreate no longer shows (the status reads "recreated with your text."); the fold, a reopened line's lit choice, the readable Customise row passed; in-app seed 483920 generate 17.3 s three times (warm 2.4 s). Open: a ~3 s delay between a change and its frame on several actions (the ring dock's Assistant chip repaints 2.97 s after the lift, the 12-12 stall did not recur), Godot table and `get_viewport()` errors when a vault note renders, the compact strip drew no imported tick, and four 12-12 smaller findings still present. Not run: the Android connect (a), (b), (f), the timeline Undo, finger input.

- **The fourth pass's defects, fixed off-device (2026-12-13; see "The Pad's 2026-12-13 findings, fixed off-device"):** the
  ~3 s repaint delay after a text field's focus change on touch, the table note's 46 RichTextLabel errors, the
  `get_viewport()` error on a note select, the tablet's 20 dp popup rows, Create keeping the template's name and the
  note pane pushed past the window by a long field chip. The Pad confirms the delay with the next build.

### Performance, GPU and memory

- CPU by default on every device; a stored GPU choice still wins and a save carries `use_gpu` (Ruling HP,
  `EngineBridge.default_gpu_on()`); the GPU, when chosen, is used only where it pays (Ruling EZ item 3) and every GPU
  result is vetted; device reuse with explicit device-loss handling (Ruling Y). Serial stages parallelised bit-identically;
  release builds use LTO; generation may freeze the main thread, zoom and sharpen must be fast (Ruling BP). The previous
  world is freed before the next (`release_world`).
- **Three exact speed-ups are in (Ruling JP, 2026-12-07):** the blocked `cartalith_terrain::box_v`, the branch-light
  `cartalith_erosion::MinHeap::pop` and the packed `u64` key of `cartalith_hydrology::build_routing_surface_with`, with the
  division-free wrap (`cartalith_jsmath::wrap_index`) at 14 hot sites; output bit-identical. See "Ruling JP landed" below.
- **A generate's warm-up starts the markers' table as a job** and the busy overlay lifts without it (2026-12-12): see
  "The warm step after a generate" below.
- Measured figures live in `PERFORMANCE_BENCHMARKS.md` (16k on the PC, Pad 3 and 6T timing); the open rows (the serial
  floor, 32k, SP-G0, `build_water_bodies` on GPU, the zoom residual) are in `OUTSTANDING_WORK.md`.
- History: `archive/STATUS_2026-11-29.md` (GPU, CPU multithreading and memory groups).

### Tooling, tests and discipline

- `cartalith-trace` (structured logging, off unless `CARTALITH_TRACE` is set; Ruling GP), the Fennara launcher
  `tools/fennara_drive.py`, the `cartalith-playtest` skill and windowed `_*_probe.gd` / `tools/*_drive.gd` drives with
  literal mutants. Ruling BK's annotation pass over existing code is open; its known defects are listed in
  `OUTSTANDING_WORK.md` (see "Rust annotation pass"). Batch 41 (2026-12-20) improved the docs of 19 `cartalith-civ` files (comments
  only, proved by a comment-stripped diff and `cargo test -p cartalith-civ`); the log is `docs/evidence/bk-annotation-batches.md`.
- **Program outline drafted (2026-12-20, `OUTSTANDING_WORK.md` item 4a, started early by the owner).** `PROGRAM_OUTLINE.md`
  at the root describes `main` at `8b2fc431`: what the program is, the generation pipeline stage by stage, the features by
  domain, each at a named symbol, with its unchecked claims listed as UNVERIFIED in its last section. `README.md` now opens
  with a picture of the program and links it. The Fable read for gaps is done (2026-12-20): the outline gained the
  erosion order and the manual-passes block, the late terrain edits, the `WorldState` contract, the civilisation pipeline,
  the editing subsystems, the two save paths, the workflows, the name-reached surface and the thread owners, each re-opened
  at the code of `8b2fc431`; what stayed unchecked is its last section. Not yet done: a refresh after CB-9 (the causal
  belts are off at `8b2fc431`).
- Annotation-pass defects fixed 2026-11-30: `cartalith-trace`'s `write_f64` (used by `Fields::record_f64`) writes a NaN or infinity
  as JSON `null`, not `0` (`tools/trace_report.py` only prints or string-compares values, so it tolerates it; test
  `non_finite_float_is_null_not_zero`, mutant `null` back to `0`, red). `chronos_bridge::now_secs` returns `Option<i64>` (`epoch_secs`:
  `None` before 1970), and `TimelineDecision::decided` is `Option<i64>`, absent when unknown (nothing reads it; old saves'
  integers load as `Some`); tests `pre_epoch_clock_is_unknown_not_zero` and `decided_time_may_be_unknown_and_old_saves_load`.
- **Parallel test runner, Ruling KH item 1 (2026-12-13).** `cartalith-native/tools/par_test.py` (stdlib Python) builds with
  `cargo test --workspace --no-run`, runs the same 289 executables four at a time, slowest first (order cached in
  `<target>/par_test_times.json`), runs the doctests as one more job and prints one summary line; a failure prints only the
  failing tests' output, and it exits non-zero if a binary is missing, crashed or did not print exactly one `test result:` line.
  Checked at its symbol against plain `cargo test --workspace --no-fail-fast` on the same tree (`8f7ae5dc`): **289 binaries and
  19 doctest runs on both, equal per binary (a script compared each `Running` block's result line with each `--out` log):
  10 547 passed / 0 failed / 224 ignored in the binaries plus 1 / 0 / 2 in the doctests = 10 548 / 0 / 226.** Wall, with other
  agents building the whole time (so contended, not clean): par_test 871 s and 1 140 s (two runs), plain cargo 1 726 s (one run,
  the CPU busier then); the study measured 704 s plain against 279 s. It is an accepted way to declare green
  (`.claude/hooks/agent_rules.md`, `SESSION_HANDOFF.md`, `TOOLCHAIN.md`).
- **Shared test worlds, Ruling KH item 3 (2026-12-13).** Two modules that regenerated one world per test now build it once per
  test binary with a plain `std::sync::OnceLock`: `cartalith_civ::landmark`'s `real_world` (keyed by `(gw, gh, seed)`; ten tests
  asked for `(256, 192, 24601)`; every caller only reads) and `cartalith_godot::knowledge_bridge`'s `shared` (the three `SEEDS`;
  seven read-only tests). The two tests that edit the civ data and the "committed fixture worlds equal the engine today" test keep
  generating their own. No test or assertion removed or changed: lib tests unchanged at 1 284 passed / 5 ignored (`cartalith_civ`)
  and 1 559 / 65 (`cartalith_godot`). Measured on the built test exe with a filter, contended CPU (other agents building), CPU
  seconds are the steadier figure: `landmark::` 31-33 s CPU, 13.6-15.4 s wall before, 13.7-14.7 s CPU, 9.2-10.0 s wall after;
  `knowledge_bridge::` 203-208 s CPU, 40-80 s wall before, 68-76 s CPU, 14 s wall after (one test thread: 105 s to 44 s, so no
  order dependence). Mutants: the engine's world input changed (`knowledge_bridge::world` factions 8 to 0) turns the shared tests red
  (6 of 10, four of them on the shared world); `landmark`'s `build_real_world` seed + 1 turns the same test red before and after
  sharing (`every_way_graph_kind_places_on_a_world_generate_terrain_really_made`). Not done: `civ_pipeline_tests` (each test varies
  the parameters) and the urban/town modules (they build towns, not worlds).
- **Merged `cartalith-godot` test binaries, Ruling KH item 4 (2026-12-13).** The 39 run-by-default test files that `#[path]`-include
  `src/render.rs` or `src/params.rs` (and `pack`, `param_catalogue`, `knowledge_service`, `world_summary`, `export_stream`,
  `export_options`) are now modules of two binaries, `tests/render_it/main.rs` (31 files) and `tests/params_it/main.rs` (8), each
  compiling the source modules once; no `Cargo.toml` change. A test is addressed `cargo test -p cartalith-godot --test render_it
  <file>::<test>` (the three files named like a source module they include are `export_options_tests::`, `param_catalogue_tests::`,
  `world_summary_tests::`). **Not merged, deliberately:** every file with an `#[ignore]`d harness (cited as `--test <file> --
  --ignored`), `params_mapping.rs` and `mrb_belts.rs` (the belt lane edits them), and the files that include nothing. **The
  test count is not identical, and cannot be:** an included `render.rs` carries its own `#[cfg(test)]` tests, so each old binary
  re-ran them (the 39 files held 365 tests of their own and ran 64 distinct `render::`/`params::` tests 1 834 times in all). Checked
  from the logs of the run before (`8f7ae5dc`) and after: the 365 own tests are the same multiset of (file, test, outcome); the 64
  included tests are the same names with the same outcomes, now run once; 2 199 test runs became 429. Those 64 still run in the 26
  binaries that include `render.rs` and in the lib test, so no distinct test was lost. Build: `cargo test -p cartalith-godot --tests
  --no-run` after a one-line `render.rs` edit rebuilds 28 units, not 58 (cargo `--timings`: **415 unit-seconds / 33 s wall before; 201
  and 267 unit-seconds / 26 and 31 s wall after**, two runs; the CPU was shared with other agents, so read the unit counts and the
  direction, not the seconds); a cold rebuild of the crate's own units (`cargo clean -p cartalith-godot`, dependencies warm) took
  230 s before and 168 s after (one run each). Less than the study's 12-into-1 trial promised because 26 render-including files stay
  separate. Mutants, each red in the merged binary: `render::cell_color` red channel + 9 (40 of 350 `render_it` tests red);
  `param_catalogue`'s hydrology regen row (2 of 79 `params_it` tests red). `--test <file>` citations repointed in the live documents
  and the evidence logs (14 in 11 files; `archive/DOCS_RESTRUCTURE_PLAN_2026-11-29.md`'s `ac2_actions` is in `archive/` and stays
  stale), and 213 `tests/<file>.rs` path mentions outside `archive/` and `docs/evidence/` (the evidence logs keep the paths they ran at;
  four `godot-project/_*_probe.gd` comments keep the old paths: they are `.gd` and were not touched).
  Final tree (after the rebase onto `f6d003f7`): `par_test.py` 433 s and 483 s wall on a quieter machine, 252 binaries (289 - 39 + 2),
  **8 784 passed / 0 failed / 227 ignored** plus doctests 1 / 0 / 2 (the 6 more passed than the 8 778 of the first run and the one more
  ignored are the upstream commits' own new tests).
- **The rest of the test suite on the same regime, Ruling KH's extension (2026-12-14, owner: "Check all the other tests also and
  follow the same trimming regime").** No test deleted and no assertion weakened except the ten named below; integration test
  files became modules of one binary per crate, `tests/<crate>_it/main.rs` (a test is addressed `--test <bin> <file>::<test>`).
  Integration binaries before to after: assets 12 to 1, climate 11 to 1, erosion 8 to 1, hydrology 5 to 1, io 5 to 1, knowledge 5
  to 1, llm 6 to 1, noise 2 to 1, rng 2 to 1, spatial 5 to 1 (`<crate>_it`); terrain 24 to 4 (`terrain_it`); engine 27 to 16
  (`engine_it`); civ 58 to 14 (`civ_it`, which shares one `pre_rv1_world`); godot 58 to 11 (21 more files into `params_it`, 24 into
  `render_it`, 3 into the new `godot_it`); `cartalith-gpu` (2), `cartalith-llm-loopback` and `cartalith-trace` untouched. Every
  executable cargo builds: **252 to 79**, 81 on the final tree (`ruling_ki_river_reading`, `hypsometry_ki` and `ki_frames` are new upstream files).
  **Held back as their own binaries**, so the lanes that edit them keep a small rebuild: `mrb_belts`, `params_mapping`,
  `mountain_relief`, `mountain_relief_civ`, `coast_detail`, `volcano_appearance`, `planner_audit_{journey,rivers,slope}` (godot);
  the three `golden_parity_orogeny*` / `golden_parity_world_structure` files (terrain); `hypsometry_{climate,ih,ii,il}`,
  `geology_gf{1,2,4,5,6,7,11}`, `gf8_rock_paint`, `world_structure_orogeny` (engine); `ruling_cd_*`, `ruling_eu_river_legs`,
  `ruling_im_river_current`, `ruling_ki_river_reading`, `ruling_ip_hull_table`, the four `route_*`/`zero_length_route` files,
  `f33_dominant_stage_biome` (civ); and the two `thread_pool_setter_*` files, which must stay alone because the global rayon pool
  is built once per process. Fold them in when the lanes close.
  **Counts, from the per-binary logs of `par_test.py --out` before (`13ed123a`) and after (`par_test.py` on this tree):** the
  1 057 tests of the merged files are the same multiset of (file, test, outcome) before and after, 0 keys differing; the 105
  `render::` and 21 `params::` tests that the included sources carry run once per binary instead of 1 521 and 24 times; ignored
  227 before, 228 after (one new upstream harness). Test runs 8 998 to 7 578 (-1 420: the 8 removed below and the duplicate
  re-runs of included source tests). Plain `cargo test --workspace --no-fail-fast` on the final tree agrees with `par_test.py`
  per binary: see the final-tree paragraph at the end of this bullet. **Removed (the only deletions):** the six canary
  `crate_compiles_and_tests_run` tests (`2 + 2 == 4`) in the lib of climate, erosion, hydrology, noise, rng and spatial (each crate
  has many other tests), and two body-identical twins in `cartalith-civ/src/timeline.rs`
  (`catchment_density_mean_returns_zero_when_no_land_cell_is_in_range`,
  `settlement_population_never_negative_and_nan_norm_b_is_treated_as_zero`); the copies in
  `tests/civ_it/golden_parity_settlement_population.rs` stay, and its header names the removed twins. The third pair of the study
  (`ac2_live` / `ac4_live::dechunk_rejects_garbled_bodies`) is **kept**: each calls its own file's `dechunk` helper, so they are
  different symbols, not one test twice. One test needed a change to keep working: `knowledge_eval::rankings_are_identical_across_two_processes`
  re-runs the test executable by name, so its child filter is now `knowledge_eval::digest_child` (built from `module_path!()`).
  **Shared worlds:** only `cartalith-godot`'s `zero_factions_tests` (three read-only tests now read one world per (seed, width)
  from a `OnceLock`, ~8 generations became 3; 10 tests of that module 8.0 s to 4.6 s on a contended machine). Not done: the
  urban, engine and civ-pipeline tests, which build towns or vary the parameters per test. **Build**, `measure` of `cargo`'s own
  fresh units after a one-line edit: `cartalith-godot/src/render.rs` (now `cartalith-render`'s) with `cargo test -p cartalith-godot --tests` rebuilds **28 to 4**
  units (143 s to 19 s wall, contended), and `cartalith-engine/src/lib.rs` with `--workspace` **149 to 46** (303 s to 43 s).
  **Run time barely moves** (`par_test.py`, same machine, warm builds: 189 s before, 169 s after; the sum of the per-binary
  times is no lower, 536 s to 670 s, because the merged binaries run their tests at four threads each beside four workers):
  the wall is set by a few long binaries (`cartalith_godot` lib, `cartalith_engine` lib, `multi_gpu`, `cartalith_urban`), which this
  pass does not touch. The win is the build and the duplicate re-runs, as for item 4. **Mutants**, each red in the merged
  binary and restored: `rng_it` (`wrapping_add(0x6D2B79F5` to `...F6`, 1 red), `noise_it` (hash multiplier `374761393.0` to
  `...394.0`, 3), `spatial_it` (`norm_region` default minimum width 8 to 9, 1), `climate_it` (`lat_at` 180 to 181, 2), `engine_it`
  (geojson `CRS_NOTE`, 2), `terrain_it` (`gauss_blur`'s `r / 1.6` to `1.7`, 7), `hydrology_it` (the no-rain accumulator seed
  `acc.fill(1.0)` to `2.0`, 2), `erosion_it` (`erode_thermal`'s talus times 1.01, 2), `civ_it` (the wildlife label `"Grazers"`
  to `"Grazerz"`, 2), `knowledge_it` (the title field weight 3.0 to 0.0, 4), `llm_it` (`MAX_ID_CHARS` 200 to 201, 1), `assets_it`
  (the scatter-weight floor 0 to 0.5, 1), `io_it` (`pack_height16`'s alpha 255 to 254, 2), `render_it` (`render::cell_color`
  red + 9, 53 of 524 red, in 19 of the modules), `params_it` (the `rasters/strahler_order.u8` entry name in `cartalith-io`, 3 red;
  and `params::defaults`' `crater.physical_model`, 1) and `zero_factions_tests` (the world generated with one faction, 7 of 10
  red). Six first-choice mutants stayed green and were replaced by one at covered code: a `blur` radius in `analysis.rs`, the
  hydrology rain floor `0.05`, `HILLSLOPE_STABLE_D`, the bm25 `K1`, `SDF_TOP_MIN` and `SLIPPY_MANIFEST`; those constants are not
  pinned by a test I found (not measured at the baseline, so whether the merge hid them was not checked).
  **Citations:** about 610 `tests/<file>.rs` paths and 112 `--test <file>` commands in the live documents, Rust and `.js` comments,
  two `Cargo.toml` comments and the generated `cartalith-llm/data/action_static_sources.json` (and its twin literal in
  `llm_it/ac1_static_sources.rs`) now name the new binary. Left stale on purpose: `archive/` (36 files, 353 mentions, mostly
  `STATUS_2026-11-29.md`, `OUTSTANDING_WORK_ARCHIVE_2026-11-22.md`, `CHANGELOG_native_retired.md`, `GEOLOGY_FIRST_SCOPE_2026-11-29.md`
  and `UNIFIED_TOOL_PLAN.md`), the evidence logs (`measurements`, `metrics`, `.log`, `workspace_tests.txt`, `ap10_measure.py`: they
  record what ran then) and the comments in ten `.gd` files (the Godot project was not touched; a path there means a file now in a
  `*_it` folder). **Probes and drives:** none deleted; `cartalith-native/godot-project/.ignore` makes ripgrep (and the Grep tool) skip
  `*_probe.gd`, `*_probe.tscn` and `tools/*_drive.gd` (a `glob` argument or `--no-ignore` still finds them); the four orphan
  `.uid` files (`_civgpu_probe.gd.uid`, `_ct_probe.gd.uid`, `shell/quick_bar_phone_list.gd.uid`, `shell/quick_bar_phone_row.gd.uid`; scripts
  gone, uid strings cited nowhere, untracked) were deleted. Of 924 probe and drive files one pair duplicates 80 % or more:
  `tools/dup_verdict_drive.gd` and `tools/ladder_fix_drive.gd` (81 % of lines; next 74 %); reported, not merged. **Output:** every
  default run is already quiet (a script over the 252 baseline logs found no line other than `test ...`, `running` and
  `test result`; harness output appears only under `--nocapture`, and `par_test.py` prints one line), so no output was changed.
  **Final tree:** on the tree rebased onto `e3aa004b`, `par_test.py` and plain `cargo test --workspace --no-fail-fast` (4 min
  54 s wall, one run) agree per binary on all 79 (a script matched each `Running` block's result line to each `--out` log): **79
  binaries 7 362 passed / 0 failed / 226 ignored plus doctests 1 / 0 / 2 (19 runs) = 7 363 / 0 / 228**, which is the `par_test.py`
  line (169 s wall on warm builds; the same tree before this change at `13ed123a`: 8 784 / 0 / 227 in 189 s). After the last
  rebase, onto `a8e55fca` (Ruling KI's frozen-heights commit, which adds the held-back `hypsometry_ki` and the ignored harness
  `ki_frames`, left alone), `par_test.py` again: **81 binaries, 7 426 passed / 0 failed / 230 ignored** (doctests included).
  The extra passed tests over the first post-merge run (7 357) are the upstream commits' own new tests.
- History: `archive/STATUS_2026-11-29.md` ("Tooling M1, the `cartalith-trace` crate"; "Discipline row cleanup").

## Landings cited by title

### Codebase refactor: the new generation order, the date line fix, the sediments, the new map look, the hills that follow the rock, the young volcanoes after the ice, realistic volcanoes and sea depths and lava in every style are on (2026-12-28)

On branch `claude/codebase-refactor`, from main `926d06b9`; not on `main`. The latest build (v.26.12.24-002, Build entry above) is from `f3581494b`, so it lacks C-4, C-7 and everything below dated 2026-12-27 or later. The plan is `REFACTOR_PLAN.md`
(steps, gates, order, and the reference value of every gate in its §2), the decisions Ruling LC, Ruling LD and Ruling LE.
**The table below runs to `9cee3fd61`**; R2's structural steps since RR-4 change no output. The paragraphs up to the table describe `391a68b49`: the third go-live (`602401a29`, `r1.5-merge11`: `r1.5-merge10`, which holds SW-3, with OG-11d), the fourth (`r1.5-merge12` `946bc0f02` and `r1.5-merge13` `f3581494b`, 2026-12-24) and C-4, which went on by itself on 2026-12-26, then the date-line names (`efe57e99c`) and small shell batch c (`391a68b49`); **and at `r1.5-one-seed`**, which adds C-7 (`8cbe0a3d6`), small shell batch d, the world rename and one seed, and the softer relief (`r1.5-soft-relief`).

**What a user of that tree would see, against main:**

- **Worlds are made in a new order, and it is on (SW-1).** Erosion, ice and repairs come first, then the rivers, as deep as their water and the distance make them, then the climate
  of the finished land (`WorldParams::causal_tail`, C-2 with LC-31). Craters wear by their own age and ground (`CraterParams::own_age`, C-6b), volcanoes by their own years
  (`VolcanismParams::age_weathering`, C-5). **Every new world differs from what `main` makes.** Generation is 1.9 % slower at 800 km, 3.9 % on a planet, 4.9 % with the ice off (quiet PC).
  Told to the owner and accepted: a 150 km map has 42 % less lake water and more snow. **The tree of SW-3 against SW-1's order, timed by the clock on a PC that was also working** (five alternating runs of two, the parts together; the sediments were not timed alone): 800 km 9 409 to 9 368 ms, a planet 8 765 to 8 654 ms, ratios of medians 0.996 and 0.987, of minima 1.036 and 1.026. Within OG-7's 10 %; read as rough.
- **The continents wear sediments, and towns read the world's own rock (SW-3: `gen.geology_cover`, `gen.rebound_lifts_beds`, `civ.rock_column`; C-10 and C-8; Ruling LC items 43, 49 and 53).** A new stage S4l lays sandstone, limestone and shale on the continents before the mountains rise (`cartalith_terrain::geology::cover`), thick in basins and thin on arches, absent on shields, worn by how high the ground stands and how long it stood. Planets are now 68 % sediments, 30 crystalline, 25 limestone (Earth, without water and ice: 71, 22, 24; before: 23, 68, 4). A town, its soil, ore and trade read the same rock as the Lithology panel (158 of 158 towns on four worlds). **Every world, region and planet gets other land once, at its next generation.** Ranges stand; **the highest ground of the low arches in front of a range loses 1 to 4 % on the 800 to 3 200 km maps measured, 10 % at worst (median 1.9 % over 17 maps), their middle heights lose more where soft beds cover them (one map 255 to 196 m)**; the median slope of a small map that lies wholly in a forearc falls by up to a fifth; one planet (24601) feeds 0.76 times the people it did. **The drawn map keeps its old rock tint,** which names another rock than the panel on 70 to 98 % of the land (a row, GF-9).
- **Hills outside the mountain belts follow the rock (C-4: `gen.relief_reads_rock`; Ruling LC items 7, 57, 58 and 59; on since 2026-12-26).** Each hill there wears towards the low ground beside it at the rate of its
  rock (`cartalith_terrain::country::wear`, the rock of the belt's stage 6 column, not `resistance_field`): granite keeps 93 % of a hill, sandstone 82, shale 54, and the land rises again by four fifths of what
  went, spread over 200 km. A quiet change: at most 0.4 % of the pixels of a whole map differ clearly on the three maps drawn, 1 to 10 % at 16 times closer on the largest changes. Belts, the sea, flat ground and Classic worlds stay as they are. **From its second check, the figures that hold:** the
  largest rise is 283 m on a region (seed 2113) and 312 m on a planet (seed 2122), not the 84 and 133 m the build named (the wear's own step; on the finished map a river may take another course, and 6 or 7 single cells a map that it no longer cuts then stand up to 1 400 m higher); the land's middle height stays within 2 % on every world tried but seed 2 (+2.1 %) and seed
  2114 (-2.7 %); where hard rock meets shale outside the belts there are new steps one cell wide, on up to 9 % of the contacts in general and 18 % on the worst map (seed 2104, 800 km, 2 048 cells).
- **Young volcanoes stand on what the ice left (C-7: `volc.young_after_ice`; Ruling LC items 11, 35 and 60; on since 2026-12-27).** A scoria cone, stratocone or shield under 10 000 years old
  is off the land while the rivers and the ice of the past wear it (`stages::late::young_cones_off`, `stages::relief::ground_under_young`), and is laid whole on what they left (`cartalith_terrain::young_cones::lay_down`): every place under it rises by the
  volcano's thickness there and by nothing more. No draw, mark or sea level moves. On the 41 worlds of its builder 125 of 168 summits end within 5 % of their plan, 13 more than a tenth lower (44 before); climbing rivers 325 to 317, lake cells 155 918 to 155 697, towns 1 462 to 1 451. A quiet change: at most 0.2 %
  of the pixels of a whole map differ clearly, up to 6 % close to a young volcano. **Told with it:** old valleys show through a young cone; the last river pass cuts gorges into fresh cones, as it does today; an old caldera no longer cuts a young cone, so some stand up to 1.5 times as high as planned;
  the worst world measured is seed 9701 (250 km, strong ice), new steps up to 2 286 m. Generating takes 0.4 to 3.5 % longer.
- **Softer relief, on in Natural Vibrant and Satellite relief** (Ruling LC item 65, the owner's "D: softest"; branch `r1.5-soft-relief`, checked twice, mended, and merged 2026-12-28 with 8 001 tests passed and 0 failed; drawing only, no world moves). On steep ground the added fine relief was cut off flat at its limit, which drew a maze of
  walls, and the zoomed tiles lit their middle band four times too steeply. Now the bumps are lower and round (`TerrainAppearance::zoom_detail_hold` 2), the light is right (`tile_meso_match` 1) and weaker everywhere (`exag` 2.4 for 3.4; Satellite's `land_tone_contrast` 0.25 for 0.5). In the mountains at 64 times zoom the roughness goes from 5.5 to 2.3, in Satellite relief from 7.9 to 4.0.
  **Follow:** Ink, Watercolor, Print, Atlas and Cel / Toon. **Unchanged in 2D and in exports:** Default, Village, Imhof relief, Blueprint, Ink wash, Nautical, Night and Tanaka relief (Quality tier), Antique, Woodcut and Vintage atlas (Antique Parchment); their 3D view has the snow curve below too. **Projects:** an untouched one takes it on opening, a relief value the user set stays, a look saved to a file stays as it was saved.
  **Told with it:** the whole map and exports are flatter, planet mountains less rugged close up. **Zooming in:** from 4 to 16 times the picture looks calmer on about 84 % of the land, as it nearly always did (82 % before; Satellite relief 78 %), and D deepened that on the steepest ground: at 16 times it has 13 % less contrast to the eye than before (Satellite 26 %). That is the calm the owner chose, not mended. **Steep snow keeps its form in 2D and exports** (`TerrainAppearance::snow_form`, 1; the seven looks above except Satellite relief, which sheds steep snow): at 64 times over the steepest snow of seed 90017 11 % is pure white, 59 % without it and 36 % before the softer relief. It takes the white away on the two other worlds checked too; only on 90017 does it also raise the fine detail. `evidence/refactor-r1.5-soft-relief-mend-2026-12-27/`. The 3D view shows the same picture; close up, as before, without the added fine relief (below), and **bright snow is rolled off once more there** (`view3d_quadtree.gdshader`, `snow_shoulder`; Standard and Full tier). At 64 times on the highest summit none of the frame is near white, 58 % without it and 20 % before the softer relief. Turning the 3D light comes closer to the map drawn for that sun than before (0.7, 1.2, 0.4 L* off at 4, 16 and 64 times, for 1.0, 1.7, 0.6). **Close up the 3D view has none of the map's added fine relief** (from tile level 7, fading from 4: `lod_bridge::view3d_detail_scale`; owner, Ruling LC item 66), so that summit shows hardly any fine detail at 64 times. **The 3D camera** is held clear of the ground as drawn and goes back to the pitch and distance asked for once the way is clear (`View3DCamera.clamp_to_ground`): `evidence/refactor-r1.5-soft-relief-bumps-off-2026-12-27/`. `evidence/refactor-r1.5-soft-relief-3d-snow-2026-12-27/`. `evidence/refactor-r1.5-soft-relief-2026-12-27/` (the choice), `evidence/refactor-r1.5-soft-relief-on-2026-12-27/` (the switch).
- **Thin streams are whole in the 3D view** (2026-12-28, branch `r1.5-3d-stream`; drawing only, no 2D pixel moves; Standard and Full tier). The view chose a tile level for each pixel, and the thinnest streams are only in the finer tile, so a stream broke where the level fell. A node now draws its own tile's rivers at full strength (`view3d_quadtree.gdshader`, the `m > 0` block), as the 2D map does for the tile it lays. Over 12 small-stream places of 3 seeds: water pixels of the map missing in 3D at 4 times from 1 465 to 25, at 16 times from 1 929 to 192; at 64 times nothing was wrong. `_view3d_quadtree_probe.gd` leg B checks it. `evidence/refactor-r1.5-3d-stream-2026-12-28/`.
- **Volcanoes are no higher than real ones, the sea is as deep as Earth's, lava runs downhill, and no new town stands at a living crater (C-11, C-13, the lava course and C-12: `volc.height_limit`, `gen.sea_floor_earth`, `volc.lava_course`, `civ.crater_keep_out`;
  Ruling LC items 61, 62 and 67 to 71; on since 2026-12-27, on branch `r1.5-volcano-groups` until it is merged).** A drawn metre of a volcano is a metre of an ordinary map however high the sea stands; the highest are 424 m (scoria cone), 4 900 m (stratocone) and 10 200 m (shield), alone or in a group
  (`cartalith_terrain::height_limit_m`, `volcano_piles`). The sea is at most as deep as Earth's in the mean and at its deepest, times the "Ocean depth" slider (`sea_floor::settle_sea_floor`); it was up to 77 km. No coast moves for it and an ordinary map's sea keeps every bit. Of the 1 091 volcanoes of
  47 worlds 522 stand above the sea (504 before). No settlement the app places stands in a living volcano's crater or within 4 km of its rim (`cartalith_civ::crater_zone`); an extinct crater with good soil may hold one. No living crater holds a lake (Ruling CX item 6; the bar failed at the switch-on and is mended since 2026-12-28): a young cone stands on the floor of an old caldera, and only a crater the sea can reach stays wet. Acid water is drawn in craters only. **Lava in every map style, in the style's colours** (`TerrainAppearance::lava_style`; item 70).
  **Told with it:** the deep sea of island maps turns from dark to grey in Satellite relief (item 72: fine as it is) and lighter in Night, Tanaka relief and Nautical; on coarse planets with a very high sea the coast may stand 2 km higher (seed 9419); an existing project shows the two lava changes on opening, and its land follows at the next Generate. The full suite with the softer relief in it, before the crater mend: 8,061 passed, 0 failed, 259 ignored (`refactor-r1.5-volcano-golive-2026-12-27/README.md`).
- **A caldera that collapses below the sea stays there** (SW-3: `gen.collapse_below_sea`, C-9; Ruling LC item 51): a bay where its rim is open, a lake where it is closed, at most 300 m under the sea, where it used to come back as a flat plain one metre above it. 12 of the lane's 20 worlds have such a floor. The map draws a closed one in the sea's colours, and a flooded caldera has no landmark pin (rows).
- **One name for a lake across the date line** (OG-11d; Ruling LC item 54): a lake that crosses a planet's date line has one name and a label on each side; 12 of 20 planets have one, and a new planet gives 356 of 628 lake labels another name. Edits of a lake's label stay with the lake they were given to: **each edit keeps its origin and is never filed again** (`label_bridge/lake.rs::settle_lakes`). An older project's names and edits are as they were until it is generated again or turned with "Center landmasses", which renames no lake on a new planet.
- **One seed gives one world on every device, on the processor** (FX-10d with FX-10e; Ruling LE; Ruling LC items 49 and 52): while a world is made no call reaches the platform's maths (counted on 30 worlds, run on a test program that carries the C library's functions); `cartalith-jsmath` has `js_tanh` and the guard test `std_maths_ban.rs` holds every crate. **Town plans:** about one in thirty is laid out anew (33 of 1 387 by the check), a frozen town keeps its plan and is listed as drawn by older rules (`URBAN_RULES_VERSION` 32). **Rivers and roads:** on about one planet in seven a river runs a cell aside for the same seed (1 of 14 planets, no region; 5 river cells of 158 463), and 2 of 157 sea lanes of one region moved; no place or person moved. **Not covered:** worlds made on the graphics card, shaders, and what is drawn.
- **The look's second round and the window margins' leftovers:** a parameter the picture is drawn from (Peak altitude, lapse rate, gravity, the snowline, the lake rules) redraws the map and the tiles without a Generate (`WorldGen::drawing_key`), after the last write and not while a button is held; the coast edge and the sea's shades look across a planet's date line (`render::across`); credits and the Quick bar fit a low window, a window keeps the size it was pulled to, and a window docked again keeps its scale.
- **On a planet the land fits at the date line** (`gen.seam_fit`, SW-2; LC-32 with OG-11b): coasts, rivers, craters and volcanoes go over it. A regenerated planet keeps its continents and gets mostly
  new towns, roads and names. **One open sea** (`cartalith_terrain::open_sea`, OG-11c): the largest sea counts as sea wherever it lies (`gen.largest_sea_open` on regions). Regions do not move but for a rare inland sea.
- **The new map look** (LC-46; drawing only, saved maps too): Natural Vibrant has the "rich" palette, a sea coloured by its depth in metres and a pale edge in the water along the coast; Ink, Watercolor, Print, Atlas
  and Cel / Toon follow it, Satellite relief and Antique do not. In every look plains stay calm on zooming, planet mountains have tops, and no colour speckle is finer than a few picture pixels.
  An 800 km map keeps its relief from 1 024 cells up; on 512 cells its plains lose about half of their fine detail from 16 times on.
- **An old project opens with the land it was made with** (its colours are the new look's, its towns keep the rock they stood on); **the first Generate gives other land** (Ruling LC items 1 and 43), 97 % of the land on the world tried, where one of 234 towns kept its name and place; since SW-3 also with sediments and sunken calderas, but a project saved before the rock model gets the sediments and the calderas only with the land box ticked (next bullet).
  The fixes of `params::R15_FIXES` are in no box of the question below, so **nothing on the screen says the land changes for them**. That is an owner question in `OUTSTANDING_WORK.md`.
- **Generate asks which newer rules an older project takes** (Ruling LC items 55 and 57; `rules_question.rs`, `regenerate_cards.gd::ask`, `app.gd::take_rules`): tick boxes in eight groups (borders, towns, roads, states, rivers, land, journeys, names),
  ticked at first except where the old value may be the user's own choice; an unticked box is kept in the project (`rules_left_old`) and asked again; Edit ▸ Undo puts the old rules back; a refused or failed run
  leaves the settings as they were. A project from before 2026-11-22, which drew straight province borders (the owner's fault, seed 51203), is asked. The card at opening opens the same question.
  Whatever the boxes say, a project whose land is older than today's land rules is warned before its first Generate (Ruling LC item 78; its row in the refactor's step table).
- **A Religions layer** (Ruling LC items 56 and 57; `cartalith_civ::belief_map`, `religion_layer_bridge.rs`, `shell/religion_wash.gd`): the leading religion of an area as a colour, its strength for how dominant it is, stripes for
  a mixed land, a key with the years, custom religions under their own name. Off by default, not saved, needs a CIVIL ▸ Religion run. Not in an export or the 3D view.
- **The New world window and the palette switch** (owner's fault, 2026-12-24): numbers and fields are readable in the light colours, dropdown rows stack when they do not fit, the two columns take the width the screen gives,
  and a palette switch there and back keeps every colour. Where the preview column would get under 360 units the window stacks it above the settings (tablet at 200 %), and the phone window narrows to its content (393 wide); what still does not fit is in `OUTSTANDING_WORK.md`.
- **Smaller:** a parameter write that changes no pixel no longer draws the map again, and the waiting list opens by itself for lake edits after a regenerate.
- **One name at a planet's date line** (2026-12-27): a mountain range or a river that crosses it has one name, and a landmass label over it stands on its land (`labels/range.rs::range_features`, `name_style_bridge.rs::join_chains` and `share_range_names`, `labels/follow.rs::seam_shift`). Labels only. Ranges and rivers follow the lakes' flag `joined_lakes`: a planet saved by a refactor-branch build since 2026-12-23 carries it and shows the joined names when opened, edits kept; a project without it keeps its two names until generated again or turned (`SAVEFILE_COMPAT.md`; whether that is acceptable is an owner question).
- **Shell rows of 2026-12-27:** Credits say where gdext's source is, recount the licences (262 packages, 20 own) and carry the Godot engine's licence and third-party notices (not the Rust crates' notice texts); Edit > Bookmarks says why its greyed row is greyed; the Undo and regenerate offer is no longer hidden behind the Waiting list.
- **Regenerate keeps the user's own work** (`regenerate_sized`, `regen_keep.rs`): places, borders, roads, labels, icons, notes, journeys, names. What finds no room waits in a list
  **beside the map** (tab WAITING, `right_dock.gd::open_waiting_list`; the lower sheet on a phone), and a row shows its place on the map. What cannot be kept is named before the run.
  "Center landmasses" turns every mark and the forced lakes at once.
- **After a settlement is deleted, a province names its own seat, or none, until the recompute** (2026-12-27): every bridge that read `Province::capital_settlement_index` goes through `regen_keep::seat_now`, and a save made in that window keeps every province. The same lane closed holes in the test net; `carve_fjords` on a planet is still held by nothing (`refactor-r1.5-test-holes-2026-12-27/README.md`).
- **The tests are consolidated, two rounds** (2026-12-28, tests only; branch `r1.5-test-consolidation`, with `r1.5-volcano-groups` as of `e8619066b` in it): 167 fewer in the source (8 017 to 7 850), 354 fewer runs, 31 fewer test programs (92 to 61), the same towns and worlds made once per run. 247 tests became 83, mostly tables; three went without a successor of their own, each still guarded or without a check in it. Every name that moved, merged or went is in the ledger, for GT-par. The full suite is green on the final tree and every gate gives the crater mend's values, so nothing moved. What is left waits for the file split (T1, T3 to T5) and RR-4 (`refactor-r1.5-test-consolidation-2026-12-28/README.md`).
- **A save with damaged heights, temperature or rainfall opens repaired** and says how many cells (`cartalith_io::repair`; `SAVEFILE_COMPAT.md` §6.4b).
- **Closing:** the app no longer crashes while it closes (Windows; `on_stage_init` pins the library), and the title bar's x always gets an answer, over any dialog and during a run
  (`shell/modal_gate.gd`, `app.gd::_ask_exit_while_busy`). The x of a popped-out window whose own question is open is that question's Cancel (`popout_close.rs`, Windows). Pictures imported just
  before a generation, and after File > Close project, reach the disk.
- **Texts and dead controls (Ruling LC item 42):** about 1 200 texts rewritten in plain sentences or removed; "Not built" blocks and controls that did nothing are gone, each with a row in
  `OUTSTANDING_WORK.md`. The tile bake and Finalize are hidden (`DccWidgets.bake_offered`, false); a locked world can still be unlocked. New on screen: river names and Show catchment in the right dock,
  Defensibility, a route row that opens its own route. Search lists a setting only while it has a control. Pop out and Dock are icons.
  No window paints over its own frame any more (WM-1).
- **Shell:** a right click offers no way that is not drawn (`way_pick_all`); province lines follow every claim edit; a colour drag redraws the pins alone; "Exist only" opens the town under the pin; a faction colour
  reaches pins, borders and docks at once; picked journey stops survive a failed run and turn with the map; a town's picture zooms out for the drawn river where the river hardly showed.
- **A baked atlas belongs to its land** (AK-1: `bake_bridge::field_digest` in the key). Every existing key changed once; old folders stay on disk.
- **Three more things move worlds with no switch, all approved on pictures:** lava domes are at most 300 m high; on a whole-planet map
  distances to water, copper and sea, the tide and the travel cost see across the date line; the platform's maths functions in climate, hydrology, civ and assets are our own,
  so that one seed gives one world on every device (`URBAN_RULES_VERSION` 31).
- **No JS golden has moved.**

**Built, merged and OFF: nothing.** SW-2, SW-3, the own commits of C-4 and C-7, and the switch-on of 2026-12-27 (C-11, C-12, C-13, the lava) switched on the last of them. **Dormant:** the stream power's uplift follows the belt's envelope (`stages::relief::uplift_envelope`, RX-05), only with `stream.uplift` above 0, which is 0 in both defaults.

Since `REFACTOR_PLAN.md` RR-4 (2026-12-29) our own records are the standard (Ruling LE); a golden that only the HTML path needed went with RR-5. Evidence folders are under `cartalith-native/docs/evidence/`. "Verified" names who
checked: an independent verifier, or a merged-tree check: `refactor-merge-verify-2026-12-21/` (on `cbbc4b51`, merged as `4ef9b46b`),
`refactor-merge-verify-2026-12-22/` (on `ca00bbc5`), `refactor-r1.5-merge7-verify-2026-12-23/` (on `59212d4c5`, the first go-live), `refactor-r1.5-merge8-2026-12-23/` (the joining lane's own gates), `refactor-r1.5-merge10-2026-12-23/` (the same, SW-3) and `refactor-r1.5-merge11-2026-12-23/`.

**Gates of the third go-live.** **Full suite on `602401a29` (`refactor-r1.5-merge11-2026-12-23/`): 7,888 passed, 0 failed**, 258 ignored, 90 binaries, doctests 1 passed. **Every other record and the window run are those of `r1.5-merge10` (`d982ea3c3`, `refactor-r1.5-merge10-2026-12-23/`), taken before OG-11d was joined** (which changes labels only; its own lane ran GT-save, GT-func and GT-has on its code, and the lane did not re-take the bench, tile and world records): GT-bench (CPU, GPU, planet), GT-lod, GT-export, GT-info, GT-world and GT-coast recorded, the values in the plan's §2; GT-switch with the nine keys; GT-save on both routes (app route 5 of 5 on the new records); GT-base 12 passed; GT-trace; the three knowledge fixtures made again; clippy capped, no error. In a window on the desktop `_regenflow_probe` (a world made, saved, opened, generated again, another seed, an older project): 105 checks, 0 failed, exit 0. The look's and the windows' second round were walked by their check on desktop, tablet and phone. **Not run on it:** GT-frame (no reference frames since SW-1; RR-2 makes them), GT-deny, GT-lod in three processes, a device, a release build, the sediments' time alone, and any look at a picture on the joined tree (the sheets of C-10 and C-9 were judged by script, and the owner saw them).

**Gates of the fourth go-live and of C-4.** `r1.5-merge13` (`f3581494b`, `refactor-r1.5-merge13-2026-12-24/README.md`): full `par_test` 7,919 passed, 0 failed, 258 ignored, 92 binaries, doctests 1; GT-export, GT-info and GT-world equal to merge10's, GT-lod in one process, GT-save on both routes, GT-has the 8 known, GT-func eight rows added and none changed, clippy nothing on a changed line; windowed drives of the Religions layer, the tick boxes, the New world repairs and the owner's seed 51203. **C-4's switch-on** (`8c8a55665`, `refactor-r1.5-c4-on-2026-12-26/README.md`): full suite **7,928 passed, 0 failed**, 258 ignored, 92 binaries; no gate world draws a belt, so no world value moved (GT-switch one key more, GT-world one line more a route, GT-save's app route 35 bytes longer in `params.json`). **Not run:** GT-frame, GT-lod in three processes, a device, timing; nobody has looked at C-4's switch-on pictures.

**Earlier trees**, for the rows below: `cbbc4b51`, `ca00bbc5`, `559f9f6d`, `184f0044` with `66fb1445e`, `cdfd4f7ad` (7,771 passed) and `98f567cf7`, the first go-live (7,823 passed), and `3125d187f`, the second (7,851 passed). Their gates are in `git show 1f47f6cdf:cartalith-native/docs/STATUS.md` and in the check folders the rows name.

| Step | State | Commits | Evidence folder |
|---|---|---|---|
| R0, census and baselines | done; read-only | `2466cf49`, `a74d4046`, `d8cc235b` | `refactor-r0-2026-12-21/` |
| R1, design, review, causal order, plan | done; plan approved (Ruling LC item 12) | `aed85b8e`, `7133ab5a`, `9cc2a0fd`, `8e8aaaeb` | (root documents) |
| G0-a, switch dump (GT-switch) | built, verified, merged | `a533e315`; merge `887339c1` | `refactor-r2-0-2026-12-21/lane-a/`, `lane-a-verify/` |
| G0-b, per-field world digest (GT-world) | built; verifier: FIX FIRST (a dropped roster carry-over went unseen); fixed; merged and verified on the merged tree | `fe30857b`, fix `fc30f8df` | same |
| G0-c, `stage-trace` feature | built, off by default; verifier: geology fields missing; fixed; merged. Feature-off digests verified on the merged tree | `9cde4a9f`, fixes `fc30f8df`, `74d6e9ce` | same |
| G0-d, save re-save (GT-save) | built, verified, merged. App route last green on the FX-09b, FX-09d and FX-09e builds | `9a5fc40c`; merge `7f62e79a` | `lane-c/`, `lane-c-verify/` |
| G0-e1, `_has` and `#[func]` join (GT-has) | built, verified, merged | `6fd2a9f7`; merge `c61993f7` | `lane-b/`, `lane-b-verify/` |
| G0-e2, `#[func]` shapes (GT-func) | built; verifier: FIX FIRST (three called functions start a job or read files); fixed and re-run by its builder; merged. G0-k reran it. Covers 267 of 929 | `9a5fc40c`, fix `8bb66e40` | `lane-c/`, `lane-c-verify/` |
| G0-f1, frame gate (GT-frame) | built; verifier: FIX FIRST; fixed, 50 self-tests; merged. G0-k reran it | `6d65e925`, `b0ad5ed9`, fix `98c07340`; merge `14a3fa72` | `lane-d/`, `lane-d-verify/` |
| G0-f2, masks | built from 4 or 5 runs a cell; 9 of 18 masked cells hold out of sample and gate pixels, the other 9 only report them (`INFO_CELLS`) | same | same |
| G0-g, export digests (GT-export) | built, verified, merged. Did not cover the live export's lake rule (L-08) until P-2 (2026-12-28, below) | `6fd2a9f7`; merge `c61993f7` | `lane-b/`, `lane-b-verify/` |
| G0-h, info-tile digest (GT-info) | built, verified, merged | same | same |
| G0-i, world40k timing (GT-time) | built, digest verified, merged. One quiet run: 6 362 ms, median of 5 [6 335..6 378], PC | same | same |
| G0-j, layering test (GT-layer) | built, verified, merged; two gaps the verifier found are fixed | `6fd2a9f7`, fix `ef33908b`; merge `a5a8d69b` | same |
| G0-k, every "before" record | **finished 2026-12-28, merged** (`r2-t2f`, `5fa049aca`). T8's verifier confirmed GT-coast, GT-bench, GT-base, GT-lod (three processes), GT-export and GT-info against their records. GT-func, GT-has and GT-save's app route were run on the go-live tree. The shell cells of GT-frame and GT-func are recorded with RR-2 (branch `rr2-records`). The `func_shape` entry in `run_probe.py` is in. The quiet GT-time record is taken (`refactor-r2-t2f-2026-12-28/README.md`): the planet takes 7.77 s today and G0-k's own commit 6.59 s, so 1.2 s is the program (Tectonics +0.6 s, the other terrain stages +0.2, civilisation +0.4); that commit is 0.2 s slower than on 2026-12-21, all in the civilisation, cause not looked for; the other 0.8 to 1.1 s of RR-1's 8.5 to 8.9 s was most likely the lanes beside it (a subtraction). The record for `0c5eb1691`: **7,788 ms, median of 25 [7,601..8,002]**. **The 18 % is covered by Ruling LC item 77:** the moves go on, R3 wins it back, and a step is judged against its own parent | `b95a3331a` | `refactor-r2-t2f-2026-12-28/` |
| T8-a, T8-b, the stage split | built, **verified, merged**: 53 stage calls in `cartalith-engine/src/stages/`, output identical (90 GT-coast digests, both GT-bench arms, 50 random worlds old against new). **The check did not run** GT-save's app route, GT-func or timing (the builder's own timing: not slower), and GT-frame only on 4 cells: 11 of 11 byte frames equal R0's; one on-screen frame differed under load and not in three reruns | `400c13d4` to `35c3167e`; check `efda5f41`; merge `94b3c0b5` | `refactor-t8-2026-12-21/`, `refactor-t8-verify-2026-12-22/` |
| T8-c, the stage graph test | built, **verified, merged** (`tests/stage_graph.rs`, `stage_graph.txt`). The verifier found forms the scan did not see; the C-2 preparation closed most, two are left for C-2 | `5b864d8d` to `e55eb76b`; merge `94b3c0b5` | `refactor-t8c-2026-12-22/`, `refactor-t8-verify-2026-12-22/` |
| FR-1, Fable review 1 (OG-4) | done, read-only: the split is a sound base. Answered: go ahead (Ruling LC item 22) | `25fc68b4`, `da8ad9a4`; merge `0cdc6bbf` | `refactor-t8-fable-review-2026-12-22/` |
| C-1, rock resistance before the relief | built, **verified by reading, merged**; identical, peak memory unchanged | `e804693d`; merge `039f8a10` | `refactor-r1.5-c1-2026-12-22/`, `refactor-r1.5-c2-prep-verify-2026-12-22/` |
| C-2 preparation | built, **verified by reading, merged**: S23 in five stages, order rules, one driver per tail order (`src/tails.rs`), `WorldParams::causal_tail` off everywhere and still today's order. **The verifier built and ran nothing;** the gates above are the builder's. Neither ran GT-save's app route, GT-lod or the progress probes | `8c8f994c` to `184f0044`; check `ec9c99d3`; merge `039f8a10` | `refactor-r1.5-c2-prep-2026-12-22/`, `refactor-r1.5-c2-prep-verify-2026-12-22/` |
| FX-12a to FX-12d, FX-12f, the probe repairs | built, **merged**; every repaired probe and form green twice, 22 of 22 mutants killed, by the builder. No independent check. No product file changed. FX-12e's cells (`fgui2_walk`) were red until FX-12p merged; since then the walk reports 0 issues; the two cells (desktop, tablet) that the exit crash turned red now and then are cured by FX-17 | `4906ceb0`, `60310db1`; merge `90370cd1` | `refactor-r1.5-fx12-probes-2026-12-21/` |
| FX-10c, the list | done, merged; read-only: 79 parity-bound lines and 6 partners to switch. No independent check | `f2399cfb`, `78af8d08`; merge `d49a93a0` | `refactor-r1.5-fx10c-2026-12-22/` |
| FX-12, triage of the red GUI probes | diagnosed, merged; no code changed. Three product defects (OG-1, Ruling LC item 17); the rest are probe, fixture or timing faults; the cause of g2, not found then, is a map fitted while the stale slot is shown (FX-12p-g1 ends it) | `571d8200`, `a7f0c58e`; merge `c096a431` | `refactor-r1.5-fx12-2026-12-21/` |
| R1.5 block C, the shell: FX-03, FX-13 with S-02, S-03, S-04, S-05, FX-12p-e1, -e2, -g1, LC-24a, LC-24b, and the repair of the probes they turn red | built, **verified by an independent check (`r1.5-shell-verify`), approved on pictures where they move one (S-04, Ruling LC item 24; LC-24a, item 25), merged together as `r1.5-shell-verify`** (the check's advice: the probe repairs belong with the lanes, or eight probes and a drive go red). No Rust file changed. The check: all 31 cells of `run_probe.py`'s table pass every check line; S-03's lists equal row for row (597 / 624 / 619); S-04's dock and viewer boxes equal for 467 towns; the check's mutants all killed but one, which the lane's own probe holds (`e2_column_in_dialog`). **Found, not fixed by it:** the Stylus tester's tilt dial still overlaps (e1 is PARTIAL: the Reset button covers 5 % of it at 100 % text, and three text lines run over it at 130 %); S-04 reaches 22 of 208 towns on an island world, among them a walled town, with the frame up to 5.4 times larger; the exit crash is not this lane's (the base tree crashes too, 2 of 10; FX-17 cured it). Colours of pins and "Exist only" were found here and are fixed by FX-16a and FX-16b | `1d3738863`, `88d6767f0`, `5d8d29c7d`, `180ef06b8`, `ee5d066d7`, `74739a353`, `a58622f1f`, `4ebaf37bb`, `c8473f82f`, `c1dfc4097`, `14609ce6e`; check `93e55d0a5`; merge `66fb1445e` | `refactor-r1.5-shell-c-2026-12-22/`, `refactor-r1.5-fx12p-2026-12-22/`, `refactor-r1.5-shell-followup-2026-12-22/`, `refactor-r1.5-shell-verify-2026-12-22/` |
| FX-08a, FX-08b, OG-11a, NQ-5, LC-25, FX-16a, FX-16b: regenerate keeps the user's work, lake fixes, damaged saves, town framing by the drawn river, two shell bugs | built, **verified, merged**, approved where a picture or text was owed (Ruling LC items 22, 26, 33, 40; item 28 asked for the two bug fixes). FX-08a was sent back twice and FX-08b once (six faults, F1 to F6); the last check says MERGE and found one more silent loss, picked journey stops (FX-16f, since mended). **Left, told:** a note on a landmass or province whose shape changed comes off and the list says so; it comes back when the region does (2026-12-27, the row "One seed, one world") | `60b96eb6e`, `d6c0381b7`, `386ccf2b7`; check `fa81587bf`; fixes `fed18b648`, `4fc15fa8d`, `9bd2780d3`, `4277df83a`; check `ac4b99d91`, `8081d6122`; merge `e9351940a` | `refactor-r1.5-fx08a-2026-12-22/`, `refactor-r1.5-fx08b-2026-12-22/`, `refactor-r1.5-shell3-verify-2026-12-22/`, `refactor-r1.5-fx08b-fix-2026-12-22/`, `refactor-r1.5-fx08b-fix-verify-2026-12-22/`, `refactor-r1.5-og11a-2026-12-22/`, `refactor-r1.5-nq5-2026-12-22/`, `refactor-r1.5-drawn-river-2026-12-22/`, `refactor-r1.5-shell-bugs-2026-12-22/` |
| RX-07, RX-08, FU-01: the seam of a planet | built, **verified, merged**, the mudflats' line (`stages::passes::tidal_flats`) included; no switch. A planet cut at another column has the same places and layers bit for bit (`seam_wiring_tests.rs`). Regional maps identical. **More moves than the pictures showed:** on one of eleven planets (seed 66, 1 024 cells, ageing and craters on) places go from 54 to 49 and 40 of 65 roads keep their course; the cause is a copper deposit across the date line (accepted by Ruling LC item 30) | `dd69d7635`, `60f0edbbe`, `3f7b9b08d`; check `3d3998ebe`, `eaf7abe78`; merge `dd58d2be4` | `refactor-r1.5-seam-2026-12-22/`, `refactor-r1.5-seammaths-verify-2026-12-22/` |
| FX-10b, FX-10c: the first half of the maths calls (climate, hydrology, civ, assets) | built, **verified, merged**: 176 calls take `cartalith-jsmath`, with the new `js_pow`, `js_tan`, `js_log2`; no switch, no JS golden moves. 2 of the check's 79 sea lanes take another course; 6 of 132 towns on old imported maps with `urban_snap_inputs` off are laid differently unless frozen. The three knowledge fixtures and the two ignored baselines were taken again once. The second half is FX-10d | `a37a32c80`, `06b0b016a`, `f3dba9d7d`; checks and merge as above | `refactor-r1.5-fx10bc-2026-12-22/`, `refactor-r1.5-seammaths-verify-2026-12-22/` |
| C-5 with NQ-6, volcanoes age by their own years; the dome cap | built, **verified, merged; the 300 m dome cap is live, the ageing on since SW-1**. The check found the cap to be the only thing that moves with the switches off; its two demands before the switch-on (an old project's zoomed tiles follow how its ground was stamped; tests for the wiring) came with SW-1 | `82648ea36`; check `6e0b6931b`; merge `338a5d17b` | `refactor-r1.5-c5-2026-12-22/`, `refactor-r1.5-c5c6-verify-2026-12-22/` |
| C-6b, craters by their own age and setting (variant A) | built, **verified, merged; on since SW-1** | `a66d90fec`; check and merge as above | `refactor-r1.5-c6b-2026-12-22/`, `refactor-r1.5-c5c6-verify-2026-12-22/` |
| C-2, the causal order of the last stages; C-3, its count | built, **verified (SWITCH ON), merged; on since SW-1**. On close maps it made more deep cuts, which LC-31 cures | `71a5cac84`; check `3915cc4b8`; merge `39e5079c4` | `refactor-r1.5-c2-2026-12-22/`, `refactor-r1.5-c2-verify-2026-12-22/` |
| LC-31, how deep rivers cut | built, **verified, approved on its pictures (Ruling LC item 41), merged; it acts only in the causal order, so on since SW-1**. With the switch off nothing changes (90 of 90 GT-coast digests). With it on: cells the carve cuts deeper than 500 m on 18 wide maps: 69 446 in today's order, 388 with it; at 150 km 60 960 and 35 814; no channel ends on dry land. **Not met, told:** closed hollows over 20 m, 2.6 % more than C-2's; four river mouths stay behind a low sill | `cc2a3abd0`, `a8ac2100b`; check `36b40831e`, `2dd841f0b`; merge `39e5079c4` | `refactor-r1.5-lc31-2026-12-22/`, `refactor-r1.5-lc31-verify-2026-12-22/` |
| **SW-1, the switch-on of C-2 with LC-31, C-6b and C-5**; C-2b with it | built, **verified (ready), approved on its seven sheets (Ruling LC item 43), joined with LC-32 and C-8, merged: ON**. With the three forced off the same binary gives every old record. `params::R15_FIXES` holds the load rule; `WorldState::volcanoes_aged` records how the ground was stamped. No ruled bar re-pinned. **Told:** the planner reads too little water on close maps (older than this, a row); the GF-0 bars' harness was broken before it (a row) | `8412edc88` to `805a023f6`; check `9ba3bf708`; join `89e35107b`, `a8ac2b6c5`, `367076b83`; merges `bacd8704d`, `98f567cf7` | `refactor-r1.5-sw1-2026-12-23/`, `refactor-r1.5-sw1-verify-2026-12-23/`, `refactor-r1.5-merge7-verify-2026-12-23/` |
| LC-32, the land fits at the date line | built, **verified twice, approved on its pictures (Ruling LC item 43), merged; on since SW-2** (`gen.seam_fit`). On nine planets the mean step at the line goes from 131 to 698 m down to 14 to 97 m. **Two causes, not the one the plan named:** the crust's noise first, its age second. The check found the river valley, a volcano's far half and an import's arcs still cut; all three mended. With the switch off one thing changes: a volcano that stands over the new edge of a turned planet is known on both sides (0 of 200 ordinary planets) | `0fea6526d` to `fe3d6a9fa`; checks `7d6a9e5f8`, `6220961a9`, `bf62f0431`; merge `e539eadc0` | `refactor-r1.5-lc32-2026-12-23/`, `refactor-r1.5-lc32-verify-2026-12-23/` |
| C-8, the civilisation reads the rock column (RX-04); fault 5b | built, **verified (merge with both switches off), merged; on since SW-3, with the sediment cover** (Ruling LC item 43): the column's inside of continents was granite, so a planet would have lost a quarter to half of its rural people. A civilisation keeps the rock it was placed on (`CivData::rock_column`). Fault 5b's cause: other rock, other runoff, a river one cell further, and the carve after it | `01190c817`, `1f4b64a01`, `e45e4ca6d`; check `f18e3d600`; merge `e539eadc0` | `refactor-r1.5-c8-2026-12-23/`, `refactor-r1.5-c8-verify-2026-12-23/` |
| **SW-2, the switch-on of the date line fix and the open sea**; OG-11b, OG-11c with it | built, **verified (OG-11b/c apart, then the switch-on), approved on its sheets (Ruling LC item 44), merged: ON**. Every region's record is SW-1's to the bit; every planet moved. With both forced off the same binary gives SW-1's records. An opened old project keeps its land, bit for bit. **Told by the check:** ordinary planets move by OG-11 more often than the lane said (9 of 25, at most 102 cells); a second sea that touches the map only at the date line is no longer open | `8238b71c9`, `900b1ff59`; check `c9bcacb14`; switch-on `81e24c2f4`, `618320442`; check `18fce2a5a`; merge `ccb13e7e1` | `refactor-r1.5-og11bc-2026-12-23/`, `refactor-r1.5-og11bc-verify-2026-12-23/`, `refactor-r1.5-seam-on-2026-12-23/`, `refactor-r1.5-seam-on-verify-2026-12-23/` |
| C-10, the continents wear their sediments | built, **checked twice: the first check sent it back to be mended, the recheck says MERGE; approved on its sheets (Ruling LC items 43, 49 and 53), merged; on since SW-3.** The first check found that on forearc hills the bed the erosion met was not the bed the map shows (5 to 85 % of the forearc of regions) and that low arches showed no basement; both mended (now 0 to 1 %; an arch is worn by how far its belt lifted it). Rock shares on 26 worlds: planets 68 % sediments (Earth 71), regions 64 % sediments and 33 crystalline; the belt study's bars on its fifteen worlds: none that held is lost, two that missed now hold. **Missed and told:** bar 3 on two regions (the land's blur in cells, not the rule's: 4.8 and 5.9 points against 4), the median slope over the 26 worlds 0.96 against a bar of 0.97 (0.94 on the five maps of 150 to 400 km), sea level moves on 11 of 26 worlds with belts (centimetres, a metre or so on one 150 km map), planet 24601 feeds 0.76 times the old label's people (bar 0.8; accepted by the coordinator, and not in Ruling LC item 53). **Left, rows:** the erosion knows two beds and the map all; arches can wear 2.5 to 3.9 km of cover; the old rock tint on the drawn map; hard and soft beds in the slopes (GF-9) | `ceae3aa12` to `dde3e743a`; checks `a5cfb51e4`, `96cbef813`, `799ad6230`; merge `1a7f04fb2`, with its check `d982ea3c3` | `refactor-r1.5-c10-2026-12-23/`, `refactor-r1.5-c10-verify-2026-12-23/` |
| C-9, a caldera that collapses below the sea stays there | built, **verified (MERGE; one test gap, closed), approved on its sheets with a limit of 300 m (Ruling LC item 51), merged; on since SW-3.** A floor is a bay where its rim is open and a lake where it is closed, at most 300 m under the sea; a second fault stood behind the coast hold (the collapse took the cone's drop as stamped, so floors lay 5 km under). 12 of 20 worlds have such a floor; 22 of 22 digests with the switch off equal the base; no town in water, no river ends in a hollow. **The row's cause for fjords was wrong, and the check confirms it:** ice takes at most 5 to 8 cells of a world below the sea, so the hold is not what stops a fjord. **Left, rows:** calderas above the sea keep a too large drop; a flooded caldera has no pin and a closed one is drawn in the sea's colours; overlapping volcanoes leave a remnant in S14 | `1a9a92083`, `92be07f08`, `3468edb0f`, `7364cca84`, `75d28dd3b`; check `d529a93d8`; merge `733f8ab51`, with the ruling `14b53e6a7` | `refactor-r1.5-c9-2026-12-23/`, `refactor-r1.5-c9-verify-2026-12-23/` |
| C-4, the hills outside the mountain belts follow the rock | built, **sent back by its first check (a wall along the belts' edge), mended, checked a second time (its surviving mutants have tests now, but the one that moves nothing), approved (Ruling LC items 57 and 58, and item 59 with the larger rises and the rock steps): ON since 2026-12-26** (`gen.relief_reads_rock`, the tenth key of `R15_FIXES`), its own commit | `c858aec9d`; check `3993a4734` | `refactor-r1.5-c4-2026-12-23/`, `refactor-r1.5-c4-verify-2026-12-24/`, `refactor-r1.5-c4-verify2-2026-12-26/`, `refactor-r1.5-c4-on-2026-12-26/` |
| C-7, the young volcanoes after the ice | built, **sent back by its first check (lumps and holes under the highest cones) and by its second (a valley fill that ended in cliffs), mended twice, passed by its third; on since 2026-12-27 (Ruling LC item 60), its switch-on checked on its own** (`volc.young_after_ice`, the eleventh key of `R15_FIXES`) | `d71db464f`; check `5a5d2c687`; its missing test `bc2d343d0` | `refactor-r1.5-c7-2026-12-26/`, `-verify-2026-12-27/`, `-fix-2026-12-27/`, `-fix-verify-2026-12-27/`, `-fix2-2026-12-27/`, `-fix2-verify-2026-12-27/`, `-on-2026-12-27/`, `-on-verify-2026-12-27/` |
| **C-11, C-12, C-13, the lava's course and the lava of every style: the volcanoes' height, towns at craters, the sea's depth** | built, **checked three times (each build, then the groups with a dry run of the switch-on, which found one lake at a living volcano's foot), mended, approved (Ruling LC items 61, 62 and 67 to 72), on since 2026-12-27 on this branch; its switch-on checked 2026-12-28: one bar failed, no lake in a living crater, on 2 of 50 worlds; mended the same day; that mend checked apart and passed on all six points (`refactor-r1.5-volcano-golive-verify-2026-12-28/`, last part).** First mend: with the limit the step that dries a living crater keeps to the crater. Second: a young cone stands on the floor of an old caldera instead of being cut by it, and a living crater closed off under the sea is dried too; 0 lake cells in living craters on 151 worlds. No ruled bar re-pinned | mends `8d95b6a99` and the commit that adds this sentence; checks in the folders | `refactor-r1.5-c11-2026-12-27/`, `refactor-r1.5-sea-depth-2026-12-27/`, `refactor-r1.5-volcano-groups-2026-12-27/`, each with `-verify-`, `refactor-r1.5-volcano-golive-2026-12-27/`, `refactor-r1.5-volcano-golive-verify-2026-12-28/` |
| **SW-3, the switch-on of the sediments, the beds a rebound lifts, calderas below the sea and towns on the world's own rock** (called SW-2 in its commit, in `DECISIONS.md` §7p and in `GENERATION_PARAMETERS.md`) | built by the joining lane, **its own gates, no check apart; approved (Ruling LC items 51, 53 and 54), merged: ON.** `gen.geology_cover`, `gen.rebound_lifts_beds`, `gen.collapse_below_sea`, `civ.rock_column` in `R15_FIXES` (nine keys). With the four forced off the same binary gives FX-10d's values, one by one. Test gaps of the checks closed, each with its mutant red: a supervolcano's floor leaves the coast hold; S4k hands on how far an arch stands, and S14 takes the volcanoes off. **Found together:** a sunken caldera under the cover is andesite on every cell of floor and wall; none came up over a date line on 60 planets; S14 does not take every volcano off whole, so 0.6 % of the cells beside volcanoes name another rock | `975861b36`, `75d28dd3b`; join `0225c17b1`; merges `1a7f04fb2`, `733f8ab51`, `d982ea3c3` | `refactor-r1.5-merge10-2026-12-23/` |
| FX-10d with FX-10e, the maths of the world on our own functions | built, **checked (right in what it does; one line to mend first, mended), approved (Ruling LC items 49 and 52), merged.** 248 calls: terrain 139, erosion 16, engine 10, spatial 13, the card's numbers 4, the app's town sites and river course 20, the town generator 34, and FX-10e's two places (11 and 1). **No platform call is left while a world is made** (30 worlds of 30 and both bench worlds, counted on a test program that carries the C library's functions; today's program makes about 88 million on a planet). The full suite was red on one test: the workspace's own list of crate edges did not know `cartalith-gpu` uses `cartalith-jsmath` (the builder ran 14 crates, not that one). **The builder's "land, rivers, roads: nothing" held on 20 worlds and not on every planet**: one planet in about seven has a river a cell aside. Guard: three ways round it are open (a raw name, an `extern "C"`, a call inside a listed function) | `3b6aaa1ba` to `58a06ef0c`, `bc0a074fc`, `6db408f21`, `200829514`, `6d81d4383`; check `d1cd7212d`, mend `6ab7c4b22`; merges `357c950ec`, `7c3ae8743`, `f18798948` | `refactor-r1.5-fx10d-2026-12-23/`, `refactor-r1.5-fx10d-verify-2026-12-23/` |
| OG-11d, one name for a lake across the date line | built twice. **The first form was turned down by its check** (a user's lake name was lost, or landed on another lake 150 cells away, when a world change was taken back: 12 of 48 runs). **The second form (an edit keeps its origin and is never filed again) was checked: ready to merge, no edit lost and none on another lake;** approved on its picture (Ruling LC item 54), merged. **Left, rows:** (the waiting list, "restore all generated labels" and `reset_lake`'s `same_spot` test were mended at the fourth go-live, row "Small items A"); ranges and rivers had the same two-name fault (mended 2026-12-27, row below); "Center landmasses" renames every generated river | `92b415a8e`, `5605bfcd4`, `1b65f576b`; checks `7e5a5427d`, `5fd455fdf`, `6e86f9d53`; merge `1e275e90d` | `refactor-r1.5-og11d-2026-12-23/`, `refactor-r1.5-og11d-verify-2026-12-23/` |
| Date-line names for ranges, rivers and landmass labels (no plan step) | built, **checked (PASS), merged.** Builder's full suite on `7e4f51b36`: 7,950 passed, 0 failed, 259 ignored. The check: region maps identical to the base, every world gate it ran equal to the record; three mutants survive. **Not run:** a window, export images, GT-save's app route, a device | `34424ebee`, `7e4f51b36`; check `78dd36e95`; comment mended `28fef75ce`; merge `efe57e99c` | `refactor-r1.5-dateline-names-2026-12-27/`, `refactor-r1.5-dateline-names-verify-2026-12-27/` |
| Small shell rows, batch c (no plan step) | built, **checked (pass with notes), merged.** GDScript and one paragraph of `PROVENANCE.md`; no Rust, no generation change. The check's surviving mutant (the exit card's answers hidden, probe green) and the Credits wording are mended. **Not run:** a device, an app build, the Rust tests | `27bf866ee` to `384915437`; check `24c12ee2a`; mend `589f3444f`; merge `391a68b49` | `refactor-r1.5-small-c-2026-12-27/`, `refactor-r1.5-small-c-verify-2026-12-27/` |
| Small shell rows, batch d (no plan step) | built, **checked (pass with notes), the notes mended in a second round, checked again in the join (pass).** GDScript only. A shrunk main window refits the open dialogs, keeps what is being typed and does not remember the cut size. New World keeps its tick boxes across a form change and fits a 340 and a 320 dp phone and a tablet at 150 % from 1 230 px; its Lake water balance box counts over an older project (the mend is `WorldGen::choose_new_world_rule`, of the one-seed lane; this batch's own is out). Names off gets no late labels (this batch's mend; the other lane's is out). Layers' Close is on a phone's screen; the rules note survives Create's auto-populate line; a vertical swipe on the elevation ramp scrolls the sheet; a drag on a phone toggle's gap scrolls. The older red probes `pc6ask`, `vfy_nw32`, `nwsize`, `phoneclose`, `phonescroll` and `newworld_rules` are green; `menuwire` keeps one red on tablet and phone. **Not run:** a device | `e971410d4`, `9c8deb4ae`; check `f550c3995`; check of the join `06ecce357` | `refactor-r1.5-small-d-2026-12-27/`, `refactor-r1.5-small-d-verify-2026-12-27/`, `refactor-r1.5-merge14-verify-2026-12-27/` |
| Rename the world (no plan step; owner request, Ruling LC item 64) | built, **checked in the join (fail on one point: a long name pushed the theme button off a narrow menu bar), mended, checked again (pass; one edge, a character YAML forbids in a name, mended).** A pencil beside the world's name (menu bar; the phone's app-bar pill) and `File ▸ Rename world…`; `WorldGen.set_world_name`. A typed name is kept through save and reopen, Rename all, a same-seed regenerate and a region cut out (`cartalith.world_name_typed`); a new world gets a generated one. The menu bar fits any name (`DccShell._fit_menu_bar`): the name is cut with an ellipsis, then the readouts give way, never a menu, undo, redo, the pencil or the theme button, down to 880x560 units and a tablet at 200 %. A line break becomes a space and a name with nothing visible is refused; `world:` in the Chronos document is quoted; the print title holds all 48 characters. **Left:** other scripts print as `?` | `f67d23cae`; check `06ecce357`; mend `3f0443974`; check `440e9eac6` | `refactor-r1.5-world-name-2026-12-27/`, `refactor-r1.5-merge14-verify-2026-12-27/` |
| One seed, one world; and what a regenerate keeps (no plan step) | built, **checked three times (the last: pass but for one point, a note written while a dial was away could open on another town), that point mended** (fourth round; checked, pass with notes, `f34b412aa`). **On the processor the same seed and settings give the same world** by every route, on any thread count, headless or in a window. Three faults of the shell's routes mended: a New World took over the GPU choice of the project open before it (another land, other towns); the form's Lake water balance was ignored over a project that has it off; Names off let a late label run through. **A note never opens on another place than the one it was written on:** the id of a town that is edited or named by anything (a note, a conflict, a frozen town, a journey) goes only to a place that is the same as every place it has stood at (`regen_keep::match_places`, `PlaceRecord::earlier`); provinces follow by their seat, a landmass keeps its number through a sculpted shore when it is plain which one it is, and what is off waits under its number, also through a recompute. A detached note is always in the waiting list, after a reopen too. 48 random walks through up to five worlds, with notes written, edited and deleted in each and a save between them: none wrong, none unlisted, every home note back (before: 171, 5,333 and 4 off, of 38,925 looks). The two other old reds were outdated expectations; which seven places wait in the old save is pinned. No generation code changed: GT-bench, planet and GT-lod as before. **Joined with `r1.5-merge14`** (the two rows above): of two mends for the balance and for Names off one each is left, and a typed world name and a waiting province come through one save together. Suite before the fourth round: 7,978 passed, 0 failed, 259 ignored | `b67cbadeb`, `063d66d39`, `f052b4b07`, and the commit with this line; checks `984e24df8`, `440e9eac6` | `refactor-r1.5-one-seed-2026-12-27/`, `refactor-r1.5-one-seed-verify-2026-12-27/` |
| **LC-46, the map's look** | built, **approved on its sheets, coast edge included (Ruling LC item 48), verified after the merge (MERGE)**. Screen, tiles, export and 3D agree. **The lane's "6 to 11 % slower" is not confirmed:** 0.4 % by processor time. One fault, now mended: Peak altitude changed without Generate left the old map beside new sea tiles. Tundra on a planet reads 5.1 against its bar of 2.5; the check puts that down to the rivers in the measure (2.7 without them). **Second round** (`ef5f20291`, `7e1579e09`), checked with the windows' (MERGE AFTER, merged): a changed parameter redraws, the coast edge and shades look across the date line; the check found that **58 of 205 parameters redraw the map for nothing** (mended at the fourth go-live, row "Small items A"), and that sky view and cast shadow reach 59 to 74 columns from the edge, not four as the lane's README says (the horizon search; by design) | `c0066d1ac`, `bf052a163`, `b014115e4`, `d82391d87`; merge `ccb13e7e1`; check `dd3acd028`, merged `3125d187f`; second round `ef5f20291`, `7e1579e09`, `08f8fbff5`; check `718bbd177`; merge `c0b940ec7` | `refactor-r1.5-look-2026-12-23/`, `refactor-r1.5-look-verify-2026-12-23/`, `refactor-r1.5-look-2-verify-2026-12-23/` |
| WM-1, window margins | built, **verified, merged**. Its check's six leftovers were mended in a second round (no plan step), **checked with the look's second round: no fault of it is new, no window grows off the screen, and the tablet's `least` leg goes from 27 red to 1**; small older ones stay (rows) | `f0addba9b`; check `4516e5883`; merge `ccb13e7e1`; second round `2da86acb6`; check `718bbd177` | `refactor-r1.5-window-margin-2026-12-23/`, `refactor-r1.5-window-margin-verify-2026-12-23/`, `refactor-r1.5-look-2-verify-2026-12-23/` |
| P-1, the tool that proves a move | **finished, checked and merged**. The first independent check failed it (a constant whose import was lost became a catch-all pattern); the second passed it for T7-a, T1, T2 and T3 and found three holes that blocked T5 (`refactor-p1-verify-2026-12-28/`). Those and the four small ones are mended: the verifier's mutants for them are red, its T3-b and T5 shaped moves green. The last mends had no third check. `cartalith-native/tools/move_check/` compares two commits item by item (tokens, docs, visibility, conditions, and what each name means), test names, and clippy's findings against `tools/clippy_list.tsv`. The twelve mutants of PREP-F §4.3 red; T7-a and T1 rehearsed in a scratch copy, green with their lists, and 13 mutants hidden in them red. What it cannot see is in its README | merge `d9e7b754a` | `refactor-p1-2026-12-28/` |
| **T7-a, `cartalith-civ/src/lib.rs` split** (R2's first step) | **built, checked and merged 2026-12-28** (`refactor-r2-t7a-2026-12-28/check.md`). 31,556 lines are 11,465: the crate root's tests are in `src/tests.rs` (10,710), the journey planner in `src/journey.rs` (9,385), given on by the root under its old names. `move_check` green on all three commits, no item edited. Every engine gate the step names equals RR-1's records (suite 7,712 passed, 0 failed, 259 ignored, the same test names). A changed constant in the moved planner turns `move_check` and two tests red. The window gates ran on the tree that also holds T1 and T9: GT-func and the app save route with the merge, GT-frame after it (passed). `golden_parity_sea_routes.rs` line 14 still places unit tests in `lib.rs` (that folder was another lane's) | `f87bf5df1`, `aad5a4db1`, `90c832c8e` (comments) | `refactor-r2-t7a-2026-12-28/` |
| **X1, exact duplicates become one, dead code goes** | **built, checked (`refactor-r2-x1-2026-12-28/check.md`) and merged 2026-12-28.** One copy each, in `cartalith-terrain`, of the D8 table, the corner sampler (`bil_c`, `sample_arr`), the box blur (`box_h`, `box_v`, `blur_once`) and the simulation's `slope_at`; each held to the bodies it replaced by a test. `box_v` works in bands of 64 rows, so the renderer's exports keep their memory budget. Dead: two tables, five functions, a wrapper, and the eleven `#[func]`s of Q-6. The drawing side's `slope_at`s, the two civilisation passes and every pair of D-9 stay apart, with a comment that says why. No value moved: `move_check` green on each commit, the suite 7,723 passed, 0 failed, 259 ignored, every engine gate equal to RR-1's records on the tree with T2-b in it (GT-coast on the nine alone), the app's own save too; GT-func's record is 8 lines shorter, the lint list one finding. The planet world is not slower (three pairs, medians 9,428 and 9,321 ms, peak memory equal). GT-frame (in the check): 39 of 40 cells, `func_shape` red by the four removed functions. **Not run:** a device | `9edb4d253` to `df08c6241`, nine commits; `2ba8b266c` (comments) | `refactor-r2-x1-2026-12-28/` |
| **T2-b, the civilisation pass takes its progress marks as a hook** | **built, read line by line by the coordinator, merged 2026-12-28**. `compute_civilisation` keeps its signature and hands the pass, now `compute_civilisation_with`, `&gen_watch::mark`; every `log!` stays in `gen_watch`, whose path is the device's log tag. The pass's 1,070 lines are the parent's but for the hook and the 14 marks. The log of one generation and one Recompute is equal but for the times, and a new test hears the fourteen steps in order from that module (two marks swapped, one dropped, or a line logged elsewhere: red). `move_check` green; names, layer, lint, bench (processor and planet), base, world, switch, save and surface equal the records; suite 7,713 passed, 0 failed, 259 ignored. **Not run:** a window, a device. What T2-d has to move with it is listed there; the plan's list missed `barred_sites` and `CONTINENT_MIN_CELLS` | `239e0e91b`, `94d428203` | `refactor-r2-t2b-2026-12-28/` |
| **T2-f, the head of the terrain generation by itself** | **built, checked apart (PASS, `check.md`) and merged 2026-12-28.** `generate_terrain_inner` takes the tail as an argument and a flag, `keep`; `generate_terrain` passes the tail the world asks for with the flag off. With it on, `stages::HandDown` comes back too: `belt_env`, `belt_weight`, `cover`, `held_curve`, `land_curve`, `caldera_floors`. Only the new test asks: the head alone, on a region, a planet and a Classic region, each with a young volcano, equals the world's own run bit for bit; 7 mutants of 7 red. The check's three small findings are closed: `stage_graph.rs::generate_terrain_only_picks_the_tail` holds `generate_terrain` to picking the tail and passing `keep` false (its two mutants red), and what a tile also needs is in `OUTSTANDING_WORK.md`, world-scale terrain. The scan in `stage_graph.rs` unchanged and green; on the tree merged with X1 (`74474537a`) names, layer, trace, lint, bench and world equal the records; every gate it ran equals the records; suite 7,717 passed, 0 failed, 259 ignored; peak memory equal on three worlds. **GT-time, on a quiet PC:** terrain -0.11 %, with the civilisation -0.40 % (a byte-identical copy of the parent: +0.49 and +0.02 %); beside other lanes it had read +4.05 and +3.95 %, over the 3 % stop. **Not run:** a window, a device | `644394b97`, `f0333335e` (a comment) | `refactor-r2-t2f-2026-12-28/` |
| **T2-a, the water classification to `cartalith_civ::water`** | **built, checked apart (PASS, in its README) and merged 2026-12-29.** The one classification that every map path draws and the civilisation layer reads (`water_bodies_floored_balanced` with its helpers, from `render.rs`; `water_bodies_at`, from `sea_live_bridge.rs`) stands below both; the old names give it on, so no caller changed. A verbatim move: `move_check` green on both commits, no rule of the lakes touched (L-05, L-06 and L-07 are not in it). Every engine gate equals RR-1's records. The planet world's processor time is 0.3 % lower; its wall time could not be told from that of an identical copy (+4.3 % against the copy's +6.5 %, on a machine shared with other lanes). Two ceilings of the layering ratchet came down. The check: 35 worlds byte for byte, GT-func equal, 17 GT-frame cells green; two old test gaps in the moved code are in `OUTSTANDING_WORK.md`. **Not run:** the other 22 GT-frame cells, a device | `5bb239b06` (the move), `34e08d9a2` (prose, attributes, ceilings) | `refactor-r2-t2a-2026-12-28/` |
| **H1, one JS min-heap** | **built, checked apart (PASS, in its README) and merged 2026-12-29.** `cartalith_jsmath::JsMinHeap<P, V>` stands for erosion's `MinHeap`, civ's `MinHeap` and `DijkstraHeap` and the town generator's `push` and `pop`: the reference's order between equal priorities, erosion's branch-light sift (Ruling JP), `f32` for the floods and `f64` for the road and town searches as before. The six step costs were not touched. A debug build refuses a NaN priority everywhere. Held to every old body pop for pop on 50 sequences, mostly ties; both tie rules turned over, or the road search narrowed to `f32`: red. Every engine gate equals RR-1's records; suite 7,724 passed, 0 failed, 259 ignored. The planet world takes 11 % less processor time (civilisation stage 15 % less), an identical copy of the parent 0.1 %. The check: 288 sequences per old heap (864,887 pops) without a difference, 9 of 9 mutants red. **Not run:** the other 22 GT-frame cells, a device | `cf83f04f2`, `86b9b2897`, `00d4037a1` | `refactor-r2-h1-2026-12-28/` |
| **T3-0, the seams cut in place** | **built, checked apart (PASS, in its README) and merged 2026-12-29.** Beside `river_stroke.rs` and `export_raster.rs` stand `river_stroke_core.rs` and `export_raster_core.rs`: everything in them without Godot, with its tests and `bake_bridge`'s `human_bytes`, so that T3 moves whole files. 279 items moved and none changed (`move_check`); the `#[func]`s stay where they were. No output byte moved: 76 files written by the live export methods, 491 MB, are equal on the parent and on the step, every engine gate it ran equals the records (GT-coast and GT-deny ran in the check; the card and planet arms of GT-bench and GT-time did not), all 40 screen cells pass (19 at the build, 21 in the check), the suite reads 7,725 passed, 0 failed, 259 ignored; ten mutants show that the tests that read source text still read what they guard. **Not run:** a device. First, a commit of its own: GT-lod reads the tiles on both sides of a planet's seam. X1's check had found it green when `TileFields::new` forgot the world wrap; now 36 of its 324 tiles turn red, and the 288 of before are equal one by one (record `4b3500e86d805ddb`). Left in place: `AtlasFields` (its calls go at T2-d and T2-a) and the composition in `export_render_with` | `875f5a7c3`, `64b91fd1e`, `b01753ea9`, `a966d6710` | `refactor-r2-t3-0-2026-12-28/` |
| Test gaps the checks of T2-a and T3-0 named (no plan step) | **merged 2026-12-29, read by the coordinator; tests and records only.** GT-coast has an arm at the app's own settings (17 lines beside the 90): each of the eleven switches RR-5 removes moves at least one. Held now: the maar rim rule, `view_mesh`'s offset, the river names' share. Not closable by a test: `fans_under` (no export reads its answer, a painted export takes its fans from the paint source; keep or drop the input before T3-d) and the playa-mask order (shows from about a million cells) | `33fe69a59`, `5ad4f4466`, `9355fdf25`, `554a084bd`, `ff5eeb13b` | `refactor-r2-gaps-2026-12-29/` |
| **T3-a, the crate `cartalith-render`** | **built, checked apart (PASS, in its README; 40 of 40 screen cells) and merged 2026-12-29.** The renderer and its looks, the icon packs with the imported colours, the gamut proof and the print sheet, the volcano look, the export writers and the export options stand in a crate without Godot; `cartalith-godot`'s `lib.rs` passes the old names on, so no caller changed. A verbatim move: ten pure renames, `move_check` green on all five move and prose commits. The renderer's tests went along and link the crate, so 61 tests that ran in two programs run in one; `paint_preview_cost` waits for T5-c and `colour_import_tests` stayed. GT-lod's tiles are not slower across the border (median of 30 views -1.6 %, an identical copy of the parent +2.2 %). 17 gates equal the records. The `par` and `gold` records were taken again by the check (`71f6bd0ea`): 7,439 passed, 0 failed, against 7,500 on the parent, the second copies gone, by name none lost. 76 live exports, 491 MB, are equal byte for byte; All 40 screen cells pass (21 at the build, 19 in the check). **Not run:** a device | `5e85497be`, `0410b87f0`, `7afa36dc0`, `5d01b5937`, `72578552d`, `753770345`; merge of RR-4 `3c44192c5` | `refactor-r2-t3a-2026-12-29/` |
| **T3-b, rivers, sampling and shading in `cartalith-render`** | **built, checked (PASS) and merged 2026-12-29 (`evidence/refactor-r2-join1-2026-12-29/`).** The river family with `valley_shade`, the drawn water's point test with its two switches (`town_water_core`), the two render curves (`way_render`) and `sample_bridge.rs` (`sample`) left `cartalith-godot`, which passes the old names on. A verbatim move: `move_check` green on all five move and prose commits, no `#[func]` moved. `cartalith-engine` and `cartalith-climate` are normal dependencies of the crate now, as the target graph has them. Fifteen tests that ran in two programs run in one. 17 gates equal their records, `par` and `gold` (7,428 passed, 0 failed) are recorded anew by name; 76 live exports are equal byte for byte; 18 of 40 screen cells ran, all pass. GT-lod's tiles in release: median 0.0 %, an identical copy of the parent +3.2 %; measured again on a quiet machine after the join, **+1.3 %** in 28 of 30 views (about 0.1 ms a tile), the copy 0.0 %. **Not run:** 22 cells, a device. Two tests of `sample` that name `journey_bridge` stay until T5-d. Open, and older than the step: no test sees `town_water_core`'s shore field lose the forced lakes. | `58118ddec`, `665ee1958`, `eb9794043`, `352cdf6e0`, `7b050c146` | `refactor-r2-t3b-2026-12-29/` |
| **T2-c, `CivData` and what belongs to it to cartalith-civ** | **built, checked apart (PASS, in its README) and merged 2026-12-29.** The civilisation layer as the app holds it, with its four impl blocks and what a rebuild takes and gives, stands in `cartalith_civ::pipeline`; the faction roster and the place editor's rows in `cartalith_civ::faction_roster`; the rules by which a same-seed regenerate and a recompute keep the user's places, regions, roads and lanes in `cartalith_civ::regen_keep`. cartalith-godot passes the names on. 264 items moved, 4 of them with one path changed by hand (`move_check` green on every commit); 76 tests went along. Every engine gate it ran equals the records, 16 GT-frame cells pass. The planet world is not slower (+0.8 % processor time, an identical copy +0.6 %); the territory wash was about 15 % slower in a debug build and is not any more (`#[inline]`). Mutants: 13, all caught, five of them only by the four tests this step adds. **Not run:** a device; GT-base, GT-coast, GT-info and the planet bench on the last two commits (two `#[inline]` and tests); the other GT-frame cells | `cc149371e`, `47e2607de`, `3e9fb6e4a`, `64a991f39`, `5cf2d43f4`, `18887857e`, `918ae7576` | `refactor-r2-t2c-2026-12-29/README.md` |
| **T2-d, the civilisation pass to cartalith-civ** | **built, checked (PASS) and merged 2026-12-29 (`evidence/refactor-r2-join1-2026-12-29/`).** `compute_civilisation_with`, its 29 helpers and constants and `CivData`'s operations without the Territory tool stand in `cartalith_civ::pipeline`, the military reading (`MilWorld`, `CivView`, the garrison and institution rules) in `cartalith_civ::pipeline::mil_world`. In cartalith-godot stay the wrapper with the log marks (D-7), the seven functions that take `CivTools` (T5-b) and the `#[func]`s; it passes the old names on. `move_check` is green on every move commit (8 items edited by hand, paths only); 36 tests went along, none lost. One new crate edge, civ to climate, for the currents and the wind. Every engine gate equals its record, the full suite has 7,443 passed and 0 failed, 17 GT-frame cells pass. Not slower: in 15 paired turns the civilisation stage of the planet world is -0.4 % (a copy of the parent -0.8 %), processor time +0.0 %; a first run had +1.3 % and did not repeat. Mutants: 16, twelve caught; the four others survive on the parent too. **Not run:** a device; the other GT-frame cells | `4f27329fa`, `99c70c025`, `1768dc168`, `d79b873ec`, `69fe7369e`, `6781338fe`, `04bb137a4` | `refactor-r2-t2d-2026-12-29/README.md` |
| **T3-c, the zoom tiles to cartalith-render** | **checked (PASS) and merged 2026-12-29.** `lod_bridge`, `lod_worker` and `info_tile` stand in `cartalith-render`, with the harnesses of GT-lod and GT-info (whose `-p` changed) and the world they read; `cartalith-godot` passes the old names on. The six files moved byte for byte, `move_check` is green on every commit, no `#[func]` moved. Cut first, in place: the detail statistic (`tile_detail`), `render::session_npr`, the test volcano over the date line, and the trace name of the tile jobs, written out so that a trace file reads as before. 97 tests change program, none lost. Every engine gate equals its record (GT-lod in three processes, GT-info both digests), the full suite has 7,383 passed and 0 failed; 15 screen cells ran, eleven pass, the four `regenflow` cells differ in their saves by RR-5's 34 keys alone. Tile times in release: 0.0 % against the parent (an identical copy 0.0 %), so T3-b's small loss stays (+1.8 % against `1a72dfa8b`); debug 4.2 % faster. Mutants: 13, eight caught, the other five survive on the parent too. `_d6async_probe`, `_infotiles_probe` and `_glaciallodkey_probe` are red, on the parent alike. **Not run:** 25 screen cells, a device | `2ffcddc97`, `61f0dd1e1`, `29672e009`, `f7b2c4ae3` | `refactor-r2-t3c-2026-12-29/` |
| **T3-d, the export's Godot-free code to cartalith-render** | **checked (PASS) and merged 2026-12-30.** `export_session` and `export_raster_core` stand in `cartalith-render` byte for byte, `AtlasFields` whole beside them (`atlas_fields`), with GT-export's harness, whose `-p` changed; `export_raster.rs` keeps its 18 `#[func]`s. `tiff` and `jpeg-encoder` left `cartalith-godot`, and layering rule 7 (only the renderer depends on the export codecs) is enforced; the layering scan names every file it must find. The live exports of parent and step are equal byte for byte: 76 files of T3-0's set, 17 new ones (16384 px in five bands, a planet over its seam, Cancel, paths that cannot be written) and the six of the shell's own export with labels. Every engine gate equals its record, GT-export all three digests, the full suite has 7,386 passed and 0 failed (three more, the older-land warning's); nine screen cells pass. Export times in release: about 1 % slower than the parent (an identical copy 0 %); peak memory the same. Mutants: ten at the seams, seven caught, the other three survive on the parent too; three broken scans of the layering test, all caught. The check: 294 own live exports and the shell's own equal, every gate OK, six more screen cells; six of its mutants (tile order and manifest, a session's size, the stroke law, two atlas maps) pass the unit tests on both sides and show only in live exports. **Not run:** 25 screen cells, a device | `0e6f5a239`, `fdee4c4cc`, `3b25e3c2d`, `dc72eea97`, `aae558ceb`, `482d1e65e`, `762131587` | `refactor-r2-t3d-2026-12-29/` |
| **T3-f, the tests that run twice** | **merged 2026-12-30, read by the coordinator; nothing to check apart, since no code moved.** Counted again on the tree of T3-d: **48 names still run twice** (`paint_bridge` 42, `knowledge_service` 5, `substrate` 1), all from modules that stand in `cartalith-godot` until T5-c, T5-e and T4; no `#[path]` include could go. Of the 124 counted on 2026-12-28, 76 (the renderer's and the river modules') now run once, in `cartalith-render`, since T3-a and T3-b; none is lost. One test header corrected (`params_it`) | `cartalith-native/docs/evidence/refactor-r2-t3f-2026-12-30/README.md` |
| **FR-2, Fable review 2** (the midpoint of R2) | **done 2026-12-30, read-only; its facts checked (`CHECK.md`) and worked into `REFACTOR_PLAN.md`.** What stands is sound. No row of T5 as planned moved 91 fields of the middle of `WorldGen`, so T5-a is now three steps (T5-a0 the crate, T5-a1 those fields, T5-a2 the helpers they free), and five tests are due before the steps that need them (PT-1 to PT-5). The owner answered its D1: T5-2 is the small version (Ruling LC item 79). D2 to D5 follow its advice unless the owner says otherwise. The check corrected what three moving rows wait for, added two start values and put T6's direct engine calls at 56 | `refactor-fr2-2026-12-30/` |
| **PT-1, PT-2, PT-4, PT-5, the safety tests before T5** (no plan step) | **built and merged 2026-12-30 (`r2-pt`), read by the coordinator, not checked apart; tests, probes and gates only, no product code.** The four `regenflow` cells are recorded again (`C:/cw/rr_ref/gui3`, `frame_gate.py --ref` twice) with a script's proof of what differs from `gui2`; `rr_gates.py populated` builds the populated project (now every document slot and the kinds added since G0-d) on two builds and compares the saves through an open, a save and a Generate with the keep (3 to 5 s); `rr_gates.py keep` runs the undo, keep and colour-paint probes and `_undokinds_probe.gd` as a gate. Every mutant listed in the README is red. Three faults found, filed in `OUTSTANDING_WORK.md` (a save can lose the asset library's record; the village undo renumbers roads; a save carries a timing). **Not run:** a device | branch `r2-pt` | `refactor-r2-pt-2026-12-30/` |
| **The asset library's record survives an open and a save** (no plan step; the user's data) | **built 2026-12-30 (`r2-assetrec`), checked twice (FAIL each time), mended after the second check, that last change read by the coordinator, and merged.** A save wrote the device's library as the project's record, so every item whose picture is not on the device lost its record at the next save, and with none there the whole `library/assets.json` went. The open project's own record is now kept beside the library (`cartalith_assets::held_record`) and laid over it at every save; the user's edits and deletions since the open count. A project whose pictures are all here is saved as before, byte for byte. Also mended: an imported heightmap world took the outgoing project's unknown files along. No format change. **The check's two faults, mended:** a missing picture that the user brings back is that item for good, so deleting, replacing, renaming or moving it counts; and one picture is one record, also when it was renamed or moved while the project was closed (the device's library remembers what each picture was called: `LibraryItem::former`, in its own store only). A new world no longer gets a project's empty slots and collections. A record of another version that this build cannot read is kept, and the save says once that the user's own pictures are not in it. 111 mutants red, 7,418 passed and 0 failed. **The second check's fault, mended:** a custom slot renamed while the project was closed and then changed with it open has its pictures again. Its other finding is a stated limit: a record without a key can be taken for another picture of the device that has or had its name. Limits and two questions for the owner in the README. **Not run:** a device | branch `r2-assetrec` | `refactor-r2-assetrec-2026-12-30/` |
| **An open leaves no empty slots in the device's asset library, and a card before a map is replaced** (Ruling LC items 80 and 81; no plan step) | **built 2026-12-30 (`r2-cards`); checked: item 81 PASS, item 80 FAIL (a collection of the user's own could be lost), mended after the check (what the user touches is no longer lent, slot and places alike: `AssetDB::keep_slot`); that mend read by the coordinator, and merged.** (80) What a project brings that holds no picture here, its empty slots with their tags and rules and their places in collections, is in the library while the project is open, so that the user can fill it, and is never stored on the device (`AssetDB::own`, `world_art::let_go`); a slot that gets a picture or that the user changes becomes the device's own. A save still writes the project's record whole. Empty slots that older opens left stay. (81) Generate over a cut-out region or an imported picture asks first, "Replace this map?", with item 78's card, one card also when the land is older too (`regenerate_plan`'s `replaces`, `regenerate_cards.gd::warning`); every way to a Generate passes it. New World's Create is as it was. Held by eight Rust tests (one of them 50 random walks), the `populated` gate and the drive of item 78 with a new step (red on the parent on three forms), 34 mutants; the gates are green, full suite 7,426 passed, 0 failed. The `regenflow` cell differs from its record by the line number of a forced panic, which the parent has too. **Not run:** a device | branch `r2-cards` | `refactor-r2-cards-2026-12-30/` |
| **T5-a0, the crate `cartalith-app`** | **built, checked (PASS) and merged 2026-12-30.** Three modules without Godot: `session` with `WorldSession`, a plain struct that is empty until T5-a1 and stands as the field `s` on `WorldGen`; `platform` (free space on a volume, memory in use, each with its code per system); `new_world` (the New World preview's request, the named worlds' knobs). It depends on `cartalith-engine` only. A verbatim move, `move_check` green on every commit; `lib.rs`'s ceiling fell from 3829 to 3356. The start values' test (PT-3) stands beside the struct and does not compile when a field has no line in it. No behaviour change: gates and screen cells in the README. With it a dry run of T5-a1 on three fields: `DRY_RUN_T5A1.md`. **The check:** an own token comparison, 53 preview requests and the system figures equal in the app, gates green with 7,395 passed and 0 failed, three screen cells; old test gaps and one stale comment filed | `refactor-r2-t5a0-2026-12-30/` |
| Small left-overs of the refactor (no plan step) | **built and merged 2026-12-29, read by the coordinator; no behaviour change.** Gone: `busy_overlay.gd::_tier` and `::_engine_kind`, `pen_link.gd::_name`, `DccWidgets.stage_category`; `markdown_editor.gd::note_link` stays (its probe tests it). `_exportoptions_probe`'s two size checks expect the plate frame (mutant red). H1's two doc sentences are mended. `_busysync_probe` is red before and after alike. No Rust test run. Evidence `evidence/refactor-r2-small1-2026-12-29/` |
| An older project is warned before its first Generate (Ruling LC item 78, no plan step) | **checked (PASS) and merged 2026-12-29 (`r2-warn`).** A project opened from a save whose land lacks `substrate.sea_floor_settled` (every release save up to v.26.12.24), or holds a removed land rule as off, reads on the card Generate shows: "Generate makes new land by today's rules, so the land will change. Cancel keeps the open map as it is." Where nothing else would ask, a card of its own (`rules_question.rs::RulesAge::land_is_older`, `regenerate_plan`'s `older_land`, `regenerate_cards.gd::ask`). The land box's sentence no longer says the box decides the land. With it, what RR-5's check left to mend, but `npr.lava_course`'s test. **At the merge:** `layering.rs`'s pin of `rules_question.rs` goes from 368 to 459 | `refactor-r2-warn-2026-12-29/` |
| The zoom tiles' three old faults (found by T3-c's check; no plan step) | **built, checked by another agent (PASS) and merged 2026-12-30 (`r2-tilefix`)** (200 random moves on five set-ups against a parent build, real panics, ten gates, eight screen cells; README, "Independent check"). It found the cause of the one frame that differs, an old fault left open: with EF-9 off, a late unwanted tile (`_drain_lod_tiles`) switches the whole view's blend until the next move, up to 114 of 255. Panning back no longer draws parked tiles again: `viewport_host.gd::_update_lod` takes them back before it parks others. 32 trips there and back: 1,609 tiles drawn anew before, 1,000 after (EF-9 off: 613 and 278); the cache still holds 35 at most. A change of look clears the 3D view's waiting tiles too (`WorkerState::forget_tiles`; provoked in the app: 4 stale tiles each time, now none). A tile job that panics gives its place back and is not run again under the same snapshot (`Place`, `spawn_job`). Eight new tests close these and the six old gaps (28 mutants, all caught; 50 runs). `_d6async_probe`, `_glaciallodkey_probe` and `_infotiles_probe` are green, the last two corrected, no threshold changed. The settled picture is the same: GT-lod in three processes and GT-info equal their records, 11 of 12 screen cells pass against RR-2's reference; the twelfth (`regenflow_shots`) differs by what was merged since and equals the parent build. Ten gates of ten; full suite 7,394 passed, 0 failed. **Not run:** the other 28 screen cells, a device | `bc7929d9f`, `041f2b189`, `c5314c76c`, `a8183eb97` | `refactor-r2-tilefix-2026-12-29/` |
| The R2 preparation and its Fable review (no plan step) | done, read-only; answered by Ruling LC item 50 and worked into the plan. 14 of 40 steps still true, 26 needed new text | `3fc0226d0`, `f717182c9`; merge `4c3b89fec` | `refactor-r2-prep-2026-12-23/` |
| AK-1, the atlas key follows the land; RX-05; RX-06 (OG-8) | built, **verified, merged**. RX-05 is dormant. RX-06 measured: the early sea-level estimates lie within 0.05 % of the final level; no change | `90d20f905`, `e7f7a3276`, `113b67d14`; check `bcf5ee3ff`; merge `84f830fef` | `refactor-r1.5-ak1-2026-12-23/`, `refactor-r1.5-ak1-verify-2026-12-23/` |
| FX-17, the crash while the app closes | built, **verified, merged**: 0 crashes in 107 closes against 12 in 110, the exported release app included. Windows only; Linux and Android were not looked at for the same fault. The window close that did nothing was Godot's, under an exclusive dialog; cured by the next row | `a0bacee04`, `d0fc257bf`; check and merge `c5bb7b95e` | `refactor-r1.5-exit-crash-2026-12-22/`, `refactor-r1.5-exit-crash-verify-2026-12-23/` |
| The title bar's x always gets an answer (no plan step; found by FX-17) | built, **checked twice (the first cure made a worse fault: typing after a save became commands), merged**. With it: the project's picture is taken without dialogs, and the asset library is written out at File > Close project | `fdd14aa49` to `5d4e022e5`; checks `0c23e2618`, `5609bf3f9` | `refactor-r1.5-close-button-2026-12-23/`, `refactor-r1.5-close-button-verify-2026-12-23/` |
| FX-08c, the waiting list beside the map | built, **checked (nine faults, all mended), approved (Ruling LC item 43), merged** | `196ecbb88`, `7d6f77725`, `9cc754c25` to `dcaf6dc2b`, `0caab9429`; checks `6e9e13adc`, `2ad1b449d` | `refactor-r1.5-fx08c-2026-12-22/`, `refactor-r1.5-fx08c-verify-2026-12-23/`, `refactor-r1.5-shell-merge-2026-12-23/` |
| FX-16c to FX-16f, FX-17b, the shell finds | built, **verified (no fault), merged**. A colour tick at 2 048 x 1 536: 75 to 77 ms before, 29 ms after | `1612e7b18`, `fe2a4cff5`, `66816c2d9`, `41cd556bd`, `1c53e777e`; check `6780af9cc` | `refactor-r1.5-shell-finds-2026-12-22/`, `refactor-r1.5-shell-finds-verify-2026-12-23/` |
| LC-42, the app's texts and dead controls | built, **checked three times (two rounds sent back), approved on the short list (Ruling LC item 43), merged**. `tests/gui_text_words.rs` and `_guitext_probe` hold the word list | `4180750a4` to `b3086737e`; checks `0c7e28430`, `f8990ede2`, `f2c98867a` | `gui-text-audit-2026-12-22/`, `refactor-r1.5-gui-texts-2026-12-23/`, `refactor-r1.5-gui-texts-verify-2026-12-23/`, `refactor-r1.5-shell-merge-texts-2026-12-23/` |
| Four small shell items (no plan step; Ruling LC items 43 and 45): a pop-out's x, GT-frame's ROUNDING, Search, the icons | built, **verified, merged** | `1ef6fc7b8`, `f50b34b85`, `f9ee3d31c`, `bbfc053ee`; check `7844cae79`; merge `98f567cf7` | `refactor-r1.5-shell-small-2026-12-23/`, `refactor-r1.5-merge7-verify-2026-12-23/` |
| Small items A (no plan step): needless redraws, the waiting list for lake edits, a `reset_lake` test | built, merged (`r1.5-merge12`); checked in the merge12 window check. Over 209 parameters the draw key moved with no picture change 59 times before and once after (`passes.glacial_snowline`, a row). A flooded caldera's pin was left out: it needs a new rule | `6a88906af`, `5e0e0d525`, `162ffd923`; merge `2f5635447` | `refactor-r1.5-small-a-2026-12-24/`, `refactor-r1.5-merge12-2026-12-24/window-check/` |
| Small items B (no plan step): five gaps in tests and probes (the zero platform maths calls guard `no_platform_maths.rs`, the damaged-saves probe, four probe gaps, `exit_check` with `library_pin_condition.rs`, the `gf0_bars` replay) | built, merged (tests and probes only). The guard is Windows only and does not reach the civ layer assembled in `cartalith-godot`; `GF0_TODAY=1` still fails | `21dc1ebee`, `69e2a1026`, `2d9c920fb`, `7ca6df684`, `3d4b06e27`, `7e50df3ab`; merge `42517ce27` | `refactor-r1.5-small-b-2026-12-24/` |
| The New world window and the palette switch (no plan step; owner's fault) | built, merged. The window check before build 24-001 found two faults on tablet and phone (cut at a tablet's UI 150 %; stuck icon colours after a switch), mended on `r1.5-newworld-look-2` and re-probed by merge13. Left: a tablet at UI 200 % (rows) | `8d4e2ddbc`, `30c1f3e06`, `9320dbfb2`, `c81561362`, `d7e3d0952`, `cfe304f72`, `529164c02`; merges `3b72e3ce5`, `1e1af8ea9` | `refactor-r1.5-newworld-look-2026-12-24/`, `refactor-r1.5-merge12-2026-12-24/window-check/` |
| Tick boxes at Generate (no plan step; Ruling LC items 55 and 57) | built, **checked (MERGE AFTER, faults mended), approved, merged**. The owner's seed 51203 asks only the borders box and ticked gives curved province lines | `3b080f966`; check `a57ea535e`; mend `821ed21d7`, `8f6dfd872`, `7d0bd3dec`; merge `a0719a330` | `refactor-r1.5-province-lines-2026-12-24/`, `refactor-r1.5-province-lines-verify-2026-12-24/` |
| The Religions layer (no plan step; Ruling LC items 56 and 57) | built, approved, **checked at merge13** (0 failed in every case), merged; the row is called Religions | `da17a92f7`, `182d694bb`, `aec196c72`, `7e74aeb22`; merge `c349c9333`; name `2af6eeeb3` | `refactor-r1.5-religion-layer-2026-12-24/`, `refactor-r1.5-merge13-2026-12-24/` |
| The world look study (no plan step) | done; evidence only, no product code. Answered by Ruling LC items 46 and 47; the build is LC-46 | `bf2de7f42`, `b037dba5a`, `24748f43b`; merge `12dbceb69` | `world-look-study-2026-12-23/` |
| FX-01, clippy completes as configured | built, merged, verified on the merged tree | `7f8b95cc`; merge `8c1a4036` | `refactor-merge-verify-2026-12-21/` |
| FX-04, one `exclude_filter` on both presets | built, merged (`export_presets.cfg`). The `.pck` of v.26.12.23-001 was listed (Ruling LC item 10): no `_*`, `tools/` or `addons/` entry | `a038e996` | none |
| FX-07, stale example digest | done, merged (document only) | `f17cc9b7` | none |
| FX-09b, FX-09d, FX-09e, crate upgrades | built, merged, verified on the merged tree. `cargo deny`: 16 advisories and 4 yanked at R0, 12 and 0 after these; FX-09a and FX-09c cleared the 12 | `1dd68d7e`, `116edb2f`, `c8d810cb` | `refactor-merge-verify-2026-12-21/` |
| FX-06, panics in `#[func]` bodies | built, merged, verified on the merged tree (`ca00bbc5`). The 16 census bodies cannot panic from GDScript (each keeps its proof in a comment); the one reachable site, `export_print_sheet`, now refuses a wrong type | `9ae80b58`, `578f7bd7`, `ea9cfc7a`; merge `ab45e717` | `refactor-r1.5-fx06-2026-12-21/`, `refactor-merge-verify-2026-12-22/` |
| FX-15a to FX-15d, shell GDScript against Rust | measured, merged, verified on the merged tree (`ca00bbc5`). No caller switched. a equal; b differs in HSL on greys (one 8-bit level at most); c one pin-glyph decision on 34 fill colours; d equal on Windows x86-64, **arm64 not run** (OG-9 open) | `20746223`, `7178409d`, `5e5f3496`, `14fd9bbc`; merge `ca00bbc5` | `refactor-r1.5-fx15-2026-12-21/`, `refactor-merge-verify-2026-12-22/` |
| FX-09a, FX-09c, zip 9.9.0 and zstd 0.14.4 | built, verified by an independent verifier, merged. `cargo deny check`: `advisories ok`, 0 advisories. Saves re-save byte-equal on both routes; five damaged or odd shapes read differently (`SAVEFILE_COMPAT.md` §3.4). `exportdialog` was not run on the phone form | `f045f6dd`, `1cc51945`; merge `db421d24` | `refactor-r1.5-fx09-2026-12-21/`, `refactor-r1.5-fx09-verify-2026-12-22/` |
| C-6a, the crater calibration sheet (OG-3) | done, merged; no code. Approved by the owner 2026-12-22 (Ruling LC item 20); its constants replaced by variant A (item 34) in C-6b | `09c95ea7`; merge `04a52157` | `refactor-r1.5-c6a-2026-12-21/` |
| FX-10a, which std `hypot` and `exp` lines are parity-bound | done, merged; read-only list, no code changed. 297 lines: 58 std calls and 7 `sqrt` spellings to switch, with 7 paired port-only lines; the rest stay. No independent check | `9a38ebdd`; merge `712b7e63` | `refactor-r1.5-fx10a-2026-12-21/` |
| Duplicate audit (Ruling LC items 15, 16) | done, read-only: 85 rows, 24 true, 29 separate, 32 near | `8d651a2f`, `4d053a8b`; merge `0d2915b7` | `refactor-dup-audit-2026-12-21/` |
| Fable review of the near-duplicates (OG-11) | done, read-only; answered by Ruling LC item 18. Fixes: the second table | `a2778ae9`, `8807923c`; merge `45a63329` | same, `FABLE_REVIEW.md` |

**How many steps, 2026-12-30 (the merge of `r2-t5a0`): 141 steps, 123 merged, 18 open; T5-a1 is built, not checked and not merged (`refactor-r2-t5a0-2026-12-30/BRIEF_T5A1.md`).** Basis: a step is a table row in `REFACTOR_PLAN.md` §3.1 to §3.7 that is
neither an owner-gate row (OG-2, OG-3, "OG-3 answer") nor withdrawn (FX-05, T2-e, T3-e, T5-f): 148 rows less 7. S1 is one row and both its parts are merged.
The tick boxes, the Religions layer, the New world repairs and the small items of the fourth go-live are not plan steps and are not counted.
The total went from 139 to 141 on 2026-12-30: FR-2 split T5-a into T5-a0, T5-a1 and T5-a2.

| | Steps | Which |
|---|---|---|
| **Merged** | **123** | R2-0 13 (all); T8 4 (T8-a, T8-b, T8-c, FR-1); block A 6; block B 16 (all); block C 23 (all but FX-15b'); block D 34 (all); RR 8 (all: P-1, P-2, P-3, RR-1 to RR-5); R2 19 (T7-a, T1 with T1-b, T9, T2-b, X1, T2-f, T2-a, H1, T3-0, T3-a, T2-c, T2-d, T3-b, S1, T3-c, T3-d, T3-f, FR-2, T5-a0) |
| **Open** | **18** | Block C 1 (FX-15b'); R2 10 (T4, T5-a1, T5-a2, T5-b to T5-e, T6, M1, T5-2); R3 3; R4 4 (R4-4: the builds are made in `C:/cw/c6b`, whose template is 4.8; the main checkout still reads 4.7.2) |

123 + 18 = 141. The last world change (`r1.5-volcano-groups`) is merged (`ef3f0e3cb`), so RR and R2 may go on (Ruling LC item 50).
RR and the first ten R2 steps were re-read at `0025ffd60` with a builder brief each: `refactor-rr-prep-2026-12-27/`.

- **Never to be merged:** `r1.5-c2-on`, `r1.5-c5-on` and `r1.5-c6b-on`; SW-1 took their code by hand.
- **Withdrawn:** FX-05 (Ruling LC item 15). **No drawing step for rivers** (Ruling LC items 39 and 41).
- **Found by the lanes, not fixed anywhere:** `OUTSTANDING_WORK.md`, "Small finds of the refactor's lanes".
- **Known limits of the gates:** `REFACTOR_PLAN.md` §2, and each lane's README.
- **Small layout faults of the shell mended** (2026-12-27, GDScript only): Generation rules' Close stays inside the window, the status bar inside a tablet at UI scale 125 and 150 % (`dcc_shell.gd::_fit_status_row`), the phone's sheet headers are 44 dp, the Stylus tester's dial lies under no readout, and the waiting list keeps its place across a change of form (`right_dock.gd::_hold_waiting_top`). Evidence `evidence/refactor-r1.5-gui-small-2026-12-27/`.
- **No category widens its dock, and the tick boxes can be seen** (2026-12-27, GDScript only): a column's slider name gives way (`DccWidgets.slider`), the tablet's Religion chips and label rows fit, and the export dialog's and travel library's boxes are `DccWidgets.tick_box`'s. Evidence `evidence/refactor-r1.5-gui-small-2026-12-27/`.
- **A phone's tick boxes keep one size, and the Stylus tester's pressure bar is off the text** (2026-12-28, GDScript only): `DccWidgets.phone_switch` scales from the box's own source icon (it multiplied the last result and could run the app out of memory), `StylusTester.bar_rect` sits in the column's margin on a phone, and a `DccTheme.rule` hairline no longer stops a swipe. Probes that were red before the lane are mended or given a row. Evidence `evidence/refactor-r1.5-gui-small-2026-12-27/`, "Round 2".
- **A dock keeps its scroll over a resize, and the pen link's Status row says why it is grey** (2026-12-28, GDScript only): `dcc_shell.gd::_hold_dock_scrolls` takes each dock's scroll before a new size is laid out and writes it back until something else scrolls the dock; the Status row is a `menus.gd::_readout`. `_pc8planner`, `_popcard`, `_popout_roster` and `_popout` probes are green again (window count through `_probe_kit.gd::native_windows`). Evidence `evidence/refactor-r1.5-gui-small2-2026-12-28/`.
- **A change of drawing keeps the view** (2026-12-28, GDScript only): `viewport_host.gd::refresh` frames the map only for a new `EngineBridge.world_epoch`; a style, look, ramp, paint, undo or recompute redraws the deep-zoom tiles at the view as it stands (`_redraw_at_view`). `_viewkeep_probe.gd`, three forms. Evidence `evidence/refactor-r1.5-gui-small3-2026-12-28/`.
- **Center landmasses frames the map again, and a map pin keeps its body at deep zoom** (2026-12-28, GDScript only): `app.gd::_do_center_landmasses` fits the 2D view after a turn; `pin_marker.gd::draw` fills the teardrop in its own unit frame (in map coordinates it could fail to triangulate, and then drew no fill). Probes `_zoomhud`, `_stylepresets`, `_plateframe`, `_ap5` and `_lookreset` were stale and are mended; `_ap5`'s phone fit diff stays red (`OUTSTANDING_WORK.md`). Same evidence folder.
- **The phone's Journeys door scrolls with CIVIL's categories, and pack symbols stop at the map's edge** (2026-12-28): `dcc_shell.gd::_ensure_dom_rows` puts the door first inside the dock's scroller (the category list 108 to 160 dp, the sheet unchanged); `map_overlay.gd::_rebuild_feature_icons` clips the feature symbols to the map, so none draws on the plate frame, and on a Whole-world map draws the part past the date line on the other side (`feature_icon_draw_list` returns `wrap_x`). `_ms3_probe.gd`, `_packclip_probe.gd`. Evidence `evidence/refactor-r1.5-gui-small4-2026-12-28/`.
- **Each domain keeps its own dock scroll for the session** (2026-12-28, gui-small5): `dcc_shell.gd::_domain_scroll`, on the left dock, the phone's sheet and the right dock, on all three forms. A domain opened for the first time starts at the top, one returned to stands where it was left, and a new world, an opened or a closed project starts every domain at the top (`forget_domain_scrolls`). The write waits for the panels to be laid out: writing it in the frame of the swap left the scroller's range on the old content. `_domscroll_probe` 41 / 41 / 38 on desktop, tablet and phone (26, 26 and 23 of them fail on the old shell), four mutants red. `_ap5_probe` is 12 of 12 on the three forms (its edge widths are now measured across the rim, and the phone's fit check is placement only); `_plateframe_probe`'s one tablet red was a real clip of a pin head after zooming out (the next entry). Evidence in the follow-up section of `evidence/refactor-r1.5-gui-small4-2026-12-28/README.md`.
- **A pin near the top edge keeps its head at every zoom** (2026-12-28, gui-small6): `map_overlay.gd::_lay_plate_scissor`, called by `_draw` and now by `view_changed`, so the scissor's pin-head allowance follows the zoom. `_plateframe_probe` passes on desktop, tablet and phone; without the new call the tablet's first-row pin is cut again (64 of 76 px). No measurable cost on the zoom or pan path (2 us a call).
- **RR-2 recorded: the GUI reference of the clean-up** (2026-12-28, branch `rr2-records`, on `f057cf090`): 40 cells, two full passes and 15 cells a third time; frames in `C:/cw/rr_ref/gui` (outside git, pinned by a manifest), masks, check lines and the list of report-only cells in `evidence/refactor-rr-2026-12-28/gui/`. Pass B against A: every cell passes; a changed panel colour in the shell fails it. **Every cell gates its check lines, but only 8 of the 23 cells with pixel frames gate their pixels**; the other 15 are report only, each with its reason. Its GT-func list is RR-1's, byte for byte bar line ends; GT-has the 8 known. The rerun closes the owed check of the frame gate; it is not a second reading of that code. **Recorded a second time the same day, into `C:/cw/rr_ref/gui2`, which is the reference now** (the first, `gui`, is untouched): the probes wait for the picture (`_probe_kit.gd::Kit.steady`: the app's own settled signals, and a fixed text over times, clock, port and memory readouts, whose values the gate therefore no longer sees), 16 cells were recorded again, and frames taken in motion report only. **18 of the 23 cells with frames gate their pixels** (were 8); `ctxphone` (the phone sheet rests at 1 062 or 1 063 px), `regenflow` x3 and `regenflow_shots` report only. The pinned GT-func table there is step X1's (RR-1's less eight lines). A changed panel colour is red against it.
- **22 unused functions of the shell are gone** (2026-12-28, R2 step S1-a1, branch `r2-s1a1`, GDScript only, no behaviour changed): `pin_marker.gd::fan_lifts`, `llm_assistant_window.gd::_entity_fields`, `colour_paint_tool.gd::_simplify`, `dcc_settings.gd::all_roots` and `::pressure_mapping_text`, `DccWidgets.stale_mark`, `llm_profile_switch.gd::selected_id`, `markdown_editor.gd::insert_note_link`, `workspace.gd::_not_built`, `map_overlay.gd::set_selected_label` and `::get_overlay_adjust`, `adjust_panel.gd::current_layer`, `busy_overlay.gd::message_tier`, `::solid_extent` and `::engine_kind`, `context_card.gd::in_submenu`, `info_tiles.gd::tile_at`, `pen_link.gd::device_name`, `phone_menu.gd::peek_grab_rect`, `right_dock.gd::note_dirty`, `view3d_quadtree.gd::node_cap` and `::patch_triangles`. Each name was searched again in every tracked text file, and as a name built from parts; only comments named them, and those are mended. **Left without a reader, not removed:** `busy_overlay.gd::_tier` and `::_engine_kind`, `pen_link.gd::_name` (written, never read), `markdown_editor.gd::note_link` (only `_mdedit_probe.gd` calls it). Checks: a parse check of the 19 touched scripts and `app.gd` (red when a removed function is still called), the tests that read the shell's source, and twelve probe cells of `run_probe.py`, parent against step: 11 pass, and the 3D cell's red frames are printed times and tiles still landing, seen without the step too. The full suite was not run (no Rust changed). Evidence `evidence/refactor-r2-s1a1-2026-12-28/`.
- **Ten exact duplicates of the shell are one each** (2026-12-29, R2 step S1-a2, branch `r2-s1a2`, GDScript only; checked (PASS) and merged): `DccWidgets.ignore_mouse`, `::padded` and `::popup_full`, `DccBrowseDialog.overwrite_guard`, `DccTheme.field_h`, `Workspace.category_expander` and `::engine_busy`, `CommandIndex._gather_menu_buttons`, `EngineBridge.ramp_metres`, `DccUnits.pyramid_tiles`. One commit a family, 176 lines fewer. `RightDock._write_layers` and `RenderWorkspace._apply_layer_stack` were on the list and stay two: their warnings differ. Proof, lookalikes left apart and what was not run: `evidence/refactor-r2-s1a2-2026-12-29/`.
- **RR-2 rehearsed, not recorded** (2026-12-28): all 36 cells of `tools/run_probe.py` ran (63 minutes of window time a pass), 33 green; `_func_shape_list.txt` gained the row for `choose_new_world_rule`. The gate tools are mended for the recording (same day): saves compared member by member, `newworld_sync` gates, five probes added (40 cells, about 54 minutes a pass), readings that differ between runs replaced; the recording itself is not made. The one real fault it found is mended: on a phone at its own density the waiting list's rows now become pressable in 3D (`view3d.gd::card_rect_changed`). Evidence `evidence/refactor-rr2-dry-2026-12-28/`; the rows are in `OUTSTANDING_WORK.md`, "Small finds of the refactor's lanes".

**R2, step T1 with T1-b (2026-12-28, branch `r2-t1`).** The app's parameter table stands in the engine: `cartalith_engine::params`
(`crates/cartalith-engine/src/params.rs`, by `git mv`), and `cartalith-godot` keeps `use cartalith_engine::params;`, so every
`crate::params::` path still works. The nine programs that compiled the file by `#[path]` (seven test programs, two examples)
link it instead; `layering.rs` pins 13 includes, from 18, and none of them reaches into another crate any more. `with_call_args` and `reference_grid_h` followed into the same module
(T1-b); `lib.rs` imports them, so none of their users changed. The independent check passed it; its points are mended (`evidence/refactor-r2-t1-2026-12-28/`,
`check.md` and the README's last sections): the test that keeps `causal_tail` out of the stages pins the table's lines and skips no file, and the
floor of `reference_grid_h` and the zero test of `with_call_args` have a guard each.

**R2, step T9 (2026-12-28, branch `r2-t1`).** No crate depends on one above it, not even in its tests: `cartalith-gpu` lost its
dev-dependencies on the engine and on civ. `tests/affordance.rs` and the two graphics-card examples are `cartalith-civ`'s, and the one test
of `multi_gpu.rs` that generates a world is `cartalith-engine/tests/integrated_gpu_8192.rs`. `layering.rs` rule 3 has no exception any more.
Checked with T1. That test finds the integrated card by its printed name; `multi_gpu.rs::the_integrated_card_prints_its_name` pins it, and the test is red on such a card under another name.

**The screen gate of T7-a, S1-a1, T1 and T9, RR-3, and two late checks (2026-12-28, branch `r2-frame-t1`).** **GT-frame:** **passed** against RR-2's reference with `--rust-step`, one build of `01e230240` (library sha256 `a5fd74a6db76`): 40 cells, 367 frames and saves, 5 888 check lines, 0 cells failed, no rerun needed. Report-only cells show differences outside their masks (not judged); their images are in `C:/cw/t8-gt/diff`, for the owner because S1-a1 touched the shell. Log and summary: `evidence/refactor-r2-t1-2026-12-28/gt-frame-run.log`, `gt-frame.txt`.
**RR-3:** `evidence/refactor-rr-2026-12-28/README.md` is now the one page a builder copies every gate from, engine and screens, with what each does not see; RR-1's own account is `RR-1.md` beside it.
**Check of `33b59214a`** (four mutants of its own on a copy of `move_check`, three probes of the `surface` comparison): a tuple or named field made wider is red. **Green, so not seen:** a `use` widened to `pub(crate) use`; `#[macro_use]` put on a `mod` line; a `//` comment that moved to another item (the last is documented). A `surface.list` line covers everything under its path, and `moved c::f => d::f` hides the loss of `c::f` when `d::f` already stood there with the same shape. Not mended.
**Check of the mend `570e55720`** (one mutant): `the_tail_switch_is_read_once` cuts a line at its first `//`, also inside a string, so `let _u = "//"; let _x = p.causal_tail;` in a stage stays green (without the string it is red). Contrived; not mended.

**RR-4, our own standard in place of the HTML's (2026-12-28; checked, two lost protections mended, checked again (PASS, `check.md`), merged 2026-12-29; evidence `evidence/refactor-rr4-2026-12-28/`).**
Tests and records only, no product code. The 621 golden tests are sorted by what the app does with their code (`sorting.tsv`): 571 keep their
numbers as our own record, 45 test code the app runs with other settings, 5 go with RR-5 and are marked. Two records at `params::defaults` run in
the ordinary suite: `stage_reference_app.txt` (nine worlds, every stage, every field) and `civ_record_app.txt` (the civilisation layer, three
worlds). The civ goldens no longer generate any part of their world, so none reads a switch that RR-5 takes out. 310 tests of one shape are 81
tables; the suite is 7,490 passed, 0 failed, 259 ignored (was 7,716). 33 mutants against the old tests and the
new ones: 24 caught by both, 5 only by the new, none only by the old, 4 by neither (`mutants.tsv`; the README says why). With RR-5's switches on in the
HTML's own settings, none of the 113 civ, render and record tests that stay goes red. Found on the way: two rules of the village seeding (a road's reach, the step onto the map's river)
move no village on 72 worlds; the row is in `OUTSTANDING_WORK.md`. The independent check (`check.md`, 2026-12-29) found two protections lost: the
save table could not see two switches that are swapped, and the test that a region never reaches round itself was marked to go with RR-5. Both are
mended, with five rows for faults no test caught; 20 mutants are red (`mutants_mend.tsv`). With X1 and T2-f merged in, the
suite is 7,499 passed, 0 failed, 259 ignored.

**RR-5, the HTML path is out (2026-12-29; merged; suite 7,397 passed, 0 failed, 226 ignored; checked apart: PASS, with texts and test bars to mend, `OUTSTANDING_WORK.md`; evidence `evidence/refactor-rr5-2026-12-29/`).**
The generator has one path, the app's: 34 hidden switches, the HTML's order of the last stages and what only they reached are gone, about 3,500 lines of product code
and 10,600 in all, with the tests that needed them. No world at the app's settings moved: nine worlds of every stage, GT-coast's 17 lines and the other
engine records are equal but for what a removed switch or its product had written there (the README lists every line). Old saves open as before (eight compared with the parent, a save that carries a removed
key tested); generated again they take today's land. The tick-box question for an old project names fewer rules, and is not asked where only removed
ones were old. Gates, mutants and what a bar now reads are in the README.

**RR-1, the engine records of the clean-up: taken (2026-12-28, branch `rr1-records`; evidence `evidence/refactor-rr-2026-12-28/RR-1.md`; the builder's page is `README.md` beside it).** Every engine gate of `REFACTOR_PLAN.md` §2 ran twice with equal values (GT-base's two differences were a seconds figure and print order), and from here R2 is compared with `records/` there, by `tools/rr_gates.py <run folder> <gate>...` (new; it compares the values, which `gate_check.py` does not). Suite: 7,712 passed, 0 failed, 259 ignored, 61 binaries. `tools/clippy_list.tsv` written again (1,055 findings to 1,050, none new). No product code changed. **Found:** GT-coast's 90 digests did not move since 2026-12-23 because its harness holds C-4, C-7, the height limit, the lava's course and the sea depth off, so it does not see them; the planet's generation took 8.5 to 8.9 s against 6.36 s on 2026-12-21, on a PC where another lane ran windows at times, so it is not a proven-quiet record. **Not taken here:** GT-frame (RR-2).

**Two holes of the move proof closed (2026-12-28, branch `rr-surface-gate`; checked apart the same day, below; in `r2-t1`).** The check of T7-a found that a `mod` made `pub` (908 new public paths), a private item made `pub` and a lost `//` line all passed `move_check` green. All three are red until the step's list names them with a reason (`wider`, `mod -`/`mod +`, `comment-gone`; self-tests red before), and the lists of T7-a, T1, T1-b and T9 are written up to it. `tools/rr_gates.py` has a gate `surface`: the public surface of the 20 library crates by rustdoc JSON, `--parent` against the tree, with a list for what a step moves; 24 s warm, 78 s cold (`REFACTOR_PLAN.md` §2; blind spots in `evidence/refactor-p1-2026-12-28/README.md`). Its list for T1/T1-b/T9 is `evidence/refactor-r2-t1-2026-12-28/surface.list`.

**P-2 and P-3, two of RR's proof tools: finished and checked (2026-12-28, branch `rr-p2-p3-gates`, merged in `74e6ea24d`).** The first independent check (`evidence/refactor-p2-p3-verify-2026-12-28/`) failed three points; the recheck of the mend passed all three and named smaller gaps, closed by the last commit below, which has had no check of its own. Evidence `cartalith-native/docs/evidence/refactor-p2-p3-2026-12-28/`.

- **P-2, test files only.** `export_digest::with_ctx` draws as the live export does: lakes with the floor, the kept maar lakes and the water balance, the volcano colours and lava attached, the appearance carrying the world's facts. GT-export and GT-info read a second world (seed 71077345: a young cone, lava, a crater lake). GT-export `82f074e56500130f` > `b3f946c6e31d7eb8` and `7ce07033861fa30c`; GT-info `6a1dcb2133c099f2` unchanged and `f98fd61616075ed9`. The four clippy warnings of the gate files are fixed.
- **P-3.** `tools/gate_check.py` refuses an empty or shorter gate output; `run_probe.py` records the `.dll`'s sha256 and `frame_gate.py --rust-step` demands two different ones; GT-android (`cargo ndk ... check`) is in the gate table; `cartalith_engine::APP_VERSION` replaces the five `env!("CARGO_PKG_VERSION")` sites of `cartalith-godot`, the text unchanged. P-1 (`tools/move_check/`) is another lane's. On both together: the two crates' tests (2881 passed, 0 failed), GT-layer, GT-lod, GT-bench processor and GT-save (both routes) green; the full suite not run.
- **The mend (2026-12-28, tests and tools only; evidence README, "After the independent check").** GT-export now draws as the app exports (session NPR, painted river, valley shading, no save flag; a second world at seed 1 with an acid crater lake): `b068ddb301d8e8a7` and `aff8e4ee53fe0682` over 15 artifacts each (the values above for GT-export are superseded). GT-lod draws the river and the valley: `63f56503fe5b8124`. GT-info's young world `48d99273bbd7034f`, its gate world unchanged. `gate_check.py run` runs a gate and checks it in one command; `run_probe.py` refuses a library older than its source. The composition in the export test is a copy of `export_render_with`'s, not a call: a shared function is left to T3-0.
- **The gaps the recheck named, closed (2026-12-28, tests and tools only; evidence README, "After the recheck").** GT-export adds delta fans and a planet (wrapped) world: `f6dac009c2e44602`, `0ef0dc37d036bde2`, `fb343df8d21a5e29`. GT-lod adds the grid raster of the local-contrast band, delta fans and a young-volcano world seen on an acid lake: `cc9cbd4d43d24963`. `run_probe.py` exits 0 only for a PASS and refuses a library of another tree; `gate_check.py` without `run` warns that it judges age by file time. Not gated: asset packs, painted cells, colour paint, forced lakes (`OUTSTANDING_WORK.md`).

### CB-8's foreland keeps sloping away: tried and REVERTED (2026-12-21)

**Reverted the same day** (owner, "Revert it, build"; Ruling LA (at)): the Opus check found straight escarpments up to 347 m and 45° parallel rivers where carried cuts meet. The code is `680d50f6`'s again; the moat at the foot stands (`POST_REFACTOR_DECISIONS.md` item 5). The text below records what was tried.

Evidence: `cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/README.md`, section 17. Owner: "Fix it, then
build" (section 16's finding). Default behaviour, no switch (Ruling LA (ar)); CB-8 runs only under `tect.belt_causal`, so
no JS golden moves.
- `belt::dissect::slope_away` (in `erode`, after D10's floor, before `edges`): past the toe each ground cell is cut at least
  its inward 8-neighbour's cut less any drop the ground already had from it, capped at `LET_DOWN_M_PER_KM` (30 m/km) times
  the distance left to 20 km, never under `min(input, floor)`. `DissectInputs` gains `m_per_unit`.
- Toe-side cells 0-2 km out rising away from the belt: 800 km 71077345 53.6 % to 8.8 % (pre-CB-8 11.1 %); 3 200 km 12345
  32.1 % to 8.9 % (2.9 %). 2-5 km: 27.7 to 14.9 % (13.5) and 21.7 to 10.2 % (7.1). The 10-20 km band rises where the
  carried cut lets down: 52.8 to 64.9 % (45.0) and 50.8 to 51.6 % (37.3).
- Toe step over 50 m 6.3 to 3.6 % and 18.2 to 8.4 %; median -9.2 m and -19.1 m (the toe side lower, as before CB-8).
  0 far-field and 0 sea cells moved; the edge's rim unchanged. Step at the 20 km line p99 10.2 m and 37.5 m (the cap's last
  cell, about the ground's own p90 neighbour step there). Lakes: 800 km 1 334 to 1 596 (toe band 28 to 28); 3 200 km 41 283
  to 38 933 (toe band 3 004 to 2 502). Cost +0.2 % and +0.6 %.
- `coast_detail`: 9 of 27 digests move (every `c9`); `k1` and `f1` hold. Tests: `the_foreland_keeps_sloping_away` (new), a
  moat check in `the_carving_fades_out_past_the_toe`; 6 new named mutants red, 17 of 17 with section 15's.
- `par_test.py` after the rebase: 7 609 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed).
- **Opus check, 2026-12-21 (README section 18): the numbers reproduce, the pass is deterministic (1 thread and the pool
  give byte-identical worlds), cost +0.5 % and +0.2 %; three test gaps closed (`the_carried_cut_runs_outward_only`). Not
  release-ready as it stands:** the max over the inward 8-neighbours spreads a deep cut in 45-degree cones, and where cones
  meet it leaves straight, grid-aligned escarpments (800 km: 471 neighbour pairs over 100 m, max 347 m), which the finished
  world keeps; on one crop the main river and its tributaries now run straight and parallel at 45 degrees for about 50 km. A weighted mean in place of the max brings the
  moat back (0-2 km rising 43.8 %). The rise past 15 km (47.4 % of cells rising over 10 m/km on 800 km) is real but shows
  no line. Owner's call: build with it, revert `ae0bfd11`, or a design round.

### CB-8's toe and the map's edge: the carving fades out instead of stopping (2026-12-21)

Evidence: `cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/README.md`, section 15. Owner: "Fix both now"
(the two seams in section 14 of the same README). This is default behaviour with no switch (Ruling LA (ar)). CB-8 runs
only under `tect.belt_causal`, which is on in the app since CB-9 and off in `WorldParams::defaults`, so no JS golden moves.
- `belt::dissect::fade` is now D12's zone fall times a toe fall: `1 - smoothstep(0, FADE_KM, d)` from the cells with
  `E` over `E_TOE_M`. D1's ground is every cell with a share, at or over the sea. Before, `E` over 10 m was the gate.
- On the edge rows and columns, the creep reads a rim cell over the sea that has a share as the cell itself (open). After
  the run, `dissect::edges` gives each such rim cell its inward neighbour's cut. A world map's side columns are not
  edges. A rim cell with no share is held, so the Python pins stay exact.
- Measured on the shipping `c0+sh+rk` arm. The finished-world toe step went from a median of 65.7 m (p99 757 m, 56 % of
  pairs over 50 m) to -0.2 m (245 m, 6 %) on 800 km 71077345. On 3 200 km 12345 it went from 53.2 m (1 559 m, 51 %) to
  -1.4 m (739 m, 18 %), which is within the ground's own neighbour steps at 1.5625 km cells. The relief-stage rim went
  from a p99 of 1 441 m and 1 352 m over its neighbour to 30.1 m and 63.7 m, the steps before CB-8.
- Still true after the change:
  - 0 cells moved 20 km or more from every zone, and 0 sea cells moved.
  - Generation time is within about 5 % (three paired runs).
  - Lake cells rose 14 % and 3.5 %. That decision is parked until after the refactor.
- `coast_detail`: 9 of 27 digests move (every `c9` line), and every `k1` and `f1` line holds.
- Tests: `the_carving_fades_out_past_the_toe`, `the_maps_edge_takes_its_inward_neighbours_cut`, `the_maps_edge_is_open`,
  and a re-cut `it_moves_only_its_ground`. The fade test also pins the toe's fall. 11 named mutants are red.
  `par_test.py`: 7 608 passed, 0 failed, 232 ignored, 81 binaries.
- **Opus check (2026-12-21, on `d6bcc1c4`; evidence README section 16): verified, land with notes.** Section 15's table
  re-derived from two harness builds, identical; the pre-CB-8 fields byte-identical; 0 far-field and 0 sea cells moved; no
  step at the toe fall's 20 km line (p99 0.22 m and 2.72 m); the rim's step is its pre-CB-8 one, the share of rim cells the
  water leaves by is kept (62.6 % against 62.9 %, 49.1 % against 49.1 %), more rivers reach the edge (99 to 120, 22 to 31), no
  two-row ledge; a world map's seam columns are carved as any column (world40k 31337). Three of nine verifier mutants
  survived (the open rim's row clause, a share cut-off inside the fall, an edge raised to the floor); the tests now cover
  them (a turned ramp, columns 16-27 move, an edge under the floor held), all red. Tests only, no behaviour change.
  `par_test.py`: 7 608 passed, 0 failed, 232 ignored, 81 binaries. **Listed for the owner:** past the toe the foreland now
  tilts back toward the mountains in a band (toe-side cells 0-2 km out that rise away from the belt: 53.6 % against 11.1 %
  before CB-8 on 800 km, 32.1 % against 2.9 % on 3 200 km), and the toe band's lakes rise 2 293 to 3 004 cells on 3 200 km.

### The grey bar on 4242's volcano: craters clamp only what they touch (2026-12-21)

Evidence `cartalith-native/docs/evidence/volcano-bar-4242-2026-12-21/README.md` ("The fix"). Owner: "Fix the grey bar";
"Shouldn't be behind a switch, default behaviour" (so no §7p switch: a disclosed change, and a saved world regenerates
with it).
- `cartalith_terrain::stamp_one_crater` takes `soft_top`; the engine passes `tect.orogen_relief`, the volcano stamps'
  own condition. On: clamp only cells with `t < 1.25`, only at 0; `soft_ceiling` owns the top. Off (every JS golden):
  the reference's square-window clamp, unchanged.
- Seed 4242, Earth-like, 800 km: the crater window's 1 150 cells at exactly 1.0 and its 58-row wall are gone (0 and 0);
  frames before and after opened.
- `coast_detail` digests: 7 of 27 move (4242 at 800 and 3 200 km, every arm; 71077345 `k1` at 3 200 km); world40k and
  12345 hold. Test `crater_soft_top_keeps_the_ground_it_never_touched`, mutant `if soft_top {` -> `if false {` red.

### Ruling LA (ao): high basins inside belts, measured, not built (2026-12-20)

Evidence `cartalith-native/docs/evidence/cb6-belt-basins-2026-12-20/README.md`. Nothing is committed to the engine.
- A CB-6 change that keeps stage 3's large, deep, non-foreland basins (`hooks.patch`) leaves 42 at 3 200 km at 75 lake
  cells and takes 31337 from 1 799 to 1 335.
- 42's 207 cells without `fill_own` are the foreland moat: keeping the moat gives 212.
- The kept high basins are drained later by the integrated drainage and carve, CB-8, the late breach, stream power and
  the glacial pass.
- The owner's question is in `OUTSTANDING_WORK.md` (climate and heights row).

### CB-9's lakes: the levelling keeps the belt's basins (Ruling LA (an), 2026-12-20)

Evidence `cartalith-native/docs/evidence/cb9-belt-effects-2026-12-20/README.md` (harness `measure_cb9_belt_effects`).

- **Built, behind `tect.belt_causal` (off in the app until CB-9):** the substrate's levelling reads Ruling II's basins on
  the ground with the belt's envelope joined (`hypsometry::remap_land_heights_on`, `level_land`'s `basin_ref`), and
  remaps each basin cell against its overflow point's ground (`spill_pour_and_basin_weight`), so with the envelope
  joined again an upland hollow the envelope rims keeps its depth. The first build (`ee86f99b`) counted the envelope's
  step at the overflow twice (its verifier: a 140 m basin left 205 m deep; on 71077345 mostly new lakes, 1 252 of the
  3 823 unlevelled lake cells kept); fixed the same day. 71077345 at 800 km, 2 048 cells: 3 110 lake cells in 20 lakes,
  **1 326 of the 3 823 unlevelled lake cells kept** (the rest traced 2026-12-21, evidence section 4: the levelling keeps
  their basin, 87 % of them deep in both arms after it; CB-8 and the late breach then keep a different, slightly smaller
  set of hollows in both arms, 2 588 against 2 457 deep cells on the final field, and the lake balance grows the
  difference to 3 823 against 3 110 lake cells; temperature is not it; no small fix, owner options in section 4), median 827 m, frozen land
  6.64 %. The nine KW (d) worlds at 384 cells: within 2 lake cells of the first build, medians 441-903 m, frozen within
  0.04 point. Every other world passes no reference and is bit for bit as before. Tests
  `a_basin_of_the_reference_keeps_its_depth`, `an_envelope_step_at_the_overflow_is_not_counted_twice` and the engine's
  `the_substrate_levelling_keeps_the_basins_the_envelope_rims` (the call site), three mutants red alone. Verified
  2026-12-21 on `75d5ef06` (overflow tracking, ties, edges, wrap; `SUBSTRATE_OWN_BASINS` exists only under `cfg(test)`;
  715 against 581 reproduced; the `pour[j] = j as u32` mutant red alone).
- **Found, not defects:** 71077345's 445 lake cells with the belts off sat behind the old stamped ridge, a dam one or two
  cells wide; the causal belt drains that plain. 4242 at 1 600 km's frozen land (7.9 to 1.0 % at 384 cells) is the
  levelling of a belt at about 20 degrees, Earth-like, and reverses at 2 048 cells (1.70 to 2.29 %). The rest of the
  remap's lake loss is Ruling II's lowland effect, smaller under CB-9 than with the belts off.
- **Owner's call:** CB-6's `fill_own` drains every belt-owned basin, dry endorheic ones included.

### Ruling LA (a): the plate frame outside the world (2026-12-20)

The plate frame is drawn **outside** the world and covers no cell (owner, Ruling LA (a)). Every in-map render is now the
border-0 path (`render.rs`: `apply_border`, `border_cover`, `border_cover_f` and their fades removed); the frame is
`render::plate_frame_rect`, drawn by `viewport_host.gd`'s `_frame_layer` as four strips around the map
(`WorldGen.plate_frame_images`, `get_plate_margin_cells`) and written around an export's map by `render::PlateFrame`
(streamed, session and monolithic), so an export is the map plus `margin_px` on each side (53 at 2 048 wide) and its map
pixels equal the border-0 export's. `MapOverlay._interior_rect` is the whole map (no inset, no clip); reset covers the
plate; the print sheet's scale is measured across the map. Seed 483920's town #0 at (8, 49) has its pin, click and plan
on desktop and the phone form (`_plateframe_probe.gd`, mutants `cover` and `paper` red; `_rivertown_probe.gd`'s
`_under_frame` is now a check). Default-look render goldens re-baselined, old values at each pin; `js_reference` and every
border-0 column unmoved; world digests identical on three seeds. Unmasked tile-edge differences are filed in
`OUTSTANDING_WORK.md`. Evidence: `cartalith-native/docs/evidence/plate-frame-outside-2026-12-20/`.

### Probes under Godot 4.8: finger pairs (2026-12-20)

- **Done.** 54 `_*_probe.gd` scenes now send a finger the way the engine does (`Input::_parse_input_event_impl`): the mouse twin
  stamped `device = InputEvent.DEVICE_ID_EMULATION` first, then the `InputEventScreenTouch` or `ScreenDrag`. 39 had the touch before
  the twin or an unstamped twin and were reordered in place (`_cl11`, `_ms2` to `_ms11`, `_sh`, `_edfc`, `_announdo`, `_view3d_light`
  and the rest of the list in the evidence README); 15 pushed the stamped twin alone and now call `godot-project/_finger_helper.gd`
  `push_twin` (`_ve0`, `_ve2`, `_ve4` to `_ve7`, `_ve9b`, `_ve10`, `_cmp`, `_notefolder`, `_pc5note`, `_vfolder`, `_lmkind`,
  `_coachtip`, `_pinpalette_touch`); `_gestclass_probe.gd` sends fingers instead of a bare mouse; `_view3d_light_probe.gd` sends the
  touch alone on touch forms (the engine makes the twin; its extra hand-made mouse pressed twice).
- **Measured** (phone form `--vp 1080x2340 --density 2.8125 --force-touch`, Godot 4.8, DLL from this tree; before = a copy of the
  project before the edits). The probes that ran short now run: `_ve8` 52 checks with 3 red became 87 green, `_ve4` 4 of 79, `_ve5`
  3 of 90, `_ve2` 25 of 93, `_ve0` 5 of 52, `_ve6` 20 (timed out) of 70, `_ve10` 49 with 15 red became 52 green, `_ve7` 44 with 37 red
  became green, `_cmp` 4 of 32, `_pc5note` 10 of 116, `_lmkind` 23 with 8 red became 27 green, `_pinpalette_touch` 30 with 8 red became 40
  green, `_edfc` 154 with 5 red became 185 green, `_announdo` 147 with 34 red became 179 with 4 red, `_gestclass` 2 red became 0. Every
  other edited probe has the same count and the same reds before and after; desktop is unchanged (the desktop branch of each edit is
  untouched; the red desktop legs were re-run before and match). Per probe: `evidence/probe-touch-pairs-2026-12-20/README.md`.
- **Mutants.** `_finger_helper.gd::push_twin` with its touch half removed (the old `_mouse`) turns `_ve4` red at 4 checks (was 79) and
  `_ve5` red at 3 (was 90); the old order is the "before" run of `_edfc` (5 red). No app code changed.
- **Not done.** The 18 `tools/*_drive.gd`; `_icontouchresize_probe.gd` (edited, parse-checked, not run: it needs a reference asset pack);
  about 80 probes that push a bare device-0 mouse on a touch form (right for a plain Button; wrong only where a scroller or swipe is the
  check). Reds the longer runs now show are in `OUTSTANDING_WORK.md`.

### Raw line breaks in string literals, the timeline slider, two probes (2026-12-20)

- **Done** (the verifier's finding on `bfc5d5bd`; items 1 to 4 of the old OUTSTANDING row). (1) **`vault_window.gd::_open_compare`** split on a real line break typed inside the string (`3ad51623`); the repository stores LF, a Windows or Android checkout makes it CR LF, nothing split and the compare showed one line. It now uses the `"\n"` escape. A scan of every non-probe `.gd` under `godot-project/` (`tools/gd_raw_newline_scan.py`) found **24 literals in 10 files**, all now escapes: `vault_window.gd` 2 (`_open_compare`), `app.gd` 3 (the two frozen-town reports), `markdown_editor.gd` 9 (the backlinks and mentions block, one preview line), `menus.gd` 3 (the cache and settings-reset confirms), `credits.gd` 1, `data_manager_window.gd` 1, `llm_assistant_window.gd` 1, `place_editor_window.gd` 1, and the drive scripts `tools/text_size_drive.gd` 2 and `tools/vault_refusal_drive.gd` 1. The scan lists 48 more in underscore probes and helpers (`--probes`), left alone. (2) **`app.gd::_tl_sync_collapsed_slider`**: assigning `min_value` and `max_value` clamped the slider's stale value and emitted `value_changed`, whose handler is `tl_set_year`, so the year snapped back (300 to 100); signals are now blocked around the range change and the value is written with `set_value_no_signal`, as its doc says. (3) **`_announdo_probe.gd`** chose the Label tool's "empty" spot with `request_at`; the tool tests the generated labels (`_auto_label_at`) and `label_pick_all`, so a press could land on a generated name. `_edfc_probe.gd::_empty_spot_at` gained a `_spot_clear` hook (true by default) and `_announdo` overrides it with the tool's two tests. (4) **`_ve9b_probe.gd`** takes `commemorated` (`NameSource::Commemorated`) in the name-source match, and its phone overview check looks for `secret.md  ·  private` (the two-line row has no ` (` after the path).
- **Measured** (debug DLL built from this tree, scratch APPDATA, Godot 4.8; desktop `--vp 1600x1000`, phone `--vp 1080x2340 --force-touch --density 2.8125`, `_cmp` phone and `_pc5note` phone without `--density`, which they refuse; `_pc5note` phone `--vp 393x852 --touch`): `_cmp` desktop 28 checks 0 failed, phone 32 and 0; `_pc5note` desktop 116 and 0, phone 116 and 0; `_announdo` phone **195 and 0** (179 with 4 red before); `_ve9b` desktop 86 and 0, phone 78 and 0.
- **Mutants** (scratch copy, exact literal, restored, each run alone): `mine.split("\n"), theirs.split("\n")` to the CR LF form turns `_cmp` desktop red ("the line background really is set on a changed line"); the two `set_block_signals` lines removed turns `_pc5note` desktop red, 2 checks ("pressing a row moves the year (tl_year = 300)", "the row the year falls in is lit"); `_spot_clear` returning true turns `_announdo` phone back to 4 red of 179.
- **Not done.** The item 5 of the old row (`_fanring` M 20) stays in `OUTSTANDING_WORK.md`. The 48 probe-side literals.

### Deep-zoom tile joins: the tests now render the app's halo (2026-12-20)

Satellite shows no seam at deep-zoom tile joins, and the map's edge ring agrees between tile and screen: both open rows
(item 2 of the plate frame follow-ups, and the LA (a) lane's edge-ring and crest/SDF finding) were the test rendering
through the unhaloed reference entry (`render_biome_tile_rgba`, `pad == 0`), which the app never calls for a deep-zoom
tile. `golden_parity_tile_biome.rs` now renders with `tile_halo_px`'s halo (filled past the map edge by clamping, as
`amplify::samp` does): `adjacent_tiles_agree_with_the_crest_and_sdf_bands_on` un-ignored, 2.75 against a bar of 2 x 4.41
(unhaloed 15.99); the screen identity compares the whole raster (worst 1, 0 bytes over; unhaloed 11 bytes, worst 10).
Halo forced to 0 reds both and the LOD-entry control. Shipped path, seed 483920, z 5 and z 7, Satellite and Natural
Vibrant: shared-column seam 0.000 (unhaloed 6.8-18.3), frames looked at. No render code changed. Left: the coast band
alone keeps 3.09 against 4.30 at the 2-texel halo (under the bar; its distance transform cannot see a shore past the
halo), noted at `tile_halo_px`.

### Plate frame follow-ups: the overlay clipped to the plate, the estimate framed (2026-12-20)

Items 1, 3, 4 and 5 of the verifier's follow-ups to Ruling LA (a); item 2 (the Satellite tile seam) closed by the entry above. Labels and
pins no longer draw past the plate: `MapOverlay._draw` lays one scissor at the plate's outer edge
(`_plate_clip_rect`, the margin fed by `ViewportHost._rebuild_plate_frame` through `set_plate_margin_cells`), so names may
sit on the frame band but never leave the sheet; border 0 and export copies unclipped as before.
`_plateframe_probe.gd` check 7 reads drawn pixels outside the plate (0 on desktop and phone, zoomed out and at x4 panned
past the west edge; `--mutate noclip` reds). `export_image_estimate` / `export_raster_estimate` report `margin_px` and
price the framed file (`pixels`, `peak_bytes`, `file_bytes`); the export dialog shows the framed size.
`_rivertown_probe --quick` grades the under-frame check (`--quick --mutate frame` reds). Stale prose fixed in
`FEATURES.md`, `GENERATION_PARAMETERS.md` and two `MISTAKES.md` rows. Evidence:
`cartalith-native/docs/evidence/plate-frame-outside-2026-12-20/README.md`, "Follow-ups".

### Edge names slid inside the plate (2026-12-20)

Names near the map's edge are no longer cut mid-word by the plate scissor (`iana Province`, `Vikvikbjorholm Provi`).
`MapOverlay._into_plate` slides a region or hand-placed label (`_label_local_box`, which the live cull, a click and
`_draw_labels` all read) and a settlement name (`_settlement_plan_step`, a slid candidate that would land on its own pin is
skipped) the least distance that puts it wholly inside the plate (3 screen px of halo room); a name that fits and border 0
are unchanged (an export copy was NOT, until the entry below: it inherited `_plate_cells`); the scissor stays as the net.
Not nudged: names along a river, lake axis or crest (a point-label lake name IS nudged, like any label),
journey labels, and pins (a first-row pin's head lost 15 px past the plate's top edge until the entry below). `_plateframe_probe.gd`
check 8 (every name's footprint inside the plate zoomed out, at x4 and at x1.6 with the west edge panned in; at x1.6 with
the scissor off, 0 px of ink west of the plate; controls: a name was slid, ink inside) is green on desktop (32 checks) and
phone (31); dropping the label nudge, the settlement nudge or both turns it red alone, and `--mutate noclip` reds on a
stray child the scissor alone hides. Check 4 grabs with the overlay hidden (border 0 has no plate to slide names into).
Evidence: `cartalith-native/docs/evidence/plate-frame-outside-2026-12-20/README.md`, "Follow-up: edge names slid inside the
plate".

### Export estimate on small grids; first-row pin heads (2026-12-20)

**Estimate.** `export_estimate`'s `file_bytes` (PNG `estimate_file_bytes`, JPEG `estimate_jpeg_file_bytes`) was a power law in
`width / grid width` fitted at 2048 cells on an earlier renderer: about 2x low on a 384-cell grid (-40 % at 2048 px, -53 % at
4096) and, at 2048 cells, +3 % at 2048 px and -20 % at 4096 (the old table had drifted: 8192 px wrote 28 MB then, 39 - 48 MB
now). Measured (`_exportestimate_probe.gd`, headless, written file against the estimate, 3 worlds x 3 grids x PNG and JPEG
q90, widths 2048 to 16384, plus frame off, one 32K PNG and JPEG q50 and q95): **the written size barely depends on the grid**
(a 384-cell grid's 2048 px file is as large as a 2048-cell one's, 3.0 - 3.5 MB each), so the `w / gw` variable was the miss.
Refit: bytes/px = A x (w / 2048)^-B x (gw / 2048)^C on the written width (PNG 1.137 / 0.162 / 0.11, JPEG 0.201 / 0.119 / 0.10;
`gw` kept as a small term, a coarser grid writing 0.80 - 0.87 of a 2048-cell file per pixel). Residuals over every written file:
PNG -17.8 .. +10.7 % framed, -4.0 .. +6.2 % unframed; JPEG -20.5 .. +16.7 % and -2.1 .. +17.7 %; held out (not fitted): 32K PNG
on 384 cells +2.0 %, JPEG q50 and q95 -8.4 .. +23.4 %. Inside +-25 % at grids 384, 1024, 2048 and widths 2048, 4096, both
formats. The JPEG "extrapolated" flag is now by width alone (2048 to 16384 measured). The dialog's `size_text` is unchanged
and reads as before ("about 3.3 MB (estimate)"; 32K PNG "about 540 MB"). `cargo test -p cartalith-godot --lib export` (78) and
`par_test.py` (7565 passed, 0 failed) green; `the_estimates_track_every_measured_file` holds every written file to the bar,
`the_model_constants_are_pinned` pins the six constants. Not measured: JPEG 32K, grids past 2048, PNG 32K on a larger grid.
Evidence: `cartalith-native/docs/evidence/export-estimate-2026-12-20/README.md` (table, fit, logs).

**Pins.** A first-row pin's head is no longer cut by the plate scissor: `MapOverlay._plate_scissor_rect` is `_plate_clip_rect`
plus a pin-head allowance at the top only (`PLATE_PIN_ALLOWANCE_K` 1.25 x the tallest tier's pin height); names are still
slid inside the plate itself (`_into_plate` reads `_plate_clip_rect`), so no name reaches the allowance. `_plateframe_probe.gd`
check 10 (the topmost drawn pin rises past the plate's top edge, control, and the overlay's ink fills its head's strip: 782 of 782
px on the phone, 0 of 782 with `PLATE_PIN_ALLOWANCE_K` set to 0) and check 7's outside-ink measure now starts at the scissor's top
edge. Probe (windowed, scratch APPDATA, the worktree's own DLL): desktop 40 checks
green; phone (`--vp 1080x2340 --force-touch --density 2.8125`) 39 checks, one red that does not belong to this change: check 9's
control ("handed the live plate margin, the export-sized copy slides >= 1 label") reads 0 on the phone, and reads 0 with the
allowance at 0 too (check 9 reads label boxes, not the scissor); not triaged. With the literal `PLATE_PIN_ALLOWANCE_K := 1.25` ->
`0.0` (scratch edit, restored) check 10 reds on both forms (phone 0 of 473 px of ink, desktop 0 of 12). Check 10 zooms to 0.6 of
the contain zoom, where a desktop head rises 7.5 fb px past the plate (at the contain zoom it just fits).

### Export copies slide no edge name (2026-12-20)

Verifier 2026-12-20 on `c1f08f21`, items 1 and 2. `MapOverlay.copy_state_from` copied `_plate_cells` into the export copy, so
`_into_plate` slid names toward a plate that lies outside the image (the frame is written in Rust around the map's pixels):
2 labels at 2048x1536 moved and the ink went 201 905 -> 206 451 px. `"_plate_cells"` is now in `EXPORT_STATE_SKIP`; a copy keeps 0,
`_plate_clip_rect` returns `Rect2()` and `_into_plate` returns every box as it was. `_plateframe_probe.gd` check 9 builds an
export copy at the 2048 px export's gain with the frame on and one with border 0 and compares every label box (control: the
same copy handed the live margin slides 2 labels; 12-13 labels compared; a box poking past the corner stays put). Desktop 37
checks and phone (`--vp 1080x2340 --force-touch --density 2.8125`, default window) 36, both green; removing the skip-list entry
turns check 9 red alone (2 differ, 2 slid), and `--mutate exportleak` does the same in-probe. The false prose is fixed:
`_plate_cells` and `_into_plate` docs, and the entry above (export copies; lake names). Still open from that row: a slid name
can sit on another town's pin; stale probes `_declutter` B1 and X6, `_labelroles` 6.

### Straight-shore wall (2026-12-20)

**Not in the code at present (2026-12-20, Ruling LA (g)):** the wall code was restored to its pre-wall state by `c2ee1561` after rounds 1-3 failed verification (round 3: a wall under a row of houses on 483920 #7); the text below describes the reverted rounds. *Round 4 (below) re-applies rounds 1-4 on top of that restore, `URBAN_RULES_VERSION` 30, awaiting verification.*


A shore wall with a waterfront street between it and the water now runs along the shore behind that street, instead of
keeping the 22 m water raster's staircase (owner report 2026-12-19 on seed 483920 #3 at 384 x 288, *"That wall should be
straight"*). Ruling IB's settle (`wallhug::settle_on_shore`, `774e2eb3`) was intact; that run fell through its last fallback,
one offset behind the furthest street, which left lots outside. The new last fallback lays the line behind each street
where it is (`local_offset`), rising behind a lane on the taper's slant, and only where that turns less than the old run
(`total_turn`). With `civ.bank_sites` on; rules version 27; runs
the earlier candidates laid are unchanged. Evidence: `cartalith-native/docs/evidence/straight-shore-wall-2026-12-19/`.

**Follow-up (2026-12-20, after the verifier).** That line was drawn over the street it followed: on #3 it covered 163 m
of quay. It also kept V's at lane heads (73.7 degrees on #3; 62 and 68 on #7) and sides of 3.8 and 4.0 m. Now:

- **Clearance.** The line clears each street's drawn stroke (`ShoreStreet`'s band: `drawn_wall_half_m` plus
  `drawn_street_half_m`, from the shell's `WALL_W`, `W_FILL` and the casing), checked by `line_clears`.
- **Simplify.** It only moves the line inland.
- **Lane heads.** The line rises behind a lane head with a flat top.
- **Riverbanks.** It runs in front of a riverbank's house line.
- **Short sides.** No side of a run the street-following line lays is under `SETTLE_LOCAL_MIN_SIDE_M`, enforced by
  `merge_short_sides` and `drop_loose_ends`. Runs the earlier candidates lay keep their own sides (483920 #0 and 912345
  #8 keep 1.4 m ones).

**Measures.** Both seeds, all towns at 384 x 288, measured on the waterfront wall:

| | ra | t60 | teeth | deg/km |
|---|---|---|---|---|
| before | 55 | 92 | 55 | 749 |
| first change | 23 | 65 | 32 | 651 |
| now | 22 | 59 | 25 | 645 |

- **#3:** quay, bank and street overlap go from 163, 189 and 115 m to 0, 0 and 14 m.
- **Unchanged towns:** 468 of 474 are byte-identical. The same six change.
- **Rules version:** 28.
- **Checks:** `_rivertown_probe --quick` passes 20 of 20 in app state, and `par_test` is green.
- **Evidence:** the README's "Follow-up" section.

**Round 3 (2026-12-20, second verifier).** The bands were the ink plan's, but the default map look draws wider, and in
it the wall still covered 147 m of #3's quay. Now:

- **Bands.** They come from the wider of the two looks (`drawn_street_half_m`, `drawn_wall_half_m`, citing
  `urban_layout_look.gd` and `urban_layout_draw.gd`).
- **Shortest side.** `SETTLE_LOCAL_MIN_SIDE_M` is 9 m.
- **Test.** A new test pins the find's `clears` check (483920 #5's gate case).

Results:

- **#3's quay overlap is 0 m** in both looks: 43 m in the map look before the work, 147 m after round 2.
- **No street class is worse than before** in either look, on the four towns that change. *Corrected in round 4:*
  the round-3 line put a row of houses under the wall on #7 (third verifier); see round 4 below.
- **912345 #8 and #10** fall back to their walls from before the work.
- **470 of 474 towns** are byte-identical to before the work.
- **Waterfront turns:** ra 25, t60 62, teeth 30, 660 deg/km (before: 55, 92, 55, 749).
- **Rules version:** 29.
- **Evidence:** the README's "Round 3" section.

**Round 4 (2026-12-20, third verifier).** On 483920 #7 the round-3 line spared lots whose centres lay under its stroke
but which reached about 5.4 m past it. About ten houses for 140 m were built under the wall and outside it.

- **Change.** A lot is now spared only where all of it that the line leaves outside lies under the stroke
  (`wallhug::lot_under_stroke`, checked against the parcels' polygons).
- **#7 and #10** fall back to their walls from before the work. Their houses under the wall are as before.
- **#3 keeps its straight wall.** Its houses under the wall are fewer than before the work in both looks: ink outside
  21 -> 12, map outside 51 -> 44.
- **#0 still has one more building outside** (564 -> 565) and two more under the map look's stroke inside. These come
  from round 1's re-platting; no building that stood inside before stands outside now.
- **472 of 474 towns** are byte-identical to before the work.
- **Rules version:** 30.
- **par_test** on the rebased tree: 7 538 passed, 0 failed.
- **Evidence:** the README's "Round 4" section.

### Godot 4.8 (Ruling KT, 2026-12-15)

**Checked 2026-12-22 (docs pass 6): the build template was not 4.8 then.** `cartalith-native/godot-project/android/.build_version` read `4.7.2.stable` in the main checkout (the folder is not in git, so this holds for that checkout only; `android/build/build.gradle` dated 17 August). Plan row R4-4 reinstalls it before the next APK. The builds since 2026-12-23 are made in `C:/cw/c6b`, whose folder reads `4.8.stable`; the main checkout still read `4.7.2.stable` on 2026-12-26. The editor and the export templates are 4.8 stable, and the sentence below was written about all three:
The editor, the export templates and the Android build template are 4.8 stable; the recipe is `ANDROID_BUILD_SCOPE.md` §3.14 and
the editor's path is in `TOOLCHAIN.md`. Both trial exports work: the Windows release starts to the shell, and the release APK has
the permissions, signer, launcher, pen plugin and minSdk/targetSdk of the 4.7.2 build and carries the fresh `.so`. **Nothing built
with 4.8 has run on a phone or tablet yet** (`OUTSTANDING_WORK.md`, "Device passes"); the last shipped build is a 4.7.2 one.

- **gdext 0.5.6** (`cartalith-godot/Cargo.toml`): 0.5.5 panics when the 4.8 editor loads the extension.
- **A dropdown's list** moved at nearly twice the finger, because 4.8's `PopupMenu` now scrolls itself and the shell's proxy did
  too. `DccWidgets.TouchScroll.POPUP_SCROLLS_ITSELF` leaves the drag to the engine; the coast is still the proxy's, since the
  engine gives a popup none. Check: `_flingscroll_probe`, "follows the finger once".
- **A resting finger** gets a second touch press from 4.8 on Android (`long_press`), which closed a held tool fan and restarted
  the phone rows' hold. `DccWidgets.drop_long_press_touch`, the root window's first listener, removes it. Check:
  `_longpress48_probe` (`--mutate` turns it red); the press itself is made by the probe, so a real hold is still owed.
- **A `TextEdit`** now scrolls and coasts by the engine's own code under a finger; the proxy's coast steps aside.
- **A scroll that starts in an unfocused note or text box no longer leaves it focused** (and the keyboard up). Not a 4.8 change: the
  probes had sent the touch before its mouse twin and hid it; the engine's order showed it on 4.7.1 too. `TouchScroll._note_focus`.
- **Compared with 4.7.1** on one seed, desktop, tablet and phone (boot, the map at three zooms, the Window menu on the phone, the 3D
  view, the Vault): the same pictures but for timing texts, and a dark seam through the phone's round buttons that 4.8 no longer draws.
- Synthetic gestures still arrive twice from `Input.parse_input_event`, so the gesture guards stay.

### The Pad's 2026-12-14 shell defects, fixed off-device (2026-12-14)

Off-device fixes for the defects the Pad pass of 2026-12-14 found (`cartalith-native/docs/evidence/device-pad-2026-12-14/README.md`); each needs a glass re-check, and nothing here was installed on a device. Checked by `tools/pad_fix_drive.gd` (one phase per defect, real input, the tablet form 1700 x 1000 and where it applies the desktop and the 393 x 852 phone) and `tools/timeline_rfix_drive.gd`, each check red on main and green after; frames, numbers and mutants are in `cartalith-native/docs/evidence/device-pad-fixes-2026-12-14/README.md`.

- **The vault header "1. World Manifest".** `vault_bridge.rs::vault_info` answers the name of the link store's FIRST vault entry, which a world file can leave stale, so the Connected line and the Browse header named another folder than the one bound. `SafConnect.vault_label` names the bound root's leaf (the engine's name only when nothing is bound); the Connected line is the name once, and the address under it only when it differs. Reproduced with a store whose first entry is that name: 3 forms red on main, green after.
- **The import prompt (R8) scrollbar.** The prompt's `ScrollContainer` is sized to its cards, but its own `panel` stylebox takes 12 px of the viewport (159 of content 159 gave a viewport of 147 and a visible bar). `ChronosPrompt.fit_to_list` adds that stylebox's minimum height. New check: a list that fits shows no scrollbar.
- **The hold ring after a card row.** `ContextCard`'s action branch hid the card and ran the row but never closed the ring that opened beside it, so the ring and its hint "ring . centre cancels" stayed over the Label manager's window, and over the Window menu and the 3D view in the Pad's frames, until a tap on CLOSE. The card now calls `ContextBroker.ring_close()` before running the row (a no-op with no ring).
- **The new-note folder list's selected row.** The folder `Tree` (`vault_folder_pick.gd`) set no selected ink or ground, so the stock theme drew a white name on a near-white slab. It now carries the file tree's own tokens (`accent_wash` ground, `text_bright` ink).
- **Preferences "Render quality  quality".** The popup rows are the engine's lowercase tier names and the value is the checked row's text; the rows are now capitalised (ids are the tier's index, so no engine name changed).
- **Not reproduced: `Lambda capture at index 1 was freed`.** Three planner reopens with domain switches between, and `open_journey_planner_with_card`, on the tablet form with an `OS.add_logger` backtrace catcher: no such error on this tree (`pad_fix_drive.gd` phase `lambda`). It came from the 12-14 APK, before the 6T lane's `busy_run` planner open; owed a look in the next Pad log.
- **The ~3 s delay: the cause is NOT found, and no behaviour was changed for it.** `tools/pad_lag_prof_drive.gd` runs the Pad's actions on the tablet form through the real SAF handler over `tools/saf_fs_driver.gd` with 200 and with 1 000 notes in 12 folders: a note select asks the provider the same 12 `available` + 9 `root_id` + 3 `read` at both sizes, the new-note form 12, Create 23 + 5 `children` + 11 `read` + 6 `stat`; the longest main-thread frame gap in any action is 24 to 31 ms at 200 notes and 52 to 64 ms at 1 000, so storage work on a PC is not a 3 s cost and does not scale with the vault per action (opening Browse reads each note once: 203 and 1 003 reads). `app.gd::_draw_through_ime` (the earlier cure) was in the build that still lagged. What the PC cannot say is what the Pad's `ContentResolver` and the Oplus soft-keyboard path cost, so `shell/lag_log.gd` (added by `app.gd` on Android or with `CARTALITH_LAGLOG`) prints one device-log line per stall after an input, `[cartalith-lag] frame gap N ms, last input M ms ago, storage C calls / U ms since the last frame`, and `VaultSafHandler.stat_calls` / `stat_usec` time every provider op. A large gap with storage near 0 ms points at the keyboard or the OS; storage ms of the gap's size points at the provider (then `available()`'s 12 probes per action are the cure); no line while the screen was late means the frames were on time and the OS composited them late. Needs the Pad: one run of the vault actions reading `adb logcat -s godot`.
- **Probes red on main, decided one by one** (the app was right in all five; the probe was stale):
  - `_detent_probe` S-FULL: strict `>=` on a 48.18445 against 48.18447 overlap (float noise; `COVER_EPS` 0.5 px) and `hSheetClose` looked up by the text "✕" when the close became a drawn icon with `accessibility_name` "Close" (`ba578eb3`).
  - `_quickbar_phone_probe`: "Quick bar..." lives inside Preferences > Application since Ruling JQ item 1; the probe now drills in first (83 checks became 120, all green).
  - `_view3d_probe` F: asked for six indexed 3D rows, three of them unavailable; Ruling IK IA-3 (`2355d260`) removed the "Anti-aliasing . anisotropy" and "Alternate frames" rows, three remain.
  - `_view3d_terrain_probe` D: the unclamped orbit no longer goes below the ground (min margin 390.5 m, `below` 0) so "goes below" can never pass; the control now asks that the unclamped path comes closer than the clamp's own floor (0.2 cell, 468.8 m), which it does, and the clamped path holds above it.
  - `_view3d_light_probe`: only long, not red. On this tree (desktop 1600 x 900, debug library) legs b to x run 64 checks with no failure and were cut by a 1 700 s limit inside leg X, and leg L alone (`--legs l`; every look, x16 oblique and top-down, a sweep each) is 20 checks, 0 failed, in 1 612 s: about 55 minutes in one process against the harness's 1 500 s. The probe's own `--legs` flag (lower-case letters; `a` always runs) splits it. Both followed up 2026-12-15: "Probe health (2026-12-15)" below (the length was the 3D view re-asking tiles without end; B7 is a real seam).

### Probe health (2026-12-15)

The three items of the Pad fix lane's "Probe health" row, worked off-device on the PC (no device used); numbers, frames,
logs and mutants in `cartalith-native/docs/evidence/probe-health-2026-12-15/README.md`.

- **A still 3D view no longer re-asks tiles without end** (`view3d_quadtree.gd::update`). A node splits only when its four
  kids are resident, but a landed kid was not visited until the split, so it was the LRU victim of its sibling's landing
  and was asked for again: at x16 oblique on seed 483920 the worker built about 5 000 tiles a minute with the camera
  still, 4 to 6 tiles were always outstanding, and `_render_policy` (busy while anything is asked) kept the view drawing.
  The resident kids of a node that will split are now kept like visited nodes; a prefetched kid is evicted after every
  tile no longer wanted and is never evicted for another prefetch (`room_pre`). Against main at the light probe's leg C
  poses: x4, x64 and top-down x16 byte-identical; x16 oblique draws its deepest level on 39 % of the frame against 21 %
  (the level `L_3d` asks for; 115 nodes against 106), tiles built at the shot 404 against 5 364. The quadtree probe at the
  tablet composition draws the same frames as main (within 3 grey levels); its B1, B6 and touch G checks fail there on
  main and after (1700 x 1000 `--force-touch`, not the probe's own 1080 x 2340), routed. Guarded by leg C's new
  check (a still view settles: nothing asked, 0 tiles built over 120 frames), red on main's quadtree. The 6T's "draws every
  frame while still" and "tiles stream for 35-55 s" (2026-12-14) may be this; not checked on glass.
- **`_view3d_light_probe` runs in minutes.** Its 55 min were `_settle` running to its 60 s limit on every pose (the item
  above). Each leg now prints `LEG <letter> took N s`; the default run checks every bar once per kind of view, and `--full`
  adds every pose of legs C, F and R, every look of leg L and the printed-only `relight_k` sweeps. Desktop, debug library:
  `--full` 99 checks, 0 failed, 259-316 s; default 71 checks, 0 failed, 123-139 s; tablet default 72 checks, 1 failed
  (B7 below), 126-133 s; phone default 64 checks, 0 failed, 93-118 s (two runs each). Nothing runs probes by default (`par_test.py` is the cargo suite;
  `view3d_light_mutants.py` passes `--legs`, so it takes the default run).
- **B7 (coast) on the tablet is a real seam in the relight, not a stale probe; not fixed.** The relit factor steps 4.4 grey
  levels across two tile edges in that frame against 1.3 beside them, from the meso band only, and the relit colour 10
  against 5.7 where the map-sun frame does not step; the desktop has the same seam (row 298, 4.6 against 1.3) and passes
  only because its seam samples are under 5 % of its border samples. Cause: `lod_bridge::synthesize_tile_rgba_and_relief`
  crops `TileRelief::shade` to the tile's core, so `view3d_quadtree.gdshader::normal_at`'s meso stencil is one-sided at a
  tile edge and the two tiles read the slope 3 texels apart; the 2D tile shades from the padded buffer and has no seam.
  The fix is Rust (keep the pad, offset the read): routed in `OUTSTANDING_WORK.md`. The probe stays red on the tablet.
  (Fixed later the same day: "3D two-finger touch, the B7 seam and the quadtree probe at the tablet size" below.)
- **A drive cannot read green after a SCRIPT ERROR** (`tools/fennara_drive.py::drive`). A GDScript runtime error ends only
  its own function, so a drive whose helper died still printed "checks N, fails 0"; `--shell` exited 1 but ended on that
  line, the legacy form had no exit code, and the run scripts that import `drive` judge on `startswith("FAIL")`. Any
  `SCRIPT ERROR` line now appends a last `FAIL N SCRIPT ERROR line(s) ...` line, and the legacy form exits 1 on a FAIL.
  `tools/script_error_drive.gd` errors on purpose: exit 1 on desktop, tablet and phone; `drive_proof.gd` still exits 0.

### 3D view: enough tile layers for a large view (2026-12-15)

Off-device, final runs on Godot 4.8; numbers, frames, mutants in `cartalith-native/docs/evidence/v3d-layers-2026-12-15/README.md`.

- **A large Standard view no longer runs out of tile layers: fixed on the PC.** Above about 0.91 million px a Standard view borrows
  Full's 512 layers (`View3DGate.layers_for`), only where the gate stored them on that device. Landscape phone form, 1684 x 1000:
  share of pixels at 2D's level 0.9785 / 0.4931 / 0.5322 -> 1.0000 at x4 / x16 / x64; the desktop with its docks closed had it too
  (0.9924 -> 1.0000). Cost 137 MB of graphics memory, for those views only; the other forms keep their 256 layers. A view that
  grows past the limit reloads its tiles once. The 3D test runs once more on first entry (`PROBE_VERSION` 2).
- **Not refining ground under the docks: rejected, measured** (it frees 24 to 52 of the 381 to 473 layers needed).
- **Android's Standard stays at 64 layers**, so 3D on the Pad and 6T is still coarser than 2D (owner question).
- **The 3D probes' standing reds were the probes'** (`_view3d_quadtree_probe` B6, `_view3d_probe` A, `_view3d_terrain_probe` H, G,
  B): crops and touches over chrome, and frames taken before 2D settled. No limit was loosened. New quadtree leg K closes the docks.
- **`_view3d_quadtree_probe` leg F's memory check can fail now (2026-12-19).** Its baseline was read after leg A had entered 3D, and 3D's arrays stay allocated after `set_3d(false)`, so `3D above 2D` read -15 to -5 MB and could not fail. The baseline is now read in `_ready` before 3D is first entered (`_baseline_2d`: 2D at x16 about the world's centre, tiles settled), F fails if it was not read, and leg K's layer-cost bound stays as the narrower check (the borrowed layers alone; it runs on the desktop form and not on the phone's). Readings (512 x 384, seed 483920), F run alone (`--legs f`): desktop 135.3, 136.1 and 141.4 MB against a 149.6 MB bar (the 2D baseline itself moves 65.7 to 70.9 MB between launches), tablet form 145.3 (4.3 MB under), phone form (1080 x 2340, Full's 512 layers) 273.7 against 299.2. **Was left (closed next entry), and it was the new check doing its job: in a full run on the desktop form F reads 151.0, 151.8 and 151.3 MB, over the bar by 1.4 to 2.2, and on the tablet form at 1280 x 800 156.7 (phone full run 274.2, within).** The 3D view holds 12 to 15 MB more textures after legs B to K than with F alone (3D steady 219.6 against 207.1 MB; legs B, C, D and G each alone before F leave it at 207.1, E and K together at 211.2; which leg or whether it is the app retaining textures across 3D entries was not isolated), so the full probe was red on F; closed 2026-12-20 (the next entry: it was Godot's glyph cache, not the app); no limit was loosened. The 1280 x 800 full run has ten other reds (chrome-free crops 112 x 416 px, legs K and G): the probe is sized for 1700 x 1000 and these were not touched. Mutant (scratch copy): `View3DGate.LAYERS["standard_desktop"]` 256 -> 1024 turns F red, 550.2 MB against 149.6. Nothing in the app changed.

- **`_view3d_quadtree_probe` leg F in a full run: the extra 12 to 15 MB was Godot's glyph cache, not a texture the app keeps; F now reads its 2D baseline in the same session state (2026-12-20).** Bisect on the desktop form (3D steady, textures): F alone 207.1 MB (180.1), the full run 219.6 to 223.8 (192.6); legs B, C, D, E and G each alone before F leave it at 180.1, K alone at 184.2 (+4.1); the rest appears only when the legs run together. Where it sits: ten 3D exits and re-entries in a row (a probe-only leg, not kept) held `OBJECT_NODE_COUNT` and the orphan count flat, the tree held the same 62 textures, and the 3D arrays stayed allocated through every exit, as designed; what grew was `RENDER_TEXTURE_MEM_USED`, in steps of 4.2 MB (5.9 once at the first), each in the two frames in which deep-zoom tiles landed at x16, and it never came back down. A control settles what kind of memory that is: twenty `Label` sizes of one sentence grew the monitor 12.4 MB (0.17 then 0.70 MB per new size) and it stayed after the labels were freed, which is the text server's glyph atlas (Godot never evicts it). Legs B to K draw more text and more sizes than F alone, so a full run carries 12.5 MB of glyph pages that F alone does not, in 3D's read and in 2D's. **Not found, and not claimed:** which label draws the new glyphs at tile landing (a page census of the shell's fonts shows 1024 x 1024 pages added in the same cycle as each step, but it double counts shared font variations, so it is timing evidence only). **App finding, by design and not changed:** `ViewportHost` keeps the View3D node for the session and `View3DQuadtree.clear` keeps its arrays, so leaving 3D gives back no layer (137 MB at 256 layers, 274 MB at 512, still held in 2D); that is the cost Ruling KW (b)'s memory share has to count. **Fix, probe only, bar unchanged (149.6 MB, or 299.2 at 512 layers):** leg F now drops the View3D (`_drop_3d`, through `ViewportHost._view3d`), reads 2D at x16 with tiles settled (`_baseline_2d`, the world's centre as before) and enters 3D again, so both reads share the text cache; it fails if the drop freed less than half of §3.12's layer figure (a drop that frees nothing leaves 3D's arrays in the baseline, the first mistake `_mem_2d` names), and if the baseline was never read. The 3D renderer keeps 8 to 15 MB of render buffers after its first use (13.0 MB fresh, 23.6 after the view was freed), which are 3D's cost; the baseline takes that growth out (`_buf_fresh`), so F reads as strictly as it did against a never-entered baseline (F alone 135 to 141 MB then, 145.0, 144.9 and 142.1 MB in a full run now: the desktop and 1280 x 800 forms are inside the bar by 4.6 to 7.5 MB, phone form 273.6 to 277.7 of 299.2 at 512 layers). `_ready` still reads one baseline first (it warms 2D's tiles and records the fresh buffers). Mutants (scratch runs, restored): skipping the free (`old.queue_free()` to `pass`) turns "dropping the 3D view freed its tile layers" red (0.0 MB freed against 68.0); `View3DQuadtree._ensure_arrays` allocating `_cap_layers + 40` layers (about 21 MB the app should not hold) turns F's memory check red, 157.1 MB against 149.6. The pre-fix probe in the same full runs read 151.0 to 152.8. **Seen, not mine:** on the 1280 x 800 form the ten reds in legs B, K and G are unchanged; the frame bars of F (orbiting, zooming) read 16.9 to 17.6 ms in some runs on a PC shared with other lanes' windows and 8 to 12 ms in others; and the phone form (1080 x 2340, density 2.8125) read B2's skirt share 0.00128, 0.00142 and 0.00128 against 0.0010 in this tree (0.00056 in an earlier phone run from an older checkout); legs A to E are untouched by this entry and the cause was isolated in the next entry (it was the probe's timing, not the tile changes).
- **`_view3d_quadtree_probe` on the phone form: B2's skirt share was the probe's timing, not the app; B6 x64 did not reproduce; the probe now settles before it reads a skirt and fails a wait that ran out (2026-12-20).** Setup: the phone form on the PC (`--resolution 1080x2340 -- --force-touch --density 2.8125`, seed 483920, 512 x 384), debug dll built from the tree under test, scratch APPDATA. **Probe or app: the probe.** B2's skirt pass ran the descent in real time (two frames per step) and counted green pixels, so a frame that caught a finer node drawn beside coarse neighbours that were still loading counted as a gap; the share is the number of such frames, which follows how fast tiles land. Same tree, same probe: 0.00001 on a quiet PC (full run and `--legs bc`), **0.00142 with 14 busy-loop processes alongside** (`--legs bc`), 0.00057 in a second loaded run; the earlier 0.00056 and 0.00128 to 0.00142 are this spread. Bisect with the probe held fixed: the tree at `4337aeb4` (before `9698abd4` and `916d0c77`, after `908d93cd` and `2dccde81`; its own dll) read 0.00142 on a PC shared with other lanes' builds, and the tip (`93fe3995`) read 0.00142 under the busy loops and 0.00001 without them, so the tile-synthesis change is not what moved it (`908d93cd^` was not built: the tip and `4337aeb4` agree, and the cause was reproduced by load alone). The descent frame (`c_skirt_24.png`) shows it: loaded, a deeper tile's square drawn blurrier than its neighbours with a green edge; quiet, the same pose is one level and no green. **Fix:** the skirt pass settles after each step (`_settle(30.0, 4)`), so it counts the gaps between nodes that stay (the bar's own meaning, `SKIRT_SHARE_MAX`); settled, the share reads 0.00000 (1 of 17.8 million) quiet and 0.00000 (1) under the busy loops. And `_settle` no longer times out silently: it prints `SETTLE TIMEOUT`, counts it, and the run ends with the check "no wait for the quadtree to settle timed out" (B6's `_pair` and every other leg ignored the return value before). **B6 x64 (3D 0.154 against 2D 4.754) did not reproduce:** 1.927 against 4.754 (0.405 of 2D, bar 0.4) in six runs, tip and `4337aeb4`, quiet and loaded; the 2D side is identical, so it is 3D's frame, and a frame taken while tiles were still landing is the candidate (an unseen settle timeout on a loaded PC); not proven. **It is not Android's 64 layers:** the PC's phone form runs the desktop Standard row with Full's 512 layers (`View3DGate.layers_for`), the probe prints `cap 512 resident 413 needed 161` at x64; Ruling KW (b)'s coarser-by-design case is Android's row and `OUTSTANDING_WORK.md` keeps it. **Note the margin:** 0.405 against 0.4 at x64 on this form (0.47 on desktop); a small change in 3D's tiles would turn it red, and the bar was not touched. F's frame bars, re-read once (full-run reading was 19 ms): static p95 10.9 ms, orbiting 10.3, zooming 14.3 against 16.7, `--legs f`, while other lanes' cargo builds held the CPU near 95 % (so a loaded reading, not a quiet one, and green). Mutants (scratch, restored): the skirt hung up instead of down in `view3d_quadtree.gdshader` (`y -= skirt_m;` to `y += skirt_m;`) turns B2's skirt check red, 0.55745 against 0.0010; the skirt pass's settle limit set to 0 (`_settle(30.0, 4)` to `_settle(0.0, 4)`) turns the new timeout check red, 48 timeouts. **Not a mutant of the fix:** removing the per-step settle reads 0.00057 under load in one run (it is 0.00056 to 0.00142 run to run, which is the flake itself), and two geometry mutants in the shader (the height morph inverted, one inconsistent level) moved the settled share only to 0.00003, so the 0.0010 bar still has a 30-fold margin over a settled gap and was left alone. Nothing in the app changed.

- **`_view3d_quadtree_probe`: every wait that can time out now counts and prints (2026-12-20).** `_settle` did since `612c5203`; `_settle_2d` (B6's `_pair` and leg H before the 2D capture, the candidate cause of B6 x64's one-off 0.154), `_await_placed` and the 120 s `v.busy()` wait in the 3D entry fell through silently. All four go through `_wait_timed_out`, print `WAIT TIMEOUT <name> after N s`, and feed the same end-of-run check ("no wait for the quadtree to settle timed out"). The skirt pass also prints `INFO skirt share on the N of 48 steps whose settle timed out: ... (no bar)` (the share over only those steps, `-` when none). **Run once on the phone form** (`--resolution 1080x2340 -- --force-touch --density 2.8125`, seed 483920, 512 x 384, scratch APPDATA, the debug dll of `sw`'s tree at 06:32, no Rust changed): 50 checks, 0 failed, 0 timeouts, the INFO line `0 of 48 steps`, skirt share 0.00000 (1 of 17 815 680), B6 not red; 2 m 38 s wall with other lanes' builds running (a loaded reading). Mutant (scratch, restored): `_settle_2d`'s default limit set to 0 turns the end-of-run check red on `--legs b` (desktop, 12 timeouts printed, 56 to 104 tiles pending each). The probe only; nothing in the app changed.

### 3D two-finger touch, the B7 seam and the quadtree probe at the tablet size (2026-12-15)

Off-device (no handset); numbers, frames, logs and mutants in
`cartalith-native/docs/evidence/v3d-touch-b7-2026-12-15/README.md`.

- **Two-finger gestures reach the 3D view on Android: fixed off-device, needs a glass re-check.** Android delivers both
  fingers' presses and then, while its scale detector has the pair, only magnify and pan gestures; `View3D._gui_input`
  dropped any gesture while two touches were held, so the 6T's spread did nothing in 3D (2026-12-15 glass re-check). The
  guard is now `_raw_pair` (the raw pair has moved by `ScreenDrag` in this touch); the raw path also turns on a sideways
  drag. `sixt3_drive.gd` phase `v3dtouch` (both fingers held plus the gestures, raw two-index spread, tilt and turn, no
  double count): main 4 red on the phone and tablet hosts (pinch ratio 1.0000, no tilt, no turn), the fix 0; phase `v3d`
  green after. Mutant (main's guard back) killed.
- **B7, the relight's seam at tile edges: fixed.** `lod_bridge::TileRelief::shade` keeps `shade_pad` (the meso reach,
  `max(2, trunc(min(w, h) / 64))`) pixels of the tile's halo on every side; `view3d_quadtree.gd` sizes the `hgt` layers to
  it and `normal_at` reads across the edge (`hgt_pad`). Tablet B7 coast p95 7.00 -> 4.00 (bar met), summit 12 -> 9; the
  seam rows' factor step 4.36 -> 1.44 against 1.34-1.56 beside them; desktop B7 passes as before. Relit frames at x4,
  x16, x64 and top-down x16 differ from main only on tile edges (0.10-0.59 % of pixels), where main drew a step line;
  map-sun frames unchanged. New test `relief_shade_carries_the_neighbours_ground_across_the_seam` (red with the crop back).
- **`_view3d_quadtree_probe` at 1700 x 1000 `--force-touch`, decided.** G was the probe's (it touched the 3D card's
  button row, not the view; `_free_point` now finds where the view takes the finger): passes. B1's EF-9 boost was looked
  up off-centre (the visible map is not centred in the host; `_r2_off`): B1 x4 0.4393 -> 0.9615. What is left is the
  app's: Standard's 256 layers are full at every pose of a 1 684 x 1 000 top-down view, so 3D draws coarser than 2D (Full,
  512, passes B1 x16 and x64); and B6's crop is the probe's (off the aimed cell, over chrome). Both routed.
- The 3D probes on the final tree: desktop all green (light 71, quadtree 31, `_view3d_probe` 59, terrain 49 checks); the
  light probe green on the tablet (72) and phone (64), `_p3dheight_probe` green (25). The tablet and phone reds left in the
  quadtree, `_view3d_probe` and terrain probes are the same on main (never run at those compositions before; routed).

### The 6T's 2026-12-14 shell defects, fixed off-device (2026-12-14)

Off-device fixes for the shell faults the 6T pass of 2026-12-14 found (`cartalith-native/docs/evidence/device-6t-2026-12-14/README.md`); each needs a glass re-check, and nothing here was installed on a device. Checked at the symbols and by `tools/sixt3_drive.gd` (one phase per defect, run on the phone form, 1080 x 2340 at 2.8125, and where relevant the tablet and desktop forms), each phase red on the tree before the change and green after; the numbers, the frames and the mutants are in `cartalith-native/docs/evidence/device-6t-fixes-2026-12-14/README.md`.

- **3D two-finger gestures.** `View3D._gui_input` handles `InputEventMagnifyGesture` (zoom by the factor) and `InputEventPanGesture` (the delta tilts and turns), because on Android the platform gesture detector consumes the two-pointer case and sends only those two events (as `ViewportHost._input` already handled for the 2D map). A repeat guard on frame, position and value stops Godot's double delivery; the two-touch path is kept and a platform gesture while two touches are held adds nothing. The detector gives no twist angle, so a two-finger sideways drag is the rotate.
- **3D renders on change.** `View3D._render_policy` puts the SubViewport on `UPDATE_DISABLED` after `RENDER_HOLD_FRAMES` (8) frames in which the camera, size, tile counters, light and exaggeration are unchanged, wakes it on any change, on visibility, focus and resize, and draws once every `RENDER_HEARTBEAT_MS` (2 s) as a safety net. `render_always` is the seam for a probe that writes a shader parameter or the camera behind the view's back (`_view3d_light_probe`, `_view3d_quadtree_probe` and `_view3d_terrain_probe` set it). Phone form: 1 109 renders in a 3 s still window before, 2 after.
- **Preferences > 3D detail** page header follows the pick (`PhoneMenu._retitle_after_pick`).
- **MAP sheet (phone).** `_set_phone_detent` now refreshes the sheet body, so a detent reached by a drag no longer leaves the tool-options strip drawn under the MAP body (blank lower part: 401 px at half, 848 px at full before); `_phone_undo_fits()` hides the undo chip when the gap cannot clear the app bar (it covered the top bar's title at full). The MAP tab still selects CARTOGRAPHY: left as shipped, owner question in `OUTSTANDING_WORK.md`.
- **CIVIL sheet's Journeys door** is inset and spaced like the palette above it (`DomJourneysPad`). Its layout never overlapped the dock: the "Relationships" row was a scrolled row cut by the scroller's top edge, which touched the pill.
- **3D LIGHT row (phone).** The Height and Light tracks are about 189 dp wide (56 dp before; `PHONE_3D_TRACK_STRETCH`), and the phone has a "Map sun" button (`_phone_map_sun`) that forgets the stored azimuth.
- **First planner open.** Not reproduced on the PC (the first `open_journey_planner()` is no slower than later ones on the phone form; the first `jp_compute` costs 67 ms against 3 ms, 15.9 ms of it the wildlife cache). The first open of a world from the Story row now shows the busy card at once on the phone and tablet (`DccApp.open_journey_planner_with_card`, `_planner_cold`). The cause on the 6T is not attributed and the stall itself is not removed: `jp_compute` cannot run on the generate worker (its dictionary argument panics off the main thread).

### 6T glass re-check of the 2026-12-14 fixes (2026-12-15)

A test APK built from `origin/main` at `5dab3feb` (no version bump, so it still says v.26.12.14-001; shell build `bb7a43eaca82`; not dropped, the Build line above is unchanged), installed on the 6T with `adb install -r` and driven by an agent with the owner asleep. Evidence `cartalith-native/docs/evidence/device-6t-2026-12-15/README.md`. The battery reached 0 % during the 3D legs (a 75 mA charger), so the tilt and sideways injections and the relit/unrelit pair were not run.

- **Passed on glass:** the 3D detail page's header follows the pick (`PhoneMenu._retitle_after_pick`); the phone's Light track is 532 px (189 dp) and Map sun greys after a press (`_phone_map_sun`); the MAP sheet's body reaches its foot at full and half (`_set_phone_detent`); the undo chip is hidden at full and clear of the bar at half (`_phone_undo_fits`); the CIVIL Journeys door is inset 26 px with scrolled rows passing under it (`DomJourneysPad`); Discard and exit leaves no crash line and no new tombstone; hold cards fit (rows 13..948 px of 1 080). Seen on the way: the Pad fixes' vault header naming the bound folder, "Render quality   Quality", the new-note folder list's selected row.
- **Not passed:** a paced two-finger spread does nothing in 3D (it zooms the 2D map 338 to 541 %), so `View3D._gui_input`'s gesture arms are not reached on the 6T; a still 3D view presents 14-16 fps with the app at 270-300 % CPU and its tile counter stuck for minutes (33, then 20 tiles), so tiles stay in flight and `_render_policy` keeps drawing (2D idle: 0 presents, 13 % CPU); the planner's busy card shows 2.1 s after the tap, not at once, and the first planner frame comes 10.8 s after the tap (second open 0.9 s).
- **Lag log on the 6T** (`shell/lag_log.gd`): the ASK tab 3.1 s in one stall (provider 0.5 s; the panel's place facts 2.27 s); Browse 0.9 s and the selection's note 0.95 s (provider 0.2-0.4 s); Create 1.6 s with no line; note select 0.17 s. Every bottom-nav tab and sheet switch stalls about 2 s with storage 0 (STORY 2.07-2.27 s, MAP 2.54 s, 2D/3D 2.90 s). The log skips a second long gap after one input (the planner's 8.7 s card period printed nothing).
- **Also seen:** the black surface on a first launch again; boot stall 8.43 s; one generate of seed 483920 at 60.6 s, handlers 9 969 ms, tap to poll end 119.6 s (52.6 s, 8 200 ms, 99.5 s on 2026-12-14; one run, not attributed); after a raised label card closes the undo chip sits over INSPECT. What is left is in `OUTSTANDING_WORK.md` (the 3D row, the planner row, "Found on the 6T 2026-12-15").

### 6T 2026-12-15 faults worked with no phone (2026-12-15)

Evidence `cartalith-native/docs/evidence/device-6t-2026-12-15-offdevice/README.md`. Run on the PC at 393 x 852, 1080 x 2340 at density 2.8125,
tablet and desktop with real input (Godot 4.7.1: the 4.7.2 console exe was gone; the APK is 4.7.2). **No phone, no timing quoted, and the 2 s tab stall is
not claimed fixed**: what is recorded is work removed, counted as node entries.

- **Tab and sheet switches (`_refresh_phone_sheet_body`, `_phone_dom_on`).** Every STORY, MAP and domain press reparented the whole dock
  (`_mount_dock_in_sheet`), about 8 450 control re-entries per press, the same on the first and the second switch. Now the dock stays in its
  hidden host unless a domain sheet shows it: STORY 29 / 5, MAP 281 / 275, domain tab 191 per press. The four right-dock rebuilds a domain
  pick ran are one (`RightDock.hold_rebuilds`, `release_rebuilds`, `_hold_dock_rebuilds`). Left: one 172-node right-dock rebuild, the MAP body's 100, and the
  planner's first open, 9 208 controls inside `journey_planner_view.open()` before `_show`. The 2D/3D switch is the 3D lane's and was only counted.
- **The lag log names the step** (`LagLog.step_begin`, `step_end`): `, steps: <path> <ms> ms` on a stall line, for the tab press and its sub-calls,
  `_on_workspace_changed`, `ViewportHost.set_3d`, `open_journey_planner`, `planner_show`, `planner_hide`.
- **Lag log, second gap (`LagLog._process`).** A gap that begins where a printed stall ended, inside the input window, is blamed on the input; bounded by
  the window itself (thirty 300 ms stalls print at most 21 lines).
- **Undo chip over INSPECT (`ToolStrip`'s `visibility_changed`).** `ToolFan._process` shows the strip again with no re-inset, so the chip and the zoom pill were
  placed for the hidden strip. Reproduced on the PC and fixed there.
- **Cosmetics.** The vault pill on two lines (`vault_window.gd`, phone form); `_set_phone_height_visible` hides the 3D HEIGHT heading and its wrappers in 2D;
  `PhoneMenu._inset_peek_row` gives the raised card's rows the title's margin.
- Drives `tabswitch_drive`, `lag_chain_drive`, `after_delete_drive`, `cosmetics_1215_drive`; mutants in `tools/tabs_mutants.py`. What the next phone run must check is
  in `OUTSTANDING_WORK.md`'s 2026-12-15 row.

### Ruling KQ (d): belt worlds keep their lakes (2026-12-15)

Owner Ruling KQ (d): *build 51203's lake fix now*. Evidence `cartalith-native/docs/evidence/belt-lakes-51203-2026-12-15/README.md`.

- **Cause, confirmed by lifting it.** Where the km belts protect most of the land, no curve brings the land median to
  Earth's, so `hypsometry::remap_land_heights` ran to `GAMMA_MAX` = 8 and flattened the land outside the belts. Capping
  gamma at 1.5 gives seed 51203 (Earth-like, 2 400 km, 384 cells) 1 190 lake cells, against 1 before and 1 177 without the remap.
- **Built: `hypsometry_kq`** (hidden §7p switch; on in `params::defaults`, off in `WorldParams::defaults` and on load when
  absent). Where belts are drawn in km and the median is out of reach at `GAMMA_MAX`, the fit uses only the land the
  curve can move. 51203: 1 to 1 203 lake cells, frozen land 32.85 to 34.29 %. Scaling the late breach's cap
  (the row's second candidate) restored no cell and was not built.
- **Who moves (384 cells):** 21 of 90 Earth-like worlds (30 seeds at 1 600-3 200 km); 0 of 40 Classic, 0 of 24 with the
  belts off. Ruling KI's frozen guide holds (largest +10.6 %) and KJ's Classic medians do not move. No pin re-recorded.
- **For the owner, not accepted here:** the land median rises on the moved worlds; at 3 200 km seeds 42 (603 to
  1 118 m), 1 (960 to 1 617) and 300125 (977 to 1 680) leave Ruling KM O2's 224-1 006 m.
- **Limits.** Which seeds are hit depends on the grid: at 2048 cells 51203 at 2 400 km never lost its lakes and is
  unchanged, while seed 2 at 3 200 km goes from 3 958 to 17 038 cells. Worlds whose median is just reachable keep the old fit (31337 at
  3 200 km keeps 673 of 1 777). `tect.belt_causal`'s second `level_land` call is untouched.
- Harness fix: `ki_frames.rs` now draws balanced lakes; Ruling KI's sheets were made without them.
- Tests: `params_it::hypsometry_kq` (2), `hypsometry::tests::a_mostly_protected_world_is_fitted_on_its_free_land`,
  mutants red. `par_test.py` on the final tree: 7 464 passed, 0 failed.

### Ruling KI: frozen land held near Ruling II's (2026-12-14)

- **What.** Ruling KI's climate item (owner 2026-12-13, "Fix before refactor"), the `OUTSTANDING_WORK.md` row "Climate
  and heights, what is left" (b) and (d). Fixed on the height side; the climate model is untouched (Ruling IN item 1).
  `cartalith_terrain::hypsometry::remap_land_heights` takes `lift_cap_m`: with it, the lift Ruling IL's kept share adds
  above the curve passes through `ki_lift_knee(l, c) = l / (1 + (l/c)^4)^(1/4)` at `KI_LIFT_CAP_M` = 575 m (a small lift
  kept almost whole, none past 575 m; monotone, no libm). Hidden §7p switch `hypsometry_ki`: on in `params::defaults`, off
  in `WorldParams::defaults` and for a save without the key; read only with `hypsometry_earth` and `hypsometry_il` on.
- **Cause, by ablation.** Every cell frozen under IL and not under II is explained by the lapse rate times IL's lift (100 %
  in every arm, seed and width; `GAIN` rows): foothills and belt skirts lifted 0.3-0.9 km. 575 m came from a measured sweep
  (a smaller share alone keeps the spread with width; caps flatten it; README section 2).
- **Measured** (`cartalith-native/docs/evidence/frozen-heights-ki-2026-12-13/README.md`, five seeds, 800 / 1 200 / 2 400 km):
  frozen land **+14.3 / +15.0 / +15.3 %** of II's (IL +18.4 / +23.4 / +33.0; per seed +4..+33); frozen at and above 3 km at
  or under II's; lowland 0.3-0.9 C warmer than IL; lakes 0.99-1.06 of the switch-off world's; land share equal to IL's;
  median land 0.82-0.91 km (IL 0.90-1.13; an owner question in the row). On the Earth-like archetype, belts off and at
  Ruling KF's state, KI equals IL (frozen within 0.1 %, median within 2 m); KF's B13 median does not move.
- **(d).** 83744's 20 % lake loss was Ruling II's alone: under IL and KI its lakes are 1.06-1.07 of the switch-off
  world's. II's lost pooled cells are not restored by any one later stage (16 ablations), so that cause is narrowed, not
  pinned. Seed 51203 is the one losing lakes now: its switch-off lake is a below-sea basin the river carve makes only at
  that world's relief. The belt skirt's p95 under every remap arm is the switch-off world's own (204 m/km at 800 km).
- **Frames.** Six before/after sheets (51203, 483920; x1, x4, x16), all opened: coasts unchanged, cold uplands greener,
  lakes the same shapes, minor river reroutes at x16, no new artefacts.
- **Pins.** Switch off reproduces origin/main `b1d3a714` byte for byte (FH-R2 7 of 7 on the old pins, the knowledge
  fixtures). `g1_0_baseline_columns` (707 / 800 km, 2 rows) and EA-0's six sweep hashes were **already red on
  `b1d3a714`**, moved by the Volcano leftovers (`757efd92`; both pass with its two switches forced off, measured
  2026-12-14). Re-recorded for Ruling KI with both steps named: FH-R2 relations, belief and urban on 20 of 20 rows (roster
  none), `G1_0` manpower 20 of 20 (governments none), EA-0 standing (133, 14, 143) -> (137, 8, 145); 12 of 12 ignored
  baselines pass on the new pins. The three `knowledge_eval_*` fixtures regenerated (settlements 47/45/42 -> 52/42/46).
- **Tests.** `hypsometry::` 8 (new: `knee_keeps_small_lifts_and_holds_large_ones_under_the_cap`,
  `bounded_blend_caps_each_lift_and_keeps_the_rest`, `shipped_cap_is_575_m`), `cartalith-engine`
  `bounded_lift_lowers_the_uplands_between_ii_and_il`, `param_catalogue` (194 rows; not offered, on for new worlds),
  `params_mapping` (reloads off); `border_harness`'s province-growth fixture moved to seed 483920 (under KI, 912345 has
  one province per faction and nothing grows; 483920 grows 12 569 cells). 17 named mutants: 16 red, 1 equivalent (dropping `hypsometry_il &&` at the call site:
  with IL off the lift is zero and the knee returns it, so the output is bit-identical; the guard keeps that identity by
  control flow; `mutants.log`).
  Green on the tree rebased onto `e3aa004b` (LB-4): `par_test.py` OK, 8 853 passed, 0 failed, 230 ignored, 255 binaries,
  doctests 1 passed; the 12 ignored `fh_r2_baseline` / `g1_baseline` tests pass there too.

### Ruling KI: the river current read round the carved beds (2026-12-13)

- **What.** Owner Ruling KI (*"Better reading, RR-7 after"*), no generation change (Ruling IO item 3).
  `JpWorld::channel_slope` with the journey's `JpPlan::river_reading_ki`: the bank rung reads the lowest uncarved land in
  the nearest ring that holds any, out to `river_class::BANK_RING_KM` (2 km), instead of the 3 x 3 neighbourhood, and a
  fourth rung reads that bank to the river's mouth before the floor. Hidden §7p switch `civ.jp_river_reading_ki`, on in
  `params::defaults`, off in `WorldParams::defaults` and when absent on load; a new journey copies it, a saved one keeps
  its own. Off is Ruling IO's ladder bit for bit (ring 1 is the 3 x 3 set).
- **Measured** (`cartalith-native/docs/evidence/river-reading-ki-2026-12-13/README.md`): at 2048 x 1311 the floor share
  25.7 / 31.5 % -> 0.0 / 0.0 %, B4 p50 0.74 / 0.54 -> 0.99 / 0.99 m/s (384 p50 1.15 / 1.47, within 1.5x); at 384 every
  bar line identical. The IM-6 offers' recommended hulls do not move; the hull census at 2048 moves 9 of 119 offer-cells
  (pooled Longship 25.2 -> 21.0 %).

### Volcano leftovers: a scalloped caldera rim, maars sited by water (2026-12-13)

- **What.** The `OUTSTANDING_WORK.md` row "Volcano leftovers" (before the refactor, Ruling KG). Two hidden §7p
  switches, on in `params::defaults`, off in `WorldParams::defaults` and for a save without the key.
  `volc.super_scalloped_rim`: `volcano_kinds::stamp_supervolcano` divides each cell's normalised radius by
  `1 + rim_push * fade` -- nine landslide scallops 0.05-0.15 of the radius deep (Crater Lake's debris-avalanche
  embayments, Bacon et al. 2002; Toba's chain of overlapping calderas, NASA Earth Observatory) plus value-noise
  roughness of 0.04, fading to nothing at the apron's edge -- so the wall, the floor's edge and the lake follow a
  scalloped rim. `volc.maar_water_sites`: `volcano_kinds::late_kinds` with `LateKinds::maar_water` tries 16 bearings at
  1.3, 2.0 and 2.6 cone radii, counts a site wet also when a river cell or the sea lies within 3 km
  (`MAAR_WATER_KM`; maars where magma meets groundwater, in valley floors, Lorenz 1973, 1986), and keeps the
  admissible site nearest water, then the lowest; the crater still never sits on a river (Ruling DJ item 2).
  `LateReport::maar_site_refusals` counts every refused site by `MaarRefusal` (a diagnostic; moves nothing).
- **Measured** (`cartalith-native/docs/evidence/volcano-leftovers-2026-12-13/README.md`, six census worlds, 2048 x
  1311, 800 km, `volcano_cx_bars.rs` `volcano_leftovers_census`): maars **1 -> 9** on 82 scoria cones (per world 1->3,
  0->0, 0->2, 0->1, 0->3, 0->0). The remaining refusals are the setting's own: on 24601 and the Hawaii-like seed 8 every
  cone's sites are at sea (island cones), elsewhere the refused cones stand on a parent's flank (steep or in its summit
  zone). Refused sites by reason before -> after (8 -> 48 sites a cone): sea at centre 346 -> 2 103, steep 139 -> 891,
  summit 87 -> 499, dry 44 -> 205, river 14 -> 92, sea in crater 18 -> 92, edge 2 -> 22. The caldera lake (246371, the
  only rule-placed caldera with a lake): symmetric difference from its moment-fitted ellipse **0.034 -> 0.098** of its
  area, shore length over that ellipse's perimeter 1.268 -> 1.366, 11 267 -> 12 483 lake cells.
- **Frames** (x1, x4, x16 kept, x64 opened too; before left): coasts, rivers and colours unchanged on all six x1 maps
  outside the volcanic features; 246371's lake and 314159's dry caldera now scalloped and rough at x4 and x16; new maars
  beside cones near rivers. Moved besides the targets: one stream near 246371's caldera re-routes (the rim moves the
  wall before erosion runs). The resurgent-dome islands stay circles (not in the row).
- **Tests.** `volcano_kinds` 14 (new: `a_maar_is_sited_by_water_and_dry_ground_stays_dry`,
  `a_scalloped_caldera_departs_from_the_ellipse_and_ends_at_the_apron`, `the_rim_roughness_pulls_in_as_well_as_out`),
  `cartalith-engine` `volcano_leftovers_switches_reach_generation`, `param_catalogue` (193 rows; both keys not offered,
  on for new worlds), `params_mapping` (both reload off). 17 named mutants, 17 red (two survived the first pass and were
  killed by added assertions). The switch-off arm reproduces the committed `knowledge_eval_*` fixture worlds on all three seeds byte for byte (params forced off, `committed_fixture_worlds_equal_what_the_engine_produces_today` green); with the switches on, 71077345's fixture gains one maar row and is regenerated (nothing else in it moved). `cargo test --workspace --no-fail-fast` on the rebased tree: 308 result lines, 10 552 passed, 0 failed, 227 ignored.

### Mountain belts: CB-9, the causal belts on in the app (Rulings KM O4, LA (am), (ap), (aq); 2026-12-21)

- **What.** `tect.belt_causal`, `tect.belt_sheets` and `tect.belt_rock` are on in `params::defaults` (World Structure maps
  with a planet frame; Classic never reads them), off in `WorldParams::defaults` (no JS golden moves) and off for a save
  without the keys (an older world regenerates as made). Ruling LA (ap): the "New mountain ranges (early version)"
  toggle is hidden (`NOT_OFFERED`, offered 148 to 147) and the three move together (`params::BELT_PIPELINE`: the
  `set_fn`, `rules_behind`'s group; saves still load each key as written). The WORLD workspace no longer draws a row for
  any hidden key (it drew all of `NOT_OFFERED`; `world_workspace.gd` `_build_param_row`). Ruling LA (aq): `fill_own`
  unchanged. Evidence: `cartalith-native/docs/evidence/cb9-switch-2026-12-21/README.md`.
- **Verified.** Full `par_test` green (see the commit). The 18 switch-off `coast_detail` digests are identical before and
  after the flip and to CB-6's reference; the 9 belts-on (`c9`) digests are identical before and after (defaults only
  moved). Tests: `params_mapping.rs` `exactly_the_ruled_divergences_ship_at_the_app_boundary` (app on, parity off),
  `an_old_save_without_the_causal_belts_regenerates_as_made_and_is_offered_all_three` (pre-flip digest literals),
  `the_three_belt_switches_move_together_but_load_as_saved`; `elevation.rs`
  `a_world_with_the_causal_belts_conforms_at_every_seam`. Eight literal mutants, eight red. Windowed `_cb9_probe.gd` on
  desktop, tablet and phone: 23 checks, 0 failures each (C2 failed before the World workspace fix).
- **Not met: CB-T.** Quiet machine, five repeats, 2 048 cells: belts on over belts off 1.61 (3 200 km 12345), 3.22
  (800 km 71077345), 1.53 (planet 12345); the bar is 1.5. Not tuned; for the owner (Ruling KS gate).
- **Owed.** The owner's eye review of the lake frames (four questions in the README) is CB-9's acceptance. The export
  estimate over-reads Earth-like worlds at 8 192 px by 28-53 % with the belts on or off (a fit gap from before CB-9).
  Not re-run here: the plan's section 2.5 re-baselines (Rulings IE-KI table, B13a/b/c, CB-R2 on every flank, CB-R4,
  karst's and the carve's bars).

### Mountain belts, causal pipeline: CB-0 to CB-4 built, the switch off (Rulings KK, KM and KP, 2026-12-15)

- **What.** Owner Ruling KK asks for the belts rebuilt in causal order behind one hidden switch; the design is
  `MOUNTAIN_BELT_REALISM_STUDY.md` section 11 (stages, quantities in km, bars, re-baseline, milestones CB-0 to CB-9,
  early kills, owner decisions O1-O6, answered by Ruling KM).
- **Offered from Ruling KV (2026-12-15) until CB-9 (2026-12-21), which turned it on by default and hid it (Ruling LA (ap); entry "Mountain belts: CB-9"):** World ▸ Tectonics ▸ "New mountain ranges (early version)";
  CB-6's folded part is in it since 2026-12-20 (entry "CB-6's stage 5"; the app's `tect.belt_folds` is on, which turns the
  whalebacks on under the switch); CB-6's thrust sheets are built behind their own hidden switch, `tect.belt_sheets`, off
  at both boundaries (entry "CB-6's thrust sheets"), so the offered switch does not draw them; CB-7's rock is built behind its own hidden switch, `tect.belt_rock`, off at both boundaries (entry "CB-7's rock types"); CB-9 is not built; the arc cores are built (entry "island arcs on the front tier") and join it when they land after the Opus check.
- **The switch.** `tect.belt_causal` (hidden until Ruling KV; `cartalith_engine::TectonicParams::belt_causal`): **off in
  `params::defaults`, in `WorldParams::defaults` and for a save without the key** until CB-9 (Ruling KM O4), so no
  world the app makes moves. Parameter count 197.
- **CB-0, built.** With the switch on and BR-2's zones drawn (`Substrate::belt_rock`), the relief stage reads them
  (`cartalith_terrain::orogen::apply_orogen_relief`, `gully_zone`, `ZONE_RAMP_KM`): no gully term in the fold belt,
  internal zone, retro wedge, foreland basin and arches; no 400 m lift where a zone is drawn; both ramped over 10 km.
  The late breach takes every zone cell into its mask (the engine's `late_breach_cells`). Measured
  (`cartalith-native/docs/evidence/causal-belts-cb0-2026-12-14/README.md`; 3 200 km on five seeds, 800 km 123456,
  the planet), f1 (the app) -> c0:
  - the switch-off arm bit-identical to origin/main: `coast_detail` digests 18 of 18, `mrb_belts` heights 6 of 6;
  - fold belt: B5 4/5 -> 5/5, B3 2/5 -> 3/5, B2 and B4 unchanged, LB-B4 27/52 -> 39/50 segments; **B1 coherence 4/5
    -> 1/5** (the folds alone are more orderly than real belts);
  - closed basins over 25 km^2 in the belt 193 -> 24 at 3 200 km (12345: 24 -> 2); one new 16 692 km^2 flat 3 m deep
    over 4242's arches;
  - land share within 0.0024, coast D within 0.006, B6 and B7 within 5 km and 1 m/km, generation 0.97-1.02 times f1's;
    the belts 217-301 m lower on average (the lift gone; CB-2 sets the height), the land away from them RMS 8-20 m;
  - frames: at x4 and x16 the fold trains run as ridges where the comb crossed them; **the image is worse where no
    folds replace the gullies**: the planet's ridge at x4 (smooth, its ribs gone), the 800 km fold-belt flank at x4,
    31337's snowfield at x1 (fine relief in those zones 10-29 % less). Not bent; the two ways out are in the
    README, section 4.
  9 named mutants red.
- **CB-1, built (data only).** `cartalith_terrain::foreland::beds_at` gives each foreland patch its bed stack, top down,
  on the patch's own `column_at` (unmoved): a thin cover shale, the competent member, shale; a thick cover shale,
  member, shale, a second member (a new draw), shale; a craton's cover none. The member is the column's (limestone or
  sandstone, the one BR-3 folds); the detachment layer is 0.1 of the cover (`DETACHMENT_SHARE`, a judgement); no weak
  bed more than twice another (`WEAK_RATIO_MAX`, a judgement); beds and detachment sum to the cover; basement gneiss; a
  bed's erodibility is its rock's `kappa`. A pure function of planet km and the seed. Nothing reads it yet but its two
  tests (`the_bed_stack_has_the_designs_shape` over every patch of five planets,
  `the_bed_stack_is_one_per_patch_and_a_function_of_planet_km`); 5 named mutants red (same README, section 5).
- **CB-2, built (the envelope in metres).** With the switch on and BR-2's zones drawn, each margin draws its own
  belt in metres (`cartalith_terrain::belt::causal_sections`, `MarginLine`; `planet_window::planet_margins`): the
  pair's length and junctions on the planet's grid (one length in every map of a seed), the summit at its own
  convergence and length (never the map's width), the crest at 0.57 of the summit (`SUMMIT_CREST_SHARE`, measured on
  the study's six DEM windows: 0.504-0.707), culminations on a 150 km planet lattice (`culmination`, measured), the
  section bounded by 300 km and a third of the length with the crest lowered to fit, and plunges over the section's
  width at junctions, where the boundary stops being a margin, and seaward at coasts. The envelope joins after the
  normalisation (`belt::join_envelope`) on `S0` with the drawn zones' stamps taken off (`belt::ground_under`; without
  it a stamp's trench ran down 12345's crest). Measured (`cartalith-native/docs/evidence/causal-belts-cb2-2026-12-14/README.md`;
  3 200 km on five seeds, 800 km 123456, the planet on five), f1 -> CB-2:
  - the switch-off arm bit-identical to origin/main (`mrb_belts` heights 11 of 11; `coast_detail` digests, README
    section 7); land share within 0.0025, coast D inside Earth's 1.01-1.27 on 5 of 5, generation 0.92-1.05 times f1's;
  - the envelope alone: B6 138 km and B7 24 m/km at 3 200 km (f1's finished belts 180 km, 64 m/km), 129 km and
    51 m/km at 800 km, 137 km and 42 m/km on the planet; section width (CB-S1) 2 of 5 at 3 200 km (248, 52, 302, 328,
    259 km; f1 441-645) and 5 of 5 on the planet (254-294 km; f1 333-411);
  - **failing, with numbers:** on the finished height CB-S2 0 of 5 at 3 200 km, B7 93 m/km at 3 200 km, B10 above
    2 km 3 of 5 and above 4 km 1 of 5, B11 1 of 5 (planets 12345 and 71077345: land above 2 km 17 % against f1's 7 %,
    largest body 28.6 and 26.3 M km^2). The cause is the ground under the envelope: `S0` normalised without the belt
    spans the whole range, so with the hypsometry remap off planet 12345's land away from every belt doubles (median
    877 -> 1 773 m), and under the belts it stands 1.2-4.7 km below the surface. Section 11.1 levels that ground
    before the envelope joins: CB-3. CB-C4 (a) 82-132 m RMS against 25 (the 1 024- and 2 048-cell frames differ by
    up to 1 km, and each cell-quantised step moves the envelope by its slope); CB-C2 (a) 2 of 5 planets (the plunges
    decorrelate the mean crest from convergence; the aims rank at 0.89-1.00);
  - frames: the belts are narrower with one crest and plains either side; where a margin plunges the belt goes
    (31337's northern snowfield, 12345's southern block); **worse, not Ruling KN's:** 31337 at x1 shows the
    unlevelled ground as high bare land along the window's north edge, and its south-west arm's tip breaks into
    parallel strips along the fold axes at x4; the planet's 12345 ridge has long smooth flanks (Ruling KN).
  21 named mutants, 20 red; `ground_unused` (the engine wiring of the ground) survives, unguarded at the engine level
  (README section 8). Section 11.2 item 1's world anchor (`peak_m` at the planet's width) is left
  to CB-3 with the levelling.
- **CB-3, built (the levelling before the envelope, the planet unit anchor).** With the switch on and a causal belt
  drawn, the ground under it (`belt::ground_field`: `S0` without the stamps under the zones) is levelled with the
  world's own hypsometry switches and no belt protection (the engine's `level_land`, one body for both sites), then
  `belt::join_envelope` adds `E` in metres, and the old remap site is skipped. The world's sea level is still solved
  after the volcanoes (section 11.8's fallback: keeping `S0`'s failed B13a, +0.0101 on 3 200 km 31337). Where
  `causal_anchor` holds, `derived_peak_m` reads the planet's collision energy at the planet's width, one anchor per
  seed; Ruling KF's gate reads the map's own (`gate_peak_m`), since the planet's shut it on 800 km 123456. Measured
  (`cartalith-native/docs/evidence/causal-belts-cb3-2026-12-14/README.md`; 3 200 km five seeds, 800 km 123456, the
  planet five), f1 / CB-2 -> CB-3:
  - the switch-off arm bit-identical (`mrb_belts` heights 11 of 11, `coast_detail` digests 18 of 18);
  - passing: B13a everywhere (within 0.0040); B13c at 800 km (1 260 m, inside the re-derived real 314-3 073 m) and on
    3 of 4 belt-centred 3 200 km windows; the belt land less `E` halves on the planet (3.0-4.7 -> 0.7-1.8 km);
    planet CB-S2 3 of 5, B7 50 m/km; B4 5 of 5;
  - **failing, with numbers:** CB-S2 0 of 5 at 3 200 km (0.74-0.84, 31337 0.31); B7 105 m/km at 3 200 km and
    131 at 800 km; B10 2 of 5 and B11 2 of 5 (planets 12345 and 71077345: 18 % of land above 2 km); B13b 1 of 5 at
    3 200 km and on the planet, +139 % at 800 km (plains above the belt-free world's: the anchor at 800 km, and,
    inferred, `S0` normalised on its own range carried into metres by Ruling IL's share); 31337's high bare north
    edge higher (rows 0-100 median 1 495 -> 1 908 m: the remap's fixed top is now that edge); section 11.6's Ruling KI
    guide 29 % at 3 200 km; and section 11.8's anchor kill trips (frozen land at 800 km 12.7 -> 20.2 % where the
    gate is shut and the stamps scale with the planet's anchor), not reverted: the owner's choice (O3);
  - the ground under the belts is not low in `S0` (1.7-2.5 times the plains' height on two seeds), so the levelled
    ground under a belt stays at 1.2-1.9 km at a 4 km peak (README section 5);
  - frames: 800 km now draws its belt, without CB-2's crest snowfield, but **worse at x16** (smooth crest under the
    texture); 31337's drowned fold strips gone; planet 12345's thin crest on a broad pale highland;
  - item 4, the type-end plunge (31337's margin 8-13, 120 m mean crest against a 3 516 m aim): typing the margin on
    the planet, not small; recorded.
  21 named mutants, 21 red, CB-2's survivor `ground_unused` among them (README section 8). `par_test.py`: 7 452
  passed, 0 failed, 230 ignored, 81 binaries.
- **CB-3b, built (the causal ground read at the stamped field's scale, Ruling KP).** Ruling KP (2026-12-15): (a) keep
  the planet anchor; (b) read `S0` over the stamped field's range. The ablation ran first, on CB-3's worlds, and
  confirmed CB-3's inference: with no levelling the plains stood 26-231 % above the belt-free world's at 3 200 km;
  the remap took most back, and Ruling IL's keep share carried the rest (-13 to +23 % with it off). Built:
  `belt::ground_field` takes `top`, the stamped field's highest value (`compute_height` over every margin's old
  stamp, computed in `tectonic_substrate` before the stamps are dropped, only under the switch), and reads land as
  its height above the coast over the stamped field's; the sea and the coast are untouched, and the map never
  stretches past `S0`'s own range. Measured (`cartalith-native/docs/evidence/causal-belts-cb3b-2026-12-15/README.md`;
  3 200 km five seeds, 800 km 123456, the planet five), CB-3 -> CB-3b:
  - the switch-off arm bit-identical (`coast_detail` digests 18 of 18, `mrb_belts` dumps 4 of 4);
  - passing now: B13b 1 -> 4 of 5 at 3 200 km and 1 -> 5 of 5 on the planet (within 1.3 %); B10 above 2 km 2 -> 4 of
    5 and above 4 km 2 -> 5 of 5; B11's largest bodies on planets 12345 and 71077345 30.5 and 24.2 -> 6.4 and 8.6 M
    km^2; B13c 3 -> 4 of 4; CB-S2 at 800 km 0.51 (in); 31337's north edge 1 908 -> 1 256 m (the belt-free world's
    1 221 m; f1 813 m); Ruling KI's guide on belt maps 29 -> 9 % at 3 200 km; the belt land less `E` 0.25-1.2 km on
    the planet;
  - **failing, with numbers:** B13a on 31337 +0.0081 (CB-3 +0.0040; band 0.005; section 11.8's B13a kill trips): the
    reference's 2 000-bin sea solve puts the coast's whole bin on land, 0.3073 at the solve against 0.3000, and the
    lower plains fill that bin (README section 9); B13b on 810621 +25 % and at 800 km +67 %: the planet anchor alone
    (0 % and -3 % with the map's own), kept by Ruling KP (a); CB-S2 1 of 5 at 3 200 km and on the planet (crests now
    under half their summits on three worlds); B7 77 m/km at 3 200 km and 113 at 800 km (CB-3 105 and 131); B11 2 of
    5 (as f1); B1 1 of 5 (Ruling KN's);
  - section 11.8's anchor kill (800 km frozen land 12.7 -> 20.2 %) unchanged, accepted by Ruling KP (a); CB-T 1.00-1.12;
  - frames: planet 12345's pale highland either side of the crest is gone (the ridge stands on the plains as f1's);
    800 km's lowland is green again, its belt lower and smoother than CB-3's at x16 (the gullies are Ruling KN's).
  27 named mutants, 27 red (README section 8). `par_test.py`: 7 454 passed, 0 failed, 230 ignored, 81 binaries.
- **CB-4, built (the tiers in place of the stamp fallback, and an exact sea level).** Under the switch, where Ruling
  KF's gate is shut the world draws the **front tier**: the section's fold belt and front only, the summit held at
  `PEAK_BASE_M`, the narrowest core, no plateau (`belt::Causal::front`; `causal_sections` reads the margin at
  `v_cm = 0`). The old collision and ocean-continent stamps are no longer drawn there. The gate's thresholds are
  unchanged and choose the tier (Ruling KM O1). The world's sea level is solved on an exact order statistic
  (`cartalith_terrain::exact_world_structure_sea_level`, the engine's `world_sea_level`) under the switch only. The
  exact solve exposed a bug the stamps hid: the late breach (`orogen::breach_belt_pits`) read the front tier's enclosed
  forearc sea as a hollow and filled it into land (800 km seed 2: land share 0.336); with a causal belt drawn a cell more
  than the 50 m notch cap under the sea is left out of the breach mask (`deep_sea`). Measured
  (`cartalith-native/docs/evidence/causal-belts-cb4-2026-12-15/README.md`; 800 km 123456, 1, 2, 3, 4, 1 600 km 31337,
  4242, 71077345, 3 200 km five seeds, the planet five), CB-3b -> CB-4:
  - the switch-off arm bit-identical (`coast_detail` digests 18 of 18 on the final binary);
  - **B13a 5 of 5 at 3 200 km** (31337 +0.0081 -> +0.0009; the largest is -0.0035) and within 0.0035 on every 800 km,
    1 600 km and planet window; section 11.8's B13a kill cured;
  - section 11.8's anchor kill (800 km frozen land 12.7 -> 20.2 %) cured and reversed: 8.3 % (4.3..20.9) on `ki`, with
    the land median 504 -> 908 m (CB-3b 602); Ruling KI's guide on belt maps +16 % at 800 km, +10 % at 3 200 km, +7 %
    on the planet; frozen land is now below the app's on four of five seeds at 800 and 1 200 km (whether that is in the
    owner's accepted bands is the owner's);
  - 3 200 km and the planet as CB-3b to rounding (B6, B7 77 m/km, B10, B11, B1, CB-S2, coast D); CB-T 0.86-1.32;
  - **failing, with numbers:** B13b +23.7 % on 3 200 km 810621 and 800 km 3 of 5 (123456 +66 %, seed 1 -17 %: the planet
    anchor, Ruling KP (a), and a front belt that covers 0.89 of the island); the front belts' bars at 800 km: CB-S2 4 of
    5, B2 3 of 5, B3 2 of 5 (ridges 14-20 km on seeds 2-4), B4 2 of 5, CB-S1 2 of 5 (B6, B7 read nothing on a front
    window); the land median 280-350 m above CB-3b's on 800 km seeds 1 and 2;
  - frames (13 sheets opened): 3 200 km and the planet as CB-3b; the gate-shut windows replace the stamp's thin ridge
    with a belt of real width (800 km seed 4 and 1 600 km 4242 better), but the regular fold trains read as a washboard
    on plains and as thin straight spits into the forearc sea (800 km seeds 1 and 2, 1 600 km 71077345 at x1 and x4),
    and the crest is smooth at x16 on every front window (Ruling KN's). Ruling KM O1 is re-judged on the sheets by the
    owner.
  39 named mutants, 38 red; the one survivor, `sea_wiring_off`, is guarded by the harness's B13a (README section 8).
  Opus verifier (2026-12-15): re-ran the switch-off identity (`coast_detail` k1 and f1, 18 of 18 digests equal to
  CB-3b's), B13a on the five 3 200 km seeds and five 800 km seeds, B13b at 800 km and the 800 km `ki` frozen land
  (8.26 %, 4.35..20.95), each equal to the README's to the digit; moved the breach's deep-sea rule into
  `breach_leaves_deep_sea` with its own test, which kills `deep_sea_ungated` (the builder's second survivor); found
  the 800 km spits are core-zone cells (90-99 % of the land gained over f1 on seeds 1-3) that `belt::join_envelope`
  lets stand out of `S0`'s sea, striped by the fold field. `par_test.py` on the final tree, rebased on `c74a9167`: 7 461 passed, 0 failed,
  230 ignored, 81 binaries.
- **Also.** BR-2, BR-3 and LB-4 below are still what the app draws. BR-4 stays parked on the local branch
  `br4-drainage`; it and BR-5 are replaced by this design.
- **CB-5's Python prototype (section 11.8), run 2026-12-15: no-go as section 11.1 states it.** No code changed.
  `cartalith-native/docs/evidence/causal-belts-cb5-proto-2026-12-15/` (`cb5_proto.py` on `mrb_belts` `c0` dumps of
  `b8b934b4`: 3 200 km seeds 12345, 31337 and 4242, planet 12345). Trunks were routed on the envelope (Hovius outlets,
  one in three antecedent, a graded concave floor, a 2 m/km tilt) under synthesised whalebacks. CB-R3, the share of
  outlets that carry half their catchment at the outlet cell: 0.63, 0.65, 0.82 against 0.00-0.07 with no trunks
  (planet 0.89). The courses deliver what they collect (course to outlet 1.00). 27-40 % of each strip drains past every
  course, straight down-dip; a 2 m/km tilt cannot turn a 17-35 m/km wedge. Tilts of 10 m/km, terraced synclines, long
  whalebacks and a frontal ridge reach 0.65-0.89 by seed, never 0.8 on all three, and add closed basins. On CB-4's own
  relief, trunks raise the belt's closed basins from 2-5 to 32-73. The valleys read as trenches (1.4-1.9 km deep planar
  V-gorges; 19-25 courses per world straight for over 20 km). The planet gains 400-odd one-cell pits. What would
  change is the README's section 6: CB-R3 read at CB-6; structure that drains the strips along strike; pinned floors in
  place of carved valleys; courses as km vectors; no cut under two cells.
- **Section 11 revised for it (2026-12-15, docs only).** Pinned floors as km vectors at a capped depth, no tilt,
  strips drained along strike by staggered whalebacks (CB-R3 read at CB-6; CB-5 judged on CB-R3a delivery and
  CB-R3b own-course share; no trunk under two cells); not yet run. Owner decision O7 (section 11.9) is not adopted.
- **CB-5's revised prototype re-run (section 11.8's "next prototype run"), 2026-12-15: no-go on every criterion.**
  No app or engine code changed. `mrb_belts` (test code) now dumps `.ground.f32` (`L`), `.s3.f32` (stage 3 as
  `belt::join_envelope` forms it) and `.lines.json` (`MarginLine`, which carries no points or strike) beside `.env.f32`.
  The prototype is `cartalith-native/docs/evidence/causal-belts-cb5-proto2-2026-12-15/` (`cb5_proto2.py`); it ran on
  `c0` dumps of 3 200 km seeds 12345, 31337 and 4242, 1 600 km seeds 12345 and 31337, and planet seed 12345. Its
  courses are smoothed km polylines with curvature noise; its floors are capped at 1/8, 1/4 or 1/2 of the fold
  amplitude, with no sides and no tilt; its structure arms are `rand`, `stag` and `stag_fall`; it routes by plain D8.
  - At 3 200 km: CB-R3 is 0.07/0.25/0.00 (`stag_c2`); CB-R3a at most 0.69; CB-R3b at most 0.28; CB-R4 202-588 basins;
    CB-R5 21-29 straight runs over 20 km. CB-R6's cap is broken on 26-68 trunks a world. The RMS move where `E` is 0
    is under 1 m.
  - The planet keeps no trunk: all 715 corridors are under two cells.
  - **The dumped `S3` alone holds 148/194/292 closed basins in the belt** (61/133/275 in `L` alone). The first run's
    low-passed stand-in held 1/14/9, so it hid this. **Corrected by the next run:** that dump carried BR-3's folds;
    stage 3 itself holds 45/93/93.
  - Diagnostics on filled `S3`: staggered relays cut the basins to 109/89/1 (random relays 276/335/526). The first
    run's corridor hold lifts delivery from 0.57/0.68/0.37 to 0.80/0.86/0.81. Neither reaches its bar.
- **Stage 3 drained, then CB-5's trunks a third time (Ruling KQ (a)), 2026-12-15: no-go. Python only, no Rust changed.**
  `cartalith-native/docs/evidence/causal-belts-cb5-stage3-2026-12-15/` (`stage3_drain.py`, `trunks.py`), on run 2's
  worlds with BR-3's folds off. No held corridor and no O7, as ruled.
  - **The fill works.** Raising only the belt's own closed basins, to real foreland river grades, leaves 1/4/3 of them at
    3 200 km (seeds 12345, 31337, 4242), 1/0 at 1 600 km (12345, 31337) and 11 on the planet, from 45/93/93, 12/15 and 61.
    Ground outside the belt zones moves 1.2 m rms at most. The basins come from `L`'s relief; the moat makes almost none.
  - **The trunks fail.** CB-R3b (own-course share, at least 0.8) reads 0.16/0.44/0.21 and 0.16/0.18, about the same as
    without the fill. CB-R4 on the stage-5 surface reads 106/101/210 and 51/24 (at most 30 at 3 200 km). CB-R3a 0.91-0.96,
    CB-R5 0-2 straight runs and CB-R6 0-3 trunks over the cap are near their limits after course fixes. The planet keeps
    no trunk.
  - **Cause.** The folds send the water into pits between whalebacks or out between the trunks.
  - **Found beside it, not changed:** `belt::join_envelope` adds `E` to un-levelled ground on old sea cells that the core
    lifts, beside levelled ground on old land, so a wall runs through the core (a median 775 m on 3 200 km 12345).
- **O8's order measured (folds first, then the rivers that form), 2026-12-15. Python only, no Rust changed, nothing
  adopted.** `cartalith-native/docs/evidence/causal-belts-cb5-o8-2026-12-15/` (`o8.py`, `pattern.py`, `grid.py`), on the same worlds and the drained stage 3.
  - **The rivers choosing every gap meets every bar CB-5 is judged on** on the five regional worlds (12345, 31337, 4242 at
    3 200 km; 12345, 31337 at 1 600 km): closed basins 1/4/3/1/0, CB-R3a 1.00/0.98/0.99/1.00/1.00, CB-R5 and CB-R6
    clean, RMS outside the belts 3-7 m. CB-R3b is true by construction in this order. The planet draws no fold and no trunk.
  - **Beside the Zagros and the Valley and Ridge** the junction angles and the share of streams along strike match; the water
    gathers into big rivers about half as much, CB-R2 misses on every world, and CB-R1 is over on 4242 (1.03; limit 0.8).
  - **Older rivers kept across the folds** (about one in three; a judgement, no source found) and **the trunks' own pins**
    both change the pattern little.
  - Not shown: whether erosion keeps these rivers. Found beside it: on cells twice as wide, 54-64 % of the big rivers at
    3 200 km leave by the same gap.
- **CB-6's fold shapes, 2026-12-15: not settled after two rounds. Python only, no Rust changed.**
  `cartalith-native/docs/evidence/causal-belts-cb6-shapes-2026-12-15/` (`folds.py`, `flank.py`, `read.py`); the design so far is
  `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10. Five tuning worlds, two held-out seeds (71077345, 483920), the 800 km worlds, the planet.
  - **Washboard fixed** (Ruling KR (b)): it was `fold_relief` on the forearc. With folds only where a fold belt belongs, RMS outside the
    belts falls from 3-7 m to under 1 m on the tuning worlds.
  - **31337's western comb halved, not gone:** 28 big rivers before, 12-15 after; CB-R2 9.63 before, 2.31-4.37 after (limit 1.91-2.23).
  - **Flanks without folds comb, and there are more of them now.** Over CB-R2's limit at 3 200 km: 39 of 42 flanks, old prototype 12 of 14. After a
    stand-in for erosion 32 of 36 against 9 of 14, so the new design is worse there. `orogen_dissect`'s algorithm does not cure a comb on smooth ground.
  - **The contour look stays** before erosion: coherence 0.74-0.90, real belts 0.18-0.60.
  - Closed basins 0-4, CB-F1, CB-C2 (b) and closed crest loops clean. 72-90 % of big rivers at 3 200 km leave by the same gap on
    cells twice as wide (57-76 % before).
  - **None of six real belts lies inside CB-R2's limit** when the same code reads them (1.56-6.91; only the Alps have the 8 outlets it asks
    for, at 1.56). The limit was not moved; section 11.9's O9.
- **CB-6's fold shapes, round 3, 2026-12-19: not settled. Python only, no Rust changed.**
  `cartalith-native/docs/evidence/causal-belts-cb6-flanks-2026-12-19/` (`hov.py`, `cb6f.py`, `crest.py`, `finished.py`); the study's
  sections 11.9 (O9) and 11.10. Tuned on the same five worlds; the held-out seeds 71077345 and 483920 were run once the design was frozen.
  - **Real flanks without folds drain as parallel rivers.** Peru's Pacific side, the Sierra Nevada's west side and central Chile send
    13-19 big rivers side by side, one every 41-56 km. CB-R2 as written reads them 5.80, 2.99 and 2.50, so it fails them. It puts all
    nine real flanks read outside its band. Its metric is not Hovius's: it uses the nearest outlet and counts big rivers only. Its band
    is narrower than this code's spread on real belts. **O9 is ready to ask.**
  - **Wider ridges are ready for CB-6** (spacing x 1.3, half-width 0.30-0.45): 4.4-6.1 km wide at the median and 12.5 km apart, both
    inside the real range. Coherence is unchanged (0.80-0.84 at 3 200 km; real 0.18-0.60).
  - **Highs and lows of `E` along strike are not kept.** Their amplitude was read from nine real windows: 0.10 of `E` at the divide,
    0.29 at half-flank. Laid along the margin's arc length, they drew creases. Laid as seamless noise, they helped the tuning worlds'
    bare flanks and made the held-out ones worse.
  - **The engine's finished world combs too.** On 31337's west it sends out 26 big rivers, against 15 on the smooth surface. 31337's
    west with the round's design: 13 big rivers (28 in the first prototype), inside the real span by mean spacing, about 1.6 times
    the real top by Hovius's reading.
- **CB-6's fold shapes, round 4, 2026-12-19: passes on its folded flanks except one; the build specification is written and
  waits for O10. Python only, no Rust changed.** `cartalith-native/docs/evidence/causal-belts-cb6-folded-2026-12-19/` (`hk.py`,
  `k6.py`, `tab.py`); the study's sections 11.5 (CB-R2), 11.9 (O10) and 11.10 (round 4). Under Ruling KX; tuned on the same five
  worlds, the held-out seeds run once the design was frozen.
  - **The Hovius reader had two faults, fixed in `hk.py`.** It took a flank's half-width from belt ground the flank does not reach:
    on 31337 at 3 200 km, two mainland ridges 300-400 km behind the island arc gave the arc's inner flank 368 km, so it read 10-12
    on every arm. It also counted outlets at a flank's lateral end. Round 3's "1.6 times the real top" on 31337's west was that
    reader's. Real flanks by the fixed reader: Himalaya 0.54, Alps 0.74-0.85, Peru 1.67-1.71, Sierra Nevada 1.84-1.86, Chile
    1.45-1.67; all at or under 1.86.
  - **Folded flanks pass CB-R2 but one.** Held out: 0 of 14 over 1.86, before and after the erosion stand-in. Tuning, four draws:
    1-2 of 46-48, all on 1 600 km 12345 `0+`, a half-bare flank (0.59) whose front is a bay across the strike. The bare belt
    fails there too (3.28 after the stand-in). **O10 is ready to ask.** CB-F1, CB-F2 (0.991-0.999), CB-C2(b) and CB-R4 (5 at
    most) pass.
  - **Coherence is CB-8's.** Every kept design reads 0.68-0.90 on the stage-5 surface (real 0.18-0.60). After the stand-in it
    reads 0.32-0.60 on the tuning worlds, and 0.66-0.72 on held-out 1 600 km 483920, where the stand-in, counting in cells,
    cuts half as far.
  - **The contour look: the strike turned by smooth noise (15 degrees, 30 km lattice) and axes that turn toward it over 40 km.**
    The fan of folds turning in step is broken, and the whalebacks run oblique and varied. Ridge length at the 90th percentile
    falls from 69.6 to 58.3 km (the Zagros: 61). Round 3's dashed seam and S-swirl both came from `lic`, which was not kept.
    **Stale (corrected 2026-12-20):** both lengths were read on the prototype whose fold numbering ran backwards, on
    surfaces not drained. Drained, on today's dumps, round 4 reads 18.4 / 69.4 km at p50 / p90 as committed and
    20.4 / 72.3 km numbered tip to tip (`causal-belts-cb6-rust-2026-12-20/README.md` section 2).
- **CB-8 in Python, 2026-12-20: no erosion passes every bare flank yet; no build specification; O11 is owed. Python only,
  no Rust changed.** `cartalith-native/docs/evidence/causal-belts-cb8-erosion-2026-12-20/` (`cb8.py`, `cells.py`, README);
  the study's sections 11.7 (CB-8 row), 11.8 (rock row), 11.9 (O11) and 11.10 ("CB-8 in Python"). Tuned on eight worlds at
  800, 1 600 and 3 200 km; the held-out seeds 71077345 and 483920 were run once the design was frozen.
  - **The best erosion is network growth with the folds kept** (`grow+K=2+D=0.5+keep=1`: stream power in km with creep,
    the belt rising from its belt-free ground). It passes the folded flanks (1 over of 34, Ruling KZ's flank) and brings
    coherence into 0.18-0.60 on 17 of 20 surfaces (held-out 483920 at 800 and 1 600 km reads 0.63-0.69).
  - **It fails four bare flanks, all 117-239 km wide** (2.0-2.47 against 1.86), and breaks one that stage 5 passed
    (1 600 km 71077345 `1+`, 0.91 to 2.41). Every bare flank narrower than 117 km passes. The real bare flanks that read
    are 97-107 km wide, and every real flank wider than that is folded. Stream power without uplift combs.
  - **No erosion tried is grid-independent, the stand-in included:** at half the cell size the cut is 0.55-0.75 as deep. The
    cause is the D8 router on slopes where the flow has not gathered, not area counted in cells as round 4 said. (Half of
    it: channels one cell wide are the other half, and a fixed network grid cures both; entry below, 2026-12-20.)
  - **Round 4's CB-R2 readings were taken on surfaces with internal pits** (2-55 % of a belt uncounted). Drained, its
    folded verdict holds. Some bare readings move a long way: 1 600 km 12345 `0+` bare reads 0.66 and 0.90, not 1.60 and 3.28.
  - **Rock-aware erosion does something** (section 11.8's early check, 3 200 km 4242, a stand-in rock map that follows the
    folds). CB-C2 (d) reads 0.18 with limestone crests and 0.125 with sandstone at the engine's contrast 0.5, and 0.39 at 1.0.
    The kill condition is not met for carbonate cover.
- **CB-6 thrust sheets on wide bare flanks in Python, 2026-12-20 (O11 option 2, Fable's advice): two of the four failures
  fixed, three flanks over 1.86, so O11 is parked for the owner; no build specification. Python only, no Rust changed.**
  `cartalith-native/docs/evidence/causal-belts-cb6-sheets-2026-12-20/` (`sheets.py`, `why1.py`, `fronts.py`, README,
  `results/tables.md`); the study's section 11.9 (O11, with Fable's advice recorded as advice) and 11.10 ("Thrust sheets on
  wide bare flanks"). Sheets at twice the cover's spacing on the outer half of bare flanks wider than 110 km, wedge-top fill
  between them, then CB-8's candidate; every surface drained before it is read; with the sheets off, CB-8's reading is
  reproduced.
  - **Fixed:** 3 200 km 31337 `0+` (2.15 to 1.17) and 800 km 71077345 `0-` (2.0 to 1.64 on all three surfaces), at a
    threshold of 90, 110 or 130 km.
  - **Still over:** 3 200 km 12345 `2+` (2.46; its front is mostly on seas enclosed by land) and 1 600 km 71077345 `1+`
    (2.26-2.41; CB-8's inherited drainage: `pre=0.75`, 75 % of the rise standing from the start, reads 0.89 on that flank).
  - **New over:** held-out 1 600 km 483920 `0+`, draw 1, 1.15 to 2.99.
  - No folded flank changes; B13a and B13b are 0; coherence on the sheets is 0.24-0.75 (over 0.60 on two 800 km worlds).
  - **Multiple flow directions** (`cb8.py`'s `mfd`) fix neither the grid dependence (half the cell size still cuts 0.58-0.59
    as deep) nor `1+` (2.21).
- **Early uplift (`pre`) on column 4 in Python, 2026-12-20 (Ruling LA (c)): no value fixes 71077345 `1+` without
  regressing a passing flank, so no build specification. Python only, no Rust changed.**
  `cartalith-native/docs/evidence/causal-belts-cb8-pre-2026-12-20/` (`pre.py`, README, `results/tables.md`); the study's
  section 11.10 ("Early uplift") and 11.9 (O11). The setup:
  - column 4 is stage 5 + the sheets + CB-8's candidate;
  - `pre` 0.25, 0.5 and 0.75 were each applied to every flank: the tuning worlds first, then held-out 71077345 and 483920
    at 800, 1 600 and 3 200 km on three surfaces.
  - **`pre` 0.75 fixes 1 600 km 71077345 `1+`** (2.26-2.41 to 0.89 on all three surfaces), but takes 800 km 12345 `0-`
    and `1-` over the bar (1.76 to 1.93 and 1.82 to 1.99).
  - **`pre` 0.25, chosen on the tuning worlds by a rule written before the held-out seeds were read,** regresses
    nothing and leaves `1+` at 1.93-2.19.
  - 12345 `2+` reads worse at every value (2.55-2.72). Held-out 483920 `0+` draw 1 reads 2.25 at every value (2.99 in
    column 4).
  - B13a and B13b are 0.
  - **Asymmetric sheets** (forelimb 0.35, `sheets.py`'s new `fl`) change no verdict at `pre` 0.25. They leave 800 km sheet
    coherence at 0.68-0.77.
  - `K t` 4 at 800 km brings 800 km sheet coherence into span (0.75 to 0.42): CB-8's grid dependence.
  - **The frames' straight ruled river strokes are the frames' D8 over planar ground**, not valleys in the surface.
- **CB-8's erosion made independent of cell size, column 4 re-read with it, in Python, 2026-12-20 (Ruling LA (e) and (f)):
  the cut depth is fixed; 1 600 km 71077345 `1+` and 3 200 km 12345 `2+` are not. No build specification for CB-8;
  the thrust sheets' specification is drafted. Python only, no Rust changed.**
  `cartalith-native/docs/evidence/causal-belts-cb8-cells-2026-12-20/` (`cellsize.py`, `col4.py`, `spread.py`, `seas.py`,
  README, `results/tables.md`); new options in `causal-belts-cb8-erosion-2026-12-20/cb8.py` (`lam`, `vf`, `net`, `smooth`,
  `share`; absent, the old path is unchanged); the study's sections 11.9 (O11, with the ruling) and 11.10 ("CB-8's cell
  size", "Thrust sheets on wide bare flanks: the build specification"). CB-R2 is read under Ruling LA (f): 1.86 binds on 6
  or more outlets, 3-5 by eye.
  - **The cause has two parts:** a D8 cell drains a strip one cell wide where the flow has not gathered, and a channel is
    one cell wide where it has. A floor on the area fixes only the first (a plane reads 1.005 and 0.97, a noisy flank
    0.70). A channel-initiation threshold does not fix it.
  - **The fix:** drainage area found on a fixed 1.5625 km network grid (`net`, the identity at 3 200 km), each fine cell
    taking its block's. At half the cell size it cuts 0.99-1.015 as deep on four real worlds (the candidate 0.50-0.58),
    coherence within 0.06. `net+smooth` (the area interpolated between blocks) reads 0.92-1.04 and is named the round's
    erosion, on the tuning worlds and the frames.
  - **Column 4 with it** (sheets numbered tip to tip): `1+` falls from 2.26-2.41 on 6 outlets to 1.96-2.05 on 5 (`smooth`;
    judged by eye under Ruling LA (f)) or 2.20-2.32 on 6 (`net`). Its outlets stay on one bay (spread 0.07-0.08).
    12345 `2+` is unchanged (2.46 on 12). Held out at 800 and 1 600 km, `smooth` fails no binding reading, `net` five.
    800 km coherence comes into span (sheets 0.43-0.74 to 0.29-0.41). B13a and B13b are 0.
  - **`pre`, re-tested after the fix (Ruling LA (i)):** 0.75 no longer fixes `1+` (1.34-2.40) and takes two flanks over;
    0.25 takes one over and fixes nothing. Not adopted.
  - **12345 `2+` is judged by eye for now (Ruling LA (h)),** until the lake and basin work shows whether the comb or the
    enclosed seas are unrealistic. Under it, `net+smooth` fails no design surface; the 3 200 km `none` control's 71077345
    `2-` (2.02 on 8) fails on every arm.
  - **The sheets' forelimb (0.35)** changes no binding verdict. **Real outlet spread** by our reader: 0.65-0.98 on the
    flanks that read.
  - **The cost:** at 800 and 1 600 km the erosion draws the 3 200 km map's network (no channel under 1.5625 km; block
    steps under `net`, straight trunk trenches under `smooth`, frames opened). Erosion detail below that needs another
    pass: the owner's.
  - **Mutants:** the block area counted in fine cells is killed by the depth bar (0.38, 0.47); `smooth` made nearest
    survives it (it is `net`), so `smooth` is judged on the frames.
- **Thrust sheets' build specification reviewed and edited, 2026-12-20 (Ruling LA (o), (p)); docs only, no Rust changed.** An independent Opus review stood in for the owner: 15 edits applied to study §11.10 (S1 spelled out, S3 forearc read as a subaerial accretionary prism, S6 salt, S8 formula, new bars and mutants); the sheets are built in Rust next, behind the hidden switch under `tect.belt_causal`; built the same day (entry "CB-6's thrust sheets").
- **CB-7's study, 2026-12-20 (Ruling LA (r)): the rock drives vergence, the exposed beds and the erosion coefficient; a
  draft build specification for an independent review (study §11.11). Python and docs only, no Rust changed; not built.**
  `cartalith-native/docs/evidence/causal-belts-cb7-study-2026-12-20/` (`lith.py`, `cb7.py`, README, `results/`, `frames/`).
  - **Sourced review** (README section 2): Dahlen 1990, Clift and Vannucchi 2004, Schmalholz and Mancktelow 2016, Stock
    et al. 2005, Hoek and Brown 1997 and Zondervan et al.'s 2022 abstract read; the rest abstracts, each row saying which.
  - **`lith.py`** ports `foreland::column_at`/`beds_at` and `cartalith_noise::hash`: 0 mismatches over every cell of three
    dumped worlds.
  - **Vergence by detachment** (shale and basement folds with the sheets' forelimb, salt folds symmetric): forelimb ratio
    over round 4's 1.42-1.58 shale, 1.55 basement, 1.00-1.01 salt at 800 and 1 600 km, the salt mutant 1.52-1.55; at
    3 200 km a fold is 4-6 cells and shale reads 1.05-1.16. No CB-R2 verdict moves.
  - **The bed intersect** (crests on the competent member, synclines in the weak beds, fill above): CB-C2 (c) 0.998-1.000
    and 1.000 at stage 6, both mutants 0.11-0.30.
  - **Rock in CB-8's erosion**, `(kappa / 0.8) ** c` re-cut every step: no binding CB-R2 failure on any arm; 1 600 km
    71077345 `1+` reads 1.28 on 7 (c 0.5) and 1.38 on 8 (c 1); relief on competent over weak rock, against rock-blind,
    1.19-1.64 at c 1 and 0.91-1.21 at c 0.5; CB-C2 (d) reads negative at every c (it measures structure; G6 replaces it
    in the belt); crests on the member after erosion 17-61 % rock-blind, 9-43 % at c 1; p90 cut up 1.4-2.1x at c 1.
  - **Found:** the engine's forearc is granite (85-99 %), so rock moves the cut onto the fold belt; a straight-edged gap
    in the sheet ground became a straight scarp, fixed in the prototype by giving the prism's rock to the whole outer
    forearc. Owner questions owed: forearcs by trench sediment, the contrast `c`, crest breaching (OUTSTANDING).
- **CB-7's spec review, 2026-12-20 (Ruling LA (r), (v), (w), (y), (z), (aa), (ab)): study §11.11 revised to the owner's
  settings and Fable's four faults prototyped; not ready to build. Python and docs only, no Rust changed; not built.**
  `cartalith-native/docs/evidence/causal-belts-cb7-study-2026-12-20/` README section 12, `cb7r.py`, `results/review.jsonl`,
  `frames/review_*.jpg` (3 200 km 4242 and 1 600 km 71077345, blind, before and after, opened).
  - **Settings applied:** `c` 1; forearcs by trench sediment (G-R6: accretionary on 0.43 of margin points, mutant 1.0);
    the member 1.3 times with folds and sheets widened with it (G-R9, one constant, every reader).
  - **Gaps fixed in the text:** `t0` defined; G-R4 named as replacing LB-3's syncline contact; G4 true only with the new
    level at zero and outside the isograd band.
  - **Faults:** (1) the knife-edge strike valley at the core's edge: an isograd band (G-R11) takes it from 339 to 56 m on
    71077345 (blind 289; `ISO_KM` 0 mutant 239) but fails LB-B5 there (31.6 % schist); (2) speckle 0.114 to 0.003 on
    4242 (G-R12; mutant 0.096) and the member in synclines and round noses (G-R13; stage-6 synclines weak 0.639, mutant
    0.933), proud of its neighbours on 4242 (32 m against blind's 11) but not on 71077345 (2.8 m, as blind), its one-cell
    rings reading as etched lines at 1 600 km; (3) the rock's straight edges gone (G-R10), the basement arch's zone edge
    not (unmeasurable without Rust); (4) forearc relief p50 259 m with (v) alone to 301 m with fractured crystalline rock
    (G-R14, F 0.5; blind 376; mutant 247).
  - **No regression found:** no binding CB-R2 failure; coherence 0.28 and 0.35; B13a 0.
  - **Owner questions owed** (OUTSTANDING): the band against LB-B5; F 0.5 or 0.8; the one-cell outcrop; the arch's edge.
    Answered by Ruling LA (af); entry below.
- **CB-7's wider-outcrop study and zone warp, 2026-12-20 (Ruling LA (af)): study §11.11 reviewed, ready to build (in
  Rust, Ruling LA (ah)). Python and docs only, no Rust changed; not built.** README section 13 of
  `cartalith-native/docs/evidence/causal-belts-cb7-study-2026-12-20/`, `cb7w.py`, `results/wide.jsonl`,
  `frames/wide_*.jpg` and `frames/zwarp_*.jpg` (1 600 km 71077345 and 3 200 km 4242, opened).
  - **Answers applied:** LB-B5 counts gneiss only (G5: 71077345 gneiss 0.000 / 0.004 at stages 6 / 7, cover 1.000 /
    0.996; mutant 0.997); `F` 0.5 (G-R14).
  - **The etched lines:** not a narrow outcrop (it is as wide as the folds' own ~18 degree limbs make it; drawing it at
    that dip changed nothing) but the rock factor resolved finer than CB-8's 1.5625 km network. G-R15 reads it at the
    network's resolution: on 71077345 the band edge's roughness 1.79 to 1.25 times rock-blind's and fold ground's 1.31
    to 1.16 (G14; mutant `k` 1: 1.79, 1.31); 4242 bit-identical. A km gaussian (`ks`) not kept (at 1 km it halves
    4242's member relief).
  - **Zone 3's edge:** G-R10 (b) reads `p_basement` at the displaced point; 4242's zone 3 +1 252 / -2 214 cells, its
    edge 305 to 376 cells (mutant amplitude 0: no change); framed.
  - **G6 restated:** the review's relief ratio was red on the reviewed design (0.81, 0.96); `lift` (the member's share of
    ridge tops over its share) 1.53 and 1.74 against rock-blind's 1.02 and 1.07; bar 1.25; mutant `c` 0 red.
  - **No regression found:** no binding CB-R2 failure; G10 44 / 289 m on 71077345; coherence 0.49 and 0.28; B13a 0.
  - **Left for the build:** the line along the fold belt's outer edge is CB-8's carve edge (rock-blind has it, fainter;
    Ruling LA (ac), (ag) (2)); G15 and G14 at 800 km are the build's first checks.
- **Next.** Ruling KS (2026-12-15) adopts that order: folds first, then the rivers that form; CB-5 is dropped and not
  built. Stage 3's fill moved into CB-6, which is built with its folds (entry below); the thrust sheets wait on O11. The front-tier arc core (Ruling KR) is built (entry below); the wall above was fixed in the same change.

### Mountain belts: CB-6's stage 5, the folded flanks (Rulings KS, KX and KZ, 2026-12-20)

- **What.** Under `tect.belt_causal` (off by default) the engine builds stage 5 of `MOUNTAIN_BELT_REALISM_STUDY.md`
  section 11.10's round 4 over the joined field `S3` (`cartalith_terrain::belt::structure::build_structure`, called after
  `join_envelope` in `tectonic_substrate`): stage 3's own basins filled at a graded 0.2-1.5 m/km (`fill_own`); with
  `tect.belt_folds` (on in the app) whalebacks on the fold belt, internal zone and retro wedge, thrust sheets twice as far
  apart on the arches, the core and basement columns, along a strike across the fall of `E` (the margin's normal on the
  core and plateau, `belt::Belt::normal`) turned by 15 degrees of smooth noise, placed once longest first on a 3.125 km
  grid from candidates in planet km, drawn as lenses under BR-3's cap and 0.8 of `E`; then the synclines filled at
  0.5 m/km. `BeltEnvelope::structure` records the whalebacks (metres) and their axes (planet km). Under the switch BR-3's
  `fold_relief` no longer joins the envelope (`folds: p.tect.belt_folds && !p.tect.belt_causal`), which ends the forearc
  washboard. (f4): `level_land`'s second call site needs nothing (stage 5 is added after the levelling, in metres).
- **The prototype's fault, not ported.** Round 4's `k6._place2` and `folds._place` numbered each fold's forward half
  backwards (`T = (total - 0.5 - e) / total` in storage order): every prototype whaleback dipped just past its middle and
  ended blunt at one tip. The Rust numbers tip to tip (`place`; test and mutant). Round 4 re-run with only that line fixed
  moves ridge length p50 / p90 from 18.4 / 69.4 to 20.4 / 72.3 km on the tuning worlds (drained, today's dumps); round 4's
  README's 18.9 / 58.3 km was read on the faulty prototype's undrained surfaces.
- **Python against Rust** (`cartalith-native/docs/evidence/causal-belts-cb6-rust-2026-12-20/README.md` section 3; every
  surface drained, same geometry): folded flanks over Hovius's 1.86, round 4 as committed / fixed / Rust: tuning 0 of 13,
  0 of 12, 0 of 12; held out (71077345, 483920 at 3 200 and 1 600 km) 0 of 6 each; Rust's highest folded reading 1.65.
  Coherence 0.85 (0.72-0.91, real 0.18-0.60: CB-8's), ridge width 4.7-4.9 km, spacing 12.5-14.1 km, length p50 / p90
  19.2 / 69.6 and 21.1 / 80.1 km, as Python's. Bare flanks unchanged (CB-8's and O11's). CB-F2 0.996-1.000, no closed
  crest, CB-F1 and CB-C2 (b) 0 cells.
- **Unchanged:** switch-off `coast_detail` digests 18/18 identical to the arc cores' final file (3 200 km and the planet
  included; no golden moved); B13a within 0.005 and B13b within 1.7 points of the arc follow-up on its eight B13 worlds.
- **Frames opened** (x1 and x4, 31337 west, 12345, held-out 71077345, 800 km seed 1's front tier): as Python's; on 800 km
  seed 1 40 of 38 266 land forearc cells carry any fold (lens edges), no fold train.
- **Verified by:** 23 unit tests in `belt::structure::tests`, `Belt::normal`'s, the engine's
  `belt_causal_stage_5_stands_whalebacks_on_the_joined_field`. 71 of 73 named mutants are killed, one at a time
  (README section 6; `fill_lowland_steep` since 2026-12-20, by `a_plain_that_drains_already_is_not_raised_by_the_lowland_grade`: a
  sea, a zone-NONE plain at 0.5 m/km, a larger zone pit). Of the two that survive, `write_back_all` is equivalent (at or above about 1e-8
  and at 0) and `strike_e_km_huge` needs a bent `E`. `StructureInputs`, `AxisPoint::y_km` and the `DRAW_*` rows are documented; no
  behaviour changed (the source diff is doc comments only). `par_test.py` on
  the tree rebased onto origin `7d1e81b7`: 7 537 passed, 0 failed. `cargo ndk -t arm64-v8a build --release` of `cartalith-terrain` and
  `cartalith-engine` finishes.
- **Not in it:** the thrust sheets on wide bare flanks, built after it behind their own switch (entry "CB-6's thrust sheets"); CB-7's rock (under the switch the rock column
  no longer reads BR-3's fold field, so LB-3's syncline shale is gone there until CB-7 reads `BeltEnvelope::structure`);
  CB-8's erosion.

### Mountain belts: CB-6's thrust sheets on wide bare flanks (Ruling LA (e), (o), (p), 2026-12-20)

- **What.** Under `tect.belt_causal` and `tect.belt_folds`, a new hidden switch `tect.belt_sheets` (off in
  `params::defaults()` and `WorldParams::defaults`, `params::NOT_OFFERED`) builds step 5b of `MOUNTAIN_BELT_REALISM_STUDY.md`
  section 11.10 (S1-S9) in `cartalith_terrain::belt::structure`:
  - S1-S3: each collision and ocean-continent margin's flanks are measured to the divide, and on a flank at least 110 km
    wide of which under half is fold or sheet zone, its outer half (over the 10 m toe, off the sea and every ridge zone)
    is sheet ground (`structure::flank::sheet_ground`);
  - S4-S8: a second `whalebacks` pass (`Pass`: salt 86, lengths times `SHEET_K`, a forelimb down the smoothed envelope's
    fall, `front_field`) draws sheets 2 x 1.3 times the folds' spacing apart;
  - S9: clipped to their ground and joined with the folds by the higher before step 7's fill.
  `Structure` gains `sheet_m`, `sheet_axes` and `sheet_ground` (empty with the switch off); `fold_m` and `axes` stay the
  folds' alone. `mrb_belts` has an arm suffix `+sh` and dumps `.sheet.f32`, `.sheetground.u8`, `.sheetlen.json`, `.s5u.f32`.
- **Measured** on 15 worlds (800, 1 600, 3 200 km; seeds 31337, 12345, 4242, 71077345, 483920;
  `cartalith-native/docs/evidence/causal-belts-sheets-rust-2026-12-20/README.md`):
  - S1: the Rust sheet ground agrees with the prototype's `sheets.ground` on the same dump on 99.57-100 % of the union
    (12 worlds; 3 have none in either);
  - 0 sheet cells on fold ground, at the toe, on the sea or off their ground; CB-F1, CB-C2 (b), CB-C3 0; B13a at most
    0.00005, B13b at most 0.01 %; CB-F2 on sheet crests 0.955-1.000; ground within 0.31 % of the prototype on every world;
    sheets placed 57 / 9 / 50 against the specification's 62 / 9 / 41-44; pooled lengths within 25 %;
  - **not met as written:** the forelimb on 12345 (0.951 at 3 200 km, 0.991 at 1 600 km; the prototype on the same dumps
    0.98 and 1.126; 1.349-1.519 elsewhere), where the sheets are low on flat NONE-zone ground; CB-R4 +1 on 1 600 km 31337,
    a 257 km2 lake basin on zone-NONE ground split in two by a sheet (area 441 -> 413 km2). Both are the bars' to decide
    (README section 4). **Restated by the owner the same day** (Ruling LA (t), (u), (ad)): the forelimb on sheets over
    50 m reads 1.348-1.524 on every world but 12345 (3 200 km 1.02-1.11); closed-basin area on sheet ground does not grow
    on any world but 1 600 km 12345 (+70 km², two NONE basins merge); 12345 is judged by eye (entry "CB-8's fade");
  - the specification's 800 km 31337 ground figure (73 800) was read on an older stage 3: the prototype on today's dump
    reads 88 611, the Rust 88 607.
- **Unchanged with the switch off:** the 18 `coast_detail` digests identical to the base commit's and CB-6's file; the
  folds-only `c0` arm's 105 dumps at 3 200 km byte-identical to the base build's; the folds' field and axes bit-identical
  with the sheets on (unit test).
- **Frames opened** (x1, x4; 3 200 km 31337 and 12345, 1 600 km 483920, 800 km 31337): the formerly smooth bare flanks
  carry long strike-parallel ridges with trunks running along strike between them; cut lenses at the clip show at x4; on
  12345 the sheets are too low to read.
- **Verified by:** 7 new unit tests (S1-S3 worked by hand on a synthetic flank, the join and switch, the forelimb, the
  length scaling, numpy's readers, the 2-d tree, a margin piece's arc and normal); 21 of 21 unit mutants killed, each
  alone on a fresh build; the params mutant (`belt_sheets` on in `params::defaults`) killed; each of the specification's
  12 world mutants, alone on a fresh `mrb_belts`, turns its bar red (B13's by its structural clause: the sea guard's
  removal moves B13a at most 0.00011; README section 7). `par_test.py` on the tree rebased onto origin `902a194d`:
  7 549 passed, 0 failed; `cargo ndk -t arm64-v8a build --release` of `cartalith-terrain` and `cartalith-engine` finishes.
  Opus check owed.
- **Not in it:** nothing reads `sheet_ground` on a finer tile yet (`build_structure` has one caller); CB-7 does not read
  `sheet_m`; CB-R2 on the finished world is CB-8's.

### Mountain belts: CB-8's erosion of the causal belt, rock-free (Ruling LA (e), (f), (h), (i), (l)-(n), 2026-12-20)

- **What.** Under `tect.belt_causal` (off by default), wherever `tect.orogen_relief` runs, the relief stage
  (`generate_terrain_inner`) erodes a causal belt's ground with `cartalith_terrain::belt::dissect::dissect`. This is the
  Python's `grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1`, built to `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10's "CB-8's
  build specification, rock-free" (D1-D11), which was written first in this lane:
  - stream power with creep, `K t` 2, `D t` 0.5 km², 120 steps;
  - each step routed by a priority flood with first-in, first-out ties;
  - the drainage area found on a 1.5625 km network grid and interpolated between blocks, each off-ground block taking its
    exact nearest free block (`nearest_free`, scipy's tie order);
  - the belt lifted back at a steady rate from its rise (`BeltEnvelope::rise`, `dissect::rise`: stage 5 with the folds,
    and so the sheets, left out, less the belt-free ground), and floored at `min(input, sea + 10 m)`;
  - on world maps the router, the creep and the ground read across the seam.

  In the same place the relief's gully term is held off every drawn zone (`cb8_relief_zones`), and the stand-in
  `orogen_dissect` is pinned on the causal zones (its new `causal` argument). `mrb_belts` dumps CB-8 on stage 5
  (`MRB_STAGES`: `.s7.f32`, `.rise.f32`, `.cb8.json`) and reads the depth bar (`MRB_TWOX`).
- **Measured** (`cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/README.md`; 14 worlds at 3 200, 1 600
  and 800 km, folds on and off):
  - **Python against Rust on the same stage-5 surfaces:**
    - coherence and median cut are the same on all 28 world-arms, and CB-R2 on every flank of 27;
    - cell difference p99 at most 0.46 m at 3 200 km and 0.05 m at 1 600 km;
    - at 800 km, up to 49 m. That is the prototype's window padding its blocks with edge copies, as is the 1 600 km max
      of 134 m: the same Python on the whole map matches the Rust to 0.036 m. On the 28th world-arm (800 km 4242 `0+`, folds off) the Python finds no
      reading and the Rust reads 2.28 on 7.
  - **CB-R2 with the folds on: one binding failure, 800 km 71077345 `0-`** (a bare flank 141 km wide, 2.15 on 7, the
    Python's too: O11's class, which the sheets address). Three flanks are judged by eye: 3 200 km 12345 `2+` (2.09 on 9),
    1 600 km 483920 `0+` (3.23 on 4: a parallel-gullied coastal strip over a dendritic interior), and 800 km 12345 `1-`.
    1 600 km 71077345 `1+` reads 1.53 on 4.
  - **The other bars:**
    - depth at half the cell: 0.923-1.044;
    - coherence: 0.28-0.47 (stage 5: 0.50-0.89);
    - B13a within 0.0042, and no B13b line newly over 15 % (800 km seed 1 comes under, -15.1 to -11.3 %);
    - bit-identical between processes and thread counts;
    - the bar mutant `K t` 0.5 turns CB-R2 and coherence red.
  - **Cost (CB-T, at most 1.5 times): not shown on this load.** At 3 200 km the two least loaded repeats read 1.34 and 1.46
    times the switch-off arm, and the median of the five is 1.50 (the machine at 100 % on most samples). The planet reads
    1.19. To be re-measured on a quiet machine.
  - **Outside the zones (corrected 2026-12-20): CB-8 itself carved far land.** D1's ground (`E` over 10 m) reached up to
    212 km past every zone: 5 343-108 444 cells per world more than 20 km out, read on stage 5 against CB-8's surface.
    Its edge, the envelope's toe, drew straight seams (on 800 km 4242 a median step of 58 m, against 9 m before). This
    bullet first named the sea solve and the late erosion as the cause, unablated; they only carried it on. Land share
    far out moved by at most 0.0021. Bounded since by D12 (entry "CB-8's fade").
  - **The first build's nearest free block was a Dijkstra**, which moved river mouths at 1 600 km. It was found by the
    comparison and replaced before landing (README section 2).
- **Unchanged with the switch off:** the 18 `coast_detail` digests are identical to CB-6's file on the final rebased tree.
  No golden moved.
- **Frames opened:**
  - Python sheets: 3 200 km 31337 west, 12345 `2+`, held-out 71077345, and 1 600 km 483920 `0+`. In each the Python and
    the Rust cannot be told apart, and stage 5's comb becomes dendritic and trellis networks.
  - App frames, base against CB-8: 3 200 km 31337 at x4 and x16, 1 600 km 71077345 `1+`, and 800 km 12345 at x1 and x4.
    At 800 km the valleys are broad, because the erosion draws the 3 200 km network (Ruling LA (m)).
- **Verified by:**
  - 9 unit tests in `belt::dissect::tests`, among them the Python's numbers on a flank at four cell sizes and on a flood
    tie, scipy's nearest-block indices, the depth ratio 1.034, the ground, the seam, the floor, the rise and threads;
  - the engine test `belt_causal_dissects_its_ground_by_cb8`;
  - 30 of 32 named mutants killed, each alone. The two call-site wirings that survive are measured: 874 to 889 m and 874 to
    1 107 m (both killed since by a test of the relief stage, entry "CB-8's fade");
  - `par_test.py` on the tree rebased onto origin `aa0fe587`: 7 559 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed);
  - `cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot` finishes.

  Opus check owed.
- **Not in it:** CB-7's rock (Ruling LA (r): study first); BR-6's detail under 1.5625 km (after the refactor, Ruling LA
  (s)). Not measured with `tect.belt_sheets` on.

### Mountain belts: CB-8's fade, and three guards on the thrust sheets (Ruling LA (ac), (t), (u), (ad), 2026-12-20)

- **What.** Under `tect.belt_causal` (off by default), CB-8 carves only inside the belts' drawn zones, with a soft fade at
  their edge: study §11.10 row D12, written first. `cartalith_terrain::belt::dissect::fade` gives each cell
  `1 - smoothstep(0, FADE_KM, d)`. `FADE_KM` is 20 km (a judgement: twice `orogen::ZONE_RAMP_KM`), and `d` is the
  Euclidean km to the nearest drawn zone cell, padded across a world map's seam.
  - It scales `K` and `D` per cell, and D1's ground needs it over 0. A cell 20 km or more from every zone is fixed.
  - `DissectInputs` gains `zone`.
  - The relief stage's CB-8 block is `cartalith_engine::orogen_relief_stage` (relief, stand-in, CB-8, taking `tune`), so
    a test reads its wirings.
  - In `belt::structure`, three guards for the thrust sheets: S8's reach of 1.3, S9's higher-wins join, and S1's world
    wrap.
- **Measured** (`cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/README.md` section 12; this build
  against the first CB-8, `ac2d980b`, and base `b68d6f6a`):
  - **CB-8 moves no cell 20 km or more from every zone,** on 8 worlds at 800, 1 600 and 3 200 km. The first build moved
    5 343-108 444 per world there, up to 212 km out.
  - **No seams.** Across the 20 km line the change in cut between neighbours is a p99 of 0.12-0.48 m and a max of 1.28 m
    at 800 and 1 600 km; the first build read a p99 of 20-43 m. At 3 200 km (12.8 cells of fade) it is up to a p99 of
    9.2 m and a max of 24.5 m, on 12345 where a trunk river leaves the zone.
  - **Frames opened** (800 km 4242, the verifier's crop and the zone's edge): the far lowlands carry the base's texture
    again; the carving thins over a curved band that follows the zone; the diagonal seam is gone.
  - **Far land** (over 20 km out) moving over 1 m against base: 2.6 % and 13.9 % on 800 km 4242 and 71077345 (first
    build 46.8 % and 53.1 %), 3.2 % on 1 600 km 71077345 (10.2 %). Flipping the folds' switch on base moves 3.0 %, 11.6 %
    and 2.0 %. On 800 km 71077345 the remainder is downstream: `+ns` leaves 12.1 % and `+nh` 14.1 %. Not attributed
    further.
  - **On the four design worlds at 3 200 km,** CB-R2, coherence (0.28-0.38) and the depth at half the cell
    (0.921-0.951) are unchanged. 12345 `2+` is 2.09 on 9 in both, by eye. Two flanks gain a passing reading.
  - **The 1 600 km 483920 dendritic lake** (3 703 km², spill 672 m) is byte-identical in both builds; its ground was
    inside the zones. Cause, by trace and ablation: CB-8's router drains the network into three small hollows under the
    sea that are not the ocean, and the finished world's lake rule drains only to the ocean, so it pools the carved
    valleys. `+ns` and `+nh` keep it. The fix is the owner's: route D4 only to the ocean-connected sea, or fill such
    hollows first.
  - **The sheets under the owner's restated bars** (the verifier's re-read, the sheets README section 4): the forelimb
    on sheets over 50 m reads 1.348-1.524 on every world but 12345 (Ruling LA (t)). Closed-basin area on sheet ground
    grows only on 1 600 km 12345 (+70 km², Ruling LA (u)). 12345 is judged by eye (Ruling LA (ad)).
- **Unchanged with the switch off:** the 18 `coast_detail` digests identical to the switch-off file.
- **Verified by:**
  - new tests: `the_fade_falls_from_the_zones_edge_to_nothing_at_twenty_km` (the weight worked by hand),
    `it_carves_only_inside_the_zones_and_fades_out_beyond`, `the_relief_stage_wires_cb8_as_specified`,
    `a_sheets_lens_is_drawn_out_to_its_edge`, `where_a_fold_and_a_sheet_overlap_the_higher_stands` and
    `a_world_maps_flank_reads_its_margin_across_the_seam`;
  - 42 of 42 named mutants killed, each alone on a fresh build of the rebased tree. That is the first build's 29, its
    three engine mutants (moved into the extracted stage, the two former survivors among them), and ten new: the
    verifier's V4 (the floor at the sea), six on D12, and the sheets' `reach1`, `join_sum` and `world_wrap`;
  - `par_test.py` on the tree rebased onto origin `8171ef3f`: 7 565 passed, 0 failed, 232 ignored, 81 binaries
    (doctests 1 passed);
  - `cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot` finishes.

  Opus check done 2026-12-21: verified (entry "CB-8 routes across the inland hollows", its verifier's note).
- **Not in it:** the lake fix (the owner's); CB-T re-measured; column 4 with the sheets on.

### Mountain belts: CB-8 routes across the inland hollows and cuts only to the sea (Ruling LA (ae), (ag), 2026-12-20)

- **What.** Under `tect.belt_causal` (off by default), in `cartalith_terrain::belt::dissect`; study §11.10 rows D2, D9,
  D12 and the new D13:
  - **D13** (`inland`): a cell under the relief stage's sea that is not the ocean is a lake. The ocean is
    `cartalith_civ::build_water_bodies`'s, read on `sea0`. CB-8 routes the lakes with its ground, held each step at the
    flood's fill (their spill), and never writes them, so no hollow is a destination and the land share does not move.
  - **The sea's base level** (Ruling LA (ag) (1)): D2's receiver and D9's creep neighbour read the ocean at the sea
    (`max(h, sea)`), not at its floor.
  - `erode` is split from `dissect` so a test sets the fade by hand; the creep's form is named (cell-weight, not flux).
  - **Ruling LA (ag) (2), the warped outline, was built and measured, and not landed:** the carved texture's straight
    stop follows the stage-5 rise and the envelope, not D12's fade. Bending it means warping the zones and `E` where the
    belt draws them (as CB-7's G-R10 (b)), which moves stage 5: the owner's to schedule. Kept as a diff in the evidence.
- **Measured** (`cartalith-native/docs/evidence/causal-belts-cb8-rust-2026-12-20/README.md` section 13; against the fade
  build and base `b68d6f6a`):
  - **The 1 600 km 483920 dendritic lake is gone.** Lake cells 15 611 to 8 335 (base 11 097); the largest lake is
    base's 4 072-cell lake again, not the 6 067-cell (3 703 km²) carved network. Lake cells against base on four more
    worlds: 2 011 (2 432), 23 592 (22 682), 32 788 (35 455) and 680 (4 228) on 1 600 km 71077345 and 4242 and 800 km
    4242 and 71077345. Land and lakes together are within 0.0004 of base on all five. The fall below base is closed
    depressions over the sea that CB-8 grades through; the stage-5 hollows stay lakes.
  - **The coastal step** at 1 600 km 4242 (rows 719-720, column 819): 172.5 m to 25.5 m (stage 5's own is 9.6 m); the
    largest change in cut across the 20 km line there 182.1 to 35.1 m. Land beside sea deeper than 200 m is cut a median
    743 to 702 m, 370 to 320 m and 845 to 718 m on 800 km 4242, 1 600 km 4242 and 3 200 km 12345. Land 15-20 km out cut
    over 50 m: 235 to 185, 238 to 227 and 22 to 21; the rest are rivers leaving the zones through the rise.
  - **No seam:** the frames at 800 and 1 600 km 4242's zone edge, opened, read as the fade build's; CB-8 moves no cell
    20 km or more from every zone on five worlds.
  - **At 3 200 km on the four design worlds:** coherence 0.28-0.38 (unchanged within 0.01); depth at half the cell
    0.933-0.959 (0.921-0.951 before); CB-R2 unchanged within 0.1 except **12345 `2+`, 2.09 on 9 to 2.75 on 11**, over
    1.86, judged by eye (Ruling LA (h)); the change on 12345 is the fade build's canyons toward deep below-sea pits
    inside the mountains taken out, up to about 4 km in a cell (row 1219, column 923: stage 5 4 395 m, the fade build
    147 m, now 4 137 m; 1 043 cells cut over 1 km less), not a lowland cut less (corrected by the CB-8 verifier, 2026-12-20).
- **Unchanged with the switch off:** the 18 `coast_detail` digests identical to the switch-off file.
- **Verified by:** four new tests (`a_cell_at_the_sea_level_is_ground`, `a_share_scales_k_and_the_ocean_stands_at_the_sea`,
  `an_inland_hollow_is_crossed_at_its_spill`, `the_ocean_is_the_water_bodies_ocean`); 16 named mutants each red alone
  (the verifier's V1 and `K x w²` among them); `par_test.py` on the tree rebased onto origin `2d40d7f6`: 7 569 passed,
  0 failed, 232 ignored, 81 binaries (doctests 1 passed); the aarch64 build finishes.
- **Opus check (2026-12-21, on the CB-9 tree `4ec4cd04`; evidence README section 14): verified, landed with one fix.** The code does what Rulings LA (ac), (ae) and (ag) (1) say; CB-8 moves no cell 20 km or more from every zone (engine dumps, 800 km 71077345 and 3 200 km 12345, the shipping `c0+sh+rk` arm too); no seam at the 20 km line at 3 200 km (p99 2.27 m, max 30.5 m at one trunk); V1 tested; the 483920 dendritic lake is gone; the 13.9 against 11.6 % far-field remainder is the river carve answering the rain the lowered belt changes (0.0 % with `carve_rivers` off). **Fixed:** `K` unweighted by D12 in the rock branch (what CB-9 ships) survived every test; `erode` now forms `K` once for both branches (`rk` 1 without the rock), byte-identical on 800 km 71077345 `c0` and `c0+sh+rk`, its mutant red. Nine more verifier mutants and the three sheet guards red. Router docs, `mrb_belts`' `+ns` prose (the light pass keeps 4 iterations) corrected. `par_test.py`: 7 605 passed, 0 failed, 232 ignored, 81 binaries (doctests 1 passed). **Listed for the owner:** carving stops in an escarpment at the envelope's toe inside the drawn zones (the uncut cell a median 53-66 m over its cut neighbour in the finished world), and a region's edge rows and columns are never cut. Both fixed 2026-12-21 (owner "Fix both now"; entry "CB-8's toe and the map's edge").

### Mountain belts: CB-7's rock types, in Rust (Ruling LA (r), (v), (w), (y), (z), (aa), (ab), (af), (ai), 2026-12-20)

- **What.** `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11, rows G-R1 to G-R15, built behind a new hidden switch,
  `tect.belt_rock` (`TectonicParams::belt_rock`): off in `params::defaults`, `WorldParams::defaults` and for a save
  without the key. It acts only under `tect.belt_causal` and `tect.belt_folds`. Parameter count 200.
  - **The warp** (`foreland::warp_km`, Ruling LA (ai)): every rock lookup, and every zone edge and `E` where the belt
    draws them (`belt::warp_corners`), read at a 40 km planet-periodic displacement.
  - **The structure:**
    - folds verge by the detachment at their axis middle (G-R1);
    - the member is 1.3 times its draw, and the folds' spacing follows (G-R9);
    - `Structure` exports `lens_share`, `fill_m` and `prism` (G-R2);
    - forearcs take a prism and sheets by trench sediment (G-R6).
  - **Stage 6** (`geology::beds`, new): the bed stack at the warped point, cut by the stage-5 surface. Crests show the
    member, synclines the weak beds, with a structural level, a 3 x 3 span, and the schist band 0-30 km from the core.
  - **CB-8 reads the rock** each step: `(kappa / 0.8) ^ 1`, fractured crystalline at `F` 0.5, `ln f` averaged over the
    network's blocks (`dissect::RockNet`).
  - **The finished world** reads stage-6 depth plus CB-8's cut, and a core's gneiss edge bows 10-30 km.
- **Measured** (`cartalith-native/docs/evidence/causal-belts-cb7-rust-2026-12-20/README.md`), rock-blind (`c0+sh`)
  against CB-7 (`c0+sh+rk`) on 3 200 km 12345, 31337, 4242 and 71077345, 1 600 km 4242 and 71077345, and 800 km 4242
  and 71077345:
  - **Met everywhere read:**
    - G4: 0.86-0.91 and 0.998-1.000;
    - G6 `lift`: 1.28-2.27;
    - G9: 0.43;
    - G11: at most 0.004;
    - G12: 0.46-0.84;
    - the depth at half the cell: 1.016-1.071;
    - B13a at most 0.0004, B13b at most 3.2 %, coherence 0.30-0.49.
  - **Red as written, the owner's to weigh** (README section 4):
    - **G7's CB-R2: +1 binding failure** on 800 km 4242 `0+` (0.71 to 2.41 on 7), 800 km 71077345 `0-` (1.14 to 2.24
      on 8) and 3 200 km 31337 `0+` (0.83 to 2.50 on 6, widened by the warp);
    - **G10's strike valley is deeper, not shallower** (0.50-3.5 of rock-blind's). The valley moves to the schist
      band's outer edge, where shale meets schist; the frame shows no valley along it;
    - **G3** 1.14 on 800 km 71077345's shale cells and 1 600 km 4242's basement cells (2.95 and 1.51 on 800 km 4242);
    - **G5** gneiss 0.107 on 3 200 km 31337 after stage 7;
    - **G13** 0.73 on 1 600 km 71077345;
    - **G15** 1.51 on 800 km 4242;
    - **G14** at the band's edge 1.62-1.67 on 800 km 4242 and 71077345 and 1 600 km 4242 (bar 1.35; 1.06 on the
      study's 1 600 km 71077345; fold ground 1.03-1.20, met);
    - **LB-B6:** the stage-6 rock agrees on 0.41-0.80 of matched cells between windows (the columns 0.999), because the
      windows' belts differ upstream.
  - **Frames, opened:** 1 600 km 71077345 with the rock looks at least as good as rock-blind (Ruling LA (y)). Zone 3's
    edge at 800 km 4242 is no longer a ruled line. A dotted line of pits follows the band's edge in the finished relief
    at 800 km; corrected 2026-12-20 by the verifier's ablation: not the late stages' rock read (karst, the carve and stream
    power off change nothing) but the ramp CB-8's rock leaves across the kappa step, sharpened after it (G14's effect).
  - **Cost** (quiet): CB-8 with the rock is 1.13-1.22 times CB-8 alone; the whole world 1.09-1.11 times.
- **Unchanged with the switch off:** the 18 `coast_detail` digests are identical to base `59ae9532`'s. The rock-blind
  arm's 224 dumps are byte-identical but for the timing in 8 `.cb8.json`.
- **CB-8's owed items, folded in:**
  - a world map's seam hollow is inland (mutant `inland(.., false)` red);
  - a lake's spill falls as its outlet is cut (dropping the per-step reset is red);
  - the 12345 `2+` wording is corrected (entry "CB-8 routes across the inland hollows").
- **Verified by:** 15 new tests (beds 7, structure 4, dissect 3 including CB-8's two, belt 1); 26 unit mutants, each red
  alone; seven world mutants (G3, G5, G6, G13, G14 red; G10 already red, and no band reads it shallower, 1.35 against 1.63; G15's fade mutant stays green, since the bar is a ratio of two arms that both take it); `par_test.py` on the tree rebased onto origin `8b2fc431`: 7 587 passed, 0 failed, 231 ignored, 81 binaries (doctests 1 passed); the aarch64 build (`cargo ndk -t arm64-v8a build --profile android-dev -p cartalith-godot`) finishes. Opus check owed.
- **CB-7 verifier's notes fixed (2026-12-20, tests and docs only; the code is unchanged):** three unit tests, each
  turning its mutant red alone: `the_bands_cover_is_schist_under_cb7` (`geology.rs`, band schist through
  `build_geology` with a `Cb7Rock`; `&& false` on the band test), `a_cut_in_metres_deepens_a_cell_by_that_many_kilometres_over_a_thousand`
  (`depth_after`; `/ 1000.0` as `/ 100.0`) and `the_span_wraps_across_the_worlds_seam_and_stops_at_a_maps_edge` (`pair_at`;
  the `rem_euclid` wrap skipped). Ruling BK doc comments on `Cb7Rock`, `BeltBeds`' `gw`/`gh` and `RockNet`. The evidence
  README's section 5 cause of the band-edge dots is corrected (CB-8's kappa-step ramp, not the late stages' read), and
  its G6 row says it passes only on the drained surface (undrained 800 km 4242: 1.096).

### Mountain belts: island arcs on the front tier (CB-4b, Ruling KR, 2026-12-19)

- **What.** Under `tect.belt_causal` (hidden by default, offered since Ruling KV, still off) a front-tier window (Ruling KF's
  gate shut) draws ocean-ocean margins (`btype::ARC_OO`) as arcs and stands volcanic islands on an arc shelf 650 m under the
  coast (`belt::Arcs`, `arc_field`, `join_envelope`): an island noise of 30 km wavelength, gated to the arc's crest by a Gaussian
  of the core mask (`ARC_EDGE_KM`) whose edge a 20 km value noise moves (`arc_edge_noise`, `ARC_EDGE_JITTER`), so islands stand
  where the noise is high, straits where low, shores are ragged, no forearc rises and no fold stripes ride them. The old
  `ARC_OO` polyline stamps are dropped from `S0` there (`engine`'s `belt_replaces_stamp`; a realism choice, Ruling KR (c), backed by a
  render). The cells the arc raised out of the sea are left out of the sea-level solve (`belt::arc_islands`,
  `world_sea_level_without`): counting them put the coast 100 m up and B13b at -32..-45 % (the first build, 2026-12-15). Also the
  wall fix: `belt::on_ground` reads a core cell that a stamp alone sank as ground (3 200 km 12345's median 736 m step is gone).
- **Follow-up, built 2026-12-19, awaiting the Opus check** (`cartalith-native/docs/evidence/causal-belts-arc-cores-2026-12-15/README.md`
  section 9): constants `ARC_ISLE_KM` 45 to 30, `ARC_ISLE_BAND` (0.52, 0.72), `ARC_ISLE_GAIN` high end 2.0, `ARC_CORE_BAND`
  (0.72, 0.92), `ARC_SHELF_M` 650, new `ARC_EDGE_NOISE_KM` 20 and `ARC_EDGE_JITTER` 0.35. Island land per km of arc on the harness
  worlds 4-9 km^2 against 3-17 (the Aleutians about 10); **B13a within 0.005 on every harness world** (largest +0.0040, was
  +0.0104 and +0.0058 on 800 km seed 4 and 1 600 km 31337); B13b within 15 % wherever it was (seed 1 -15.7 %, CB-4's own
  -17.0 %). Held-out 800 km seeds 5-10 are in the README: seed 8's B13a -0.0095 is CB-4's own (-0.0107 with no islands).
  3 200 km and the planet and 800 km 123 456 bit-identical; switch-off `coast_detail` digests 18/18. Sheets opened; whole-land
  median shift from the wall fix on 800 km seeds 1-4 (+25 to +117 m; seed 3 514 to 589 m) is tabulated there. The two mutants that survived the
  first build (`engine_oo_stamp_kept`, `engine_islands_counted`) have guards. `par_test.py` on the tree rebased onto origin 41441f32: 7 480 passed, 0 failed. One existing test's measurement changed:
  `belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach` reads the land share over the cells that are not island arcs'
  (B13a on that world reads +0.0064 with the islands, by design).
- **Second follow-up, built 2026-12-20, awaiting the Opus check** (`cartalith-native/docs/evidence/causal-belts-arc-cores-2026-12-15/README.md`
  section 10; the independent verifier's findings on `0f5bb3fb`, all six fixed). Island *ends* were straight cuts (the 30 km island noise
  crossing its band on a lattice): the island noise is now read at a position warped by `ARC_WARP_KM` 25 and moved by `ARC_ISLE_JITTER` 0.10
  (`arc_warped`, `arc_isle_jitter`, from `arc_rough`), `ARC_ISLE_KM` 30 to 24 and `ARC_ISLE_BAND` (0.56, 0.76): ragged teardrops and hooks in chains
  (islands of 8 km^2 or more per 100 km of arc, mean 2.6 to 3.8 over 13 worlds; land per km of arc 3.7-8.9; 800 km seed 2 loses its SW chain).
  **B13a is within 0.005 on the app's own 1 024 x 656 world** (seed 2 +0.0064 to +0.0031) and on every harness and held-out world but 800 km seed 8
  (-0.0075, was -0.0095: its switch-off baseline stands 0.0118 over the archetype); B13b as before (the app world's -15.0 % and -23.0 % on seeds 2 and 7 are
  CB-4's, plus up to about 20 points from the earlier arc commits on some seeds, per the 2026-12-20 verifier; this round moves it 0 to 1.3 points). 3 200 km, the planet and 800 km 123 456 bit-identical; switch-off `coast_detail` digests 18/18 (identical to the pre-follow-up file). Tests: the late-breach test reads the enclosed sea
  itself (4 079 cells deeper than the notch cap, 530 without the rule) and B13a on the app's world; the stamp *call* is guarded through
  `BeltEnvelope::arc_stamps`; `only_the_arc_crest_grows_an_edifice` was a wrong test (a 20 km strip can sprout under the edge noise, by design) and is a one-cell strip over 40 seeds;
  `an_islands_ends_are_ragged_not_cliffs`, `the_island_warp_and_jitter_are_bounded_pure_and_read`. All 45 mutants in `tools/mutants.py` killed, one at a time (11 new); `par_test.py` 7 483 passed, 0 failed.
- **Not within CB-4's bars:** arc-centred x4/x16 renderer frames not made; 800 km seed 2's SW chain is lost (another noise realisation).

### Mountain belts BR-3 and LB-3: the fold field, on in the app (2026-12-14)

- **What.** Owner Rulings KB, KC, KE and KF; BR-3 and LB-3 of `MOUNTAIN_BELT_REALISM_STUDY.md`. Where BR-2 draws a belt
  (Ruling KF's gate open), `cartalith_terrain::belt::fold_relief` adds trains of folds parallel to the margin after the
  belt's blur: wavelength 27 times LB-1's competent member (`fold_wavelength_km`, Currie et al. 1962; 1.15 times wider
  over salt), shale folds verging away from the margin and salt box folds where the grid resolves them
  (`fold_profile`, `BOX_MIN_CELLS`), doubly plunging periclines (`PERICLINE_KM`, `PLUNGE`), axes turned by half the
  obliquity up to 30 degrees (en echelon), none on a craton's cover, off a margin piece under 60-200 km
  (`margin_piece_km`) or below 4 cells per wavelength (none on the planet), mean removed. LB-3: the rock reads it
  (`geology::BeltRock::fold`): synclines shale over the member. `foreland::ColumnFactors` gained `competent_km`;
  `Belt` gained `fold`. New hidden key `tect.belt_folds` (on in `params::defaults`, off in `WorldParams::defaults`
  and for a save without it, so a world saved with BR-2's belts regenerates as saved; parameter count 196). Under
  `tect.belt_causal` the fold field is not drawn; the key turns CB-6's whalebacks on there (entry "CB-6's stage 5").
- **Measured** (`cartalith-native/docs/evidence/mountain-belt-br3-2026-12-14/README.md`; 3 200 km on five seeds, the five
  gate-open 1 600 km windows, the one gate-open 800 km window, the planet on five seeds), fold-belt bars before -> after:
  - 3 200 km: crests per 50 km 2 -> 3 (0/5 -> 5/5), spacing 15.6 -> 9.4-12.5 km (0/5 -> 4/5), ridge ends 3.8-4.6 ->
    5.5-11.1 per 100 km (0/5 -> 3/5), ridge p90 110-147 -> 38-95 km (0/5 -> 2/5); **LB-B4** 0/47 -> 27/52 segments;
  - 1 600 km: spacing 11.7-12.5 -> 5.5-8.6 km (5/5), ends 5/5, p90 4/5; LB-B4 3/16 -> 11/15;
  - B6 and B7 unchanged (pooled 183 -> 180 km, 66 -> 64 m/km at 3 200 km); B13 against the folds off: land share
    within 0.001 and land p50 within 4.2 % on every world; coast D within 0.033, inside Earth's range;
  - the switch-off arm's digests equal LB-4's on 9 of 9, the planet and the shut 800 km gates bit-identical, Classic
    and the parity defaults unmoved (engine and `params_mapping` tests); 22 named mutants, 21 red and one
    self-consistent mutant replaced by a red one.
  Rebased over Ruling KI's `hypsometry_ki`: 3 200 and 800 km re-run, every fold bar the same (README section 10);
  `par_test` 7 434 passed, 0 failed. Sheets with the real Zagros and Valley and Ridge at x1/x4/x16; coasts, rivers
  and the land away from the belts unchanged. Constants chosen on the sheets (section 2 of the README): an earlier build drew unbroken trains that read
  as contour lines, another rings round short margin pieces.
- **Seen, not fixed.** Where a collision's core is wide (3 200 km 4242) the crest's inner half is still a smooth
  snowfield at x16 (BR-6); faint arcs where a margin bends sharply at 1 600 km; ridge p90 over 70 km on the three
  3 200 km worlds whose fold belts are half or more over salt.

### Mountain belts BR-2 and LB-2: zones in km, on at 3 200 km and the planet, gated below (Ruling KF, 2026-12-13)

- **What.** Owner Rulings KC D2 and KE. `cartalith_terrain::belt`: under World Structure, on a map with a planet frame
  (a BR-1 window or the planet), collision and ocean-continent margins drawn as zones in km instead of the stamps:
  foreland basin, fold belt, internal zone, core, retro slope and plateau (trench, forearc, arc on an ocean-continent
  margin), the upper plate from crust or push (cause C4), widths and slopes from convergence, obliquity, crust and
  LB-1's column (LB-2: salt, cover, a craton's arches). `belt::keep_coast` keeps the coast; section parameters spread
  over 80 km. Switch `tect.belt_zones`, hidden, **on in the app since Ruling KF** (`params::defaults`; off in
  `WorldParams::defaults` and for a save without the key).
- **Ruling KF's gate** (`belt::belts_on`, a pure function of the map's geometry): always on for the planet and for
  windows of 3 200 km and wider. Below that, on only where the traced margins hold at least 400 km of collision
  (`KF_MARGIN_KM`) and the belt drawn there is at most a third of the window wide (`KF_WIDTH_SHARE`,
  `belt::window_reading`); otherwise the stamps, byte-identical to the switch-off arm. On 15 seeds 1 of 15 windows
  opens at 800 km (123456) and 5 of 15 at 1 600 km; the forced-open near misses filled their windows with high ground.
  Height digests equal BR-2's (k1 at 3 200 km and the planet, w1 at 800 km); 9 named mutants red.
  Evidence: `cartalith-native/docs/evidence/mountain-belt-kf-2026-12-13/README.md`.
- **Measured** (five seeds; `cartalith-native/docs/evidence/mountain-belt-br2-2026-12-13/README.md`, re-measured with
  the switch on in the KF evidence, identical at 3 200 km and the planet): on the planet
  B6 176 km, B7 34 m/km (5 of 5), LB-B2 0.58 (5 of 5), B13 land share and p50 5 of 5, coasts unchanged; at 3 200 km B6
  183 km but B7 66 m/km and land p50 +30 to +36 % on 4 of 5; at 800 km B6 106 km, B7 163 m/km, land p50 469-3 138 m against
  240-559 m (real belt windows 314-3 073 m), 4242's land share +0.0056. LB-B3 fails at every scale. Coasts in Earth's
  range at every scale. Switch-off arm byte-identical on 20 worlds; 16 named mutants red.
  With KF: 800 km's one open window B6 288 km and B7 73 m/km; 1 600 km's B6 148 km and B7 105 m/km, and 12345's land
  share +0.008 (its core closes a strait).
- **Owed.** B13's land median at 3 200 km (+30 to +36 % on 4 of 5 seeds) is the belt's own land under Ruling IL's
  quarter keep share, inside real belt windows' 224-1 006 m. The two fixes that need no ruling did not move it; three
  choices for the owner are in the KF README's section 4. Inside the crest, x16 is a smooth snowfield (BR-3 broke it
  where the core is narrow, 2026-12-14; BR-6).

### Belt lithology LB-4: the rock column reads the belt's zones in km (2026-12-13)

- **What.** Owner Ruling KE (LD1, LD5). Where BR-2's belts are drawn (`tect.belt_zones` on and Ruling KF's gate open),
  `cartalith_terrain::geology::build_geology` takes a collision's rock from the belt's zones in km (`GeologyInputs.belt`,
  `BeltRock`, `belt_rock_zone`) instead of GF-1's band of `W_CORE` / `W_OROGEN` stress-blur cells: a collision's core
  gneiss within `GNEISS_HALF_KM` (20 km) of the margin and schist to its edge; the fold belt, internal zone and retro
  wedge, on any margin, the foreland column's competent member over shale (the contact `competent_km` below the
  surface), limestone or sandstone by the patch (`foreland::ForelandColumn::carbonate`, the patch site within 30 degrees
  of the equator); the foreland basin sandstone over shale; plateau, arches, forearc and arc keep GF-1's rules. Step 3's
  cover in lows is barred only inside a collision core. The engine passes the zones (`Substrate.belt_rock`);
  `cartalith_engine::belt_zone_map` is the harnesses' instrument. Same switch, no new key.
- **Measured** (`cartalith-native/docs/evidence/mountain-belt-lb4-2026-12-13/README.md`; 3 200 km and the planet on five
  seeds, the gate-open 800 and 1 600 km windows): LB-B5 passes on 13 of 13 (fold belt sedimentary 0.009-0.686 -> 0.991-1.000,
  gneiss and schist 0 everywhere, up to 0.81 on the planet before; collision core gneiss and schist 0.818-1.000). LB-B7:
  land share and hypsometry unchanged (p50 within 5 m, no land-sea flip), the switch-off arm's digests equal on 9 of 9,
  Classic byte-identical (engine test), karst's B5 and B8 and the carve's B8 pass in both arms. LB-B6 by construction;
  LB-B4 waited for BR-3 (measured there, 2026-12-14). Generation time: no cost above the noise (paired runs). Two defects on the first sheets were
  fixed before the commit: a straight limestone-sandstone contact at 30 degrees (now patch facies) and a granite bar
  where the internal zone's nearest margin cell was an island arc's. 12 named mutants red.
- **Seen, not fixed.** On planet 4242 an island's coast, gneiss before, erodes to the sea surface as cover and draws
  cell steps at x16 (the renderer's coast-at-sea-level artefact the mountain row records; such coast cells fall
  7 638 -> 6 436 over the 13 worlds). GF-1's own cover outside the belts still switches facies at one latitude.

### Belt lithology LB-1: the foreland column per margin segment (2026-12-13)

- **What.** Owner Ruling KE (LD1-LD3). `cartalith_terrain::foreland`: the rock column a mountain belt and
  `build_geology` will read, as a pure function of planet km and the seed: patches about 460 km across
  (`segment_at`), each with thick (8-12 km) or thin (1-5 km) cover alternating across the planet, a detachment
  (salt, shale, or a craton's cover under 2 km; salt weighted to 10-35 degrees, about 0.3 of the planet) and a
  competent-layer thickness of 0.19-0.44 km (`column_at`; `factors_at` blends patch edges over about 80 km).
  `planet_window::PlanetFrame` says where a map lies on the planet; `window_plates` returns it. Read by nothing in
  generation yet (BR-2 and LB-4 read it); no switch, no world moved.
- **Measured** (five seeds, the 40 075 km world and 800 and 3 200 km windows,
  `cartalith-native/docs/evidence/belt-column-lb1-2026-12-13/`): LB-B1 segment runs along the collision margins
  median 334-425 km and 2.19-2.33 changes of cover class or detachment per 1 000 km (bars 200-600 km and 1-3) on
  5 of 5; salt 0.21-0.43 of collision-margin length (mean 0.31; 71077345's margins lie mostly inside the salt band);
  LB-B6 by construction, and on the app's worlds 0.995-0.9996 of the 800 km window's margin cells read the 3 200 km
  window's segment at the same planet km (within a 3 km matching tolerance). Eight named mutants red.

### The Pad's 2026-12-13 findings, fixed off-device (2026-12-13)

Evidence: `cartalith-native/docs/evidence/pad-lag-2026-12-13/README.md`; drive `tools/pad_lag_drive.gd` (the real shell,
real taps and keys, a scratch vault through the SAF handler over `tools/saf_fs_driver.gd`), run on tablet 1700 x 1000 and
1524 x 1000 `--force-touch`, desktop, phone and 1280 x 800 `--force-touch` (the phone form).

- **The ~3 s between a tap and its frame (item 1):** every slow action in the stand-in moves a text field's focus (the
  Assistant chip focuses the Ask field, Create frees the focused Path field, a select out of the search field), every
  fast one moves none. On Android that is a soft-keyboard request, and the OS waits for a new frame the idle shell had no
  reason to draw (the Pad's `didn't commit buffer within 3000ms`). `app.gd::_draw_through_ime` keeps frames coming for
  `IME_DRAW_S` (1 s) after any `LineEdit`/`TextEdit` focus change on the touch forms: 0 frames in the 0.5 s after the
  Path field's focus before, 30 after; the desktop unchanged. **Owed on the Pad:** the 3 s gone (`pm.sh`), and the
  new-note form and a plain second select, which move no focus in the stand-in.
- **The table note's errors (item 2):** a wikilink with an apostrophe (`[[Lumen's Character Sheet]]`) went into an
  unquoted `[url=...]`; Godot's parser reads `'` as a quote, the tag swallowed its closers and every later `[cell]`
  failed. `MdEditor._tag_val` quotes every link meta. 27 errors before, 0 after; every cell drawn.
- **`get_local_mouse_position: get_viewport() is null` (item 3):** the tree's `item_selected` rebuilt the pane, removing
  the Tree during its own input. `_select_file` is now deferred. The error on a second select before, none after.
- **Smaller (item 4):** the tablet styles every `PopupMenu` as it enters the tree (`dcc_shell.gd::_style_touch_popup`;
  21 px rows before, 44 after); Create follows the edited Path (`VaultWindow._create_label`, both forms); a frontmatter
  or field chip is capped at `FIELD_CHIP_CHARS` with its text in the tooltip (`VaultWindow._field_chip`): the Pad's
  sentence-long field line was one chip wider than the window, pushing "Open to edit" and "Centre on map" out.
- **The compact strip after Import (item 5): no gap.** The Pad's strip is the tablet's L0 (no count line, no level
  control; a tap climbs), which draws plain ticks, not point or range shapes, by design; its frame shows the three
  markers and two imported ticks, as 599f9ec6 intended.

### Hold cards no wider than the phone (2026-12-13)

Evidence: `cartalith-native/docs/evidence/seacard-width-2026-12-13/README.md`. Off-device; no device used.

- **A sea lane's half card was 1 323 px wide on a 1 080 px phone** (1 481 px on the probe's world). Cause: the half
  list's rows were unwrapped Buttons, and `_peek_full_scroll` (horizontal scrolling off) passes a row's minimum width up
  to the panel. Fix, two lines: the rows wrap (`phone_menu.gd::_build_peek_row`), as the reason line under them does. The
  header title elides, as `_screen_head_title` does, because a long pin name widened the peek card the same way. Desktop and tablet build no `PhoneMenu`.
- `_ctxphone_probe.gd` leg W holds every hold-card kind and checks both heights against the screen width: settlement,
  label, road, sea lane, landmark, pin and empty ground. Before the fix: RED at 1080 x 2340 density 2.8125 and at
  393 x 852. After: GREEN 129/129 on both. Its empty-ground point is now seeded and checked empty for a touch pick
  (`_find_empty`), so legs D and E no longer go red by chance. Mutants `mut_row` and `mut_title` turn it red.
  `_ctxcard_probe` desktop 157/157 and `_ctxtablet_probe` 67/67 are GREEN.
- `_cardbtn_probe.gd` leg P sampled a chip's interior on a wrapped glyph at 393 x 852. It was red before this change and
  is now sampled 4 px in from the edge. GREEN 41/41 at 1080 x 2340 and at 393 x 852.
- Owed on the 6T with the next APK: hold a sea lane and a long-named pin, then raise the card.

### The 6T's 2026-12-13 defects, fixed off-device (2026-12-13)

Evidence: `cartalith-native/docs/evidence/device-6t-fixes-2026-12-13/README.md`; drive `tools/sixt_fix_drive.gd` (the real
shell, real touches and keys, one phase per run), run at 1080 x 2340 density 2.8125, 393 x 852, desktop and tablet, before
(`849d5f4b`, the build the 6T ran) and after. 18 shell mutants and 2 Rust mutants killed. No device was used.

- **Exit crash (item 1), owed on the 6T:** the SAF pickers handed `DisplayServer` a lambda; one freed after GDScript is
  finalized locks a null mutex. They now pass a static method Callable (`vault_saf_connect.gd::picker_callback`,
  `browse_dialog.gd::saf_picker_callback`); the drive checks the Callable is standard, delivers a pick once and forgets it.
- **Spin-box digits (item 2):** `DccShell.phone_fit` scales a `SpinBox`'s internal `LineEdit`, which its walk never
  reached: Next seed and Group size 10 px against a 29 px label before, 26 px after.
- **The phone journey planner (item 3):** the crosshair lowers the raised domain sheet to its peek strip
  (`JourneyCrosshair.begin`); its bar is in the phone's unit and stands above the bottom chrome (`_fit_bar`); the centre
  panel ends above the nav (`JourneyPlannerView._fit_center_to_chrome`, `DccShell.phone_nav_reserve`); a popup keeps the
  phone's sizes through `DccWidgets.style_popup`'s restyle on open (meta `_dcc_phone_unit`) and the matrix is refit after
  a stage pick; the timeline bar's resize and visibility now emit `phone_insets_changed`, so the zoom row clears the tool
  strip after the planner closes (inset 468 held against 547 live before). Open time on the PC at 1080 x 2340:
  `view.open` 426 ms median (422..761, 7 runs), desktop 90 ms; the 6T's 6 s is not reproduced and is owed on the device.
- **The vault-timelines prompt (item 4):** content-scaled to the phone's unit, `max_size` lifted to the screen, its tap
  floor in its own units (`ChronosPrompt._tap_floor`): 1 080 px wide and Done 44 dp tall, against 760 px and 301 px.
- **The badge after a mid-session connect and the vault's name (items 5 and 6):** `LinkStore::add_vault` puts the vault
  connected last first, the one every `vaults.first()` reader takes; `timelines_scan` answers "no vault is connected"
  while the vault is unbound, which the shell's scan retries. The badge came 2.0 to 2.1 s after the connect (desktop, tablet, phone); the engine
  and the vault window name the new vault. The Pad's "1. World Manifest" header is likely the same cause, owed on the Pad.
- **The events sheet (item 7)** stays between the app bar and the nav (`ChronosItems._sync_sheet`, `wrap_controls` off):
  4 219 px tall before. **Smaller (item 8):** L2's When column is sized from its text; the prompt prints "-300 to -20";
  the read-only document's header reads "READ-ONLY".
- **The label hold card (6T 2026-12-12, item 5):** Label manager… is among the first four chips
  (`cartography_workspace.gd`, chip 2) and a swipe up on the peek header raises the full list with Delete label
  (`phone_menu.gd::_on_peek_grab_input`); desktop and tablet cards unchanged.
- Found: a sea lane's half card is 1 323 px wide on a 1 080 px phone (`_ctxphone_probe` leg R; fixed the same day, "Hold cards no wider than the phone").

### The right-button drag under the card, and the desktop town title's T2 (2026-12-13)

- **Desktop right-button ring gesture through the card.** A still right-button hold opens the context card beside the
  ring while the button is down; the card (an embedded `PopupPanel`, the focused window) swallowed the drag and the
  release, so no slot or dock chip lit and the ring stayed open. Confirmed with real mouse events through
  `Input.parse_input_event` in the windowed shell (`tools/ringdock_repaint_drive.gd`, desktop: 4 FAIL before).
  `context_card.gd::_on_card_window_input` now hands back right-button motion and the right release while
  `MapOverlay.rmb_ring_active()` (a right press outstanding), as it already did for the tablet's finger. Desktop
  PASS after; tablet 1700 x 1000 PASS before and after (frames differ only in the readout row).
- **The desktop town title's T2 was the shell, not the drive.** The Label tool's first click opens the Labels
  category, the CARTO dock grows 2 px and the map narrows 950 -> 948 px; the map is fitted to the viewport and the
  camera was not re-solved on a resize, so at x64 the whole map slid 108 px and T2's press landed on the map's
  CARTO badge. `ViewportHost._keep_view_centre_on_resize` (first on `resized`) keeps the map point at the view's
  centre, using the old size's fit (`MapOverlay.displayed_rect_for`, which `_displayed_rect` now calls). New drive
  check T1c (the click leaves the title within 3 px; not the phone). `town_title_drive.gd` desktop edit **28 / 0**
  (before 4 failures), reopen **12 / 0**; tablet edit 28 / 0 before and after.
- Mutants (`mutants.py` in the evidence folder): `no_rmb_release`, `no_rmb_motion`, `no_resize_keep`, all KILLED.
  Evidence `cartalith-native/docs/evidence/rmb-card-handback-2026-12-13/`. Phone 450 x 975 `town_title` edit 29 / 0
  before and after, frames identical but for a 6 x 8 px patch of the top readout. `cargo test --workspace` 0 failures.

### BR-1's coasts: detail restored (2026-12-13)

- **What.** Owner rule *"Make sure image quality isn't any worse"*: BR-1's 800 km coasts were smooth blobs and
  lozenge seas. `cartalith_terrain::planet_window::window_crust` now reads the continentality field through the
  margins' fine warp (`CRUST_WARP_SEED`) and returns a coast relief (`coast_detail_km`: octaves 160 km down to two
  cells, `COAST_DETAIL_K` 0.3, `COAST_DETAIL_H` 0.5, faded to nothing at `COAST_DETAIL_BAND` 0.4 crust units from the
  coast's level), which `cartalith_engine::tectonic_substrate` adds to the base field after its blur. Window worlds
  only, behind `tect.planet_window`; no new switch.
- **Why, by ablation** (`cartalith-native/docs/evidence/br1-coast-detail-2026-12-13/`, section 3): BR-1's one margin
  leaves most coast far from young crust, where `compute_height`'s age damping cuts the height noise to a quarter
  (`rug_one`: mean D 1.036 to 1.072), and the crust the coast follows is smooth below about 100 km whether from the
  continentality field or the plates (1.049, 1.051); the blur and the shelf are not causes. Before BR-1 was smooth
  too (D 0.997-1.091), so the fix adds the missing scales rather than restoring the old mechanism.
- **Measured** (five seeds, coast box-counting dimension D over 2-64 cells, one ruler for port and Earth): eight real
  800 km coasts read 1.01-1.27 (Terrain Tiles); the fix reads 1.054-1.184 at 800 km and 1.171-1.235 at 3 200 km,
  against 0.996-1.095 before BR-1 and 1.014-1.082 with BR-1, higher than before on every seed (+0.057 to +0.190);
  islands 32-82 at 800 km (before 1-28, BR-1 4-16); land share within 0.0036 of before (B13); BR-1's bars hold (2
  plates, 1 margin, 0 junctions at 800 km); the 40 075 km world and Classic worlds byte-identical. Six named mutants
  red, `revert` (the fix undone) among them. Test `a_window_coast_is_rough_at_every_scale` (D >= 1.08 at 1 024 cells).
  Sheets: `sheet_coast_800km_before_br1_fix.jpg`, `sheet_coast_3200km_before_br1_fix.jpg`,
  `sheet_coast_real_vs_fix.jpg`, `sheet_coast_zoom_before_br1_fix.jpg`.
- **Not met, or left.** At 3 200 km a broad lowland near the coast's level reads lacy (sea pockets, one-cell islets);
  deep basins keep smooth outlines; the margins' collision/arc split moves with the bent crust (800 km s12345's
  longest collision run is now arc). A +1 m held flat beside deep water draws cell steps at x16 before BR-1, with it
  and with the fix alike (the hypsometry remap's coast hold; not this batch's). Saves made with v.26.12.13-001 open
  unchanged (the height raster is stored); regenerating one gives the new coasts.

### Mountain belts BR-1: a region is a window onto a planet's plates (2026-12-13)

- **What.** Owner Ruling KC D1 (*"Window onto a planet"*). Under World Structure a region map (no wrap, narrower
  than 40 075 km) takes its plates from a planet-scale layout (`cartalith_terrain::planet_window`: `planet_plates` on
  a 512 x 256 planet, `window_centre` on a converging margin with continental crust on one side at least,
  `window_plates` with a km-based fine warp), its crust per cell with a shelf (`window_crust`, `CONTINENT_PER_LAND`
  from Cogley 1984), its margins typed by that crust (`compute_stress_typed`) and resistance from it
  (`resistance_from_crust`); `cartalith_engine::tectonic_substrate`, `collision_energy_cm_yr` and
  `preview::land_mask` see the same window. Switch `tect.planet_window` (hidden; on in `params::defaults`, off in
  `WorldParams::defaults` and for a save without the key).
- **Measured** (five seeds, `cartalith-native/docs/evidence/mountain-belt-br1-2026-12-13/`): an 800 km region holds
  2 plates, 1 margin and 0 junctions (before 16, 32-34 and 21-27; bar B9 met); plates 2-3 / 5-8 / 16 at 3 200 /
  12 800 / 40 075 km; the 40 075 km world byte-identical (digests, terrain lines, frames); land share within 0.005;
  land median 199-548 m at 800 km (before 255-911; Earth 420.5); `generate_terrain` at 800 km 4 416 ms (4 172..4 743) against 5 465 (5 317..5 918), release, five interleaved.
  Fixed during the batch: cutting the crust at the land share itself put the coast on the crust's step (land p10
  370-1 060 m at 12 800 km); the shelf brought it to 40-74 m. Eight named mutants red. Sheets:
  `sheet_br1_800km_real_before_after.jpg`, `sheet_br1_800km_seeds_before_after.jpg`,
  `sheet_br1_scale_before_after.jpg`, `sheet_br1_zoom_before_after.jpg`.
- **Not met, or not BR-1's.** B13's land p50 within 15 % fails per seed (the window is another world); junction
  density at 12 800 km sits below Earth's 0.05-0.20 per million km^2 on 4 of 5 seeds (the 16-plate planet's own
  density); the belt bars B1-B8 and the planet bars B10-B11 fail as before (BR-2 to BR-5). Classic worlds: later
  (Ruling KC D4).

### Mountain belts: the rock under the belt, studied (2026-12-13)

- **What.** The owner asked whether the rock beneath a belt shapes it, whether impacts explain Earth's rock variety,
  and whether the plates' rock types should be randomised a little. A study, not a build: `MOUNTAIN_BELT_REALISM_STUDY.md`
  §10; evidence `cartalith-native/docs/evidence/belt-lithology-study-2026-12-13/`. No generation default changed.
- **Found.** The literature: detachment strength, cover thickness, competent-layer thickness and cover-or-basement
  shape a belt (cited in §10.1); impacts cover about 0.08 % of the land and are not the cause (§10.2). The port: the
  rock column (`cartalith_terrain::geology::build_geology`) is built after the belt and no belt stage reads it;
  measured on today's app worlds (BR-1 on, five seeds, 800 km and 40 075 km), the land within one stress-blur radius of
  a collision margin is gneiss with 0-1.2 % sedimentary rock, the band is the same on every margin, its width is in
  grid cells (7 km a side at 800 km, 352 km at 40 075 km), and turning the column off or the rock-aware processes on
  moves the belt metrics by at most 0.015 in coherence and 0.24 m/km in slope. Proposed: a foreland column per
  margin segment (LB-1 to LB-4, inside BR-2 and BR-3), not a random rock per plate; decisions LD1-LD6 owed.

### Multi-ridge belts MRB-2: the v2.36 thrust-sheet belt, built, held off, then deleted (2026-12-13)

- **Deleted (owner Ruling KC D3, "Remove it").** The thrust-sheet branch of `cartalith_terrain::build_orogeny_field`,
  `OrogenyParams::thrust_sheets` and `width_k`, `orogeny_width_scale_k`, `orogen_belt_half_width`, the switch
  `tect.thrust_sheet_belt`, its golden cases (`the_thrust_sheet_belt_is_v271s` and the two width tests, and their
  fixture rows, regenerated by `tools/orogeny_v236_capture.js`) and `tools/mrb_real_belt_check.js` are gone; MRB-1
  stays. The switch was off at both boundaries, so no world moves: the terrain crate's file is the pre-MRB-2 file byte
  for byte, and the `mrb_belts` harness's `b1` raw orogeny digest equals the MRB-2-era digest (`mrb2_harness.txt`)
  on every world measured. A save that carries the key loads with it ignored (an unknown key). What follows is the
  record of what was built.
- **What it was.** `cartalith_terrain::build_orogeny_field` with `OrogenyParams::thrust_sheets` stamped each collision
  margin as source v2.36's stack of four thrust sheets of fixed real width (`orogen_belt_half_width`,
  `orogeny_width_scale_k`; `RC_ENGINE_CHANGES.md` §6b.2), on V8's `exp`, `cos` and `hypot`. The engine passed
  `tect.thrust_sheet_belt` (hidden), **off at both boundaries** and for a save without the key.
- **Checked.** `golden_parity_orogeny_v236.rs` bit-exact against v2.71 on nine belt cases and the width tables; on
  ten real worlds the raw field's digest equals the reference's (`tools/mrb_real_belt_check.js`); 24 of 27 mutants
  red, the three survivors (std `exp`/`hypot`/`cos`) equal on every measured input.
- **Why off.** At 800 km it draws 2-4 parallel ranges (0.68-0.84 of belt stations with 4 crests, against 0.00-0.09);
  on a 40 075 km world the half-belt floors at 8 cells and the belt reads as one narrower range (2-crest share
  0.96-1.00 to 0.04-0.20), failing the batch's world-extent bar. Switching it on is the owner's call (Q2,
  `OUTSTANDING_WORK.md`). Evidence: `cartalith-native/docs/evidence/multi-ridge-belts-2026-12-13/` section 3.
- **Studied against real belts (Ruling KB item 2).** Neither MRB-1 nor MRB-2 reads as a mountain belt: ridges 125-368 km long at p90 against 39-61, 1.1-1.8 crests per 50 km against 3.0-5.8, and slopes of 52-144 m/km against 8-52. MRB-2 stayed off; the owner ruled on the study's decisions (Ruling KC): a km-based belt (BR-1 to BR-6, `MOUNTAIN_BELT_REALISM_STUDY.md`) replaces it.

### Multi-ridge belts MRB-1: the v2.35 plate-margin tracer (2026-12-13)

- **What.** The owner pulled the multi-ridge belts in before the refactor (2026-12-13). MRB-1 ports source v2.35
  (`RC_ENGINE_CHANGES.md` §6b.1): `cartalith_terrain::trace_boundaries(.., true)` counts branches by the crossing number
  (`branch_count`) and walks forward-first, orthogonal-first, claiming the stepped-past cell (`walk`); the engine passes
  `tect.boundary_crossing_number` (hidden; on in `params::defaults`, off in `WorldParams::defaults` and for a save
  without the key). One divergence from v2.71: when its loop pass meets an open chain, the port walks it both ways
  instead of re-walking it from every cell it left behind (v2.71: 11.0 points per skeleton cell on an 800 km world).
- **Checked.** `golden_parity_orogeny_v236.rs` against the reference's own tracers (v2.71 with that one line patched,
  v2.10 for the switch off) on six masks; on ten real world masks the port's digest equals the reference's
  (`tools/mrb_real_mask_check.js`). Junctions 3 894-5 789 to 21-46; the orogeny stamp 4-9 times faster.
- **Left.** MRB-1b, a walk that
  circles a small ring to the cap (`OUTSTANDING_WORK.md`). Scope, bars, measurements and frames: `cartalith-native/docs/evidence/multi-ridge-belts-2026-12-13/`.

### Ruling JY item 1, step 1: fewer LOD tiles a frame measured, not landed (2026-12-12)

- **What was tried.** `ViewportHost._drain_lod_tiles()` capped at 1 or 2 finished deep-zoom tiles a frame instead of the
  tier's `tiles_per_catchup` (Balanced 4). Interleaved `_zoomcost_probe` runs against `32608c29`, one release DLL, only
  `viewport_host.gd` differing: frames over 16.7 ms base 41-44 (and 36 for the mutant, which is base behaviour), 2 a frame
  36-46, 1 a frame 42-59; notch 7's worst frame 34-44 ms in every arm; tiles filled 2-12 % slower at 2 and ~50 % slower
  at 1. Tablet 195 / 193 and phone 2 / 4 frames over (base / 2 a frame). **No gain, so not landed.**
- **Image quality** (owner: "Make sure image quality isn't any worse"): settled desktop frames at fit, x1, x4, x16, x32,
  x64 and after the pan are pixel-identical (max difference 0). Mid-zoom frames differ in at most 0.87 % of pixels, and
  full resolution arrived later (desktop notch 7: 40 frames against 28-30; x4 -> x16: 26 against 14). On the phone the
  probe's fit, x4 and pan views had tiles still pending after 300 frames in both arms, more with the cap (19-24 against
  3-22), so the cap would have shown missing tiles longer there.
- **Why it cannot help.** Notch 7's 30-42 ms frames last for the whole fill after a level change, at every install rate:
  their cost is drawing both levels' tile nodes (and the overlay), not installing them. **Corrected by step 2
  (2026-12-13): the cause was not the tile nodes but the roads layer's dashed strokes, which swap in during the same
  frames; ablations without any tiles kept the slow frames (step 2 below).** Steps 2 (fewer canvas items per
  chunk) and 3 (bake settled layers) were still needed then. `_zoomcost_probe` now prints each notch's tile fill time
  (`tiles in <f> frames / <ms> ms`) and `--shots` adds x1, x64 and mid-zoom frames. Evidence:
  `evidence/zoom-regression-2026-11-23/install_budget_2026-12-12/RESULTS.txt` and its `frames/`.

### The warm step after a generate: the markers' table off the busy path (2026-12-12)

- **Why.** The 6T pass (`docs/evidence/device-6t-2026-12-12/README.md`, defects 1 and 2) measured a generate's warm
  step at 20.4, 40.4 and 34.0 s with the busy overlay up, most of it `markers: table (every town's layout context)`
  and one town's layout in it (13.7, 34.3, 5.6 s). On the PC the same town (seed 483920, tid 37 from a save; tid 83
  with villages) takes 1.2 to 2.6 s: 15 distinct layout passes of 60 to 190 ms each (the stretch, setback, quay,
  road-bank, harbour-front and village-fit comparisons), none repeated, no slow stage (temporary timers, not kept). A
  rule question, not a defect, so the layouts were not touched (Ruling JV).
- **What moved** (no output, no section 7p switch, no golden). (1) The generation worker's warm-up no longer builds
  the markers' table: it builds the shared caches the table used to leave behind (town water, setback fields, drawn
  river index) and starts the markers' job (`bank_site::WorldGen::market_job_ensure`), as an open already did after
  `world_loaded`; the labels wait for the table (`market_table_ready`) as after an open. (2) An exact reader that asks
  while that job runs joins it instead of building the table again (`market_job_join`, from `market_points`). (3)
  The table's towns are built in parallel (`urban_bridge::town_batch_par_in`, sharing `batch_world_in` and
  `town_context_in` with the serial `town_batch_in`) on a pool of half the machine's threads, so the main thread's
  own parallel loops do not queue behind them. (4) `EngineBridge._market_poll` waits one frame before its first poll:
  a job that had already finished landed inside `roads(false)`, before `ViewportHost.refresh` stored the stale
  answer over the landed one, and left every road `pending`.
- **Measured** (this PC, real desktop shell, `tools/warm_cost_drive.gd`, interleaved; `PERFORMANCE_BENCHMARKS.md`
  section 15): `warm finished in` 3.5 to 1.2 s (region, 5 pairs) and 20.4 to 1.9 s (40 075 km, 3 pairs); generate to
  `generation_finished` 12.0 to 10.0 s and 29.2 to 11.1 s (medians). Handlers unchanged (about 1.2 and 1.7 s). The
  engine's settlements, roads and town boxes digest equal in every run; the settled map's pixels are equal. **Found
  on the base:** at the end of every base run 158 of 242 (region) and 187 of 256 (planet, up to 10.5 cells) markers
  stood off the engine's exact offsets for the zoom shown; with the change 0. The cause on the base is not traced.
- **Not done.** The main thread's `generation_finished` handlers are still 1.1 to 1.8 s on the PC (the colour
  texture about 0.5 s of it) and 6 to 11 s on the 6T; an open's 5.7 s is the same refresh. The longest frame after
  the handlers rose from 0.05 to 0.1 to 0.2 s (the job landing). Not re-run on the 6T. Rows in `OUTSTANDING_WORK.md`.
- **Tests and probes.** `bank_site::tests::the_markers_table_a_thread_builds_is_the_one_built_in_place` now also
  checks the parallel table against the serial one (mutant: every town's answer written to the first index, KILLED).
  `tools/warm_repro.gd` (headless) checks the warm-up started the job and built nothing in place, and that an exact read
  joined it: PASS on the change, FAIL (2) on the base (the control); mutant with the join removed, FAIL (1).

### Ruling JY item 1, step 2: dashed strokes as one polygon each; the zoom bar is met (2026-12-13)

- **What.** `MapOverlay._draw_dashed_polyline` (every dashed way, sea lane and timeline ghost way) hands its dashes to
  `MapOverlay._add_aa_lines`, which builds exactly the triangles Godot 4.7.2 makes for `draw_multiline(..., true)` --
  per dash the core quad, four feather edges and four feather corners, the engine's float32 arithmetic (`_f32`), width
  compensation, feather `AA_FEATHER` (1.25, `FEATHER_SIZE`) and the GLES3 renderer's half-float colours (`_half`) --
  into ONE `canvas_item_add_triangle_array` per call. Before, each dash was nine canvas primitives that the renderer
  re-encoded every frame (`renderer_canvas_cull.cpp` `canvas_item_add_line`, `rasterizer_canvas_gles3.cpp`).
- **What the cost was.** Not the LOD tile nodes that step 1 and the brief named: per-frame traces and ablations (tiles
  never drawn, tiles with no material, no tiles at all, shader parameters de-duplicated) all kept notch 7's 30-42 ms
  frames, and they start when the roads layer swaps in its notch-7 set, where the addon villages' dashed connectors
  appear (`VILLAGE_ADDON_LOD`): objects in frame 166 000 -> 309 000. Dashes drawn solid: 4 frames over; village
  connectors hidden: 11-16.
- **Measured** (`_zoomcost_probe`, desktop 1600x900, release DLL, vsync off, seed 24601, 2048x1311, 24 notches,
  interleaved, six clean runs each): frames over 16.7 ms 31-39 (median 37) -> 1-4 (median 3), **the bar (17) met in
  every run**; notch 7's worst frame 35.4-39.9 ms -> 16.0-24.0 (median 20.4); idle at fit 8.7 -> 1.6 ms; tiles filled
  about 9 % sooner (summed `tiles in` 2795-2847 -> 2542-2591 ms) and the view sharp about 30 % sooner. Tablet
  (`--vp 1280x800 --force-touch`) 191 -> 2 frames over; phone (`--vp 1080x2340`) 2 -> 2.
- **Image quality** (owner: must not get worse). Settled desktop frames at fit, x1, x4, x16, x32, x64 and after the
  pan: max difference 0, 0 pixels. Phone 1080x2340: 0 pixels outside the onboarding toasts and the status-bar clock,
  which differ between any two runs (base against base the same). Mid-zoom frames after x4 -> x16 and notch 7 show the
  same pictures in the same order as before. Mutant `AA_FEATHER` 1.25 -> 1.5: settled frames differ at every zoom
  that shows a dash (up to 0.34 % of pixels, max 80).
- **Found on the way.** The phone's fit and x4 views settle at frames 324 and 356 (about 250 tiles wanted, landing
  about 0.8 a frame with 4 in flight); nothing is stuck, it is the phone's tile count. Evidence:
  `evidence/zoom-regression-2026-11-23/canvas_items_2026-12-13/RESULTS.txt` (runs, traces, frames, patches of every
  ablation).

### Zoom fill speed: `land_color`'s noise lookups hit a larger memo, no pixel moved (2026-12-20)

- **Profiled** (`lod_tile_bench.rs`, the 144 tiles): a deep-zoom tile pixel asks for about 27 value-noise lookups at
  some 50 sites (seed and octave), most of them `land_color`'s (grain, the texture term's three fbm, ridged relief,
  stipple, canopy). The 64-slot corner memo hit only 43-59 % of them: the sites evicted each other.
- **Changed, output-preserving:** `cartalith_noise`'s memo is 1 024 slots (`CORNER_BITS = 10`, 48 KiB per thread,
  built on the heap on a thread's first lookup), hit rate 69-97 %. Shared code: every noise caller gets it, generation
  included. No `render.rs` change: the texture term's fbm share no octave (seeds differ modulo 131), and evaluating
  per lattice cell would move bytes. Test `memo_holds_a_deep_tile_working_set` (mutants `CORNER_BITS = 6` and `8`,
  red).
- **Identity:** the 144 tile digests unchanged (md5 `cd84b22b7915ce6539cc8e83bdb31ea3`); `device_stage_bench`
  terrain and civilisation digests unchanged on seeds 12345, 483920, 810621. **Speed on the PC** (shared with other
  lanes): per-tile time after/before, paired runs, median 0.881 (0.596..1.275, 60 pairs). aarch64 build passes; **no
  glass number**. Evidence: `cartalith-native/docs/evidence/land-color-noise-2026-12-20/README.md`.

### Zoom fill speed: deep-zoom tiles cheaper to synthesise, no pixel moved (2026-12-19)

- **Profiled** (`lod_tile_bench.rs`, an ignored harness: two generated worlds, 144 tiles at the levels of x4, x16 and
  x64, one thread). Per tile, the colouriser's per-pixel loop is about two thirds of the time and `land_color`'s
  value-noise lookups most of that; the kilometre zoom detail was next (15 ms of about 65 at x64), recomputing
  per-tile constants at every texel.
- **Changed, output-preserving:** `amplify::KmOctavePlan` (the octave schedule built once per tile, the per-texel sum
  unchanged bit for bit) and a per-thread corner-hash memo in `cartalith_noise::vnoise` (shared code; every noise
  caller gets it, with no output change). Tests `km_octave_plan_is_the_per_texel_sum_bit_for_bit` and
  `vnoise_memo_returns_the_unmemoised_bits` (mutant: key without the seed, red).
- **Identity:** all 144 tile digests equal to `18c269b8`'s; frames opened. **Speed on the PC:** per-tile time
  after/before, paired runs under shared load, median 0.81 (0.42..1.67, 36 pairs). The aarch64 build passes; **no
  glass number** (no device). Evidence: `cartalith-native/docs/evidence/zoom-fill-speed-2026-12-19/README.md`.

### Zoom, phone leftovers: finished tiles left uncollected after a pan, fixed off-device (2026-12-15)

- **Fixed: tiles finished but never installed.** `ViewportHost._update_lod()` ended with `set_process(not
  _lod_backlog.is_empty())`; a call that requested nothing new (every missing tile already in flight, typical of a
  pan's last frame) switched `_process()` off with tiles in flight, so `_drain_lod_tiles()` never collected them and
  the base map showed in their place until the next camera move. Now `set_process(true)`; `_process()` already
  turns itself off when nothing is owed. Reproduced at the tablet form (`--vp 1280x800 --force-touch`, pan at x16:
  4 tiles finished and waiting in the worker for 900 frames); after: settled at the pan's end. Not the 3D quadtree's
  churn (`8a8f3600`): no landed tile was evicted (dropped landings 0 of 172 at the phone fit, 4 of 183 at x16, the
  previous view's). On today's phone form pan16 had 0 pending in 5 of 5 runs. **Needs a glass re-check.**
- **The phone's fill speed is synthesis-bound, unchanged.** Worker counters: the in-flight cap full in every sample,
  0-3 tiles waiting; Quality's cap 4 -> 8 (experiment, not kept) gave no gain (fit 1333 ms against 1408-1582).
  Phone fit (zoom 7.9, 172 tiles) settles in 376-437 frames, x16 (179 tiles) 394-469, pan16 74-121 (release and
  debug DLL, vsync off, 3-4 ms frames). x4 has no tiles at this form (0.84 px per cell, under the LOD threshold).
- **`_zoomcost_probe`: a timed-out wait prints `WAIT-TIMEOUT` and fails** (exit 1, MISTAKES "a timed-out wait must
  print or fail"); `SHARP_FRAMES` 300 -> 900 and `--shots` prints `settled in <f> frames`. HEAD's probe passed the
  phone with 30 and 37 tiles missing in its fit and x16 shots.
- **Image.** Settled shots before and after, three forms, seven views: 0 pixels over 8 grey levels except desktop
  x1 (no tiles there; the before run was captured during an overlay rebuild). **Mutants:** the old `set_process`
  line -> tablet pan16 `WAIT-TIMEOUT ... tiles pending 4`, exit 1; `SHARP_FRAMES` back to 300 -> phone 4 timeouts,
  exit 1. Evidence: `cartalith-native/docs/evidence/zoom-phone-2026-12-15/RESULTS.txt`.

### Ruling JY item 1, step 3: the overlay baked while moving, prototyped and measured, not shipped (2026-12-14)

- **What was tried** (Ruling KB item 3, owner: "Build it anyway"). The cheapest bake: while the camera moves, the
  overlay's canvas item (every layer item and the river chunks are its children) is moved into one `SubViewport`'s
  canvas, rendered once, and shown as one textured quad under the camera; after 100 ms still it goes back and the
  overlay is live. Re-rendered on a zoom change, when a pan leaves a 25 % margin, on a content change (`_draw`) and on
  a layer swap. The patch is kept as evidence (`bake_prototype.patch`); **no code was shipped**.
- **Ceiling first.** Overlay drawing nothing at all (blank arm): desktop frames over 16.7 ms 4 (median) -> 0, idle
  1.59 -> 0.28 ms. The swap trace (clean runs: desktop 3, tablet 3, phone 2; the rest loaded by other lanes'
  compiles) puts the remaining over-bar frames on the zoom step's own frame, the roads/settlements swap, and frames
  during the tile fill; a bake removes none of the first two.
- **Measured** (`_zoomcost_probe`, release DLL from `a41cbad9`, vsync off, seed 24601, 2048x1311, 24 notches; base
  and bake interleaved, 5 rounds, runs with cargo/rustc at start or end discarded; median (min-max) of the clean runs):
  frames over 16.7 ms desktop 5 (5-8, n 3) -> 8.5 (6-11, n 2); tablet 2 (2-2, n 2) -> 2.5 (2-3, n 2); phone 6.5
  (3-11, n 4) -> 3.5 (1-11, n 4) -- within the spread on every form. Pan at x16, median frame: desktop 2.49 -> 1.17
  ms, tablet 2.40 -> 1.49, phone 3.37 -> 2.77; worst pan frame 9.0 -> 7.3, 8.9 -> 7.2, 19.6 -> 18.4. The bake halves a
  pan frame that was already far under 16.7 ms and does not move the bar's count: no material gain.
- **Image quality.** Settled frames (fit, x1, x4, x16, x32, x64, pan16) on all three forms: max difference 0. Moving
  frames: the first prototype drew the texture with the ordinary blend and darkened every stroke (dashed lanes solid
  and dark); with a premultiplied blend the pan frame differs by max 2 (desktop), 0 (tablet), 21 (phone), and the
  notch frames differ by where each arm's background rebuild has got to, not by blending.
- **Check and mutant** (prototype only): `bake check` hid the settlements while the bake showed and required the
  shown frame to change; with `_bake_invalidate()` dropped from `_draw` it went red 3 of 3 (0 px changed).
- **Found on the way.** A `--shots` capture waits at most 300 frames for sharp; an arm with cheaper frames reached
  it with tiles pending (bake x4: 16, phone fit and x16 in either arm), so a cross-arm diff needs the longer wait the
  patch adds (`SHOT_SHARP_FRAMES`). Evidence: `docs/evidence/zoom-regression-2026-11-23/bake_step3_2026-12-13/` (`analyze_bake_out.txt`, `diff_shots_round2.txt`,
  `mutant_runs.txt`, the frames).

### Ruling JZ: river towns near a coast take a sea route by way of the mouth (2026-12-12)

- **What.** `cartalith_civ::river_port::river_port_mouth` finds a town's navigable river (Strahler order at or above
  `river_class::NAVIGABLE_ORDER`, 3, nearest cell in the town-kind square `um_site_kind_radius_cells`, ties to the
  higher order) and walks the map's channel receivers (`WorldState::channels.recv`) to the first ocean cell, summing
  km; within `RIVER_PORT_MOUTH_KM` (110 km) it answers the mouth. `compute_civilisation` (behind `civ.river_ports`,
  hidden, on in `params::defaults`, off in `WorldParams::defaults` and for a save without the key) appends each such
  town (not coastal, not a village or hamlet) to the sea-route ports as a copy standing at its mouth, so
  `civ_sea_routes_lanes` lays its lane from the mouth and the map's river stroke is the leg; a river-port lane end is
  put at the mouth cell's centre, where the river polyline ends. The cheaper of the owner's two options: one receiver
  walk per inland town and one more port, no second polyline. No world without a channel network (a loaded save) gains one.
- **Distance.** 110 km: Hamburg 110 km from the Elbe mouth, Bordeaux 100 km up the Gironde, the Scheldt navigable
  80 km inland to Antwerp (sourced, Wikipedia); London about 70-80 km, Seville about 80 km, Rouen about 120 km
  (recalled). The constant's doc carries the citations.
- **Measured** (`sea_site_census::river_port_census`, release, run alone; `docs/evidence/river-ports-2026-12-12/census.txt`):
  over 9 worlds (483920, 912345, 246371 at 384 and 2048, 246371 planet, owner 83744, 51203 at 2048) 15 river towns
  reach the sea; 10 lie within 110 km and all 10 end a lane at their mouth; 5 lie beyond (112, 114, 299, and two on
  51203 up to 322 km) and gain no port. Ports +10 (only on 912345@384 +3, 246371@384 +1, 483920@2048 +1,
  246371@2048 +2, 51203@2048 +3), lanes 46 to 51. The sea-route stage alone (median of 3, min..max): unchanged within
  noise where no port is added; 51203@2048 310.4 (307.8..311.5) to 343.9 (330.2..347.4) ms with 3 more ports. The
  planet and 83744 worlds have no river town within reach of a mouth. Data frames x1, x4 and x16 (off | on) in the
  evidence folder (`frames.py`, a data frame of `CivData`, not the app's renderer; `data_diff.txt` its pixel diff).
- **Image quality (owner, 2026-12-12: "make sure image quality isn't any worse").** The census compares every civ
  field but the lanes with the switch off and on (settlements, ways, road edges, territory, provinces, continents,
  trade, water bodies, tids): identical on all 9 worlds (`RIVERPORT-SAME` rows). Real-shell frames
  (`tools/river_port_frames_drive.gd`, release DLL, desktop 1600 x 900, seed 246371 at 384 made by
  `EngineBridge.generate`, each arm through CIVIL's Recompute and the viewport refresh; frames in
  `docs/evidence/river-ports-2026-12-12/app_246371_384_desktop/`, diff by `diff_frames.py`): pixels differing off
  vs on 1 766 at x1, 2 743 at x4, 2 790 at x16 at the mouth; outside the changed lanes' strokes 8, 11 and 82, every one
  on a changed lane's tail that the overlay draws onto a port marker (`_attach_route_ends`), none on a river, label,
  pin or the terrain; the control (the on arm shot twice) 0 at every zoom. **Not purely additive:** the new port
  joins the lane tree, so an older lane may re-route (old lanes kept exactly: 2/2, 1/2, 2/3, 6/8, 5/5, 6/6, 5/5,
  14/15 on the worlds with lanes; on 246371@384 in the app the port's southward lane now leaves from the mouth). On
  246371@2048 both river towns' mouths sit beside an existing lane end, so no stroke changed there.
- **Tests.** `river_port::tests` (d - 0.5 km joins, d + 0.5 km does not; mutant "distance test removed" turns it red,
  run 2026-12-12; below navigable order and river-to-a-lake answer none); `params_mapping` and `param_catalogue` pin the
  switch's split and counts. The journey planner reads no generated sea lane (it plans its own sea and river legs on
  the grid; `civ_sea_lane_cells` reads only hand-made sea ways), so it is unaffected.

`OUTSTANDING_WORK.md`, `FEATURES.md` and other documents cite these entries by name. Each keeps its heading here, with
what it built in a few lines; the full entry (causes, measurements, mutants, frames) is in
`archive/STATUS_2026-11-29.md` under the same title. Newest first.

### 3D-8: the 3D screenshot and Session mode (2026-12-13)

- **What it does.** The 3D card's "Screenshot…" saves the 3D view as a PNG at twice the view's pixel size
  (`View3D.screenshot_3d`, `SHOT_SCALE` 2, a labelled judgement). The terrain first settles at the levels a view that
  large would draw (`_shot_scale` scales the level choice), so the picture gains detail rather than enlarging the
  screen's tiles. A second `SubViewport` on the same World3D renders it in tiles of at most 4 096 px
  (`SHOT_TILE_MAX`, §3.14's judgement), each with the view's camera and an off-axis frustum (`Camera3D.frustum_offset`;
  top-down, the orthographic camera's `h_offset` / `v_offset`), and the tiles are blitted into one image. It is written
  through a new `WorldGen.encode_png_srgb` (`cartalith-assets`' `encode_png_rgb8` with `PngColour::Srgb`), whole or
  not at all. Camera input is ignored while it renders; the status line says where it went.
- **B6, measured** (`_view3d_light_probe.gd` leg X, x16 oblique and top-down; six tiles, three along the longer side):
  the tiled and one-pass pictures agree to mean |ΔL*| 0.000-0.001 on desktop (1 900 x 1 468), tablet (1 184 x 1 110 at 1280 x 800) and phone (864 x 1 872 at 432 x 936, density 1.125; cut 2 x 3); B3's
  seam ratio on every stitch line (the mean |ΔL*| across the line over the mean across the 8 neighbouring lines) is
  0.95-1.08 desktop, 0.92-1.15 tablet, 0.92-1.09 phone (bar 1.5); the shot's fine detail (mean |Laplacian L*|) against
  the same shot at the screen's levels is 1.92 / 1.44 oblique and 2.11 / 1.13 top-down on desktop, 2.85 / 1.76 and
  3.20 / 1.67 on tablet, 2.44 / 1.29 and 2.40 / 1.06 on phone (bar 1.1 x); the file reads back at its size with an `sRGB` chunk.
- **Finding: level boundaries show in the shot.** At twice the view's levels some nodes reach a deeper level whose
  drape is the deeper 2D tile, which carries less of the coarse relief shading, and the boundary between levels is hard
  (frame `x_oblique_tiled.png`). The view itself draws the same boundaries at those levels
  (`x_oblique_screen_at_shot_levels.png`, the screen with `_shot_scale` 2), so this is the renderer's level transition
  (3D-6a's territory, B3), not the stitch. And at 2 x the quadtree asks for more tiles than its layer budget holds, so
  the queue never empties: the shot stops waiting once no tile has arrived for 120 frames (`SHOT_STALL_FRAMES`) and
  says some tiles were still loading.
- **Session mode holds the 3D view.** A layout records `view3d` (whether the map shows 3D) and applying it enters or
  leaves 3D (`menus.gd` `_capture_layout`, `_apply_layout`, and the save modal's "map view" row); a layout saved before
  this has no key and changes nothing, so the seeded `Session` layout does not move the view until the user has left
  Session mode once. Session mode entered in 3D gives 3D back when it is left, and that leaves `Session` stored with
  `view3d` true (what was on screen when the mode was left, as for every other field), so the next entry opens in 3D.
  `_sessionmode_probe.gd` item 7: 7 checks, all pass on two runs in a row. The probe's other failures (the Journey
  planner check, and on alternate runs three status-bar checks) fail identically on `origin/main`, so they are not 3D-8's. The probe now restores the stored `Session` it changed: the first run left
  it in 3D and the next run's gate check (3b) found the 3D view drawn and the Journey planner refused there.
- **Mutants, every one RED** (`tools/view3d_light_mutants.py`): `shot_no_offset` (tiles without their off-axis
  frustum: tiled vs one pass mean |ΔL*| 28.3, seam ratio 17.8), `shot_no_lod` (the shot at the screen's levels: detail
  1.00 x the same shot, 1.44 vs 1.44), `layout_no_capture` (4), `layout_no_apply` (5). `shot_no_lod` survived the first
  detail bar, which compared against the screen frame enlarged (the mutant still read 1.9 x it); the reference is now
  the same shot drawn at the screen's levels.
- **Rust.** `WorldGen.encode_png_srgb` only. `cargo test --workspace --no-fail-fast` after the last rebase, onto
  a5cc2198: 100 suites, 7 434 passed, 0 failed, 230 ignored. On the tree rebased onto 9379cc08 the light probe (96 checks; leg T
  failed only while `cargo test` loaded the machine, 18.8 ms, and passed alone, p95 5.3 / 5.7 ms), the pick drive
  (desktop `DONE|PASS`) and Session item 7 were re-run green.

### 3D-4's remainder and 3D-5's leftovers: fog, every look, the Painter rig, detail, Basic picking, hover, Ctrl+K (2026-12-13)

- **Fog (3D-4 (a)).** The 3D view's `WorldEnvironment` carries depth fog toward a haze colour (`View3D.FOG_HAZE`),
  from 1.0 to 4.0 times the camera's distance to its pivot, at most 0.6 opaque (`FOG_BEGIN`, `FOG_END`, `FOG_MAX`,
  `FOG_CURVE`; labelled judgements, tuned on the frames), with the panel behind the world in the haze colour. It is
  off top-down, in every debug mode and in orthographic views (`View3D._sync_fog`), so B1's top-down view and the
  picking truth never see it; it sets the background only when the fog turns on or off and never in a debug mode, so a
  probe's own background stays (a per-frame write had put the panel colour under the picking drive's magenta, which
  read as terrain: B8 fell to 25-87 % until fixed). Measured (`_view3d_light_probe.gd` leg F): the 41 px round the pivot is untouched (max byte step <= 1) at x4,
  x16 and x64 on desktop, tablet and phone; the far terrain's distance to the haze drops 66-69 % at x16 and x64 on
  desktop (70.3 to 23.6, 81.1 to 25.5), 61-68 % on tablet, 26-68 % on phone; at x4 the world's far edge is little past
  the fog's start, so it drops 18 % desktop, 13 % tablet, 2 % phone (printed, not barred); top-down at fit the frame is
  byte-identical with and without fog.
- **Every look and the Painter rig (3D-4 (c)).** The relight now models the Painter rig (`npr.multi_sun`, on in a fresh
  session): with it on, the macro shade is `render.rs::multi_sun_from_normal`'s (two lights a quarter turn apart, a
  zenith term and a floor) and the meso stays single-sun, as the 2D tile renderer does (`view3d_quadtree.gdshader`
  `msun`, `light_of`; `View3DQuadtree._read_map_light` reads `WorldGen.get_npr`). **The exponent was re-fitted:
  `relight_k` 0.4, was 0.25.** 0.25 had been fitted on a fresh session, where the rig is on, while the relight
  modelled one sun, so it compensated for the wrong curve. Leg L's sweep (k 1 / .75 / .5 / .45 / .4 / .35 / .25 / .15,
  oblique x16, sun 315° to 135°) puts the minimum between 0.35 and 0.5 in all four looks with the rig modelled, and with
  the rig off. Mean |ΔL*| against a re-bake, relit (rig not modelled, the old relight, in brackets) against not
  relighting: Quality tier 2.51 (5.84) vs 19.16; Natural Vibrant 2.62 (5.96) vs 18.57; Antique Parchment 3.00 (5.27)
  vs 19.05; **Satellite relief 6.75 (10.51) vs 18.75** (its rock texture carries baked directional shading the relight
  cannot move, so it stays the worst look); rig off 3.15 vs 24.78. Leg R at k 0.4 (rig on): x4 1.87 (was 2.38), x16
  2.27 (was 3.52), x64 0.92 (was 0.92), top-down x16 2.55 (was 3.89); unrelit 6.06, 19.54, 12.60, 18.91. Frames of every
  look, top-down and oblique, at the map's sun, relit and re-baked, in the evidence folder.
- **The tile-edge stencil rescale (3D-4 (e)).** Leg S draws coarser levels than the view would (`_shot_scale` 0.25, a
  texel about 4 px) and compares the meso slope (new debug mode 11, `s / (1 + s)` of `normal_at` at reach `ms`) in the
  1-2 px beside each node border with the slope 4-8 px in (bands read off the printed profile: the mutant's slope is
  6 % low at 1 px and back by 4-5 px): code 1.007 desktop, 0.999 tablet; the `no_edge_rescale` mutant 0.957 (bar 0.98). Two earlier designs could not see the mutant
  and are recorded so they are not rebuilt: the relight factor (mode 5) divides two lights made from the same normal,
  which cancels most of a slope change (code 1.026, mutant 1.017 at the view's levels; at coarse levels the mutant read
  0.931 and the code 0.947 on tablet), and its neutral grey had first been ASSUMED 127.5 where a factor of 1 reads back
  as 54, so the first version read 1.000 for both.
- **§2.5's detail, wired.** `Preferences ▸ Graphics ▸ 3D detail` (Standard, High, Ultra; High the default, as the
  reference's `#v3dDetail`) sets the quadtree's patch: Standard halves the vertices a side, Ultra doubles them, clamped
  to 17-129 (`View3DQuadtree.detail_verts`; desktop Standard 33 / 65 / 129, phone 17 / 33 / 65, Full 65 / 129 / 129),
  stored as `DccSettings.view3d_detail`. Basic's single patch is unchanged.
- **Basic picks (3D-5 leftover).** `shell/view3d_pick_basic.gd` is the CPU twin of `view3d_terrain.gdshader`'s window
  and backdrop: the plane's diagonal read off the mesh, trilinear mip samples at `h_lod`, the rim's blend into the
  backdrop, the sink and the hole. `View3D.pick` answers on every tier, so Measure and the context card work in
  Basic; `pick_note()` is now "" whenever terrain is drawn. Basic's shader gained debug modes 7-10 for the truth.
  B8 on Basic (the drive's leg BB, top-down x4, orbit 55° x4, orbit 30° x8): 100 %, 100 % and 99.5 % of picks within 0.5 px on desktop, 100 / 100 / 99.7 % tablet, 100 / 100 / 99.8 %
  phone (bar 95 %); the CPU height law matches the drawn y to p95 0.02 m (desktop), 0.13 m (phone). **Open: on tablet,
  at Basic's top-down x4 pose only, the height law is off by exactly 29.68 m at every sample (two runs)**, the
  backdrop's sink at that height, so there the picker and the GPU disagree about which of window and backdrop is drawn;
  the picked cell is right (B8 100 %), the reported height is 30 m off. Not diagnosed. Two bugs found on the way: the
  picker read `get_shader_parameter` for a uniform never set (null, so `float(null)` stopped it; it now falls back to
  the shader's declared default), and the drive recalibrated the byte transfer before Basic's window filled the view.
- **Hover read-out (3D-5 leftover).** Moving the mouse over the 3D view (no button held) or zooming with the wheel
  picks once per frame after the pose is drawn and puts the cell in the map's coordinate read-out, as the 2D map does
  (`View3D.hovered` into `ViewportHost._on_sampled`; the label is lifted above the 3D view); off the terrain or out of
  the view it clears. Touch has no hover. Drive leg H (desktop): three points report the picked cell and the read-out shows over 3D;
  the sky clears it.
- **Ctrl+K in 3D (3D-5 leftover).** The command index draws a tool row 3D cannot run as unavailable with
  `GlobalTools.tool_3d_reason` (`CommandIndex.lock_3d`, also checked live in `search_block`, so a quick-bar chip's row
  is refused with the reason); back in 2D the rows are available. Drive leg K: all 15 2D-only tool rows are unavailable with their reason in 3D,
  pressing one arms nothing, and all 15 are available again in 2D.
- **Mutants, every one RED** (`tools/view3d_light_mutants.py`, `tools/view3d_pick_mutants.py`): `fog_off` (5
  checks), `fog_at_pivot` (`FOG_BEGIN` 0: the pivot box steps 9 bytes), `fog_in_topdown` (top-down differs, max 207),
  `no_edge_rescale` (leg S 0.957), `detail_ignored` (3), `no_rig_model` (5: the rig model brings no gain, Satellite
  relief no longer halves), `no_hover` (7), `no_index_lock` (2), `basic_ignore_height` (5, height law p95 1 025 m),
  `basic_no_rim` (height law p95 43 m at the rim). The drive itself was red on the fog's per-frame background (B8
  25-87 %) and on the picker's `float(null)` before the fixes above.
- **2D.** The 2D map is pixel-identical to `origin/main` (6fd30fd5) at fit, x4 and x16 on desktop, tablet and phone
  before entering 3D, and on desktop and tablet after leaving it; the phone's after frames differ only in the rows of
  the 2D shell's own hint toast, as at 3D-5. Static-frame cost (leg R, desktop): p95 13.9 ms unrelit, 12.5 ms relit.
- **Not built: the Full-tier shadowed light (3D-4 (b)), research only.** Both terrain shaders are `unshaded`, so a
  `DirectionalLight3D` shadow never reaches them. A shadow would need a lit variant whose `light()` writes only the
  shadow attenuation onto the baked drape (the drape already holds the map's shading, so any diffuse term shades
  twice), plus the shadow pass re-running the displaced vertex shader over every drawn node. Not prototyped, so no cost
  or look is measured; it stays open with the device legs.

### 3D-5: picking and the read-only tools (2026-12-13)

- **What it does.** In the 3D view (Standard and Full) a click, a tap, a right click, a held finger (500 ms tablet,
  480 ms phone) and the Menu key find the map cell under the pointer, and the 2D tools take it: Measure puts its point
  on the picked cell and its chain is drawn over the 3D view; the context card opens for the cell with the 2D card's
  rows and hits (rivers; the drape draws no markers until 3D-6). `View3D.pick` casts the camera's ray onto the surface as
  drawn: `shell/view3d_pick.gd` is the vertex shader's height law on the CPU (`level_at`, the geo morph, the mix,
  `metres()`, the patch's triangles) with a march of half a vertex and 20 bisections, over one box per drawn node. No GPU
  readback in the shell. Basic's single patch is not picked (`pick_note()`).
- **2D-only tools in 3D.** Sculpt, Paint, Colour fill, Region, Territory, Lasso, Label, Icon, POI, Move, Settlement,
  Way, Route and Conflict are disabled in the palette with their reason in the tooltip, refused by `app.arm_tool` with
  the reason in the status line, and released on entering 3D (`GlobalTools.tool_3d_reason`). The card's rows of the
  `place`, `draft` and `tool` sections and `world.sculpt_here` and `carto.region_start` are disabled with the reason
  (`GlobalTools.row_3d_reason`, `ContextBroker._lock_for_3d`). The CommandIndex has no 3D state: a palette row that
  arms a locked tool is refused at `arm_tool`, not drawn disabled.
- **B8, measured** (`tools/view3d_pick_drive.gd`, the real shell, real mouse or `InputEventScreenTouch` events,
  `fennara_drive.py --fresh`). The truth is the GPU's own: `view3d_quadtree.gdshader` debug modes 7 to 9 write the world
  x, z and y of every fragment as 24 bits of RGB and the drive reads them back (mode 10's ramp calibrates the 8-bit
  readback, which is not the identity at low values: an uncorrected read put one red-byte unit, 1 556 m, into 37 % of
  the "truth"). 1 000 random terrain pixels at each of seven poses (top-down x4, orbit 55 degrees x4 and x16, 25 degrees,
  80 degrees x16, the mesh corner, a steep peak), reprojected error against the drawn surface, bar 95 % within 0.5 px:
  **met on all three forms, 0 misses at every pose.** Within 0.5 px, desktop / tablet / phone: top-down x4 100 / 100 /
  100 %, orbit 55 x4 100 / 100 / 100, orbit 55 yaw 135 x16 98.9 / 98.8 / 99.5, 25 degrees 100 / 99.9 / 100, 80 degrees
  x16 98.8 / 98.3 / 98.6, corner 100 / 100 / 100, peak 99.8 / 99.7 / 99.7; p95 at most 0.20 px, max 1.03 px. 150 pixels
  aimed at steep ground per pose: 97.3-100 %. The CPU height law against the GPU's drawn y: p95 0.02-5.94 m (bar 8 m;
  the `other_diagonal` mutant reads 9-19 m).
- **Features and the card.** A real click on the pixel the GPU drew a settlement at measures its cell within one cell on
  every form (offsets at most 0.19 cell on desktop and tablet, six clicks each, and 0.04 on the phone, four); two such picks measure a distance. The card is for the cell under the ray and its
  rows equal the 2D card's for the same cell (a river card and a plain one on every form); rows disabled in 3D each carry a reason and no other row differs.
- **Mutants** (`tools/view3d_pick_mutants.py`, scratch copy): 7 of 7 RED: `ignore_height`, `coarse_step`, `swap_xz`, `no_marks`, `no_tool_lock`, `other_diagonal` (killed by the height-law check) and `no_card_lock` (by the card's `locked >= 1` check). On the phone a chain point under the strip below the tab bar is skipped, not counted: that strip paints over the view but takes no click, which first read as a missing dot.
- **2D and cost.** The 2D map at fit, x4 and x16 is unchanged: 0 differing pixels against `origin/main` and before 3D against after, desktop and tablet at every zoom and the phone at x16; the phone's fit and x4 differ only inside the rows of the 2D shell's hint toast in the before frame (12 441 and 16 906 px, 0 outside them). The picker costs nothing until a pick: its boxes are
  rebuilt on the first pick after the camera moves.
- **Limits.** No hover read-out. Basic's patch is not picked. A spike narrower than half a vertex can be stepped over
  (`STEP_VERTICES`); a node's skirt counts as surface, as it is drawn. The finger hold was driven by injected
  `InputEventScreenTouch`, not on glass (3D-7). Frames in `cartalith-native/docs/evidence/3d5-picking-2026-12-13/`.

### 3D-4: the lit drape (2026-12-12)

- **What it does.** In the 3D view (Standard and Full) the card's LIGHT row, and on the phone the MAP sheet's Light
  slider, turn the sun's azimuth, 0-360° in 5° steps, with "Map sun" to go back (`View3D.set_light_az`,
  `follow_map_light`, `DccSettings.view3d_light_az`; `DCC_SHELL_SPEC.md` §2.5's light). The drape stays the 2D tile;
  moving the sun relights it, per land pixel, by `(light(sun_3d) / light(sun_map))^0.25`, `light` being the 2D tile's
  own light curve over its macro and meso normals with the level's band weights and Ruling CU's contrast
  (`view3d_quadtree.gdshader`, `light_of`, `normal_at`, `band_weights`). At the map's sun nothing is computed, so the
  drape is the 2D picture (no double shading). Water is never relit (the 2D water classes ride each relief tile,
  `TileRelief::water`). The normals read the heights the colour was lit from (`TileRelief::shade`,
  `render::shading_tile`, which the 2D tile renderer now calls too). Basic stays map-shaded. Elevation stays the map's.
- **Shade-free albedo against the baked drape: decided, measured.** §3.4 proposed a hillshade-off tile lit by a
  `DirectionalLight3D`. With the hillshade layer hidden and lit at the map's own sun it is 15.9 mean |ΔL*| (p99 52.9)
  from the baked drape on desktop, 15.6 on the tablet, 11.1 on the phone, against B1's 1.0: the 2D light is more than one
  sun on one normal. So the baked tile is kept and relit (`DECISIONS.md` §4a, the 2026-12-12 paragraph). The exponent
  0.25 was fitted against a re-bake of the 2D tiles at the new sun (`_view3d_light_probe.gd` leg R; 1.0, the plain
  ratio, was worse than not relighting at x4 and x16).
- **Measured** (desktop 1600 x 900 / tablet 1700 x 1000 touch / phone 432 x 936 touch, sun 315° to 135°, mean |ΔL*| on
  the pixels the sun moves, relit against re-baked, with not relighting in brackets): x4 2.38 (6.21) / 2.42 (6.28) /
  1.83 (6.05); x16 3.52 (17.93) / 3.55 (18.16) / 2.98 (9.15); x64 0.92 (12.95) / 0.92 (12.91) / 1.79 (19.73);
  top-down x16 3.89 (18.91) / 3.72 (18.29) / 3.45 (12.35). Static frame p95, unrelit and relit: 9.64 and 9.83 ms /
  7.54 and 7.74 / 2.45 and 2.81 (bar 16.7; origin/main's desktop unrelit 9.26). B7 across node borders: the factor's step equals its step inside on all
  three forms. Coastal water: 0 of about 1 000 pixels change. Back to the map's sun: the frame is byte-identical.
  `_view3d_light_probe.gd`: 47, 48 and 40 checks, 0 failed; `_p3dheight_probe.gd` (phone MAP sheet, real swipe):
  25, 0 failed.
- **2D and memory.** `_view3d_quadtree_probe.gd` legs B, F, H on origin/main (`aaa6bcbe`, its own DLL) and on this
  change, desktop: the 2D frames at x4, x16, x64 and before and after 3D are the same on every map pixel (the only
  pixels that differ are the panel's stage timings and the status bar's "generated" time); 22 checks, 0 failed, on both.
  The 3D map-sun frames are byte-identical at x64 and top-down; at x4 and x16 8 and 58 pixels differ by at most 4
  levels, all on a draped dashed line (the recompiled shader). Static p95 8.7 ms against 11.4 before (orbit 8.8 / 7.3,
  zoom 10.7 / 13.4: run noise). Memory: the two new layer arrays cost 63 MB at 256 layers (steady 2D 266 against 203 MB,
  3D 247 against 184 MB); 3D above 2D stays -19.1 MB (bar 149.6), and 3D now minus 2D before is 43.8 MB.
- **Mutants** (scratch copy, one per change): the ratio's division (leg B, `--mutate nodiv`), Map sun's handler (leg E),
  water relit (leg D), water never recognised (leg D), the exponent at 1.0 (leg R's sweep), `shade` replaced by the
  unstyled tile (`a_styled_relief_tile_shades_from_the_styled_heights`), the water classes zeroed
  (`relief_tile_colour_is_the_2d_tile_byte_for_byte`): all killed. **One survived:** removing the one-sided stencil's
  rescale at tile edges moves the factor by up to 20 grey levels in a band at every border, but both tiles alike, so
  B7's continuity test cannot see it (no check for it yet). `cargo test --workspace`: 10 456 passed, 0 failed.
- **Not built** (`OUTSTANDING_WORK.md`, Rendering): fog, the Full-tier shadow, every look's frames (the relight was
  measured in the default look; the Painter rig is not modelled), and the device legs on the Pad 3 and the 6T.
  Frames: `cartalith-native/docs/evidence/3d4-lit-drape-2026-12-12/`.
### Ruling KA: the timeline strip folded into one slim row; the read-only document's toolbar hidden (2026-12-12)

- **R1.** The older rows above the ladder (transport, RECORDED chips, second year track, DATE, EVENTS, the six layer
  pills; on the phone the play row and slider) are one slim row on every form, so the ladder is the body of the strip
  as in the mockup. Desktop and tablet (`app.gd::_build_timeline_expanded`): transport, speeds, state, year, the scrub
  track and a `More` button; the rest lives in the `TimelineMore` popup (`_build_timeline_more`, `_tl_open_more`: layer
  pills, recorded years and Record year, the three filters, DATE and the day slider, conflicts, the year range), built by
  the functions that always built them, reopened after a strip rebuild. Phone (`DccShell._build_phone_sim_strip`): play,
  year, slider, `...` and close; the speeds and the year -/+ are in the `PhoneSimMore` popup. Ladder share of the
  expanded strip at L1: desktop 0.485 to 0.775, tablet 0.430 to 0.746, phone 450 0.599 to 0.726, phone 393 0.618 to
  0.740. Two things the fold broke were fixed: the drag bubble (it stood above the track, now clipped; it rides beside
  the playhead) and the layer pills (a toggle did not relight the pill until a rebuild).
- **R5.** `MdEditor.set_read_only` hides the formatting chips and separators; Find stays. An editable note keeps its toolbar.
- **Proof.** New `tools/timeline_fold_drive.gd` (every folded control through real input on the four forms) and
  `tools/timeline_fold_mutants.py`; before / after side-by-sides with the mockup in
  `cartalith-native/docs/evidence/timeline-fold-ka-2026-12-12/`. `world_timeline_drive`, `ladder_drive`,
  `ladder_fix_drive`, `vault_copy_import_drive` and `chronos_scan_race_drive` green on desktop, tablet and phone 393.
  `own_slider_step_drive` follows the year -/+ into the popup (green on phone 450). Pre-existing and unchanged by this
  change (identical on main): `own_slider_step_drive` on phone 393 (its 44 dp bars assume density 1.094) and
  `tlrange_drive` (phone 393: LadderCount and FilterToggle "on screen"; desktop and tablet exit 1 with 0 failed).

### Timeline findings R2 to R11; the Pad's strip and lit-choice findings (2026-12-13)

What the 2026-12-12 comparison left after Ruling KA (R7 needs no action, Ruling DY), and findings 3 and 4 of the Pad's
third pass. Shell only; no Rust. Evidence: `cartalith-native/docs/evidence/timeline-rfix-2026-12-13/` (`README.md`, 29
mockup | before | after sheets in `side-by-side/`, `make_sheets.py`, `logs/`).

- **R2.** L2's mark before each title is an icon in the lanes' shapes (filled disc, hollow ring, diamond, ring with dot,
  pill twice as wide as tall, hollow pill), tinted as the lanes tint it, not a font glyph (`ChronosItems.mark_shape`,
  `mark_icon`, `_fill_table`; `ChronosLanes._tint` is static).
- **R3.** The desktop search field drops its 36 px floor and takes the pills' mono size and a 1 px outline: 29 px to
  16 px beside 16 px pills (`ChronosItems._build_filters`).
- **R4.** The read-only generated document is in the mono face and the body's ink (`MdEditor.set_read_only`;
  `MarkdownHighlighter.plain` keeps only match colours).
- **R6.** On the phone an open note's page does not scroll, and the editor's 360 px floor made it 827 px in an 832 px
  window whose Close starts at 776, so Close lay over the last lines. A host that fills a fixed page sets
  `MdEditor.fill_host` and the floor is `FILL_TEXT_MIN_PX` (120) (`VaultWindow._build_editor_pane`, `_page_text_min`).
- **R8.** The prompt opens 760 wide and as tall as its list (scroll capped at 420 px or 55 % of the view) and grows when a
  line opens (`ChronosPrompt.fit_to_list`); the count is in the title bar only, the header kept on the phone, whose title
  bar is not legible. Before: a fixed 760 x 560 with a 289 to 362 px empty band.
- **R9.** A 10 px gutter between the cards and the scrollbar (`CardsGutter`): a line's last control stands 20 px from the
  bar, was 10 px (the 2026-12-12 "touches"); the Pad's clipped Undo gets the same gap.
- **R10.** The epoch offset field is as wide as its text, was the card's 701 to 709 px (`ChronosPrompt._more`).
- **R11.** At L1 the filter bar sits right under the strip's Filter button and above the lanes, was 152 to 157 px below
  it under the lanes (`ChronosItems._home_filters`).
- **Pad finding 3.** L1 already drew imported points and ranges on every form; L0 drew only markers, conflicts and
  capital foundings. `_pick_landmarks` now fills the room those leave (still at most five ticks) with any other
  on-track event, so an imported note shows at L0.
- **Pad finding 4.** A decided line reopens with the choice it carries lit ("decided: import" lights Import...)
  (`ChronosPrompt._default_choice`).
- **Proof.** New `tools/timeline_rfix_drive.gd` (imports a vault note onto the world through the real prompt and checks
  each finding through real input). Before: desktop 22 of 40 failed, tablet 21 of 39, phone 393 18 of 35. After: 0
  failed on all three. New `tools/timeline_rfix_mutants.py`: 16 named literal mutants, each killed by its own check.
  `timeline_fold_drive`, `world_timeline_drive`, `ladder_drive`, `ladder_fix_drive`, `vault_copy_import_drive` and
  `chronos_scan_race_drive` green on desktop, tablet and phone 393 (`--fresh`). `ladder_fix_drive`'s L0 chip check sampled one pixel, which landed on a digit
  of the year once L0 ticked the last imported event (phone 393); it now keeps the closest of three rows across the chip
  (65 of 65 on main and on this change). `cargo test --workspace --no-fail-fast` on the rebased tree: 10 526 passed, 0 failed.

### The timeline against the owner's mockup; Undo after a duplicate import (2026-12-12)

- **The comparison.** Every timeline surface (L0 to L3, the filters, the "vault timelines new" badge, the prompt closed,
  opened and after Import) captured through the real shell on desktop 1600 x 900, tablet 1700 x 1000 and phone
  393 x 852 (`--fresh`, scratch APPDATA, real input, frames at the viewport's full size) and set beside
  `design/timeline-designs-2026-11-22/timeline_designs.html` option C: 27 sheets and the findings table in
  `cartalith-native/docs/evidence/timeline-mockup-compare-2026-12-12/` (`README.md`, `side-by-side/`, `fixes/`).
- **Eight layout fixes, each with a frame and a mutant.** The prompt's verdict sentence runs on one line (it stood as a
  120 px column of three); its empty result and warning lines take no room; an empty sentence leaves "More" at the
  card's left edge (`ChronosPrompt._detail`: `fit`, `tidy`, `say`). L2's rows start under their column titles
  (`item_margin` 0); its three filter pills are one height; "Open as document" takes the bar's type size on every form
  (`ChronosItems.setup`, `_build_filters`). L1's empty lanes clear their titles on the tablet (`ChronosLanes._empty_h`);
  a point's label is no longer drawn under an earlier mark of the overflow sub-row (`ChronosLanes._layout`).
- **Undo after a duplicate import.** Import, Import again (all 21 already on the timeline), Undo: "undone" was shown
  and every event stayed, because the second import's empty token replaced the first. `ChronosPrompt._apply` now keeps
  the earlier token when an import adds nothing. Found by the new `tools/vault_copy_import_drive.gd`: a scratch COPY of a
  vault (a Chronos note, a dated table, a year-led list) imported onto a place through the prompt; events on the strip,
  "21 duplicates" and "4 duplicates" on a second import, one Undo, a save and a reopen. 30 checks, 0 failed on each
  form; 2 failed on each before the fix.
- **Drives re-run on the three forms, all green:** `ladder_fix_drive.gd` (66, 66, 65 checks), `ladder_drive.gd`,
  `world_timeline_drive.gd` (38, 38, 40), `chronos_scan_race_drive.gd`. Two were stale and are corrected, with no
  shell fault behind either: `ladder_fix_drive.gd` looked for L2's table under the strip (on the desktop it has been in
  the Context panel since 2026-11-29), and `chronos_scan_race_drive.gd` was written for the phone only.
  `DriveCtx.shot` saves a full-size frame beside Fennara's capture when `DRIVE_SHOTS` names a folder.
- **Mutants** (`cartalith-native/tools/timeline_visual_mutants.py`, applied to the scratch copy only): 9 of 9 killed,
  each by its own named check. No Rust changed. What the comparison left is routed in `OUTSTANDING_WORK.md`
  (Timeline and story).

### The large-vault freeze on Android (2026-12-13)

The Pad's third pass (`device-pad-2026-12-12/README.md`, findings 1 and 2) froze 1 to 2.5 min per vault action on the
owner's 203-note vault. Measured off-device with a counting SAF stand-in (`tools/saf_fs_driver.gd`) under the real
handler, Rust provider and shell (`tools/vault_io_count_drive.gd`, a 210-note scratch vault): before, one note open
asked the provider for about 700 folder listings and 216 note reads, and about 2 400 listings and 800 reads once the
backlink index was built. Three causes, each fixed where every caller routes through it. Shell only; no Rust.
Evidence, the before/after table and the mutants: `cartalith-native/docs/evidence/vault-saf-freeze-2026-12-13/`.

- **Listing cache** (`vault_saf_handler.gd::_children`, `_mutate`, `_retry_fresh`, `forget`): each folder is listed once
  and kept; a write or move lists fresh and drops what it listed; a name not found re-lists its folder once; a kept id
  that no longer answers re-walks fresh. Dropped on `NOTIFICATION_APPLICATION_RESUMED` (`app.gd`) and by Refresh index
  / Rebuild (`vault_saf_connect.gd::forget_listings`). Note text and modified times are never cached, so the conflict
  and deleted-note banners fire as before.
- **Private badges kept across opens** (`vault_window.gd::open_browse`, `open_for` no longer `privacy().clear()`; cleared
  on a return to the front and Refresh). The assistant's never-send check still decides at the send.
- **Unlinked mentions memoised on an Android vault** (`engine_bridge.gd::vault_file_mentions`), per note, on the
  handler's `generation` (bumped by its writes and `forget`).
- **"Save refused: not found" after Recreate** was the status line from the Save press that found the note deleted,
  never replaced; Recreate now writes "<name> recreated with your text." The next save after Recreate is accepted.
- After: an open asks 0 listings and 5 to 9 reads; a write O(path depth) listings; a whole walk only at connect, on a
  return to the front, or on Refresh; the first open of each note per vault state reads its mention candidates once.
  Ceiling: a note a sync client adds while Cartalith stays in front is listed after the next return or Refresh.
- Proof: `_vsafcache_probe.gd` 21/21, six mutants red; the drive PASS after and 13 failures on origin/main's shell, four
  mutants red; `_vaultpadsaf`, `_vesaf`, `_vesafwrite`, `_vfoldsaf`, `_notefoldersaf`, `_vaultsaf` probes green
  (`_vfysaf` fails one check on the file picker's copy fallback in `browse_dialog.gd`, which this change does not
  touch; `_safpick` is windowed only and was not run). **Not run on a device:** the Pad did not answer adb; the timing on the owner's vault is owed.

### Small UI defects from the 2026-12-12 device passes (2026-12-13)

Eight defects from the 6T and Pad passes (`device-6t-2026-12-12/README.md`, `device-pad-2026-12-12/README.md` "Second
pass"), each reproduced in the real windowed shell before it was changed. Shell only; no Rust. Evidence, before and
after frames and the three drive logs: `cartalith-native/docs/evidence/ui-defects-2026-12-13/`.

- **New World keeps the old width (D1).** `menus.gd::_reset_all_params` now also calls
  `NewWorldDialog.reset_size_to_defaults()` (Province 800 km, 14 plates, 2K, the region aspect). `_update_extent_state`
  puts the region aspect back when REGION is chosen while the aspect still reads 2:1, the one aspect that exists only
  for a whole world. The Pad's 2:1 extent was **stale state** left by an earlier WORLD pick, not an intended default:
  `ASPECT_DEFAULT_INDEX` is the region aspect, and the dialog opened 2:1 only because the chip change never reset it.
- **The phone dock's seed can now be edited (D2).** `world_workspace.gd`'s phone readout is a `PhoneSeedInput` spin box
  that writes into New World's seed (`_on_phone_seed_typed`). Desktop and tablet keep the seed in File ▸ New world, as
  designed. `_eh1_probe.gd` reads the new box.
- **New settlement label (D3).** The placeholder names the role (`"%s name" % role_name`, was "Region name" always). On
  the phone, Create sits under the field (`LabelPromptCreate`) instead of in the bottom bar, so the keyboard no longer
  covers it. Enter and `confirmed` still create the label.
- **The older-rules card overlapped the top bar (D4).** `app.gd::_place_bank_offer` on the phone keeps the card below
  `phone_content_insets()`'s top.
- **Map width dropdown, black rectangle (D5).** `DccWidgets.style_popup` draws no shadow on the phone
  (`shadow_size` 0). On this PC the shadow is a soft dark band; the 6T drew it solid black. Desktop and tablet keep it.
- **Recent worlds lists a missing file (D6).** Choice: **remove on pick, not prune at build.** The row stays listed and
  dimmed, as before, with a tooltip saying that choosing it removes it. `menus.gd::_on_recent_world` then forgets the
  path and says so in the status line (and a toast on the phone). Nothing on disk is touched, and nothing disappears
  without the user seeing it: a world on a drive that is unplugged for now is not lost at the next launch.
- **Quick bar Customise, white on pale tan (D7).** Godot 4.7's ItemList draws a row that is selected and under the
  pointer with `font_hovered_selected_color` and the `hovered_selected*` styleboxes. Those were left at the default
  theme's white, and on touch the pointer stays on the row just tapped. `quick_bar_window.gd` sets them to the selected
  row's tokens, and `dcc_shell.gd::_THEME_COLOR_OVERRIDES` now also recolours `font_selected_color`,
  `font_hovered_color` and `font_hovered_selected_color` on a palette switch. Measured on the light palette: 1.11:1
  before, 14.48:1 (Catalogue) and 14.85:1 (Pins) after, with the pointer on and off the row.
- **Pipeline status rows, one word a line on the tablet (D8).** The "(no dials of its own -- see gap note above)" note
  for stages 09 and 10 moved from the state label onto its own row under the stage
  (`world_workspace.gd::_stage_gap_rows`). Row 09 and 10's state now keeps to two lines.

**Verification.** Drive `tools/ui_defects_1212_drive.gd` through `fennara_drive.py --shell --fresh` with real clicks and
keys, on desktop 1600x900, tablet 1700x1000 and phone 393x852. Before: 16, 10 and 10 failures. After: 51/51, 51/51,
37/37. D7 and D8 are read on desktop and tablet, the forms where they were found; the phone has no Theme row, and its
sheet does not show the stage rows. D2 is phone-only by design. **Mutants:** 11 named exact-literal mutants on a scratch
copy, each restored afterwards (D1a, D1b, D2, D3a, D3b, D4, D5, D6, D7a, D7b, D8). Every one turned its own check red.
Frames opened: the phone prompt, card, popup and seed; the tablet pipeline and Customise; the desktop New World after
Reset. **Not checked on a device**: the next 6T pass owes the three phone fixes (keyboard, popup, card).

### Pre-existing drive failures (c) and (h): the drives' environment and aim, not the shell (2026-12-12)

- **(c) `touch_grab_drive.gd` and `icon_move_drive.gd`, "the fixture asset pack loaded": an unset `TG_PACK`.** Both drives
  read the pack's path from `TG_PACK` and fail when it is empty; the scratch copy `fennara_drive.py --shell` runs has no path
  back to the repository, so a run that did not export it failed. `fennara_drive.py::drive_shell` now sets `TG_PACK` to
  `crates/cartalith-assets/tests/fixtures/reference_pack.zip` of its own tree unless exported. Nothing about pack loading
  changed (`WorldGen.load_asset_pack`, the same call `_ap5_probe.gd` makes through the bridge). `--fresh`, origin/main
  `e5e29ac3`: touch grab 0 failures on tablet 1700 x 1000 and phone 393 x 852, icon move 0 failures on both. Mutant
  `tg_pack_no_default` (the default removed): "FAIL setup: the fixture asset pack loaded".
- **(h) `ia5_ring_card_drive.gd`.** `IA5_FORM` unset now means the form it booted in (the form is `--shell`'s choice); set, the
  first check still catches a wrong boot. Mutant `ia5_form_no_default`: "booted as desktop (asked )" red. The 6 phone card
  FAILs (fresh run first, reproduced) were the drive's aim: settlement 0 sits at the map's west edge (cell 17, 101), so the
  hold on its engine cell landed on the regional road that ends at its marker (card titled "regional ..."), the conflict
  door's hold 9.5 cells north-west fell on the plate's border (no card), and the peek leg repeated the first. The drive now
  holds on the drawn pin head (`_settle_screen`: `_settle_pos` plus `_settlement_pin_geom`'s head, the shape
  `_settlement_pin_hit` picks) and logs `_on_map`, the topmost control and the overlay's first hit per hold. Phone 393 x 852,
  tablet 1700 x 1000 and desktop: 0 failures; mutant `ia5_aim_engine_cell` (back to the cell) turns the phone red. Drive-only:
  no shell or Rust change, no shell bug found.

### Sculpt on the phone: the stale-cue drive's drag landed on the Pan-mode latch (2026-12-09)

- **`stale_cue_drive.gd` reopen T1/T2/S2 on the phone 393 x 852: the drive, not the shell.** With Sculpt armed
  (`ViewportHost._tool_kind` 2, `TOOL_DRAWING`), `_sync_pan_btn` shows the navpad's Pan-mode latch, and at the "half"
  detent the navpad row sits at (184, 179)-(228, 223): exactly on the visible band's centre (196.5, 200), where the
  drive dragged. The press went to the latch (`_on_map` false, the topmost pick the `Pan mode` button) and
  `MapOverlay._gui_input` saw no event at all, so no `map_stroke_sample` and no stamp. A one-finger drag on open map
  paints on the phone: the same drag started 24 px off the latch put a stamp and 6 stroke samples on 393 x 852 and
  450 x 975. No shell change.
- `_sculpt_real` now starts its drag at `_open_map_point`: the first point from the band's centre outward where both
  ends pass the host's own `_on_map` (navpad and any control drawn over the map excluded), logged when it moves. Green
  on phone 393 (fresh then reopen, 22 checks), tablet, desktop and phone 450 (0 failures; one phone-450 run failed the
  return swipe to CARTO once, a rerun was green). Mutant: back to `a.get_center()`, T1/T2/S2 red on phone 393.
  `docs/evidence/stale-cue-phone-sculpt-2026-12-09/`.

### Phone navpad with a drawing tool armed: it rides the tool strip as built; the row's premise was a mismeasurement (2026-12-09)

- **No shell change.** Measured windowed with real input (Sculpt armed from the GENERATE sheet, `tools/navpad_anchor_drive.gd`)
  on 393 x 852 and 450 x 975: at every detent the navpad row's bottom is 18 px (393) / 19 px (450) above the tool strip's
  top, the same gap as with only Inspect armed. `ViewportHost._apply_safe_insets` places it at
  `size.y - b - max(coords, _pill_reserve()) - NAVPAD_GAP - pad.y`, and `_pill_reserve()` is `ToolStrip.reserve()`.
  What the row called "about 115 px above the tool pill" is the strip itself: with Sculpt armed it grows two option rows
  (`-` / Brush size / `+` / Commit, then Discard wrapped alone), 148 px tall on 393 (160 on 450), opaque. At "half" that
  leaves a map band of 84..241 px on 393 (157 px; 92..291 on 450), so the row sits in its lower third: not on its centre
  (162.5), but most of the band. The earlier triage's centre (196.5, 200) measured the band down to the sheet's top,
  under the strip. At "full" the strip and row both hide. The stale-cue entry above stays right about its drive.
- The drive is kept as the guard: N1 row shown at half, N2 row bottom within 40 px of the strip, N3 off the band's
  centre, N4 not overlapping the strip; 17 checks, 0 failures on both phones. Mutants in the scratch copy only:
  `floor_y` without `_pill_reserve()` turns N4 red at start, half and peek; `+ 100.0` turns N2 (and N1 at half) red.
  `docs/evidence/navpad-anchor-2026-12-09/`. The design question it left was answered by Ruling JY item 2, built below.

### Phone Sculpt strip at the sheet's half, and the town title fitted to the phone (Ruling JY items 2 and 3, 2026-12-12)

- **Item 2: at "half" the strip is the SCULPT chip's row alone.** `ToolStrip.SHEET_HOLDS_OPTIONS` (`["sculpt"]`) and
  `_options_in_sheet()` leave out the option row (brush size, Commit, Discard) while `app.phone_detent()` is `half` in
  portrait; `DccShell` emits the new `phone_detent_changed` at the end of `_set_phone_detent` and the strip refreshes on it.
  At peek the row is back (the sheet's body is hidden there), so every option is one lowering of the sheet away; at full the strip
  was already hidden. Measured with `tools/navpad_anchor_drive.gd`, real input, `fennara_drive.py --fresh`: the map band at half,
  app bar to strip, **157 -> 253 px on 393 x 852** (strip 148 -> 52 px) and **199 -> 303 px on 450 x 975** (strip 160 -> 56 px); the
  navpad row still 18 / 19 px above the strip (N1-N4 green); the drive gained S1-S5 (23 checks, 0 failures on both phones): a
  tap on the brush's plus at peek changes the brush (32 -> 42 px), half hides the row again, peek shows it again. Mutants (scratch
  copy, all red): the half test read as `full` (S1, S2, S5), as `peek` (S1-S5b), and the list emptied (S1, S2, S5).
  **Other tools: unaffected.** Landscape is untouched (the docked sheet has no half body over the map). Only Sculpt is listed: Paint
  and the CIVIL and CARTO tools keep their option row at every detent, because their sheet pages were not measured to draw the
  same options and Commit at half (a tool not listed must never lose its Commit); add one to the list only with the same drive.
  Tablet and desktop have no tool strip.
- **Item 3: the phone's town title is fitted to the screen's width.** `MapOverlay._town_title_layout` hands the layout
  `title_view_x` (the screen's left and right edges in the overlay's local x) on the phone only (never in the export copy), and
  `UrbanLayoutLook.map_title_place` then scales the default-sized title down to fit it, wraps it at its words from `TITLE_MIN_PX`
  (`TITLE_WRAP_FLAGS`, ADAPTIVE: a break inside a word only when that one word is wider than the line), wraps a user-sized title
  at the screen's width without scaling it, and slides it into the screen's span, never past the town's far edge. The draw is the
  same `draw_string` at an integer size under the overlay's `1 / k` transform as before, so the lettering is rasterised at the drawn
  size, not a scaled texture (1:1 crops in the evidence folder). On 393 the title was 512 x 50 px from x = -231 and is now two
  lines, 224 x 68 px from x = 12; on 450 it was 599 x 58 px from x = -266 and is one line, 411 x 39 px from x = 12.
  `tools/town_title_drive.gd` on the phone, `--fresh`: edit leg **29 checks, 0 failures** and reopen **13 / 0** on 393 and on 450 (before:
  7 failures, T0b, T1, T2, T2c, T2d, T3a, T4a). New T0c: the whole title inside the screen's width (T0b alone read one point a
  quarter in, which a panned 512 px title still satisfied: the first three mutants survived it; T0c also keeps the 12 px margins, which the
  wrap mutant needed). Mutants, scratch copy, all red: view key
  dropped, the min-size wrap dropped, the slide dropped (see the evidence README for the runs).
- **Tablet T0b (item (e)) was the drive, not the title.** The title sits at the top-left of the town's box, a few px above the
  reachable map on 1700 x 1000 (box y 164, map from 188). The ruling keeps desktop and tablet unchanged, so the drive now pans the
  map by one real drag (`_bring_title_into_reach`, not on the phone) before T0b: tablet edit 27 / 0, reopen 12 / 0. Before and after
  frames of the tablet (1684 x 1000) and desktop (1600 x 900) are **pixel-identical** outside the bottom timing readout, which
  prints a duration; the desktop drive's T2, T2c and T2d fail the same way before and after (a drag at (590, 221) moves nothing),
  a separate pre-existing finding for `OUTSTANDING_WORK.md`. Evidence: `docs/evidence/phone-strip-title-2026-12-12/`.

### Raised landmarks drive: triage of failure (d) (2026-12-09)

- **Phone `'rect'` script error: a stale scratch APPDATA, not the drive or the shell.** `_boot` reads
  `_entry_centre(await _wait_entry("+ NEW WORLD"))`, and `_wait_entry` answers `{}` after 20 s when the entry is not
  listed; with worlds left in the scratch APPDATA by earlier drives, the phone's worlds list pushed "+ NEW WORLD" below
  the fold, so `e["rect"]` raised. Run with `fennara_drive.py --fresh` (the fix recorded in its docstring the same day),
  phone 393 x 852: 0 failures, no script error, R3 to R7 green.
- **Tablet R7 `pilgrimage_site` 0 px differ: the drive.** On the tablet the long press opens the cartwheel beside the
  card and the drive's Escape closed only the card; the ring stayed open over the map, so R7's three frames all showed
  the ring's centre (frame `tablet_234476_x16_pilgrimage_site_icons_head.png`: the CLOSE disc, not a pin). The drive now
  taps the ring's centre after the Escape (`_close_ring`, real input). Tablet 1700 x 1000 `--fresh`: 0 failures, R7
  784 / 708 px differ under Icons / Painted, head crop shows the pilgrimage picture. The tree without the tap is the
  mutant: 2 FAILs (0 px), run twice on origin/main `22698150`. Drive-only; no shell or Rust change.

### Phone nav drive (f): "fan: a press and slide up opens it" does not fail (2026-12-09)

- **Not reproduced; no drive or shell change.** `phone_nav_drive.gd` on the phone (450 x 975, `fennara_drive.py --shell phone
  --fresh`, origin/main `9738253a`, 3 runs, plus 1 without `--fresh`): 0 FAILs, "a press and slide up opens it" reads
  `{open: true, hover: NW}` (`ToolFan.press` / `pointer`, the pill's `_gui_input` forwarding touch and drag), every slot
  circle inside the screen (0.0 px). The same drive, the same shell and `drive_ctx.gd` as of `4a2881fd` (the row's tree,
  the pre-swap synthetic touch plus emulated mouse pair): also PASS. So neither the one-touch swap nor a shell commit
  between the two changed the answer, and the original red was the run's environment (the stale scratch APPDATA that
  `--fresh` now clears), not the fan's gesture handler. Row item (f) deleted from `OUTSTANDING_WORK.md`.

### Menu visual drive (g): phone expectations corrected, shell by design (2026-12-09)

- **Drive fixed; no shell change.** `menu_visual_drive.gd` on the phone (393 x 852, `fennara_drive.py --shell phone_393 --fresh`,
  origin/main `415e1efb`): the missing MENU rows `File` and `Window` do not reproduce (`PhoneMenu._fill_root` lists every
  live menu button, `DriveCtx._phone_menu` found both and their frames were captured); that red was the stale scratch
  APPDATA. Two reds remained on a fresh profile, both the drive's expectation: (1) Ctrl+= / Ctrl+- "did not fire": by
  design, the phone's menu bar is parked in the hidden `PhoneMenuModel` host (`DccShell._build_phone_shell`; `app.gd`'s
  Shift+J branch says "where no accelerator fires"), and a touch phone is reached through MENU. `_accel_fire_check` now
  returns early on the phone after pinning the cause (86 `MenuButton`s, 0 visible in the tree); mutant `model_host.visible
  = true` turns it red ("buttons 86, visible 8"). (2) "could not stage a coach tip": a fresh profile shows its first-run
  coach mark, which the staged toast replaces, so the count stays 1; the check now needs a valid tip node and at least one
  live tip instead of exactly live0 + 1. The run then reads `DONE bad=0`, exit 0. Row item (g) deleted from `OUTSTANDING_WORK.md`.

### Label drives on the phone: triage of the pre-existing failures (a) and (b) (2026-12-09)

- **(b) `labels_touch_drive.gd` G1/G3/G4/G5c/G6c: the drive, not the shell.** It chose its target from the engine's
  `auto_label_list()`, which also holds `settlement` rows (anchored on the pin; the pin draws the name beside it) and rows
  the live cull did not draw. Measured on the tablet: it picked the settlement row "Dundunbrakthornridge" and tapped its
  anchor, where the overlay draws the region name "Crungarnridge Province" over the pins, so the tap rightly selected the
  region (`MapOverlay._drawn_label_rows_at` walks `_labels` last-drawn first; the top layer draws labels after the pins,
  `_draw_top_chunk`, so the pick already follows draw order). `_auto_leg` now picks from the overlay's drawn generated rows
  (no `settlement`, no line-laid name) and taps the drawn box's centre (`_drawn_centre`). Green on tablet 1700 x 1000, phone
  393 x 852 and desktop (0 failures each); the old candidate source was red on the tablet (5 FAILs, the row's own list).
  No shell change, so desktop mouse picking is unchanged.
- **(a) the five label drives on the phone.** Not reproduced as described on a clean scratch: `generated_labels` reached
  "New World offers its generate button" and passed on 393 x 852 and 450 x 975. What was wrong:
  - **Saves went to the owner's home folder.** The save dialog lands in `DccBrowseDialog.home_dir()` (USERPROFILE), and
    drives never override USERPROFILE, so `generated_labels` G7 wrote `C:/Users/Vincent/world_<seed>.ctl` (this run's file
    deleted at once). New `DriveCtx.scratch_save_dir` points the open dialog at `user://` (the scratch APPDATA) before Save;
    `generated_labels`, `settlement_names`, `stale_cue` and `town_title` call it and refuse to press Save if it moved no
    dialog. Several older `world_*.ctl` in the home folder (2026-12-08 and before) may be earlier drive runs; not touched.
  - **Isolation:** `fennara_drive.py --fresh` empties the root's scratch APPDATA and LOCALAPPDATA before the launch; pass it on a
    drive's first phase (each drive's Run line says so). Measured: with five saved worlds the phone list pushed
    "+ NEW WORLD" below the fold (`town_title` reopen's boot check red).
  - Drive fixes the phone runs then reached: `generated_labels` G4 pressed a name lying under the tool strip's chip or the
    zoom buttons (`_map_area` counted the chip only in the lower half; `_reachable` now also refuses chrome, and the name is
    panned into reach); `settlement_names` and `generated_labels` R2b tapped a reopened name off the screen (box at x = -135;
    `_bring_into_reach` moves the view to it first); `hand_labels` H1-H3 placed on a Peak's pin, whose phone card then
    covered the map (`_free_point` now skips points on a pin or icon, `_on_mark`, in `hand_labels`, `stale_cue` and
    `settlement_names`; the same cover made `stale_cue`'s phone MENU find no `File` row twice).
- **Results, phone 393 x 852** (fresh first phase, then reopen): `generated_labels` edit 30 and reopen 27 checks, 0 failures;
  `hand_labels` 16, 0; `settlement_names` edit 31 and reopen 26, 0; `stale_cue` edit 13, 0, reopen 3 failures (T1/T2/S2,
  below); `town_title` edit 7 failures and reopen 2 (below). Tablet 1700 x 1000, the same drives: all green but
  `town_title` T0b (the row's known (e)). Seeds are New World's random ones, so the set-up branches added are exercised only
  when a world puts a name or pin there.
- **Findings routed, not fixed** (`OUTSTANDING_WORK.md`): `stale_cue` reopen T1 on the phone (a finger drag with Sculpt
  armed adds no stamp; green on the tablet); `town_title` on the phone (the title is drawn 512 px wide on a 393 px screen,
  off its left edge, so T0b-T4 and reopen R2/R3 cannot press it).
- **Mutants** (exact literal, restored in `finally`; `docs/evidence/label-drives-triage-2026-12-09/`): M1
  `DriveCtx.scratch_save_dir` moving no dialog, KILLED on the tablet (`stale_cue` "setup: the save dialog points at the
  scratch app storage" red, Save not pressed, no file in the home folder); M2 `labels_touch` taking undrawn rows back
  (`_label_hidden` dropped from the candidate filter), KILLED on the tablet (G1, G2, G4-G7 red). The (b) fix's other red
  arm is the unmodified drive (5 FAILs). An earlier M2 (an explicit `settlement` exclusion) SURVIVED: `_label_hidden`
  already drops those rows (`_label_below_lod`), so the clause was deleted.

### River names clipped to the map a person can see (2026-12-09, Ruling JX follow-up)

- **Built.** `map_overlay.gd::_river_view_clip` intersects the view with `ViewportHost.uncovered_rect()`: the host's own
  rect, and on the phone that rect less the shell's chrome over the edge-to-edge map (the insets `phone_content_insets()`
  already hands `set_safe_insets()`: top card, tool sheet and bottom bar, landscape rail and dock) and less the tool chip's
  band (`_pill_reserve()`). A river name from x4 is no longer laid under the top card, the sheet or the chip; when the
  uncovered map has no free place it waits (pan or x6), as beside a town. Desktop and tablet: the host's rect, which
  excludes the side docks the window clip used to include.
- **Measured** (seed 51203, JW's views + sweep; `docs/evidence/river-names-chrome-2026-12-09/`): names under the chrome,
  base -> new: phone 450 4 -> 0 (The Tibarcica under the chip at v0 x4), phone 393 2 -> 0 (The Tibarcica under the top
  card at sweep step 4). Desktop/tablet: no visible change; placed-but-under-the-docks names gone (17 -> 12, 19 -> 12
  placed over x4+x6, eligible named 10/10 both). `river_names_jw_drive.gd` and `line_labels_drive.gd` 0 failing on
  desktop, tablet 1700x1000, phone 450x975 and 393x852. Zoom bar (`_zoomcost_probe`, 8 interleaved runs each): frames
  over 16.7 ms median 36.5 (35..40) -> 38 (33..43), overlapping, not claimed either way. Mutant: the clip back to the whole
  viewport (5608c36a's `map_overlay.gd`) turns the new `under_chrome` check red on both phones.

### Ruling JX: river names find room beside towns; generated names take the phone's size (2026-12-09)

- **Built.** From x4 (`RIVER_LABEL_VIEW_ZOOM`) a river's name tries both banks of its line (`map_overlay.gd`
  `RIVER_LABEL_SIDES`, above first) and up to `RIVER_LABEL_VIEW_PLACES` (64) places per stretch and generalisation,
  against JW's one side and 12; it still gives way to every town name, pin and label (Ruling IT item 2). The boxes it
  gives way to are bucketed (`_grid_add`, `_box_hits_grid`). Why it gave up: laid above the line, the inside of a bend
  closes the letters up and most places are refused (`LINE_LABEL_MIN_SPREAD`), while below the same stretch passes;
  the collision box was not the cause. Item 2: `_label_font_px` multiplies a generated row's size and clamp bounds by
  `_label_form_unit` (`_pin_unit()` on the phone; 1 on desktop, tablet, in an export and for hand-placed labels).
- **Measured** (seed 51203, JW's three views at x4 + x6; `docs/evidence/river-names-jx-2026-12-09/`): names wholly on
  screen base -> new: desktop 8 -> 16, tablet 13 -> 18, phone 450 5 -> 7, phone 393 3 -> 5; rivers named of those with
  a free place 4/10 -> 10/10, 8/11 -> 10/10, 3/5 -> 5/5, 1/3 -> 3/3; none on a town's name, none off screen. The 450
  phone now names rivers at x4 beside towns (two of three views; none before). On the 393 phone at x4 those views still
  have no room: every place along the run in view lands on a town's name and pin, so the name waits for x6 or a pan.
  Generated names: desktop and tablet unchanged; phone 450 region 18 -> 19 px; on the 6T (unit 2.62, computed) 18 ->
  47 px. Zoom bar (`_zoomcost_probe`, six interleaved runs each): frames over 16.7 ms median 41.5 (34..45) -> 37
  (35..42), not worse. Pan-past (six real pans at x4): every river with a free place named at every step; on the 393
  phone The Tibarcica takes a place once the towns leave its stretch, but there it is laid under the shell's top card:
  the view clip includes the phone's chrome (fixed: "River names clipped to the map a person can see" above). Mutants (search back to JW's; form unit removed) each turn
  `tools/river_names_jw_drive.gd` red; `line_labels_drive.gd` 0 FAIL on desktop, tablet, phone.

### Ruling JW: river names readable on mobile and named in the view from x4 (2026-12-08)

- **Built.** From camera zoom 4 (`map_overlay.gd` `RIVER_LABEL_VIEW_ZOOM`, the readout's 400 %) a named river's name is
  laid on the part of its run in the view (`_river_view_clip`, `_river_stretches`' clip), its course generalised only as
  far as the name needs (`_generalise_run`, `RIVER_LABEL_GENERALISE_EM`), the places along it tried until one lies in
  the view and clear of every other label, mark and river name; below 4 the whole-run rule stands. Two causes of the
  vanishing were found: the one best place along a long river's whole run was off screen, and at x4 a river's meanders
  are tighter than its shrunken letters, so the 25 degree turn limit refused every place. A river name's size takes the
  phone's map unit (`_pin_unit`, as the pins and their names do; 1 on desktop and tablet): on the 6T 15 px becomes 39 px
  (14 dp, computed). The placement is a plan spread over the top layer's 12 chunks (`_river_plan_begin`,
  `_place_river_label`, `_draw_river_labels(rect, idx, count)`).
- **Measured** (seed 51203, 2048 x 1311; `docs/evidence/river-names-jw-2026-12-08/`): names on screen at x4 + x6 over
  three views, base -> new: desktop 0 -> 8, tablet 1 -> 13, phone 0 -> 5, 393-wide phone 0 -> 3; none off screen. On
  the phone at x4 these views had no room (every place hit a town's name), so names appear there from x6. Zoom bar
  (`_zoomcost_probe`, interleaved, six runs each): frames over 16.7 ms 41-47 (median 44) -> 35-42 (median 37.5); the
  river-name call max 14.8 ms -> 5.0 ms, none over 5 ms. Mutants (no view clip, no generalisation, no form unit) each
  turn `tools/river_names_jw_drive.gd` red; `line_labels_drive.gd` 0 FAIL on desktop and phone.

### Ruling JV: the print sheet (PDF), step one (2026-12-08)

- **Built.** `File ▸ Export ▸ Print sheet (PDF)…` (`menus.gd` `ID_EXPORT_PRINT_SHEET` 742; desktop and tablet bar, the
  phone's MENU ▸ File ▸ Export) opens the export dialog on its third format (`export_dialog.gd` `select_format`): PAGE
  (A4, A3, A2, Letter; landscape or portrait) replaces SIZE; content, look and JPEG quality apply; colour space held at
  sRGB. The map goes through the ordinary export (`ExportOverlay.run`) as a JPEG at the ladder width for 300 dpi
  (`WorldGen::print_sheet_plan`, `print_sheet::ladder_width`: A4 4 096 px, A2 8 192 px) to a temporary file that is
  removed on every path, and `WorldGen::export_print_sheet` lays out one page around it (`print_sheet.rs::build`, on the
  `pdf-writer` crate, MIT OR Apache-2.0, chosen by the survey in `EXPORT_SCOPE.md` §9.1): the JPEG embedded unchanged as
  `DCTDecode`, a hairline frame, the title (world name, else its seed), date and seed, `Scale 1 : N` (from
  `map_width_km` across the drawn width; "along the equator" on a planet) with the effective dpi, a 1-2-5 km scale bar,
  and the Biomes legend in the user's colours filtered to the classes the world has. Text is base-14 Helvetica
  (WinAnsi; a non-Latin character prints `?`). `credits.gd` lists `pdf-writer`.
- **Tests.** `print_sheet::tests` (8): the sheet re-read by `lopdf` (MediaBox 841.89 x 595.28 pt for A4 landscape, the
  image XObject's width, height and `DCTDecode` with its bytes equal to the JPEG, the title, scale, bar and legend text in
  the content stream), the scale against an independent figure (4 000 km over 277 mm = 1 : 14 440 433, bar 500 km), page
  sizes, ladder rounding, the SOF reader, 1-2-5 rounding, WinAnsi, refusals (not a JPEG, a grey JPEG, no width, a page
  too small). Eight literal mutants, each killed (ladder `>=`, `DctDecode`, the scale's width, landscape swap, SOF
  order, the 1-2-5 set, the en-dash code, the RGB check; the last survived first and got the grey-JPEG test).
- **Real shell** (`godot-project/tools/print_sheet_drive.gd`, scratch APPDATA, the row opened by real clicks and keys,
  Export clicked): desktop 1600 x 900 (seed 20260906, 2 048 grid, 4 000 km): A4 landscape 1 923 392 bytes, map 4 096 x
  2 620 px at 419 dpi, 2.9 s wall from the click; A2 landscape 5 243 467 bytes, 8 192 x 5 240 px at 363 dpi, 7.0 s
  (one run each, this PC, before the map-and-band pair was centred down the page, which moves coordinates only). Tablet 1700 x 1000 and phone 393 x 852 (1 024 grid): A4 portrait written, 1.9 and 2.0 MB; on the phone the row is reached through MENU ▸ File ▸ Export, the form fits the screen and its header follows the format. Each run checks `%PDF-`, the
  file size against the reported bytes, and the temporary JPEG gone; the temporary JPEG left in place (the `remove_absolute` line replaced) turns the desktop run red. The pages were rendered with PDFium
  (`pypdfium2`) and looked at: map, frame, title block, bar and legend placed as designed; PDFium's text extraction
  reads the title, date, scale and every legend row.
- **Owner sample** (seed 51303, 8K grid, planet 40 075 km): made through the New World dialog (World extent, Planet, 8K, seed typed with real keys;
  World structure **Earth-like**, since the picker has no row called Continents, `new_world_dialog.gd::ARCHETYPE_LABELS`),
  8 192 x 4 096 cells generated in 244 s (286 s on a first run), then the sheet on A3 landscape: 5 207 777 bytes, map
  8 192 x 4 096 px at 520 dpi, 1 : 100 000 000 along the equator, bar 5 000 km, 13.9 s. That sample had the wrong seed
  (the owner meant 51203) and showed three faults, fixed the same day (next bullet).
- **Follow-up, 2026-12-08** (`EXPORT_SCOPE.md` §9.2's last bullet): marks print at their on-screen physical size
  (`print_sheet::symbol_gain`, effective dpi / 96, from `print_sheet::layout` shared with `print_sheet_plan`; the dialog
  hands it to `ExportOverlay.symbol_gain_override`; image exports unchanged); exported pins are the screen's pins again
  (`map_overlay.gd::_pin_w`: the stroke weight had carried the export gain twice, so the outline covered the faction fill
  and every pin printed black); landmark pins take the one pin law (`_landmark_pin_r` no longer uses the old ring radius
  in an export, and `_pin_head_r` keeps the screen's floor magnified by the gain); the CONTENT switches start from the screen's layers and tier (`export_dialog.gd::
  match_screen`) and are 44 px rows on touch. The sheet was always the whole grid; names cut at the left and right edges
  straddle the wrapped seam (open row). Checks in `tools/print_sheet_drive.gd`: `GAIN` (the copy's gain equals the
  sheet's dpi / 96, A4 4.36, A2 3.78), `PINART` (capital pins rendered alone at a sheet's gain hold 10 257-10 354 px of
  their faction colour; the double-gain mutant 5 668-5 790, bar 8 000, red), `PINSIZE` (the largest landmark pin 1.29 x
  a town pin; the old-radius mutant 2.02, bar 1.6, red), `ROWS` (44 px on phone 393 and tablet), `TOGGLE` (each switch flipped by a real
  click changes the sheet's bytes: rivers, ways, labels, borders, coast, settlements; routes, colour paint and icons have
  nothing to draw on the test world and are logged; a labels-ignored mutant turns it red). `print_sheet::tests` 9 (adds
  `symbol_gain_keeps_screen_size_on_paper`, two literal mutants killed). Samples (seed 51203, Earth-like, planet):
  8K grid generated in 187 s, A3 landscape 6.4 MB at 520 dpi in 12.9 s; 2K grid in 16.5 s, A4 landscape 1.7 MB at 376 dpi
  in 1.8 s (`C:/cw/pdf_sample/cartalith_51203_8k_planet_v2.pdf`, `..._2k_planet_a4_v2.pdf`, PNG renders beside them).
- **Icons switch, explained (2026-12-09).** The `TOGGLE` check's unchanged sheet with Icons off was correct: the test
  world has no landmark, no hand icon and no feature icon. The "10 feature icons" it logged was
  `_feature_list.size()`, the KEY count of `WorldGen::feature_icon_draw_list`'s dictionary (always 10); the drive loads
  no asset pack, and with none the engine places no feature icon. The wiring is right (`export_dialog.gd` `icons` ->
  `ExportOverlay.setup` -> `map_overlay.gd::prepare_export` empties `_manual_icons`, `_landmarks` and `_feature_list`).
  `tools/print_sheet_drive.gd` now counts with `feature_icon_count()`, logs `pack=`, and lets Icons through unchanged
  only when all three counts are 0. Desktop run (seed 20260906, 2 048 grid, A4): `ICONS landmarks=0 manual=0 features=0
  pack=false`, every other switch as before; the mutant `features != 0` turns it red (`FAIL switching icons`).
- **Left** (`OUTSTANDING_WORK.md` "Print sheet (PDF), what is left"): a vector sheet with embedded Unicode fonts, a north
  arrow and a look-aware legend; SVG.

### A view that jumps to a deep zoom loads its parent level (2026-12-08)
- **Cause, confirmed at the shader:** an entry call of `ViewportHost._update_lod` wanted no parent level, and a tile
  with no parent draws `mix(base, tile, morph)` over the base map (`lod_tile.gdshader`), `morph` near 0 at its level's
  entry. Any route that comes up a whole level past the threshold in one call drew the smooth base map until the next
  level change: the assistant's `zoom_to`, and far more often `invalidate_lod_tiles()` at a deep zoom (every appearance,
  layer and sculpt control), whose wash then persisted through pans (search, go-to, Locate). Wheel, keys, pinch,
  double-tap and the Label manager's Locate step gradually and were never affected; fit turns the layer off.
- **Fix:** `LOD_JUMP_ENTRY_RATIO` (2.0, one pyramid level): an entry at or past twice the threshold's px per cell
  raises `_lod_parents_due` at once. A gradual entry still fades against the base map.
- **Checked:** `tools/jump_entry_drive.gd` (real desktop shell, seed 810621 at 40 075 km): all six routes ok; mutant
  ratio 1e9 (the old code) turns assistant, invalidate and pan red, ratio 0 turns the gradual-entry check red. Planet
  lowland x39.2 via the assistant route: texture 5.41 to 9.60, colours 1.45 to 2.97 (`richness.py`); after an
  invalidate 8.20 to 10.17. `_zoomcost_probe` 61 / 62 frames over 16.7 ms before / after (noise). Frames and logs:
  `docs/evidence/jump-entry-2026-12-08/`.

### Ruling JR: a sculpted world locks Generate (2026-12-08)

- **Built** (shell only, no engine change). `EngineBridge.generate_locked()` is true while a world is open, holds
  sculpting (a live draft, or a stamp pushed this session and since committed) and the unlock box is not ticked; the
  state resets on every change of world (`world_epoch`) and re-arms on any rise of the draft's stamp count. The WORLD
  dock's Generate world is disabled with a drawn padlock (`DccIcons` `lock`) and `GENERATE_LOCK_TIP`; a click, tap or
  long-press on it shows the same text as a note; the "I understand generating discards my sculpting" box (44 px)
  unlocks. File / World ▸ Generate world (710) is disabled with the padlock (so `CommandIndex` reports it unavailable).
  Refused, with the explanation in the status bar: `world_workspace.gd::_regenerate_live` (the dock button, the menu
  row, Ctrl+R, a quick-bar pin or command-index run, live dial edits, the rules offer, the assistant) and
  `NewWorldDialog.generate_checked` for every non-Create route (`app.gd::_run_pipeline`). The assistant's card reads
  as a settings-only Apply while locked. The discard question stays the second step.
- **Not locked, by design or ceiling:** File ▸ New world's Create and New world from selection (they make a different
  world), heightmap import, sea level live and the cheap Recompute (no height rebuild). A committed sculpt survives a save
  since Ruling JT item 2 (see that entry).
- **Probe** `tools/jr_lock_drive.gd` (real shell, real input; launcher kept out of the tree): 39 to 41 checks on desktop
  1600 x 900, tablet 1700 x 1000, phone 393 x 852 and 1080 x 2340 at density 2.8125, text size 150 % and UI scale 1.5;
  each route refused while locked and reaches the discard question (or a generation) once unlocked (Ctrl+R not on the
  phone, which has no menu bar). 13 mutants, one literal each in the five shell files, all turn it red; control green.
- **Probe follow-ups, fixed 2026-12-08.** (a) The discard question (`world_workspace.gd::_confirm_discard`) is now
  `app.gd::_confirm`'s `DccWidgets.modal_card` (destructive variant, Cancel and "Regenerate and discard"), the form the
  New-world route's own discard question (`app.gd::confirm_unsaved_world`) already used. On the phone the stock
  `ConfirmationDialog` had drawn an empty title bar, prose off the right edge and no buttons on screen. One tap on
  Generate also raised two stacked questions on the phone and the tablet (the button emitted `pressed` again from
  inside the card's presentation), so Cancel left one up; `_confirm_discard` now asks once at a time
  (`_discard_opening`, `_discard_card`). The other
  questions on the generate path were already phone-safe (`NewWorldDialog._confirm_phone_memory` through
  `DccWidgets.confirm`, the unsaved-world card); `app.gd::open_frozen_towns_report`'s plain `ConfirmationDialog` is
  not on that path. (b) At the tablet's UI scale 1.5 the worlds grid and `DriveCtx.rect_of` were both right (a real
  click at its centre presses "Continue without a world"); `DriveCtx.dump_ui` was wrong: it judged "on screen" in
  root canvas units against `rect_of`'s window px, so a control past 1/k of the window was never listed and the probe
  never tapped it. It now uses the root window's size. The probe's C7 (title, every line inside the screen, both
  answers on screen and 44 px on touch, a real tap on Cancel keeps the world, one on the destructive answer
  regenerates, one card per press) and C8 (Continue listed and dismissed by one real tap; the emitted-signal fallback
  is gone; desktop and tablet) all hold: 53 checks on desktop 1600 x 900 (and at text size 150 %, and UI scale 1.5),
  tablet 1700 x 1000 (and UI scale 1.5, and both together), 51 on the phone 393 x 852 (and text size 150 %). Seven
  mutants, one literal each (the once-at-a-time guard, a 900 px card, no drawn title, Cancel wired to regenerate, the
  destructive answer a no-op, `dump_ui` back in canvas units, Continue not closing the grid), all turn it red.
  **The card's height, fixed 2026-12-08.** On desktop and tablet a `DccWidgets.modal_card` with wrapped prose stood from
  the top of the window to the bottom (frames `desktop_04`, `tablet_u1.5_04`). Cause, measured: `AcceptDialog` with
  `wrap_controls` takes its first size when an autowrap label has no width yet (one word a line: 5 787 px on the
  desktop, clamped by the screen on the way up), and a `Window` never shrinks. `DccWidgets.modal_present` now calls
  `_fit_card_height` after `PopoutHost.present` (two frames, `reset_size()`, `PopoutHost.reshape`); the phone's
  full-screen sheet is left alone. Every `modal_card` caller presents through `modal_present` (opened: `app.gd`
  `_confirm` and the prompt card, the 14 in `asset_library_window.gd`, `diagnostic_review_dialog.gd`, `llm_consent.gd`,
  `llm_profiles.gd`, `world_delete.gd`; `menus.gd` names it only in comments), so all get the fit; the asset
  library's own one-frame `_settle_card` on eight of them was redundant and is removed (below). `jr_lock_drive.gd` C9 (card
  shorter than 75 % of the screen, at most 40 px from the lowest text line to the buttons, at most 40 px of card under
  them; times the root scale) holds on desktop 1600 x 900 (also text 150 %, UI scale 1.5), tablet 1700 x 1000 (also UI
  scale 1.5, and both): 55 checks each, phone 393 x 852 (also text 150 %) 51; with `_fit_card_height` removed the
  card reads 5 787 px (desktop) and 5 803 px (tablet) and C9 is red. Frames `docs/evidence/card-fit-2026-12-08/`
  (`before_desktop_04.png`, `after_desktop_04.png`, `after_tablet_t1.5_u1.5_04.png`).

  **`_settle_card` removed, 2026-12-08.** `asset_library_window.gd::_settle_card` and its eight calls are deleted
  (`_confirm_blank_licence_export`, `_replace_card`, `_show_pack_import_card`, `show_folder_empty`, `compare_pack_bytes`
  twice, `_merge_pack`, `_on_report`); `DccWidgets.modal_present`'s `_fit_card_height` is the one fit. New probe
  `godot-project/tools/asl_cards_drive.gd` (real input, scratch APPDATA) opens four of the cards (Report by a real tap on
  its chip; the licence, empty-folder and replace cards through the window's own functions, as they need a picker or a pack)
  and holds, per card: shorter than 75 % of the screen, lowest label or button within 40 px of the card's bottom, the
  answer button on screen and a real tap on it closes the card. Green on desktop 1600 x 900, tablet 1700 x 1000 and phone
  393 x 852 (the phone's card is the full-screen sheet by design: on screen, no 75 % reading), with `_settle_card` removed;
  with `_fit_card_height` disabled it reads 3 480 to 4 205 px and is red (8 checks) on desktop and tablet. Frames opened:
  `docs/evidence/card-fit-2026-12-08/asl_after_*.png`. Found on the way, not caused by this change (identical before and
  after): on the tablet the first tap on Done of a Report card opened by a tap on its chip is lost (`OUTSTANDING_WORK.md`).
  Not covered: the other four call sites were not raised (`_show_pack_import_card`'s result card, the compare card's "No differences" and with-differences cards, `_merge_pack`'s result card).

### Ruling JQ item 1: Preferences ▸ Application, and Lighting rig defaults by kind (2026-12-08)

- **Built** in `menus.gd`. `_preferences` builds the whole APPLICATION band (Storage locations, Assistant, Quick bar,
  Open panels in their own window, Theme, Units, Text size, Handedness and Brush edge sliders on touch, Stylus, UI scale,
  Keyboard shortcuts, Diagnostic trace, Reset to default settings) into an `Application` submenu (`APP_PREFS_NODE`), on
  every form and in the tablet's ☰ copy. The whole band moved, not only the seven rows the ruling names, because the band
  heading already made them one group. Every row keeps its id, so its accelerator, `CommandIndex` row (still group
  "Preferences"), quick-bar `pin_key` and the action catalogue are unchanged (`cargo test --workspace` green with no
  catalogue regenerated). `_light_ladder` puts each of the four lighting ladders back in its own submenu (this undoes finding
  M7's bands); the popup is 7 rows, the longest ladder 8, and each ladder row shows its rung. The phone's MENU mirrors both
  (frames below). Tooltips and command-index blurbs that named the old paths now say `Preferences ▸ Application ▸ …`; the
  drives that opened moved rows (`uiscale_pc_drive`, `text_size_drive`, `ia3_menu_drive`, `phscale_audit_drive`,
  `_tabletparity_probe`) follow the new path.
- **Measured** with `tools/jq1_menu_drive.gd` (real shell, scratch APPDATA, real input: bar clicks, Down and Enter in
  popups, finger clicks in the phone's sheets), the popup's own ScrollContainer read for its bar and rows height:
  desktop 1600 x 900 Preferences 26 rows, rows 712 px in a 712 px view, no bar (origin/main: 38 rows, 1 047 px in
  787, bar); Lighting 7 rows, 183 in 183 (origin/main: 34 rows, 935 in 890, bar); Application 13 rows, 351 in 351. At 1600 x 900 with Text size 150 % (885 in 783) or UI scale 1.5 (712 in 487) Preferences scrolls
  again; Lighting and Application fit at both. Desktop 1280 x 720: Lighting and Application fit; Preferences still scrolls
  (712 in 607). Tablet 1700 x 1000: Lighting (7 rows) and Application (15 rows) fit, also at Text size 150 % and UI scale
  1.5; **Preferences still scrolls on the tablet** (26 rows at the 44 dp touch height; before: 40 rows and Lighting 34 rows,
  both scrolling). Phone 393 x 852: MENU ▸ Preferences ▸ Application and ▸ Lighting rig defaults ▸ Azimuth open.
- **Every moved row pressed** on desktop 1600 and 1280, tablet and phone: Storage locations, Assistant, Quick bar,
  Keyboard shortcuts and Reset to default settings open their windows; Theme, Units (not the tablet's overflow, which keeps
  its own top-level Units row) and Diagnostic trace store their choice; Stylus opens; Open panels in their own window flips
  the setting and its own tick (desktop); Text size 150 % and UI scale 150 % store theirs; Lighting ▸ Azimuth ▸ 270 deg stores
  270, the Azimuth row then reads it, Use the engine's own rig forgets it. Frames opened: Preferences, Lighting and
  Application at each size, the phone's three sheets.
- **Mutants**, each red: the band's handler bound to the parent popup (the pop-out tick check); a ladder submenu without
  `_on_lighting` (the 270 deg store check); the ladder-row stamp removed (the Azimuth row check); origin/main's `menus.gd`
  (the scroll checks, tablet and desktop).
- **Left**, as an owner question in `OUTSTANDING_WORK.md`: Preferences still scrolls on the tablet and at 1280 x 720.

### Ruling JT items 2 and 3: a committed sculpt marks the save; Preferences ▸ Performance (2026-12-08)

- **Item 2, built.** `SculptEditor::committed` is set by `WorldGen::sculpt_commit` when a stamp applied, written as
  `drafts/sculpt.json`'s `"committed":true` (only when true, so an unsculpted save and every older document are byte
  for byte unchanged; absent reads false), and restored by `project_open` (not by the draft-import route
  `sculpt_restore_document`). `WorldGen.sculpt_committed()` feeds `EngineBridge.generate_lock_applies`, so a reopened
  committed sculpt is locked. A generate builds a fresh editor, so a regenerated world saves without the key.
  `SAVEFILE_COMPAT.md` §12 documents the key. Known ceiling: Edit ▸ Undo of a commit does not clear the marker.
- **Item 3, built.** `menus.gd::_preferences` builds the PERFORMANCE band's eight rows (GPU acceleration and its readout,
  Devices, Multi-GPU mode, CPU worker threads, VRAM budget, Fallback when VRAM full, Try the GPU again) into a
  `Performance` submenu (`PERF_PREFS_NODE`), first in Preferences, on every form and in the tablet ☰ copy; the phone's
  MENU mirrors it. Ids, accelerators, `CommandIndex` rows, pin keys and the catalogue are unchanged. Old paths in
  user-visible text (`diagnostic_report.gd`, the VRAM refusal in `engine_bridge.gd`) and in `phscale_audit_drive`,
  `_f7f28f37_probe` and `_perfwin_probe` now name `Preferences ▸ Performance`.
- **Measured** (real shell, scratch APPDATA, real input). `tools/jr_lock_drive.gd` new check C10 (commit, save,
  reopen locked with an empty draft; an unsculpted save carries no key and reopens unlocked; unlock by a real tap,
  regenerate, save, reopen unlocked): 63 checks 0 failures on desktop 1600 x 900 and tablet 1700 x 1000, 63/0 on the
  tablet at text 150 % and UI scale 1.5, 59/0 on phone 393 x 852. `tools/jq1_menu_drive.gd` new PERF group (12 checks:
  no band row left at the top level, ids 50/601 indexed, GPU toggle flips `use_gpu` and its own tick, the readout follows,
  the five value groups open their submenu, Fallback stores and stamps a choice, Try the GPU again disabled with its
  reason while nothing is banned) passes on desktop 1600 x 900, 1280 x 720 and the tablet; 8 on the phone. Preferences
  no longer scrolls: 18 rows, 489 px in a 489 px view at 1600 x 900 and 1280 x 720 (was 26 rows, 712 in 607 at 1280);
  tablet 771 in 771 (origin/main: 26 rows, 1 121 in 869); Performance 224 in 224. **Text 150 %** fits: 607 in 607 (desktop 1600), 905 in 905
  (tablet). **UI scale 1.5 still scrolled** (desktop 1600 489 in 487, tablet 771 in 654): fixed by the follow-up entry below. Frames opened: desktop
  1280 Performance open, tablet Preferences, phone Performance sheet, JR reopened locked / regenerated unlocked.
- **Mutants**, each red: the bridge not reading the marker (C10a); `serde` writing `false` (the Rust round-trip test);
  Performance's handler bound to the parent popup (tick and readout); its value stamp removed (Fallback check); CPU worker
  threads or Try the GPU again built at the top level (no-row-left check and their own); the submenu row pointing at a
  missing node (CommandIndex check); origin/main's `menus.gd` (the scroll checks, 1280 and tablet).

### Follow-up to Ruling JT item 3: Preferences fits at UI scale 150 %; the library Report card's "lost first tap" was the probe (2026-12-08)

- **Preferences, built.** `menus.gd::_preferences` moves the TILES & LOD band (a heading and four submenu rows: Tiled LOD,
  Tile size, Atlas cache, Chunk debug overlay) into one `Tiles & LOD` submenu (`TILES_PREFS_NODE`), the same move as
  `Application` and `Performance`: five rows become one, and the band's builders now take the new popup as their parent.
  Ids, node names (`TiledLod`, `AtlasTileSize`, `AtlasCache`, `LodDebug`), refreshers, accelerators and `CommandIndex` rows
  are unchanged; the value suffix each row stamps is written by the container's own `about_to_popup`. Nothing in the GPU
  rows moved again (they stay in Performance, first in the list). The phone's MENU and the tablet's copy follow because they
  walk the same popup.
- **Measured** (real shell, scratch APPDATA, real key input, `tools/jq1_menu_drive.gd`). Preferences' own popup, rows in
  view: UI scale 150 % desktop 1600 x 900 **378 in 378** (was 489 in 487) and tablet 1700 x 1000 **597 in 597** (was 771 in
  654); Text size 150 % desktop 469 in 469, tablet 700 in 700; the default size 378 in 378 and 597 in 597. No scroll bar.
  The drive now FAILS Preferences when it scrolls at Text 150 % and UI 150 % (before, only a reading there). New TILES group
  (7 checks desktop and tablet, 4 on the phone): no band row left at the top level, the Tiled LOD row keeps its stamp
  ("Tiled LOD   Auto on zoom"), each of the four opens its own submenu under `Tiles & LOD`. Frame opened: `tiles_open`
  (desktop), Preferences at UI 150 % on both.
- **Mutants**, each red: the four band builders given `p` again (Preferences scrolls at UI 150 % on both, and the TILES
  top-level check); the container's `about_to_popup` stamp removed (the TILES stamp check).
- **The library's "first tap on Done is lost" was a probe artefact, not a shell fault.** `asl_cards_drive.gd::_tap` pushed an
  `InputEventScreenTouch` AND a hand-made `InputEventMouseButton` straight into the viewport, which is two clicks: the
  Report chip's handler ran twice and two identical `Pack report` cards stood on top of each other, so the first tap on Done
  closed only the top one. Measured by counting the cards: both events 2, mouse alone 1, touch alone 1, and a touch sent
  through `Input.parse_input_event` (the path an Android finger takes, the engine emulates the mouse itself) 1. `_tap` now
  sends that one touch on a touch form; the drive checks "exactly one card is up" and that the FIRST tap dismisses every
  card (the NOTE and the retry are gone). `ASL_MUTATE=double_tap` restores the old pair and both checks go red on the tablet.
  Passes on desktop 1600 x 900, tablet 1700 x 1000 and phone 393 x 852, and at UI scale 150 % (desktop, tablet) and Text 150 %
  (tablet).
- **Known, not fixed here.** About twenty other drives in `tools/` carry the same two-event tap (`jr_lock_drive.gd`,
  `ia1_menu_drive.gd`, `hand_labels_drive.gd` and others, found by `InputEventScreenTouch.new()`); on them it only shows where
  a handler is not idempotent. An `OUTSTANDING_WORK.md` row names the swap.

### Probe helpers: one touch per tap (2026-12-08)

- **Done.** Fifteen drives in `godot-project/tools/` built a tap on a touch form from an `InputEventScreenTouch` AND a hand-made
  `InputEventMouseButton` pushed into the viewport (two clicks; the cause of the library Report card's "lost first tap"). Each now
  sends the touch alone through `Input.parse_input_event` (the path an Android finger takes; the engine emulates the mouse), as
  `asl_cards_drive.gd::_tap` does: `jr_lock`, `generated_labels`, `hand_labels`, `labels_touch`, `market_terrain`, `stale_cue`,
  `town_title`, `settlement_names`, `touch_grab`, `raised_landmarks`, `icon_move` (each `_dn`/`_mv`/`_up`, the hand-made mouse event
  kept for the pointer forms: `if not _touch`), `phone_nav` (`_touch`, `_drag_to`), `ia5_ring_card::_touch_at`, `menu_visual::_touch_at`
  and `text_size::_touch_at` (the mouse half deleted: those run on touch forms only). `phscale_audit_drive.gd` keeps its pair on purpose
  (inside the `--vp` SubViewport nothing emulates a mouse); `ia1`, `ia2`, `ia3`, `g15`, `x19` and `shell_batch_b*` never sent both.
  Desktop is unchanged by construction (the pointer branch was not touched), so it was not re-run.
- **Measured** (real shell, `fennara_drive.py --shell`, scratch APPDATA, DLL built once from `4a2881fd`; tablet 1700 x 1000, phone
  393 x 852 and, where the 393 boot failed, 450 x 975). After the swap, green on every form it ran on: `jr_lock` tablet 63 checks and
  phone 59, `generated_labels` tablet 29, `hand_labels` tablet 16, `settlement_names` tablet 30, `stale_cue` tablet 12, `market_terrain`
  tablet and phone, `menu_visual` tablet, `text_size` tablet and phone, 0 failures each. Every other run failed, and **each was
  re-run on unmodified `origin/main` and failed with the same FAIL lines** (`town_title` tablet 2 before, 1 after; the phone runs of the label
  drives stop before any tap). **No check that passed before failed after**; nothing was masked. The pre-existing failures are one row in
  `OUTSTANDING_WORK.md`. Passes "before" for the green runs were not re-run (nothing to compare).
- **Not done.** The 47 older `_*_probe.gd` scenes (38 host the shell in a SubViewport, where the touch plus mouse pair is the right
  sequence; nine on the main window were not swapped), a row in `OUTSTANDING_WORK.md`. No mutant: the change moves no assertion.

### Ruling JQ item 2: the planner recommends the faster hull (2026-12-08)

- **Built.** Under the hull table (`JpPlan::hull_table_io`, saved with the journey) `river_stretch::jp_recommend` takes the
  fastest fitting hull (`RECOMMEND_MARGIN_SPEED_FIRST` = 0, cost breaking only an exact tie in days); a journey without the
  table keeps the cheapest within `RECOMMEND_MARGIN` (10 %). Read at `jp_river_offers_bounded`, `jp_plan_full`'s leg with no
  hull of its own, the Godot bridge's call and the planner's stretch note (`journey_planner_view.gd`). **No §7p switch**: it
  is advice shown in the planner, not generated output, and the saved journey flag already scopes it. Evidence
  `docs/evidence/hull-speed-first-jq2-2026-12-08/` (rule, why, census, mutants).
- **Census** (`measure_current_model_im6`, `HT_HULLS=1 HT_GRID=1`, before then after, cargo 0, 2048 world): party 4 Dugout 78 %,
  River Barge 22 % to Dugout 10 %, Longship 70 %, River Barge 20 %; party 12 Longship 10 %, Raft 30 %, River Barge 30 %, River
  Galley 30 % to Longship 70 %, River Barge 30 %; party 40 Flatboat 30 %, Longship 40 %, River Barge 30 % to Longship 70 %,
  River Barge 30 %; party 150 unchanged. Pooled: Longship 14.6 % to 50.5 %, Dugout 15.6 % to 2.1 %, River Galley 6.2 % to 0 %,
  Raft 6.2 % to 0 %. The faster rule makes the Longship the recommendation on about half of offers (an owner question on the
  table's Longship speed, in `OUTSTANDING_WORK.md`); H3 and H4 hold.
- **Known gap.** Two mutants survive (the planner's call sites always passing `true`): on every fixture tried the old four-hull
  table's Longship beats the others by more than 10 %, so the old rule and the fastest agree; `jp_recommend` itself is tested
  with both flags on ranks built to differ.

### Ruling JQ item 4: the drawn glacier layer and the glacial-feature landmark at the snowline in metres (2026-12-08)

- **Built, behind the hidden `glacier_ela_draw`** (on in `params::defaults`, off in `WorldParams::defaults` and on load without the
  key; `NOT_OFFERED`, `param_catalogue::EXCLUDED`, `Regen::Live`; the tile cache key reads it as `ge`; evidence
  `docs/evidence/glacier-snowline-jq4-2026-12-08/`). Symbols opened: `render::build_glacier_potential` (now a wrapper) and the new
  `build_glacier_potential_rows`, `lod_worker::LodSnapshot::build` (the only builder of the layer in the app) and
  `SnapshotInputs::glacial_ela`, `landmark::LandmarkInputs::glacial_snow_rows`, `natural_kinds::pool_glacial`,
  `landmark_bridge::glacial_snow_rows`, `cartalith_engine::glacial_ela_rows_at`. With it on both read the latitude's glacier
  equilibrium line in metres per grid row (the rows the glacial pass carves at under `passes.glacial_ela`), not
  `passes.glacial_snowline`'s share of the peak; the landmark still needs the pass to have run.
- **Measured** (seed 810621, `params::defaults()`, CPU): on the 40 075 km world the cells with ice potential above 0.05 go from
  37 758 (3.1 % of land) to 417 302 (34 % of land by cells; Ruling IQ's 15 % is by area); on the 800 km region from 8 863 (0.43 %)
  to 6 255 (0.30 %), its metres line standing over the share line. Frames at 1x, 4x and 16x, 1600 x 900, opened: the change on
  screen is small (the snow is drawn by temperature already; 0.3 to 1.1 % of pixels on the planet, under 0.1 % on the region): the
  polar land turns an even ice blue at 1x, a mid-latitude belt gains a whiter, bluer sheet at 4x and 16x.
- **Pins.** `cargo test --workspace --no-fail-fast` on the final tree: 0 failures with the switch on. No pin was re-recorded:
  `fh_r2_baseline`, `g1_baseline` and the knowledge fixtures hash the civilisation and knowledge layers, which read neither
  the tile layer nor a landmark. The 12 ignored baseline tests: all 12 `--ignored` `fh_r2_baseline`/`g1_baseline` tests pass with the switch on (switch off is what every other test and `WorldParams::defaults` run). Ten literal mutants red (README).
- **Left.** Nothing from this item. The device is not touched (no APK or exe built).

### Ruling JP landed: the three exact speed-ups (2026-12-07)

- **Built, no switch** (output is bit-identical, so §7p does not apply). `cartalith_terrain::box_v` runs 16 adjacent
  columns a task (`BOX_V_BLOCK`), each column keeping its own `f64` running sum in the old order, and `box_h`'s wraps are
  division-free, so `gauss_blur` is about 8x faster (micro: 38.8 -> 5.2 ms world, 47.6 -> 6.1 ms region at 2048 wide).
  `cartalith_erosion::MinHeap::pop` picks the smaller child by a select and branches once a level (`push` refuses a NaN
  priority in a debug build: the guard the branch-light sift needs). `cartalith_hydrology::build_routing_surface_with`
  keeps its `open` queue as one packed `u64` `(key << 32) | index`. `cartalith_jsmath::wrap_index` replaces
  `((nx % w) + w) % w` and `rem_euclid` at 14 hot sites in `-erosion`, `-hydrology` and `-civ` (the research's `v1`
  list; `road_dijkstra_at_head` untouched).
- **Gates, all held.** `device_stage_bench` digests `base` against `new` on the same tree (`b5e8574d`, after Ruling JN):
  equal in region and world, 5 runs each, and in six more configurations (seeds 777, 4242 and a 36-plate "app" world,
  both frames). `cargo test --workspace --no-fail-fast`: 0 failed; the 12 ignored `fh_r2_baseline::`/`g1_baseline::`
  tests pass. One equality test a change against the old form kept test-only (`blur_tests::*`,
  `minheap_matches_the_previous_pop_for_pop`, `routing_surface_tests::*`, `test_wrap_index_equals_the_division_form`);
  24 mutants (one literal each, plus each of the 14 wrap sites), all killed, control green. The routing test needed
  tie-rich fixtures: the first one let the equal-height tie-rule mutant survive.
- **Measured on the PC, shared machine** (`evidence/perf-jp-landed-2026-12-07/README.md`, five interleaved rounds):
  terrain stages **-13.0 %** (region 2048 x 1311, 5.826 -> 5.068 s) and **-26.2 %** (world 2048 x 1024, 5.286 -> 3.902 s);
  whole generation **-10.0 %** (8.838 -> 7.954 s) and **-18.4 %** (8.326 -> 6.793 s). World: all five same-round pairs
  apart; region: likely, not established (pooled ranges overlap). Civilisation -4 to -5 %, not established. The 6T and
  the Pad 3 are not measured. Figures in `PERFORMANCE_BENCHMARKS.md` section 14.

### Ruling JN: a shallow pool fills as far as its inflow pays (2026-12-07)

- **Built, behind the hidden `lake_inflow_fill`** (on in `params::defaults`, off in `WorldParams::defaults` and on load
  without the key; `NOT_OFFERED`, `param_catalogue::EXCLUDED`; changing it regenerates from the climate stage, like
  `lake_balance`; the tile cache's appearance key reads it). With `lake_balance` on, a pool that does not spill holds
  every cell its inflow pays for whose drawn surface stands above its bed (`cartalith_civ::lake_balance::lake_pools`,
  `inflow_fill_level`), and `apply_lake_balance` lowers its fill to that surface, so the drawn shore contours the held
  water. The margin rule it replaces also asked a second `LAKE_DEPTH` under the balanced level, so a shallow pool was
  all lake or all playa and the lake total moved in steps with the share. A spilling pool is unchanged.
- **Share.** The rule reads `RUNOFF_SHARE_FILL` = 0.45, re-picked with `lake_runoff_measurement`'s sweep (0.25 to 0.58)
  against the owner's 2026-11-13 target, lake area as drawn (GPU on) near its size before basin routing: 246371 +7.1 %,
  483920 +1.7 %, 912345 +2.0 %; against the margin rule at 0.58, +5.1 %, +1.0 %, -6.8 % (worst world 7.1 %; the
  shipped rule's own worst against before basin routing is 9.5 %). `RUNOFF_SHARE` stays 0.58 for the margin rule, so a
  world made before the ruling regenerates with its lakes (the brief said re-pick `RUNOFF_SHARE`; one constant would
  have moved every pre-ruling world on regeneration).
- **Measured** (`lake_removed_share_measurement`, GPU, every pool above sea, margin at 0.58 against fill at 0.45): the
  owner's 51203 holds 6 232 -> 7 310 lake cells; its non-spilling pools are paid for 1 452 cells and held 42 before,
  1 123 and 1 123 after; pools paid for a cell yet holding none 14 -> 0.
  The owner window reads 2 417 -> 2 428. 246371 28 984 -> 36 762, 483920 (40 075 km) 7 326 -> 8 195, 912345 18 987 ->
  17 688. Held equals paid on every world but for cells whose bed is exactly at the level (7 cells, drawn as shore).
- **Pins.** `fh_r2_baseline::AT_CURRENT` relations moved on 7 of 20 rows and `G1_0` manpower on 8 of 20, the EA-0
  standing triple (132, 14, 144) -> (133, 14, 143) and its six sweep hashes; governments, roster, belief and urban did
  not move. Attributed by forcing the switch off in `params::defaults()` (restored, hash checked): every pin held except
  one, which was already red on main: 12345 / 800 / 24's belief column (same value with the switch on or off, and on
  `cff5c36e` without this change; bisected 2026-12-08 to `49b7e025`, the road fix `pin_node_onto_trunk`, an intended change with no switch whose commit did not re-record this pin; see the row's comment in `fh_r2_baseline`).
  Re-recorded with every old value kept in the row's comment; all 12 ignored tests green after. The knowledge fixture
  of seed 71077345 regenerated (`regenerate_knowledge_fixtures`; with the switch forced off it matched; 24601 and 9137
  did not move).
- Tests: `a_shallow_pool_holds_what_its_inflow_pays_for_with_no_staircase`, `the_inflow_fill_shore_contours_the_water_it_holds`,
  `the_inflow_fill_level_draws_the_surface_at_the_level`, `a_cell_at_the_level_is_the_shore_not_the_lake`,
  `the_inflow_fill_share_is_inside_the_measured_window`, the production funnel against `lake_pools` under both rules,
  the param registry, catalogue and mapping rows; 12 named mutants, 12 killed. Windowed relief frames of 51203 at x1,
  x4 and x16 on the desktop at 1 600 x 900, margin against fill, opened: the 1 255-cell pool at (252, 483) is a playa
  under the margin rule and a lake with a thin playa rim under the fill, its shore finer at x16; nothing else in the
  frames differs. Seen, not changed: such a pool keeps its routed river running out of it (Ruling ET moves no flow).
  Evidence `docs/evidence/lake-inflow-fill-2026-12-07/`.

### Ruling IP follow-up: the hull census over party size and cargo, passengers in the hold, the draft column (2026-12-07)

- **Census** (`river_leg_current_census::measure_current_model_im6` with `HT_HULLS=1 HT_GRID=1`, `HT_GROUPS` 4,12,40,150, `HT_CARGOS` 0,100,1000,4000 kg;
  five IL seeds, 10 routes, 800 km; origin/main `8930871a`; logs `docs/evidence/river-leg-current-2026-11-30/ht_grid_*`).
  The row's recorded 14 offers at 384 and 3 at 2048 had drifted: the 4-person, no-cargo cell now reads 5 offers (Dugout 4,
  Raft 1) at 384 and 9 (Dugout 7, River Barge 2) at 2048. Heavy cargo for a small party gives no offer (a party on foot
  cannot carry it, and a river stretch is offered only to a Walking party). **A real defect showed in the larger parties:**
  the hold gate counted cargo, food and water only, so a 3-crew 600 kg Dugout took a 150-person party on a short stretch;
  before the fix the Dugout was recommended on 53 % of 64 offers at 384 and 55 % of 126 at 2048 pooled, and on 62-83 %
  of every 12-, 40- and 150-person cell with no or light cargo.
- **Fix** (hidden `civ.jp_hull_pax_io`, on in `params::defaults`, off in `WorldParams::defaults` and when absent on load;
  `NOT_OFFERED`, `EXCLUDED`; copied into each new journey as `JpPlan::hull_pax_io`, written to a save only when on): in
  `jp_calc_water_ex`, on a river stage of a hull the rebalanced table models, the passengers (`group_size`) weigh
  `JP_PERSON_KG` 70 kg each (a labelled judgement) against the hold, in the overload gate, the load ratio and the load
  penalty; the refusal says "the load counts the 150 aboard at 70 kg each". The Dugout then takes about 8 people, the
  Raft and River Galley about 40, the Longship about 65, the Keelboat about 150. Switch off, `HT_PAX=0` reproduces the
  before grid line for line.
- **After:** pooled over the grid the largest share is the Flatboat 42 % of 64 offers at 384 and the River Barge 31 % of
  105 at 2048; every river hull (Keelboat, River Barge, River Galley, Longship, Flatboat, Raft, Dugout) is recommended
  somewhere at both widths. **H1 per cell is still over 60 % in** the 4-person cells (Dugout 78-80 % of 5-10 offers, the
  cheapest hull for a small party at the Galley's speed: left as the owner's view) and, at 384 only, the 150-person
  cells (Flatboat 4 of 6, downstream only; 44-56 % at 2048). Cells hold 5-13 offers, so a share moves 8-20 points per
  offer.
- **HT-4's draft column:** the planner's "vessel reference" table gains a "draft m" column for a journey with
  `hull_table_io` (`journey_planner_view.gd::_build_vessel_matrix_groups`; `jp_vessel_matrix` sends `draft_m` for a
  hull `jp_hull_io` models and the margin as `draft_margin`, omitted for a sea hull, which shows a dash with its legend,
  never a 0). Real shell, desktop 1600 x 900, `tools/htdraft_drive.gd` (a generated world, a route offered a river
  stretch, the group opened with a real click): Longship 0.8, River Galley 0.8, Keelboat 0.9, River Barge 1.2, the Cog a
  dash, the legend quoting 1.5; 13 checks ok; frame `frames/htdraft_desktop_1600x900.png` opened. Tablet and phone not run.
- **Not built:** the Travel Library vessel's draft and upstream fields (scope §6; not small: `VesselDef`, its save, field
  pairs, form, resolver and the name lookup in `jp_calc_water_ex`); the reference table still lists the reference's 11
  hulls at their reference speeds (no Flatboat, Dugout or Raft row). The "largest discharge" gate note stands: the grid
  did not show it mattering.
- Tests: `ruling_ip_hull_table.rs::the_people_aboard_weigh_on_the_hold` (literals: Dugout 8 fits and 9 does not on a 6 km
  stage, Keelboat 150 fits, Longship 150 does not, the load ratio above 0.875); `params_mapping.rs` (civ group 34 rows, the
  on/off split, the restore), `param_catalogue.rs` (184 rows, `NOT_OFFERED`). Mutants (exact literal, restored): the
  overload gate without `pax_kg`, the load ratio without it, `JP_PERSON_KG` 70 to 60, the switch ignored: 4 of 4
  killed (the load-ratio one only after its assertion was added). Shell mutants on the drive: column hidden, plan flag
  off, the sea hull's dash printed as 0.0: 3 of 3 killed.
### Ruling JY item 5: the Longship offered only to the party sizes it suits (2026-12-12)

- **Rule** (rides the existing hidden `civ.jp_hull_pax_io`, so `JpPlan::hull_pax_io` with `hull_table_io`; no new switch: it is the same party-against-hull family, on in `params::defaults`, off in `WorldParams::defaults` and when absent on load; `NOT_OFFERED`): `cartalith_civ::LONGSHIP_PARTY_MIN` 6 and `LONGSHIP_PARTY_MAX` 40 (`longship_suits_party`, inclusive; first built 12 and 30 in `8805654d`, **widened to 6 and 40 by the owner on 2026-12-13**, *"Wider, 6-40"*, `LARGE_ITEM_RULINGS.md` Ruling JY item 5 follow-up). Read only in `river_stretch::jp_rank_river_vessels`, so a party outside the range gets the Longship as a refused rank ("not offered to a party of N: the Longship suits 6 to 40 people ... a leg already saved with it keeps it"), which the planner's hull menu already draws as a disabled "Longship · cannot" row with that tooltip, and `jp_recommend` can never pick it. The table is untouched: `jp_ship_stats("Longship")` still 11 km/h, 5 t, crew 40; its rowed 5.5 on a river (`jp_hull_io`) unchanged.
- **Where the numbers come from.** Both are the owner's decision (2026-12-13, *"Wider, 6-40"*), not a measurement; the doc comments of the two constants say so. Background they widen from, kept in those comments: Skuldelev 2, the ocean longship, carried a crew of 65-70 [cited, `HULL_TABLE_SCOPE.md` §3: Viking Ship Museum Roskilde and Wikipedia "Skuldelev ships"], which with the table's crew of 40 already aboard left room for about 25-30 passengers (the first build's max 30); Gokstad (32 oars) and Roskilde 6 (the longest) are the same order [recalled, not opened]; the smallest crew on record for a Viking-ship replica, 12 men on the 1893 Gokstad copy *Viking* [recalled, not opened], was the first build's min 12. The new 40 is above the historical passenger room and the new 6 below the smallest replica crew: the owner's call, taken knowing both. They are two constants.
- **Not touched, said plainly.** The sea auto-pick `jp_auto_pick_vessel` takes no party and is unchanged: the Longship is the only hull that is both river-capable and open-sea, so a route mixing river and open sea can still default to it; `jp_calc_water_ex` is unchanged, so a saved journey or accepted river leg that already uses a Longship still plans it for any party (tested; the drive keeps an accepted Longship leg when the party grows from 20 to 50). Its menu row then reads "Longship · cannot" with the reason saying it is kept. The manual Vessel pickers (`_vessel_names`) still list the whole roster. The census (`HT_GRID`) was not re-run: the Longship's 50.5 % share of offers at 2048 is not re-measured.
- Tests: `tests/ruling_ip_hull_table.rs::the_longship_is_offered_only_to_the_party_sizes_it_suits` (literals taken from the owner's decision, not read back from the constants: 5 refused, 6 and 40 offered, 41 refused, 50 and 150 refused; reason text "party of 50" and "6 to 40"; recommended Longship at 20 and not at 50; days equal for 6 and 20; switch off offers it to parties of 3 and 50, outside the range; a Longship plan for 4 and 50 still computes). Mutants (exact literal, restored; `evidence/longship-party-jy5-2026-12-12/cargo_mutants.log`): the gate `&& false`, `MIN` 6 to 5, `MAX` 40 to 41: 3 of 3 killed.
- **Shell drive** `tools/longship_party_drive.gd` (real input: the party size typed into the form's Group size field, the river stretch's hull menu opened with a real click and read back from its popup rows; mouse wheel to scroll). Evidence and frames: `docs/evidence/longship-party-jy5-2026-12-12/`. Re-run 2026-12-13 for the owner's 6 to 40 range (refused sizes now 50, above the range, and 4, below it, as literals; party 40 is offered). Real shell, a generated world (seed 912345, 1024 x 656, 1 200 km), the route between two big towns offered a river stretch, the planner opened on it. **Desktop 1600 x 900 (21 ok, 0 FAIL):** party 20 typed: the Longship row is an enabled item and the recommendation; "use river" pressed: the accepted leg sails the Longship; party 50 typed: the journey still plans, the leg still sails the Longship and its menu row reads "Longship · cannot · draft 0.8 m" disabled with the tooltip ("not offered to a party of 50: the Longship suits 6 to 40 people ..."); the leg removed, the offered stretch's menu at 50 and at 4 reads the same, and at 50 the recommendation is the Flatboat. **Phone 450 x 975 at density 1.094 (21 ok, 0 FAIL):** the same sequence on the left (form) and right (results) sheets. Frames opened and looked at: `desktop/` and `phone/` (`longship_party_20.png`, `_50_offer`, `_50_applied_leg`, `_4_offer`). **Mutant** (probe-side: the journey's `hull_pax_io` flag turned off after it is made, which is the behaviour before this change): `before_flag_off_desktop/drive_mutant_red.log`, 5 FAIL (the Longship offered at 50 and at 4 and the recommendation), exit 1; its frames are the before frames. The off flag also switches the earlier passengers-in-the-hold rule off, so the Dugout row differs between the two frame sets as well ("cannot" at 20 people with the rules on, offered with them off); the rest of the planner is unchanged between them (same layout and type; only the timing text in the status bar and the rows named differ). Tablet not run. Drive notes: the phone's sheets do not scroll to the mouse wheel, so the drive sets the nearest overflowing ScrollContainer's `scroll_vertical` there after 12 idle notches (logged as `reveal: the wheel did not scroll`), and raises the left or right sheet with `app._set_sheet_open` (navigation, as `_jpwayriver_probe.gd` does); the party size, the menu click and "use river" / "walk instead" are real events. A drop-down revealed near the window's foot pops its list up over the cursor and its click selects a row: the drive reveals the menu into the top third. Also two copies of the party form exist in the tree (all "visible"), so the drive takes the one whose centre the viewport reports under the cursor.
### A confluence town binds to the river it stands beside (2026-12-07)

- **Built, behind the hidden `urban_junction_nearest`** (on in `params::defaults`, off in `WorldParams::defaults` and
  on load without the key; `URBAN_RULES_VERSION` 26). Where two of the map's drawn runs pass the vertex a town binds
  to, `urban_adapter::drawn_stretch` now takes the run whose centreline runs nearest the box centre
  (`run_dist_cells`), the river the host stood the town beside (`bank_site::origin_point`'s `river_m`), before Ruling
  HN's widest-run rule; equal distances fall through to it. Cause of the owner's 532187 #4 at 384 x 288 housing 26 of
  2 564: on a coarse grid every river is drawn about 0.78 cells wide, the trunk's run also carries a narrower upstream
  branch, so the widest-run rule bound the tributary ending on the trunk; the trunk became stamped water with the
  town's port and quay inside it, and nothing grew. The 1 641 m `river_w` is the map's drawn width, not a lake.
- **Measured** (`cs0_probe.gd` dumps, switch off against on): the owner's 532187 at 384 housed 92.3 -> 96.6 % (#4 26 ->
  3 952 of 2 564; 8 towns moved), at 2 048 x 1 311 95.3 -> 95.3 % (5 moved); 483920 at 384 98.4 -> 98.4 % (24 moved,
  4 better, 1 worse), at 2 048 x 1 311 93.9 -> 93.9 % (12 moved, 1 worse); housed p10 unchanged on all four. In every
  moved town the bound river is the one the host measured `river_m` to. Housed less: 483920 #97 at 384 (260 -> 156 of
  400), the owner's #20 at 384 (640 -> 582 of 640), 483920 #31 at 2 048 (400 -> 390): routed in `OUTSTANDING_WORK.md`.
  Test `at_a_junction_the_switch_binds_the_run_nearest_the_town`; three mutants killed. Windowed City Viewer frames of
  #4 off and on at 1 600 x 900 (`tools/junction_drive.gd`, the switch set live), opened. Evidence
  `docs/evidence/junction-bind-2026-12-07/`.

### A bay town's shore gets its shallow band; the far-port growth row re-measured and closed unchanged (2026-12-07)

- **Shallow band (built; drawing only).** In the map look the shallow band (`SEA_SHORE`, `SHORE_BAND_M` 8 m, 3-22 px)
  now also runs along the smoothed sea and lake shore of `water_mask_runs` (`urban_shore.gd::mask_band_lines`, drawn
  by `urban_layout_look.gd::_draw_shore_band`): each smooth fill piece pulled half a band toward the water and cut
  open within `BOX_EDGE_CELLS` (0.75 cell) of the town box, where the mask stops at the box and not at a shore;
  cached per inset. Before, the band followed `water_poly` only, which a bay or lake town does not have.
  `urban_layout_draw.gd::mask_release` is the one release list both draws hand the shore cache. Windowed
  `_shoreband_probe.tscn` at 1 600 x 900 on seed 483920 at 384 x 288 (towns #1, #101, #129 of the app's world; the
  look picked with a real click and keys, x4.4 by nine real wheel steps): band samples reading the band colour 0 of
  130 / 74 / 131 before, 120 / 68 / 125 after at x1 and 34 / 20 / 22 of 38 / 22 / 24 at x4; no band vertex on land
  or at the box edge; far-water palette controls read `SEA`. Mutants killed: band not drawn, inset turned outward,
  box-edge cut removed (`docs/evidence/port-growth-shore-band-2026-12-07/`, frames opened). The frames also show a
  pre-existing sand-coloured strip between #129's stroked shoreline and its mask water, the same before and after;
  not traced.
- **Settlement #6's far river port (closed, no code change).** The row's case does not reproduce: in the census
  world it was measured on (483920 at 384 x 288, villages on, `town_housing_audit`) #6 is now a river hamlet of 147
  buildings off and 118 on, housed 400 of 400 both ways (was 118 off, 43 on). On the app's worlds (483920 and the
  owner's 532187 at 384, 483920 at 2 048) river towns whose quay stands over 500 m from the market put 0.9, 0.1 and
  0.5 % of their buildings within 80 m of the box edge, housed p10 99.6, 1.0 and 98.8 % (the 1.0 is the owner's
  #4, a 1 641 m-wide river town with 5 buildings, not a port cluster: routed). The row's reading, that `grow`'s
  quay term (`d_m = min(market, quay + 35)`) costs houses, is refuted by ablation: with the quay term removed (an
  experiment build, not committed) the far-port towns house fewer, not more: 483920 #0 at 2 048 12 038 -> 8 590,
  the owner's #0 at 384 18 086 -> 12 100, 483920 #5 and #6 at 384 23 223 -> 19 360 and 21 793 -> 18 106 (of 20 000).
  Same evidence folder (`noquay_vs_control.txt`, `port_edge_census.txt`).

### Lake balance re-measured: the "removed share" figures, the owner's window, a shallow-pool cliff (2026-12-07)

No generation or save change; one new ignored harness. Opened at the symbols: `cartalith_civ::lake_balance::{lake_pools,
apply_lake_balance, RUNOFF_SHARE}`, `render::water_bodies_floored_balanced`, the four existing lake harnesses.
- **The "93/65/65 vs 74-90 %" row was two measures on different inputs, not two implementations.** Its figures are in no
  log (they first appear in audit C's row, 2026-11-12) and "removed share" was never defined, so the run is not
  reproducible. `tests/params_it/lake_removed_share_measurement.rs` (ignored; asserts that its walk equals `apply_lake_balance`'s own
  report cell for cell, two mutants killed) prints five readings per world and share. Inputs that differ: the harnesses'
  1 200 km for 483920 and 912345 against the app's 40 075 km, GPU, basin routing (after 2026-11-13) and the share (1.0
  against 0.58). Dried share of the rain-test lake cells on 246371: 58 % (basin routing off, share 1.0), 35 % (on), 73 %
  (off, 0.58), 64 % (on, 0.58). The owner's 51203 window (cells 35..295 x 50..463, GPU on, 0.58) dries 311 of 334 rain-test
  lake cells (**93 %**) and holds 2 394 others: 334 becomes 2 417. So "removed" says little: the window's lake area is 7x.
- **A real cliff, not fixed.** The balanced cell must stand `LAKE_DEPTH` under the lowered level, a second margin. A shallow
  non-spilling pool therefore flips from a full lake to a full playa: seed 51203, share 0.58, the 1 255-cell pool at
  (252, 483) (inflow pays for 85 % of its area, deepest cell 2.05 `LAKE_DEPTH`) holds 0; the pool at (1913, 795)
  (79 %, 1.75) holds 0. Non-spilling pools are paid for 1 452 cells and hold 42. Dropping the margin raises the lake total
  by 23 % (51203), 53 % (246371), 20 % (912345 at 1 200 km), 19 % (483920 at 40 075 km) and 0 on two worlds, which would
  break the owner's calibration of `RUNOFF_SHARE`; routed as an owner question (`OUTSTANDING_WORK.md`).
- **Windowed** (`_rivercomb_probe.tscn`, release DLL of `cb01d5f4`, GPU on, relief view, x1 / x4 / x16 at four centres,
  lake balance off against on): the balanced world has a chain of new lakes in the interior of the left continent, a
  smooth x16 shore, and the cliff pool drawn as a pale playa with its river running through (`frames/*_d_*`). The probe's
  read-back check fails on `tect.plates`, `tect.vel`, `volc.count` (World Structure rewrites them; not a lake fault).
- **Evidence:** `cartalith-native/docs/evidence/lake-balance-2026-12-07/` (README with every number, tables, 12 frames).

### Ruling JJ: the PC follows Windows' display scale; Preferences > UI scale on the PC (2026-12-07)

- **Built.** Off touch, `DccShell._ui_scale()` is the stored UI scale when one is stored (`DccSettings.has_ui_scale()`), else
  `_os_ui_scale()`: `screen_get_dpi() / 96` of the window's screen (`screen_get_scale()` answers 1.0 on Windows), snapped to the
  nearest of `DccSettings.UI_SCALES` (ties down: 175 % runs at 150 %), so the menu can tick the row in use and no unchecked factor
  is drawn. `_unit_factor()` gives the PC that scale, applied through `_apply_unit` (root content scale and `DccIcons.canvas_unit`,
  so icons are rasterised at it). The narrow-laptop set is re-asked in units after the unit is applied (boot and live). A resize
  that finds the OS figure changed (a window moved to a monitor at another scale) re-applies it. `--os-scale F` simulates the OS
  figure for probes; this PC is 96 DPI, so a plain desktop run is still 1:1 and no existing probe moves.
- **Menu.** Preferences > UI scale now exists on the PC: "Follow Windows (N %)" (default, ticked while nothing is stored),
  100 / 125 / 150 / 200 %; a choice applies live (`DccShell._desktop_unit_changed`), Follow Windows erases the stored key
  (`DccSettings.clear_ui_scale`), and Reset to default settings returns the PC to Follow Windows at once. Tablet and phone rows
  and paths are unchanged (the Follow row is PC-only). Text size composes: fonts only, multiplied on top of the unit.
- **Checked** with `tools/uiscale_pc_drive.gd` (real clicks on the bar, Down/Enter in the popups, the settings file read back) on
  desktop 1600 x 900 at a simulated OS scale of 100 (the real 96 DPI read), 125, 150, 175 (runs 150) and 200 %: boot unit and icon
  unit, the row, its tick and label, 200 % live, text 130 % over UI 200 %, Follow Windows restoring the OS figure; all green except
  200 % boot (below). Seven literal mutants each killed (`_unit_factor` PC line, the /96 read, the snap, `has_ui_scale`, the Follow
  row, its clear, the live desktop path). `DriveCtx.rect_of` now multiplies by the root's content scale (it missed the bar at 150 %).
  `tools/menu_visual_drive.gd` at 1600 x 900: 100 % 0 findings; 150 % frames opened and read clean (menus, submenus, popups scroll
  inside the window, the card capped at the screen), its 144 findings being the drive's own unit mix at a root scale other than 1
  (popup rects in window px against a screen in units; accelerator ink measured in frame px), except one real one, below.
- **Left, measured.** (1) At 1600 x 900 and 150 % the map is about 415 units wide and its top-left chip ("WORLD · RESOLVED") overlaps
  the zoom readout (`menu_visual_drive` `_hud_overlap`). (2) At 200 % on a 1600 x 900 window (800 x 450 units) the welcome card's
  880 x 560 floor does not fit, its "Continue without a world" missed a real click, and the docks crowd the map out; Windows does not
  offer 200 % at that size, but Preferences does. (3) `menu_visual_drive` measures in mixed units at a root content scale other than
  1 (OFFSCREEN, ACCEL, NAV below the fold). (4) Moving the window to another monitor is untested on real hardware (one monitor here).

### Ruling JF leftovers and the pin-palette P2 check (2026-12-07)

- **Built.** The old-world rules card's note and the post-Update status line name the form's own undo (`app.gd` `_undo_where`: the phone says "the undo button on the map", the other forms "Edit ▸ Undo"). `DriveCtx._row` (drive harness) looks only inside the phone menu's own list while that menu is open (`_phone_menu_bodies`), not at everything below y 100. `tools/bank_offer_drive.gd` follows Ruling JF (`c013c0e3`): a real pre-HN save is offered JF's card, whose Update regenerates the world; it passes on desktop, tablet and phone against `project_384cap_512x328_2026-09-28.zip`. `_pinpalette_touch_probe` P2 compared 44 dp against 100 px, true only at 1080x2340; the shell's phone unit is `max(1, min(density, short / 412))`, so at 393x852 it is 1 and 44 dp is 44 px. The probe now expects that from its own viewport and `--density` (passes at 393x852 and at 1080x2340, a unit mutant is killed). Verified on a debug DLL built from this tree with no Rust change. Harness and probe changes only; no shell behaviour moved except the two strings.

### Ruling JJ leftovers: the PC's UI scale fits the window; the chip and readout no longer meet (2026-12-07)

- **Built.** `DccShell._ui_scale()` on the PC is clamped to `_desktop_max_scale()`: the largest of `DccSettings.UI_SCALES` that leaves the window at
  least `DESKTOP_MIN_UNITS` (880 x 560, the welcome card's floor), never below 100 %. The stored choice is untouched and returns when the window grows
  (`_on_window_resized` already re-applies when `_ui_scale()` moves). Preferences > UI scale disables the rows above that with a tooltip saying why
  (refreshed each time the submenu opens). `ViewportHost._apply_safe_insets` now drops the zoom readout below the context chip on every form when the
  two would meet (it was phone-only, `dd7213ad`).
- **Checked** with `tools/uiscale_pc_drive.gd` on desktop 1600 x 900: `JJ_MODE=clamp` (200 % pre-stored; the welcome card's Continue really clicked,
  boot at 1.5, the 2.0 kept in the file, 200 % disabled with its tooltip, 100/125/150 % enabled, a window shrunk to 1000 x 640 clamps 125 % to 1.0 and
  grown back restores 1.25) and, at a simulated 150 % with a world up, the chip and readout rects not intersecting (frame `uiscale_nooverlap` opened: the
  readout sits under the chip). Three literal mutants killed (readout drop phone-only, no clamp, rows never disabled). The old 200 % step of the drive is
  now 125 % (200 % no longer fits that window).
- **Left.** `menu_visual_drive`'s px/unit mixing and a monitor at another scale on hardware stay in `OUTSTANDING_WORK.md`.
### Two findings from the JF leftovers pass (2026-12-07)

- **Built.** (1) Opening the September fixture on the phone showed "the saved substrate is incomplete: rasters/flow_discharge.f32, ... missing or damaged" in the toast and status line: true (the save has none of those rasters), but a list of file paths. `app.gd::_plain_open_warning` shows "this older save lacks the saved terrain data ..." (and "no territory or province map" for the claim and province grids) plus the remedy (the JF card's Update when it is offered, else Recompute civilisation); the raw warning stays whole in `last_open_warnings` and the Rust tests. Checked by `tools/open_warning_drive.gd`. (2) The HN-only offer branch was covered only by `offer_key_suffix`'s key test; `params_mapping.rs::a_save_lacking_only_the_town_switches_is_offered_only_those` now pins `rules_behind` for a synthetic save lacking only the three town switches (and HN's `civ.bank_sites` alone).

### Annotation-pass defects fixed (2026-12-07)

- **Built.** `cartalith-godot/tests/params_it/ac2_live.rs` and `ac4_live.rs`: `dechunk` returns `Result` and an unparsable chunk length, a chunk cut short or a body with no zero-length chunk is an error (`post` panics with the reason), where a bad length used to read as `0` and end the body as if complete. `cartalith-native/tools/find_gaps.py`: `resolve_mod_target` follows `#[path]` and rustc's `foo/x.rs` layout, so a `mod tests;` whose file opens with `//!` is no longer a false gap.
- **Checked.** `dechunk_rejects_garbled_bodies` (in both files; runs in `cargo test -p cartalith-godot --test params_it dechunk_rejects_garbled_bodies`, the live tests stay `#[ignore]`d) and a mutant restoring `unwrap_or(0)` turns it red. Census re-run: items undocumented 11 to 9 (only `cartalith-godot` moved; 124 to 115 on the pre-batch-38 tree), tests without `Protects:` 1 and numeric consts without a source 2, unchanged (`bk-annotation-batches.md`).

### Text size setting (2026-12-07)

- **Built** (owner request 2026-12-07). `Preferences > Text size`, 90 / 100 / 115 / 130 / 150 %, fonts only, on desktop, tablet
  and phone (the phone's MENU sheet mirrors the popup). Stored per user (`DccSettings.TEXT_SIZES`, `text_size()`,
  `set_text_size()`, `[text_size]` in the settings file; a reset to defaults drops it), never in a world; separate from UI scale.
- **How.** The shell has no `Theme`: every size is an `add_theme_font_size_override` at a call site, so `shell/dcc_text_size.gd`
  rewrites the override on each node in one place (`apply`, `apply_tree`), remembering `[base, applied]` in node meta so it never
  compounds and puts 100 % back exactly; at 1.0 it is the identity by control flow. `DccShell._install_text_size` / `apply_text_size`
  / `_ts_flush` walk the tree on a change and scale nodes as they enter it. Code that RE-writes a base size after the walk
  re-applies the factor: `DccWidgets.style_popup` (every popup open), the phone HUD labels (`ViewportHost._scale_hud_label`),
  the tablet legibility floor (`DccShell._tablet_fit_walk`, judged on `DccTextSize.base_size`).
- **Controls grow.** Docks widen by 0.8 of the growth (`DccShell._dock_w`: 304 -> 425 px at 150 %, left capped at its 520 max); a
  fixed-width ellipsising Label (a dock row's label column) widens with the text (`DccTextSize._scale_label_column`); the tablet's
  whole-bar line rises with the factor (`DccTheme.tablet_bar_whole`: a 1 280 dp tablet takes the short bar at 150 %, where the whole
  bar ran 4 px past its window).
- **Checked** with `tools/text_size_drive.gd` (real input: the menu, the submenu, the phone's MENU sheet; a census of every
  visible text control's font and every popup's, the settings FILE read back, frames at 100 % and 150 % of the dock, the Preferences
  menu, a dialog and the phone sheet) on desktop 1600 x 900, tablet 1700 x 1000 and 1280 x 800, phone 450 x 975, 393 x 852 and
  the 1080 x 2340 host at 2.8125: every control present at both sizes grew to 1.5x +-1, nothing shrank, an open popup draws at
  1.5x, no control is squeezed under its content minimum or cut by the window's edge that was not at 100 %, and picking 100 %
  puts every font back exactly. Three literal mutants (`tools/text_size_mutant.py`: setting not applied, choice not stored, 100 %
  not restored) are each killed on desktop. `tools/menu_visual_drive.gd` at 150 %: desktop 212 -> 15 findings and tablet 145 -> 13
  after the dock, label-column and bar-line fixes (desktop at 100 %: 0).
- **Left, measured.** (1) Fixed 2026-12-07, see "Right-dock Sample values wrap" below. (2) `menu_visual_drive`'s
  accelerator-column check reads the "Ctrl+J" / "Shift+A" ink 1 to 2 px off at 150 % (alignment, not clipping; the check was
  calibrated at 11 and 14 px). (3) The phone's header subtitle and tool-strip hint end in an ellipsis by design (`dcc_shell.gd`'s
  `_phone_sheet_subtitle`), so at 150 % "settlements - territory - ways - conflicts" is cut. (4) Text drawn on canvases (map labels,
  the planner's and the City Viewer's `draw_string`, 3D) is not UI text and is not scaled. (5) On Android the system font scale
  (`_os_text_scale`) multiplies phone type on its own, so the two compound. (6) The phone parts of `menu_visual_drive` (coach tip,
  Window row) cannot reach rows below the fold at 150 %, a harness limit.

### Right-dock Sample values wrap (2026-12-07)

- **Built.** A Sample row's value Label (`RightDock._build_sample`) autowraps to at most two lines instead of ending in an ellipsis,
  so "- single-layer column" (Beneath) and "transform (shear) - on it" (Boundary + distance) read whole at 150 % and on the tablet at
  100 %. The other dock rows keep their one-line ellipsis; a wrapped Label's minimum width is tiny, so the dock's width is still an input.
- **Checked** with `tools/dock_value_wrap_drive.gd` (real mouse motion over the map, Preferences > Text size picked with real input;
  the two engine strings written into the real value Labels, then every line visible and no more than 2 lines, a short value on one
  line, frames opened) on desktop 1600 x 900 at 100 % and 150 % and tablet 1280 x 800 (its right dock folds at 150 %: opened with its
  chevron) at 100 % and 150 %. Mutant (`AUTOWRAP_WORD_SMART` to `AUTOWRAP_OFF`): red on desktop at 150 % and on the tablet at both
  sizes. `text_size_drive.gd` on desktop stays green (0 fails). Not run: phone (the Sample rows are not on its dock), tablet 1700 x 1000 at 150 %.
### Ruling JH: drawn-edge quays keep their quay streets; the City Viewer's river at the drawn width; the CARTO chip passes taps (2026-12-07)

- **Built.** Opus, by the owner's rule for town placement: the results are for the owner to judge.
- **(1)** (`cartalith_urban::generate`'s `keep_quay_streets` and `quay_streets`, `HarbourWorks::drawn_edge`,
  `SetbackCtx::quay_at_reference`; rides the hidden `urban_port_near_market`; rules version 25, fixture hashes
  unchanged): a river port's quay moved to the map's drawn river edge (Rulings JD and JE) is kept only where the town
  keeps at least as many quay streets (Ruling JE's quay lane not counted) as the same town with its quay at the
  reference's inset; otherwise that layout. On the census worlds against `main` (dump counts, the lane included): the
  owner's 532187 **#4 0 -> 6**, seed 483920 **#28 2 -> 5**, **#51 4 -> 6** at 2 048 and its 384 capital **#5 15 -> 27**,
  #67 2 -> 6; layouts changed 6 of 246, 3 of 43, 15 of 236, 4 of 34; no market moves; housed p10 unchanged
  (100.0, 98.4, 98.8, 98.8). The owner's **#5 at 2 048 is unchanged** (its drawn-edge quay keeps 13 quay streets), so
  B-FK1 stays 0 of 5.
- **(2)** (`cartalith_civ::urban_adapter::view_river` into `UrbanLayout::drawn_river`, frozen with the town; the layout
  keys `drawn_river` / `drawn_river_w`; `urban_shore.gd::draw_drawn_river`, both looks): where the switch is on, the
  town is a riverbank river town and its own line is wider than every drawn stroke through its box, the City Viewer
  draws the river from the map's strokes instead of the town's band. #5 (line 385 m): the river along its south-west
  wall as the map draws it, the piers at the water's edge, not inside a 385 m band (frames opened).
- **(3)** (`viewport_host.gd::set_viewport_context`): the CARTO context chip is `MOUSE_FILTER_IGNORE` on the phone (a
  tap on it reaches the map; desktop and tablet keep `PASS` and the tooltip). `_pinpalette_touch_probe` leg P5 at
  393 x 852 and 1 080 x 2 340: red before, green after; `_blockers` already skipped `IGNORE` controls.
- `COASTAL_SETBACK_RESEARCH.md` §9.14; 9 Rust and 3 shell mutants, all killed:
  `docs/evidence/coastal-setback-jh-2026-12-07/`.

### Ruling JF: old worlds are offered the new generation rules (2026-12-06)

- **Built.** Opening a world whose save predates generation rules (any `params::LOADS_WHEN_ABSENT` switch, or
  `NUMERIC_RULES`' `civ.border_friction`) still at the value an absent key loads, while `params::defaults` differs, shows
  the existing old-world card (Rulings HN/HS, `app.gd::_offer_bank_sites`) with "This world was made by older generation
  rules — update to the new rules?", the rules named by their table labels (`civ.*` first, six and a count, the full
  list on hover). **Update to the new rules** writes today's default for exactly those rules as one grouped undo step
  (`undo_group.gd`, `begin`'s new `cap`) and regenerates through Generate world's own path (it asks first when
  authored work would be lost); **Keep as it is** writes nothing. Either answer is kept per world (`DccSettings`), and
  the key gains a `-jf` suffix (`bank_site::offer_key_suffix`) so a world that declined the HN card is still asked once.
- Engine: `params::rules_absent_from` (read at load into `WorldGen::rules_absent`, replacing `bank_sites_absent` and
  `setback_absent`) and `params::rules_behind`; `WorldGen::town_rules_offer` now lists them all, and a world opened
  without its full substrate (`Loaded`) is offered too: the September fixture is one, and a regenerate is what fixes it.
- Real shell, desktop 1600x900, tablet 1280x800 and phone 393x852 touch (`godot-project/tools/rules_offer_drive.gd`,
  fixture `project_384cap_512x328_2026-09-28.zip`): 76 rules offered; friction loads 0; Keep records "no", is not asked
  again; the declined world regenerated by its old rules draws no terrain-following province line (the owner's straight
  borders); Update sets friction 0.6 and every offered rule to its default, regenerates, 3 terrain-following province
  lines; one Ctrl+Z (phone: the undo chip) puts all 76 back. All PASS. Mutants: seven Rust (each branch of the two
  functions and the suffix) killed by `params_mapping.rs`' three new tests and `offer_key_suffix_separates_the_three_offers`;
  the GUI mutant (Update through `param_write`, no group) turns the undo checks red. Frames opened (desktop crops show
  the straight bars against lines following the massif and the river): `docs/evidence/rules-offer-jf-2026-12-06/`.
- Left: Edit ▸ Undo after the regenerate restores the rules, not the old world (`undo_group.gd`: no undo across a
  generate). `tools/bank_offer_drive.gd` (HN) now reads red on real pre-HN saves, which get the JF card; noted in its header.

### Ruling JE: quays at the drawn edge where the drawn river is narrower; junction ports on the market's bank (2026-12-06)

- **Built.** Opus, by the owner's rule for town placement: the results are for the owner to judge.
- **(a)** (`cartalith_urban::water::drawn_edge` / `walk_edge`; rides the hidden `urban_port_near_market`; rules
  version 24, fixture hashes unchanged): any river port's quay stands 4 m past the map's drawn river edge on the
  market's side where the map draws the river narrower than the town's line and the reference's piers would not
  reach the drawn water; its quay streets are judged by the drawn strokes, a quay lane (`QUAY_LANE_PROV`) runs inland
  to the town's dry ground, and a town where only this acted keeps it only where it houses all it did without it
  (`generate`'s `ja_guard_share`). The owner's 532187 **#5** at 2 048: quay gap to the drawn water 97 -> 20 m, quay
  streets 11 -> 13; B-FK1 with Ruling JD's count **1 of 5 -> 0 of 5** (#5's river port 93 -> 12 m).
- **(b)**: a moved port whose quay is in drawn water or across a drawn river from the market takes the nearest drawn
  bank on the market's side (32 directions); a quay keeps only its points at the drawn edge (`keep_quay_points`).
  Seed 483920's #31, #82, #216 at 2 048: quay streets 0 -> 1, 2, 1, each on the market's bank.
- Layouts that change against `main`: 15 of 246 and 5 of 43 at 2 048, 36 of 236 and 7 of 34 at 384; no market moves;
  housed p10 unchanged on all four (100.0, 98.4, 98.8, 98.8). Census gates exit 0 in both arms.
- **For the owner** (`OUTSTANDING_WORK.md`, "Ruling JE leftovers"): quay-street losses (the owner's #4 6 -> 0; seed
  483920 #28, #51; at 384 #5 27 -> 15, #67 6 -> 2) and #5's quay drawn inside the City Viewer's 385 m river band.
- `COASTAL_SETBACK_RESEARCH.md` §9.13; frames (opened), plots, tables, gates, 26 named mutants, all killed:
  `docs/evidence/coastal-setback-je-2026-12-06/`. Verified on the tree rebased onto `main` at `6b94341d`:
  `cargo test --workspace --no-fail-fast -j 4`, 303 result lines, 0 failed.

### Ruling JD: B-FK1 counts the river port where the sea is across the river; moved ports go to the drawn river edge (2026-12-06)

- **Built.** Opus, by the owner's rule for town placement: the results are for the owner to judge.
- **Item 1, census only** (`town_river_census::cs0_sea_across_river`, read in `cs0_hazard_census`'s new `JD B-FK1`
  line): a badged `riverthrough` town whose line from market to nearest drawn sea crosses a drawn river stroke has its
  river port's works counted, by their gap to the drawn water. B-FK1 1 of 10 -> **0 of 10** (seed 483920, #29) and
  2 of 5 -> **1 of 5** (the owner's 532187: #21 counted at 25 m; **#5 stays red**, its river port 93 m from the drawn
  water because its 385 m river line is wider than the river the map draws). No layout moves.
- **Item 2** (`cartalith_urban::water::drawn_edge`, via `HarbourOpts::drawn_rivers`; rides the hidden
  `urban_port_near_market`; rules version 23, fixture hashes unchanged): a moved river port's quay stands at the map's
  drawn river edge on the market's side where the drawn river covers the reference quay point, at the first ground the
  town's raster calls dry within 62 m (`QUAY_RASTER_REACH_M`); the reference's quay is kept where the walk runs along a
  stroke, the dry ground is past 62 m, or a drawn stroke lies between quay and market. Seed 483920's #4: quay streets
  0 -> 3. Layouts that change against Ruling JA's build: 3, 1, 5 and 2 on seed 483920 and the owner's world at 2 048,
  then at 384, all river hamlets, no market moves; housed p10 unchanged on all four (100.0, 98.4, 98.8, 98.8).
- **For the owner** (`OUTSTANDING_WORK.md`, "Ruling JD leftovers"): the owner's #5, and junction ports that keep the
  reference's quay (seed 483920 #31, #82, #216).
- `COASTAL_SETBACK_RESEARCH.md` §9.12; frames of #4 in the real shell (City Viewer x1 and x4, map x4 and x16; opened),
  plots, town census gates exit 0 in both arms, 12 named mutants killed: `docs/evidence/coastal-setback-jd-2026-12-06/`.
  Verified on the tree rebased onto `main` at `a3a159bf`: `cargo test --workspace --no-fail-fast -j 4`, 301 result
  lines, 10 285 passed, 0 failed, 218 ignored; no `.gd` file touched.

### Two phone probes red on main (2026-12-06)

The `OUTSTANDING_WORK.md` row "Phone probes red on main", run windowed on the phone (393x852 and the 1080x2340 host at 2.8125,
`--force-touch`), decided at the symbols: **both stale probes, no shell fault.** (1) `_pinicons_probe` V1 computed a pin's drawn
head from `pin_tip` and `pin_tilt` only; since `339bd1b3` (pin rings) a pin on an outer ring of a crowded fan stands
`pin_lift` px out along its tilt axis, and the phone's smaller viewer crowds pins (lifts 58 and 116 px) where the desktop's does
not, so `pin_at` rightly returned the neighbour (2 of 10 and 5 of 10 picked). The head now goes through `PinMarker.lifted_tip`,
the one place draw and pick apply the lift; 10 of 10 on desktop, tablet, phone and host. (2) `_pinpalette_touch_probe` P3's first
free spot (166, 286 on the host) sat under the phone's CARTO context chip (`viewport_host.gd::_vp_context`, a `Label` with
`MOUSE_FILTER_PASS`, beside the Layers button, 135..277 x 247..308 px on the host): a PASS control hands the press to its parent, never to the overlay
beneath it, so no `map_clicked` fired (the host's `gui_input` saw the press, the overlay's did not) and P3 and then P4 read 0
pins. `_blockers()` now counts every control that is not `MOUSE_FILTER_IGNORE`, and the portrait leg passes it; 35 checks
PASS on the host. Mutants (Python exact-literal, restored in `finally`): the lift passed as `0.0` turns V1 red on host and phone;
the old `!= MOUSE_FILTER_STOP` test turns P3, its undo chip and P4 red. No frame: nothing the user sees changed. **Left, red on
the base tree too and not in the row:** tablet T5/T6 and the landscape phone's P3 (row under Open work by area). A tap on that chip is
a dead patch of map on a touch form (a label has no tooltip there to justify PASS); not changed, no owner call.

### Probe reds at the odd sizes: three stale probes, one real shell fault (2026-12-06)

The two `OUTSTANDING_WORK.md` rows of probe failures red on `main`, run windowed one form at a time and decided at the symbols.
- **Real shell fault, fixed (`right_dock.gd::on_cursor_sampled`, `_palette_first`).** With the Pins palette as the dock's page no
  Sample rows exist (`_sample_pos == null`), so every cursor sample rebuilt the dock. On touch the press that moves the pointer from
  the map onto a tile fires the overlay's MOUSE_EXIT, itself a sample, which freed the tile before it received the press: the first
  palette tap after touching the map was lost (`_pinpalette_touch_probe` T6, "a tile tap changes the kind"; found with a
  `tree_exiting` stack trace). The early return uses the same predicate `_rebuild` draws by. Frame: the tablet after the tap, status
  "Changed the kind of Mover to Harbour". Mutants (Python exact-literal, restored in `finally`): the unconditional `_rebuild()` turns
  T6 red; the touch grab returned false turns six T5 checks red.
- **Stale: T5.** a2cb7e4d (2026-11-29, "Touch grab for Icon and Pins": `CartographyWorkspace._poi_touch_grab`) gave a finger on any placed
  pin to the tool, so a quick drag from a pin moves it (one undo step) and no longer pans; the probe asserts that and keeps the pan
  control on bare map (comparing the pin's cell, since a pan moves its screen spot).
- **Stale: P3 (landscape phone) and T5's spots.** `_free_spots` cleared a 5-radius disc round ~550 landmarks and ~240 settlements, which
  covers the plate; it now uses the overlay's touch pick (`request_at(.., "touch")` without hits) on a 3-radius lattice.
- **Stale: `_edfc_probe` (tablet 1280x800: LBN, ICN, TC chips).** `ContextBroker.note_rows` gives a Note row or chip only for ONE
  note-bindable hit (Ruling EW item 3), and with ~550 landmarks a 22 px touch pick usually has a second; the label, icon and landmark
  fixtures (`_scan_for`, `_landmark_pos`, `_bindable_hits`) now pick a spot where the element is the only bindable hit.
- **Stale: `_edfc_probe` (phone 393x852).** The phone-chrome band and the 90 px edge margins were pixels measured at the 1080 host
  (`_phone_chrome`, `_empty_spot_at`) and now scale by `_vp_scale()` (1.0 at 1080); TC's bare-ground tap needs a spot with no hit at all
  (a way 12.8 px away counted as a tap on the way), found on a 5 px lattice.
- **Green** (one run each, existing dll): `_pinpalette_touch_probe` tablet 1700x1000 28/28, landscape phone 40/40, portrait phone
  35/35; `_edfc_probe` desktop 1600x900 153/153, tablet 1280x800 and 1600x1000 183/183, phone 393x852 and 1080x2340 at 2.8125
  185/185. No Rust touched; parse-clean: both probes, `right_dock.gd`, `app.gd`.

### Ruling JA: river towns by the sea get a sea quay; a hamlet's far river port moves to the market's bank (2026-12-06)

- **Built**, behind the hidden `urban_sea_quay` and `urban_port_near_market` (on for new worlds, off in
  `WorldParams::defaults` and on load; `NOT_OFFERED`; rules version 22; both ride the setback's context, as
  `urban_harbour_reach` does). Opus, by the owner's rule for town placement: the results are for the owner to judge
  whether Fable is needed.
- **Item 1** (`cartalith_urban::setback::sea_quay`): a `riverthrough` town whose river port was built also lays a sea
  quay with `build_harbour`'s own body (`water::harbour_at`; the 58-case harbour golden is green) on its box's sea,
  at the shore point nearest its river port that is dry, no cliff, within 600 m of its market (or the town's radius
  where larger), joined to the market by dry ground, and not under the river or a drawn river stroke. Carried as
  `Town::sea_harbour` / `UrbanLayout::sea_harbour`, frozen as its own `sea_harbour` row key, drawn by adding its
  piers to the layout's `harbour` piers (`urban_bridge`), and read by the hazard census as harbour works.
- **Item 2** (`setback::port_near_market`, `PORT_MOVE_MAX_POP` 600, the generator's hamlet line): a river town under
  600 people whose port stands over 600 m from its market has it moved to the centreline vertex nearest the market,
  its quay on the market's side of the channel (`water::HarbourOpts::market_bank`). No market moves.
- **Housing guard** (`generate::generate_ja`, `ja_keeps`): a town either rule acted on is laid out again with both off
  and keeps the rule's layout only where it houses the setback's share (0.9 fine, 1.0 coarse). Without it the owner's
  532187 at 384 fell from housed p10 97.5 to 90.4 %.
- **Measured** (`COASTAL_SETBACK_RESEARCH.md` 9.11; off arm = `main` town for town on all four worlds): layouts that
  move 31 / 6 / 54 / 12 (seed 483920 and the owner's 532187 at 2 048, then at 384); river ports over 600 m from their
  market 22 -> 4, 6 -> 2, 54 -> 21, 14 -> 8 (those left: cities and capitals, which are not asked, and 3, 0, 17 and 5
  towns under 600 people the rule did not move, not traced one by one); sea quays on 12 of 18, 1 of 3, 6 of 26, 3 of 6 river-through towns; housed p10 100.0, 98.4 unchanged, 96.2 ->
  98.8, 97.5 -> 98.8. B-FK1 stays 1 of 10 and 2 of 5; badged harbours whose works stand over 23 m from the drawn sea
  6 -> 1 and 3 -> 2. The town census reads the same bars in both arms on both worlds (exit 0).
- **For the owner** (`OUTSTANDING_WORK.md`, owner questions "Ruling JA leftovers"): seed 483920's #29 and the owner's
  #5 and #21 get no sea quay, because their sea lies across or under their river; #4's moved quay stands in the drawn
  river, which the map draws wider than the town's centreline width.
- Frames of #7, #29, #216 and #4 in the real shell (map x4 and x16, City Viewer; opened), plots, 35 named mutants
  killed, evidence: `docs/evidence/coastal-setback-ja-2026-12-06/`. Verified on the tree rebased onto `main` at
  `01d80331`: `cargo test --workspace --no-fail-fast -j 4`, 301 result lines, 10 283 passed, 0 failed, 218 ignored; no `.gd` file touched.

### Ruling JB: the town census follow-ups (2026-12-06)

- **Built**, the owner's four answers to the town census reds (`LARGE_ITEM_RULINGS.md` Ruling JB). (Q1) the census reads
  a street as over the drawn river only past 1 m inside the drawn edge (`town_measures::STREET_ON_WATERLINE_M`; quays
  keep `QUAY_ON_WATERLINE_M`, 2 m; over a lake or the sea, whose depth is not known, a street counts at any depth): a
  census bar, no layout moves; 912345 #116 at 384 is no longer red. Behind the hidden `urban_water_edges` (on for new
  worlds, off in `WorldParams::defaults` and on load; `NOT_OFFERED`; rules version 21 with an eighteenth pinned fixture,
  a hamlet on an islet), acting only on a town laid round the drawn water: (Q2) a long bridge chain still one bank short
  whose far bank is off the box lands there at the map's drawn river edge, straight over from its near landing
  (`cartalith_urban::cleanup::ferry_long_bridges`, `far_edge`, reading `GenOpts::drawn_rivers`; the town's raster is
  read clamped to its box, so past the box it said the water went on); (Q3) a settlement whose ~260 m disc is mostly
  water while its own point is land lays a plan there instead of none, its market kept on the islet (the harbour front
  and the setback are not asked for it; `cartalith_civ::urban_adapter::water_refuses`, `islet_town`,
  `UmWater::centre_dry`); (Q4) a wall with a river water gate has each stretch over open water (the river's mouth into the
  sea included) routed along the shore, the river crossed on land (`cartalith_urban::wallhug::route_sea_runs`, from
  `wall_off_water`).
- **Measured, the switch forced off against on in one build** (`docs/evidence/ruling-jb-2026-12-06/`): four towns
  move, every other census row is byte for byte the same: 912345 #7 at 384 gets a 1 955 m ferry with its far landing
  0 m inside the drawn river (none before); 912345 #10 at 2 048 x 1 311 has no wall over the drawn sea (`SEA w 1`
  before; the census exits 0); 912345 #200 there is laid on its islet, 14 % of
  its 400 housed (nothing laid before); 483920 #10 there has its wall split the same way (housed 160 -> 156 %). Housed
  p10 is unchanged on every world but one: 912345 at 2 048 x 1 311 reads **100.0 -> 99.8**, the islet hamlet entering
  the distribution at 14 % (an owner question, `OUTSTANDING_WORK.md`). Lost river 1 -> 0 there.
- **The rivertown red** (`_rivertown_probe.gd --quick` at 384, ONE CURVE 173 of 194 against a 90 % bar): bisected to
  GF-9 (`7b091d22`, karst and carve on for new worlds): 177 of 193 at its parent, 173 of 193 at it. A terrain change
  moves every new world's rivers and the towns beside them; no town rule moved it. The bar is the owner's (question in
  `OUTSTANDING_WORK.md`); nothing was changed for it.
- 13 unit mutants and 4 census-graded mutants killed; frames of 912345 #7, #200 and #10 in the real shell at x4 and x16
  and in the City Viewer, both arms, opened (`frames/sheet_*.png`; #10's map crops are at the map's edge).
- Verified on the tree rebased onto `main` at `8e93433a`: `cargo test --workspace --no-fail-fast -j 4`, 301 result lines,
  10 277 passed, 0 failed, 218 ignored (`workspace_test.txt`); `_towncensus_probe.gd` and `shell/app.gd` parse-check.

### Town census reds: `urban_water_cuts` (2026-12-06)

- **The census gate probes re-run on `main` after `c15f49ea`** (`_towncensus_probe.gd` on 483920 at 2 048 x 1 536,
  four seeds at 384, the owner's 532187, and 912345 and 483920 at 2 048 x 1 311). The reds the rows named are other
  settlements on today's worlds; re-traced as classes, each to its cause (`docs/evidence/town-census-reds-2026-12-06/`).
- **Built**, behind the hidden `urban_water_cuts` (on for new worlds, off in `WorldParams::defaults` and on load;
  `NOT_OFFERED`; rules version 20 with a seventeenth pinned fixture), acting only on a town laid round the drawn
  water (`civ.bank_sites`): (1) a town the water cuts keeps its market's piece of the plan as well as the largest
  (`cartalith_urban::cleanup::remove_water_crossings_with`; the reference kept the largest alone, so at a confluence
  the market's streets were deleted and the wall stood round nothing: 483920 #0 at 2 048 housed 46 %, 83744 #6 at
  384 42 %, both with no street near the market); (2) a street killed for the water or the box edge keeps its dry
  part, and (3) a coast or bay town's shoreline is bridged by no street (`cleanup::sweep_wet_streets_with`; the owner's
  hamlet #26 lost its one road past the box edge with its houses, 20 %; 912345 #193 had a 4 m "ferry"); (4) a wall run
  still over a drawn river gets a water gate (`cartalith_urban::wallhug::gate_wet_runs`, called from
  `cartalith_civ::urban_adapter::layout_from_town`; six runs on 483920 at 2 048, one on the owner's #35, two on 912345
  at 2 048 x 1 311). Routing those runs round the river instead was built, measured inert by its mutant, and removed.
- **Measured, the switch forced off against on in one build** (rebased onto `9bc11de7`; the off arm's lines equal
  `main`'s own DLL): housed p10 100.0 -> 100.0 (483920 at 2 048), 95.0 -> 96.3, 92.3 -> 95.0, 84.5 -> 91.0 and 91.0
  -> 93.5 (483920, 83744, 912345, 246371 at 384), 98.3 -> 98.4 (owner), 99.6 -> 100.0 and 98.8 -> 100.0 (912345 and
  483920 at 2 048 x 1 311). Ungated wall runs over the drawn river 6 -> 0, 1 -> 0 and 2 -> 0; no street near the market
  1 -> 0 twice; the short ferry 1 -> 0; the owner's quarter-housed hamlet 1 -> 0. No town gained a red.
- **What is left red** (owner questions, `OUTSTANDING_WORK.md`): 912345 #116 at 384 (one street under a metre inside
  the drawn edge), 912345 #7 at 384 (Ruling HU's 2a(b) case: no ferry, its far bank outside its box), and at
  2 048 x 1 311 912345 #200 (a hamlet on an islet, not laid out) and #10 (a wall across a bay from its river gate).
- `_rivertown_probe.gd --quick` at 384 (desktop, re-run for the `c15f49ea` row): 12 of 13 checks pass; ONE CURVE is red
  on `main` (174 of 194 towns within 30 m with the switch off, 173 with it on; bar 90 %), filed in `OUTSTANDING_WORK.md`.
- 5 unit mutants and 3 census-graded mutants killed; frames of 483920 #0 and #7, the owner's #26 and #35, and 912345
  #116, #7 and #193 in the real shell at x4 and x16 and in the City Viewer, opened (every drive check `ok`).
- Verified on the tree rebased onto `main` at `0f713718`: `cargo test --workspace --no-fail-fast -j 4`, 301 result lines,
  10 272 passed, 0 failed, 218 ignored; no `.gd` file touched (`shell/app.gd` parse-checks).

### Ruling IZ item 2: harbour works only within walking reach of the town (2026-12-06)

- **Built**, behind the hidden `urban_harbour_reach` (on for new worlds, off in `WorldParams::defaults` and on load;
  `NOT_OFFERED`; rules version 19 with a sixteenth pinned fixture; it rides the setback's context, so it is in effect
  with `urban_coastal_setback` or `urban_floodplain_setback` on). A town's sea or lake harbour works (quay, back
  street, piers, harbour road) are laid only where its harbour point is within 600 m of its market
  (`cartalith_urban::setback::HARBOUR_WALK_M`, `harbour_in_reach`, asked in `water::build_harbour`); past it the
  town has no works and no landing and records `"out of reach"` (`water::INVALID_OUT_OF_REACH`).
- **The reach is a labelled judgement** (`COASTAL_SETBACK_RESEARCH.md` 9.10): the research's 30-minute walk is longer
  than a town's box, so the distance that binds inside one is the owner's 600 m of Rulings HS and IZ item 1.
  Measured first: 46 shoreline harbours on seed 483920 at 2 048 x 1 311 stand 45 to 222 m from their market, but for
  two in sliver boxes at 730 and 782 m.
- **What moves:** those two hamlets of 246 (#136, #149: quay streets 4 and 5 to 0, buildings 109 to 157 and 129 to
  178, 400 of 400 housed either way, no market moves); nothing on the owner's 532187 at 2 048 or on either world at
  384. Housed p10 98.8, 98.3, 95.0 and 97.5 in both arms. No badged harbour loses its works (10, 5, 6 and 10 badged,
  all with works, both arms); the badge, ports and sea lanes read the box's sea, not the works. The town census's
  bars are the same in both arms (its reds are `main`'s). Attribution: the switch forced off against on in one
  build, and the off arm is `main` at `51088d18` town for town on all four worlds.
- **Not built, for the owner** (`OUTSTANDING_WORK.md` "Owner questions still owed"): (a) a river port is not asked
  the distance (a town stretched along its river has its port inside its streets, far from its market), yet 22 of
  132 river ports on seed 483920 at 2 048 (6 of 33 on the owner's world; 54 of 137 and 14 of 28 at 384) are a bare
  quay and piers over 600 m from their market; (b) **B-FK1 stays 2 of 10 and 2 of 5**: its four are `riverthrough`
  towns with sea in their box whose works are a river port, so this rule does not reach them (the backlog line
  that said it would was an expectation, not a measurement).
- Frames of #136 and #149 in the real shell (map x4 and x16, City Viewer; opened), plots, 24 named mutants killed, evidence:
  `docs/evidence/coastal-setback-iz2-2026-12-06/`. Verified on the tree rebased onto `main` at `49b7e025`: `cargo test --workspace --no-fail-fast -j 4`, 301 result lines, 10 267 passed, 0 failed, 218 ignored; no `.gd` file touched. The seed 483920 dump at 2 048 was run again on that tree: the same two hamlets move, and `main`'s road change moves no town row.

### Ruling IY item 2: a box with any sea within the cap is coastal to the setback rule (2026-12-06)

- **Built**, behind the hidden `urban_coast_any_sea` (on for new worlds, off in `WorldParams::defaults` and on load;
  `NOT_OFFERED`; rules version 18 with a fifteenth pinned fixture). A town box holding sea under the harbour badge's 2 %
  is coastal to the rule where its raster's sea is no more than 600 m from the box centre
  (`cartalith_civ::setback::sliver_coastal`, read in `setback_ctx`). The badge, ports and the site kind keep the 2 % test.
- **The cap, measured first** (`COASTAL_SETBACK_RESEARCH.md` 9.9): sliver boxes are 10 on seed 483920 at 2 048 x 1 311
  (1 within 600 m of the centre, 9 at 767 to 1 128 m), 6 at 2 048 x 1 536 (all past it), 0 on the owner's 532187 at
  2 048 and 0 on either world at 384. Making every sliver coastal took nine markets 680 to 938 m into their box's
  corner and three river hamlets off their river, with no guard refusal (a hamlet houses its 400 either way). **So a
  sliver past the cap is not coastal: a judgement for the owner to confirm** (the other reading is one line).
- **What moves:** one hamlet of 246 (483920 #89 at 2 048 x 1 311: from a few houses 540 m from its own harbour quarter
  to a hamlet at that harbour); nothing at 2 048 x 1 536, on the owner's world, or at 384. Housed p10 98.8 -> 98.8,
  100.0 -> 100.0 and 98.3 -> 98.3; the town census's lines are the same in both arms (its reds are `main`'s).
  Attribution: every number is the switch forced off against on in one build.
- **Not closed by it:** B-FK1 stays 2 of 10 and 2 of 5 (those four harbours' boxes are over 2 % sea, coastal already);
  "set back without a reason" 11 -> 10, 9 with the sea past the cap; two past-cap hamlets keep a harbour quarter
  detached from their houses (#136, #149).
- Frames of #89 in the real shell at x4 and x16 (opened), 20 named mutants killed, evidence:
  `docs/evidence/coastal-setback-iy2-2026-12-06/`. Verified on the tree rebased onto `main` at `233c9ffc`: `cargo test --workspace --no-fail-fast -j 4`, 301 result lines, 10 261 passed, 0 failed, 218 ignored; no `.gd` file touched.

### Ruling IY items 1, 5 and 6: B-FK1 at 54 m, B1′ alone, the accelerator column (2026-12-06)

- **Item 1, B-FK1 restated to 54 m** (`town_river_census::cs0::FK1_REACH_M`, the literal 54.0 pinned by the unit test
  `b_fk1_is_restated_to_54_m`; `cs0_hazard_census` prints the old 23 m reading beside it). Re-run on fresh `cs0_probe.gd`
  dumps of the current tree at 2 048 x 1 311: seed 483920 **2 of 10 over 54 m** (2 over 23 m), the owner's 532187 **2 of 5**
  (2 over 23 m). The restatement moves nothing on these worlds; the four still over are coastal towns whose sea is far
  (`COASTAL_SETBACK_RESEARCH.md` 9.8), so B-FK1 does not read 0. No layout moved. Mutants: the bar back to 23 m turns the
  unit test red; the census compared against 0 m prints 8 where 2 stood. Evidence:
  `docs/evidence/coastal-setback-iy-2026-12-06/`.
- **Item 5, the rock processes are judged by B1′ alone.** `gf2_arms`' verdict line labels B2′ "informational, not a bar";
  `GEOLOGY_FIRST_SCOPE.md` §7 records it. No behaviour changed; the processes stay off (B1′ fails 5 of 5).
- **Item 6, the popup accelerator column reads "Ctrl+[", "Ctrl+=" and "Ctrl+-".** `DccWidgets.style_popup` hides the
  engine's accelerator text (transparent `font_accelerator_color`) and `_hook_accel_draw` redraws it through
  `DccTheme.key_name` over the popup's `PopupMenuItems` control, right-aligned at `item_end_padding`; no item's accelerator
  is touched, so keys fire and rebinds hold. `tools/menu_visual_drive.gd` reads the framebuffer: every accelerator row of
  every bar menu and submenu, plus the first enabled row under the keyboard focus (the engine draws a focused row's
  accelerator in another colour), has ink at the engine's right edge, a width equal to the key name's, and the label's
  vertical centre (desktop 1600 x 900, 75 rows, 0 findings; tablet 1280 x 800, 65 rows, 0 accelerator findings, the three
  `OFFSCREEN` lines are the context card's 820 px height on an 800 px canvas, which this change does not touch); the real key
  events Ctrl+=, Ctrl+- and Ctrl+[ each emit `id_pressed` for their row. Frames opened. The phone has no menu bar.
  Five literal mutants of `dcc_widgets.gd` (engine colour left visible, hook never installed, engine key name printed, first-row offset dropped, end padding dropped) are each killed by the drive against a green control (`docs/evidence/menu-accel-iy-2026-12-06/`). Known limit: the engine still reserves the width of its own
  longer key name ("Ctrl+BracketLeft"), so those rows are a little wider than the text needs; and the row heights are
  re-derived from the theme (font, icon, separator, `v_separation`), checked against the frame, not read from the engine.
  Verified on the rebased tree: `cargo test --workspace --no-fail-fast -j 4`, 301 result lines, 10 259 passed, 0 failed, 218 ignored; the `.gd` files touched parse clean (`--check-only`, `shell/app.gd` included).

### Probe rows: plate-frame check 9, the map's stalk call (2026-12-21)

Probes only; no app code changed. (1) `_plateframe_probe.gd` check 9's control ("handed the live plate margin, the export-sized
copy slides >= 1 label") read 0 on the phone because check 10 left the view zoomed and the world's edge labels were culled; the
reset before check 9 (`8b2fc431`) already brought it to 2, but the control still rested on which labels a form's view leaves near
the edge (with that reset removed it reads 0 world labels again). Check 9 now sets one label up on the map's west edge in both
export copies, asserts its box crosses the plate, and the control reads 3 on desktop 1600x1000, tablet 1280x800 and phone
1080x2340 at density 2.8125 (1 with the reset removed). Mutants: `--mutate exportleak` reds the equality check (3 slid);
`_into_plate`'s `if plate.encloses(box):` -> `if true:` (no slide) reds the control (0) and five of check 8's name and ink checks, phone.
The phone run also found check 7a red on a first-run coach toast ("Drag this handle to expand tool options", 82 867 px under
the map, frame opened): check 7 now waits coach marks out (`_view3d_probe_util.gd` `wait_no_coach`), 0 px. All three forms
63-64 checks, 0 failed. (2) `_fanring_probe.gd` leg M3: no framebuffer check saw the overlay's leader pass (M's walk finds no
stalk pixel clear of the heads in a single-place fan, by design; M2 calls `_draw_fan_leaders` on a probe canvas). M3 reads the
real map draw where two fans 7 radii apart tilt an outer stalk across open map: stalk samples from the layout (`_tilt_poi`,
`_lift_poi`, `lifted_tip`), clear of every pin by 4 px and over light map, must be darker than the no-POI frame by 0.25 in three
of four. Desktop 57 of 57, tablet 41 of 41, phone 94 of 95. Mutants in a scratch copy: the `poi_a` `PinMarker.draw_stalk` line
-> `pass` reds M3 (0 of 57 desktop, 0 of 95 phone) with M2; the `_draw_fan_leaders(rect, interior)` call in
`_draw_annotation_marks` -> `pass` reds M3 alone (0 of 57). Frames opened (`two_7` with and without the stalk). `--quick` now runs
both fan separations. Found here: on the tablet form M's two-fan picks were red on the unmodified probe as well (a
settlement pin under the right fan won `_pick_mark`); fixed in the probe, next entry.

### Pick what's drawn on top (2026-12-21)

App code: Ruling EW item 4 amended by the owner (*"Pick what's drawn on top"*, `LARGE_ITEM_RULINGS.md` EW and LA (as)).
`map_overlay.gd` `_pick_mark` now asks `_drawn_under` (new) whether each kind's hit lies INSIDE its drawn shape with no pad,
top layer first (icons, POIs, landmarks, settlements: the map's draw order), and that mark wins; Ruling EW item 4's
nearest-anchor rule now decides only presses that land in a hit pad and on no drawn shape. `marker_at`, the press's
`settlement_selected`/`landmark_selected` and the left-click card all read `_pick_mark`, so they follow. `hits_at` (the
right-click and touch-chip list) is unchanged. Probe: `_fanring_probe.gd` leg T builds a POI whose drawn head covers a
settlement's pin at a point the old rule gave the settlement (controls: both shapes hold the point, the POI is drawn, the
settlement's anchor is no farther), then checks `_pick_mark`, `marker_at`, a real press (mouse, or finger on the touch
forms; its listener's control is a press on the bare settlement) and T5 (a press in the POI's pad only, on the settlement's
pin, keeps the settlement). Desktop 1600x1000, tablet 1280x800 touch and phone 1080x2340 at density 2.8125: 106 checks PASS
each (frames `fanr_after_top_*` opened: the white POI head over the town's teal pin). Mutants: `if _drawn_under("p", ...)`
-> `if false:` (the old rule) reds T2, T3 and T4 on all three forms; the POI shape test with its pad counted reds T5's
control (desktop, phone). Other pick probes re-run on this tree: `_cl11` desktop and phone, `_cl1nudge`, `_cl23` desktop,
touch tablet and phone, `_ctthru`, `_lmfilter`, `_lmgeo`, `_lmkind` desktop and phone, `_ctxpicks`, `_townpins` desktop:
green. Red, and red identically with HEAD's `map_overlay.gd` (so not this change): `_lmglyph` L13 (its synthetic landmark is
not hit at all, `_hit_test_landmark` -1), `_ctxphone` SEL fixture x2 and PC, `_townpins` phone P3 icons and painted.

### Pick what's drawn on top: the verifier's three notes closed (2026-12-21)

App code (`map_overlay.gd` `_drawn_under`, "s" branch) and probe (`_fanring_probe.gd` leg T2, new). Follow-ups to the verifier's
notes on `d6bcc1c4`. (b) A settlement whose pin is not drawn has no drawn shape: a town whose own layout is drawn
(`_urban_revealed`, the reference's `_umRevealedSet`) gave up its pin in `_settlement_plan_step`, yet its invisible footprint
beat a nearer pad-only landmark, POI or icon; `_drawn_under("s")` is now false for it (`_hit_test_settlement` still reaches it
by pad, as before). (c) The hovered settlement is drawn 1.5 `sc` larger (`_settlement_pin_geom`; the Circles disc 1.5 local px),
and `_drawn_under("s")` now tests that size for `_hover_index`. Both were a guard and a one-liner, no switch (a hit-test
correction, no generated output). (a) Leg T2 builds each case from the app's own functions and asserts its controls: T6 a POI
head over a landmark pin picks the POI; T7 a press in a settlement's pad only, outside its drawn pin, picks a nearer pad-only
icon; T8 the same inside the drawn pin picks the pin, and picks the icon once the town is in `_urban_revealed`; T9 an icon drawn
over a town's tip picks the icon (and `marker_at` says icon); T10 a point 0.75 `sc` outside the head is on the hovered pin only.
Desktop 1600x1000, tablet 1280x800 touch and phone 1080x2340 at density 2.8125: `_fanring_probe` 119 of 119 each; `_cl23_probe`
37, 24 and 25 checks PASS; `_ctxpicks_probe` 145 of 145 (desktop only: it takes no form arguments). Mutants (literals in
`map_overlay.gd`, `--legs t --quick`, each red on all three forms): the landmark clause ahead of the POI clause reds T6's two
pick checks; the settlement shape with a 1000 px pad (`mouse, 0.0, false, _tilt_s(idx, rect)` in the "s" branch) reds T7's
setup control and T10; the icon radius scaled to 0 reds T9's setup control; the revealed guard deleted reds T8; the hover growth
deleted reds T10. The pad and radius mutants go red through the controls (the point is no longer outside the pad, or no longer
inside the icon), not through the pick itself: with a 1000 px pad no point is "pad only", so the case cannot be built. Frames
opened (`fanr_top_icon_over_town_*`: the icon at the town's tip). Not changed: `ih`/`lh`/`ph` are the pad-nearest mark of their
kind, so a press inside one mark's shape that is pad-nearer to another of the same kind falls back to the nearest-anchor rule
(the old rule's answer). T6 notes that on the phone the old rule already gave the POI over the landmark; the order mutant tells
the rules apart there regardless.

### `_fanring_probe` two-fan spot (2026-12-21)

Probe only; no app code changed. Leg M's "two fans of 12, 4 / 7 radii apart" stood fan A on `spots[6]` and fan B 4 and 7 radii
to its right, but `_free_spots` had checked only `spots[6]` against settlement pins: on the tablet (1280x800, touch) settlement
20's pin stood under fan B (frame opened: its teal head shows between the fan's heads), and `_pick_mark`'s nearest-anchor rule
(Ruling EW item 4: a POI wins only when its anchor is strictly nearer) gave three heads to the settlement. `_free_spots` now takes
the tips a case will stand at (`offsets`), each held to the same clearance, and the pair has its own spot (clearance 10 radii on
desktop, 6 on tablet and phone). No check was relaxed. Results: desktop 1600x1000, tablet 1280x800 touch and phone 1080x2340 at
density 2.8125 each 98 checks, PASS (M3 57/57, 38/38, 94/95). Mutants in a scratch copy, `--legs m --quick`: the pair back on
`spots[6]` reds both two-fan picks on the tablet (settlement 20 again); `_hit_test_poi`'s `hit_styled(..., lft)` -> `0.0` reds
four pick checks on desktop; the `poi_a` `draw_stalk` line -> `pass` reds M2 and M3 (0 of 57). Open question for the owner,
not changed: a press on a POI head drawn on top of a settlement pin selects the settlement (the anchor rule), not what is seen.

### Probe and tile-test gaps closed (2026-12-20)

Four coverage gaps the verifier found in the stale-probe and tile-seam fixes, closed in tests and probes only (no app code changed); each
mutant run alone. (1) `_fanring_probe` leg M2: the overlay's own `_draw_fan_leaders` run on a probe canvas with no heads (the in-situ stalk
check cannot see a stalk, the pins cover it), ink at the middle of every lifted POI's stalk (1 of 1, 4 of 4, 8 of 8, 16 of 16); mutant
`PinMarker.draw_stalk(... poi_a ...)` in `map_overlay.gd` replaced by `pass` reds M2 5 and M 12 (0 of 1, 0 of 8) and nothing else; desktop
and phone green (96 checks). (2) `_declutter_probe` X6b: every real landmark is floored at any export width (floor and law scale together),
so the size-law branch is reached with a synthetic 40 units (law 58.6 px against a floor of 31.1 px desktop, 27.3 phone); mutant
`PIN_SCALE_REF_PX` 1400 -> 1500 reds X6b alone (54.693 against 58.600), desktop and phone green. (3) B1's window fraction is left as the
ceiling it is, the reason stated in the probe: `DECLUTTER_SPACING` 1.5 -> 1.2 reds B1's places cap, C6 and X1 (four checks). (4)
`golden_parity_tile_biome.rs`: the coast band has its own bar (`COAST_SEAM_BAR` 3.6 against 3.09 alone and 2.75 with every band on, about 16 %
margin; the 2 x spread bar would have allowed 8.6) and a coast-only test; halo forced to 0 now reds the coast-only seam at 3.93 where the
2 x bar stayed green. The river band's 0.000 was a saturated band: the 10-cell fixture's flow is above the river threshold everywhere and a
3-cell tile sits inside the bank band. New `adjacent_tiles_agree_with_a_sparse_river_net` on a 64-cell world with a sparse net and 20-cell
tiles (seam 0.507, bar `RIVER_SEAM_BAR` 0.6, a control that the band moves 2298 bytes); mutant (the tile's river flow sampled without
`bounds.x`) reds it at 0.75. **Not caught, stated:** zeroing the halo ring of the river flow leaves the seam at 0.528, because the halo shifts
the river distance by 2 px at 0.42 cells per px, under a level; the coast bar guards the halo.

### Stale probes fixed (2026-12-20)

Four probe reds the verifier of 2026-12-20 judged stale, each confirmed and fixed in the probe (no app script changed), run windowed on
desktop and phone (`--vp 1080x2340 --force-touch --density 2.8125`), all green after. `_declutter_probe` B1's window bar is now a fraction of
the candidate places in view (`VIEW_FRACTION_MAX` 0.6, a labelled judgement; seed 1200 reads 0.29 desktop and 0.41 phone) and no longer a count
that went stale as the world grew; X6 holds an export landmark head to the screen's pin law with LITERALS (`units * rect_w / 1400`, floor 9 px x
gain x (1 + 0.12 rank)) over 60 landmarks, all of which reach the floored branch at 2048 px. `_labelroles_probe` expects only Weight dashed and a
"Font, colour and case: Label manager" pointer (case-insensitive: the phone upper-cases it), Font family and Case no longer dashed (LM-3).
`_fanring_probe` M 20 did not reproduce here (green at six window sizes and both forms); the check was found vacuous: with `PinMarker.draw_stalk`
switched off it stayed green on M 5 to 20, because a fan leaves no point on a stalk clear of the heads' dark outlines, which is also why two of
its four points could turn on antialiasing. It now walks 31 fractions per stalk and needs three in four uncovered points inked, and a new leg S
draws one `draw_stalk` on a blank canvas (ink at mid-stalk, none at lift 0), which is what pins the stalk. Mutants, each run alone, each red:
`_landmark_pin_r` returning `_landmark_radius` (X6), `DECLUTTER_SPACING` 1.5 to 0.3 (B1 window 0.69 on the phone), the dashed Case row put back
and the pointer button renamed and the Weight row renamed (`_labelroles`), `draw_stalk` switched off (leg S only). Two judgements: the 0.6 bar and
the 3/4 ink bar. The overlay-level stalk call (`map_overlay.gd`'s leader pass) is still not pinned by any pixel check; leg S covers the primitive only.

### Probes red on main, diagnosed (2026-12-06)

The two `OUTSTANDING_WORK.md` rows ("Probes red before `c2728c07`", the `_declutter_probe` row) and the list `60788c1d` called
already red, each run windowed on the forms it targets and decided at the symbols (`_coachtip`, `_pc9menus`, `_declutter`,
`_fanring`, `_townpins`, `_ctxpicks`, `_ctxbroker`, `_ctxcard`, `_ctxphone`, `_cl11`, `_edfc`; all green after, on desktop,
tablet and phone where each applies; `_edfc` NTI on the phone was fixed later the same day, see the next entry).
**Two product faults, the rest stale probes.** (1) `shell/app.gd::_input` (the sticky
ring's press guard, 2026-11-17) replaced `DccShell._input` without `super._input(event)`: for 19 days a map press no longer
closed a floating dock (Ruling DU Q8) and a tap no longer dismissed the first-run coach tips (`_coachtip` L1); the call is back,
and the mutant "super becomes pass" turns L1 red. (2) `WorldGen::way_pick` measured a generated way's stored polyline, but with
`civ.bank_sites` on the map draws it half a cell south-east with its ends carried onto towns (`route_drawn`), so a press exactly
on a drawn road's vertex read 0.25 cell off (`_ctxpicks` WY), past the pick's 6 px reach from x16; it now picks the drawn curve,
behind a bounding-box pre-filter (a pick took 5.1 ms, 45 ms with every way's curve built, 5 to 7 ms now at 238 ways: one debug
run on seed 1200); the mutant keeping the stored polyline turns WY red. **Stale probes**, each with its cause cited in the file: the
settlement marker stands at `_settle_pos` (Ruling HG), not the cell centre (`_declutter` B7, C1, C6, X1, X2; `_townpins` P1, P4;
`_ctxphone` STL); the card rows of Ruling IK IA-5 (`052fba23`: Select culture, Political history, Start conflict) and the
settlement card's scroll bar (`_ctxbroker` A and B, `_ctxcard` A, B and C); line picks list after every marker (`60788c1d`,
`_ctxbroker` G); a hand label is pressed at the box it draws, Ruling IT item 2 (`_ctxbroker` G); the trail rows exist on no tablet
(`_pc9menus` at 1280x800); B1's caps were set on 484 landmarks, the world carries 547 (`_declutter` tablet and phone, 3 % headroom);
too few clear spots with 547 landmarks (`_fanring` M, `_cl11` A4 C7 E1 E4, `_edfc` ST) or a lattice scan that ran tens of
minutes (`_ctxcard` FU, `_ctxphone` FR: the data test now runs before `hits_at`); a masked sample under a pin (`_ctxpicks` RV);
seed 2 no longer leaves unclaimed land, seed 99 does (`_ctxcard`, `_ctxphone`); the phone's domain chip over the map's top
(`_edfc` LB, TC). `_pc9menus` now refuses `--headless`. `cargo test --workspace` on the rebased tree: 10 259 passed, 0 failed, 301 suites.

### Windowed probes' exit-time crash (exit 139) fixed (2026-12-06)

The `OUTSTANDING_WORK.md` row "Windowed probes exit 139 at teardown". **Cause: a detached background thread still running
this library's code when Godot unmapped it.** `bank_site.rs::market_job_start` (the markers' table; an open of a saved world
starts it), `bank_points_marker` (the bank-points table) and `ef9_bridge.rs::ef9_boost_poll` each start a thread that the
`WorldGen` owns or listens to; a `quit` within about a second of an open frees the `WorldGen`, the thread runs on, and the
process dies after the probe printed its verdict. Reproduced on `_edfc_probe` (desktop 1600x1000: 139 twice, the log's last
engine lines are `markers job: table`) and `_ctxbroker_probe` (139); a bare scene exits 0 on the same build and `_gsw_probe` exited 0 in its one run
runs here although the row listed it (a job in flight at `quit` is a matter of timing). The same `_edfc` run with an 8 s wait before `quit` exits by its own verdict, not 139. This is the exit
crash `lod_worker::shutdown_pool` already closed for the LOD tile pool (2026-09-28); the three job threads were the
uncovered ones. **Fix:** `lod_worker::spawn_tracked` counts each such thread and `lod_worker::shutdown_jobs`, called from
`on_stage_deinit` beside `shutdown_pool`, waits for the count to reach zero (bounded at 120 s, then 50 ms for the thread's
last instructions). The three sites use it; behaviour is otherwise unchanged. Regression: the unit test
`shutdown_jobs_waits_for_a_detached_job` (a 300 ms job whose handle is dropped must have finished when `shutdown_jobs`
returns; an empty `shutdown_jobs` turns it red), and the windowed probes above exit by their own verdict (`_edfc`, `_ctxbroker`
exit 1 in a scratch copy of the tree, for checks unrelated to this; the pre-fix dll on the same run exits 139). Not covered,
and not seen to crash: the generation watchdog (`gen_watch`) and the export threads, which end with their own guards, and
rayon's global pool, which is only used synchronously. `cargo test --workspace --no-fail-fast -j 4` on the rebased tree: 301 suites, 10 273 passed, 0 failed, 218 ignored.

### `_edfc` NTI fixture and the UI copy pass's fifth round (2026-12-06)

- **`_edfc_probe.gd` NTI (the phone's "the icon is pickable") is green in the full run.** Cause, found by dumping the raw
  picks: the icon landed on the same cell as the "Note label" (the picks listed `label 2` and `icon 1` at one anchor, so the
  label, listed first, won). The probe chose the icon's spot with `_empty_spot(a, 150.0)` against `a`, a host position from
  the view the two spots were chosen in; the label pick, the phone sheet and the NTD step had moved the view since, so the
  stale `a` mapped to a different cell. Not a shell fault, and not "no strict spot": `_leg_note` now re-centres on (128, 96)
  first and asserts the icon's cell is not the label's (`NTI the icon's cell is not the Note label's`). Full probe, windowed, `RESULT: PASS`: desktop 1600x900 (153 checks),
  tablet 1600x1000 `--force-touch`, the size its header documents (183), phone 1080x2340 at density 2.8125 (185; was 1 of 175 red).
  At 1280x800 (tablet) and 393x852 (phone) other legs are red on `HEAD` too, unchanged by this fix (NTP's Note chip was one of
  the tablet's and is now green); that is an `OUTSTANDING_WORK.md` row. Mutants: dropping the re-centre turns the new cell
  check and NTI's pick red; restoring the old refusal text turns `_gsw_probe.gd` W red.
- **UI copy, fifth pass.** The user-visible developer wording the fourth pass left: 35 strings in `engine_bridge.gd`
  ("this build has no X", "binding", "rebuild the GDExtension", "predates Ruling BF", "see console" on generate, heightmap
  import and New world from selection), one in `viewport_host.gd` and `adjust_panel.gd` (the stack-adjust refusal), and the
  two whole-paragraph notes (`data_manager_window.gd` `CHECKS_GEOMETRY_NOTE`, `world_workspace.gd` Koppen gap). A missing
  feature reads "not available in this version of Cartalith". One probe pin re-pointed (`_gsw_probe.gd`, the template-source
  refusal while a world generates, which used to say the engine "predates Ruling BF"). Each changed `.gd` equals `HEAD`
  outside string literals (script, 6 of 6) and parses clean; before and after in
  `cartalith-native/docs/evidence/ui-copy-2026-10-26/COPY_CHANGES.md`, "Fifth pass".

### Landmark pins on one cell, the phone's chain, the card's name (2026-12-06)

The three rows Ruling IW's drive left. (1) The pin declutter (`map_overlay.gd::_declutter_set`, rule 3) never thins a
landmark by a kept landmark on its own CELL: a Monument on its Historic battlefield and a Pilgrimage site on the Temple or
Shrine it promotes are both drawn and tilt into Ruling FA's heart, each pickable; any other kept pin still thins them (a
city or capital 3-5 km away hides the whole cell at x4 on an 800 km world, by the ordinary rule; a Pilgrimage site always
stands among its towns, so it is drawn from x16, the Monument on an open field from x4). Pin size law unchanged. A press
on one pin of such a pair now lists that pin first (`hits_at` breaks an anchor tie by `PinMarker.rank_distance`), and a
river or way under a pin no longer comes before it (`hits_at` puts line picks after every marker, label and icon; the
phone's hold card on a Temple over a river was headed by the river). (2) The phone's hold card for a landmark leads with "Why it is here" (kind, class and the
cause as its detail line; `GlobalTools._landmark_rows`, `el.landmark_why`, phone only), which opens the right sheet's
Landmark section with the whole chain. (3) The context card, its Select list and the phone sheet name a landmark by its
link name (`ContextBroker.name_landmark_hits`), not `(unnamed) · landmark`. Drive `tools/raised_landmarks_drive.gd`
(R4-R6; the field now on the claimed cell farthest from any settlement or landmark); evidence
`cartalith-native/docs/evidence/landmark-pins-2026-12-06/`.
### Ruling IX: the coastal setback's three points (2026-12-06)

Evidence for all of it: `docs/evidence/coastal-setback-ix-2026-12-06/` (its `README.md` says how each piece was run).
`COASTAL_SETBACK_RESEARCH.md` section 9 has the tables.

- **Point 1 (a reason-free coastal market comes to the water): already built** as Ruling HS's `coast_market`
  (`cartalith_urban::setback`), which acts for every town whose box holds sea by the badge's 2 % test, badged or not.
  Re-measured on today's seed 483920 at 2 048 x 1 311: 42 of 72 coastal towns have their market at the water with no
  reason, 20 carry a recorded reason, and the census still lists 12 as "set back without a reason": 5 laid round
  their river's bank (one of them, #5, a badged hamlet whose coastal layout the housing guard refused) and 7 unbadged
  hamlets whose box holds under 2 % sea. Their markets stand 540 to 1 208 m from that sea, past the rule's 600 m cap
  for all but #101 (540 m). Nothing was built for it; whether a box under 2 % sea should count as coastal is
  `OUTSTANDING_WORK.md` 2b (c).
- **Point 2 (a sheltered shore takes half `H_SURGE`): built**, behind the hidden `urban_sheltered_surge`
  (`cartalith_civ::setback::SHELTERED_SURGE_SHARE` 0.5, `land_bits`; rules version 14). `H_SURGE` was swept at 4, 6
  and 8 m (`CS_H_SURGE`, a sweep-only override, removed): coastal records 20, 31 and 43 of 72 on seed 483920 and 3, 3
  and 3 of 5 on the owner's 532187; surge alone sets back 11, 22 and 34 of the 72 (15, 31 and 47 %), each to 82-121 m
  from its sea. The frames (`sweep_frames.png`, opened) show the same low shore for towns that flip and towns that do
  not, and at 8 m a bare strip between #27 and its sea; 4 m gives the share the research's text expects (5-6 of 36),
  so the value stays **4 m**. The half band itself, at 4 m: one town's record gains the surge reason (#27, already
  set back 77 m for its cliff) and no market moves in either world. 14 named mutants killed.
- **Point 3 (at 384 the river rule acts only where the walk finds a terrace): built**, behind the hidden
  `urban_coarse_terrace` (`cartalith_urban::setback::river_market`, `SetbackCtx::coarse_walk`; rules version 15,
  its housing guard tightened in version 17, below). On
  seeds 483920, 912345, 246371 and 83744 at 384 x 288: 621 river towns record floodplain, 64 walk to a terrace (21, 9,
  22 and 12; all hamlets; 197 to 1 100 m from the river's centreline as recorded, the walk itself capped at 500 m), the
  guard refuses 5, and the other 552 still read "no terrace in reach". Town census (`_towncensus_probe.gd`, switch off
  against on): housed p10 93.5 to 95.0, 92.3 to 93.5, 92.3 to 93.5 and 93.5 to 93.5; towns losing their river,
  markers across from their market, and buildings, streets or walls over drawn water are each the same count in both
  arms. **The census exits 1 in both arms** for reds that are on `main` already: on 912345 hamlet #107 (181,34) lays
  out no town and capital #7 (228,124) has one wall run over the drawn sea; on 83744 one wall run stands over the drawn
  river (`OUTSTANDING_WORK.md`, Towns). 16 named mutants killed.
- **A coarse coast is "no reading" and Inspect says so.** `Town::coast_unread` (`setback::coast_no_reading`) and the
  record's phrase reach the layout dictionary (`urban_bridge::layout_dict`: `setback`, `coast_unread`), and the City
  layout section of Inspect shows them under the plan (`right_dock.gd::_build_setback_rows`: "Setback", "Reason",
  "Coast"). `tools/setback_inspect_drive.gd` reads the rows back from the live tree on desktop, tablet and phone
  (22 checks each; the mutant that skips the rows turns it red). A frozen town shows none (its row carries no record).
- **CS-3, the landing: built**, behind the hidden `urban_landing` (rules version 16). `Town::landing`
  (`cartalith_urban::setback::Landing`) is where the town's path from its market reaches the water: the coastal
  rule's harbour street end, or a set-back river town's landing lane end, with the straight distance and the walk in
  minutes (`walk_minutes`, Tobler's function over the in-box heights). Inspect shows "Landing: 279 m, 3 min on
  foot". A coastal-rule town with **no harbour works** also gets a hard (`lay_hard`: a `landing` detail to the shore
  the map draws, one to three `boathouse` details), drawn by `UrbanLayoutDraw._draw_landings` on the map and in the
  City Viewer. **A finding:** on seeds 483920, 912345, 246371, 83744 and the owner's 532187 at 2 048 x 1 311 every
  coastal-rule town has harbour works (413 landings, 0 hards), so the hard is laid for none of them; it is pinned by
  the fourteenth fixture (a quay-less hamlet whose hard ends on the drawn shore) and drawn on a plate in the real
  shell (`tools/landing_draw_drive.gd`, 6 checks on desktop, tablet and phone, mutant red). Landings: 115 on 483920
  (59 coastal, 56 river), walk at most 6.1 minutes; 14 on the owner's world, at most 10.6 minutes. With the switch on
  no market, house or street differs (0 of 245, 0 of 43, 0 of 236 at 384). 31 + 6 named mutants killed.
- **CS-5, the record and the census restated.** A coastal record whose market a later rule moved (the ring search
  to the roads' bank) now names where the market stands (`setback::moved_record`, reason "its roads' bank"): the
  owner's #21 read "set back 121 m" with its market 420 m from the drawn sea and now reads "set back 407 m (storm
  surge, its roads' bank)". `cs0_hazard_census` prints the landings, the longest walk, B-FK1 counted with harbour
  works and a hard's end, and the unreasoned set-backs split at the 600 m cap. Final build, 2 048 x 1 311: on 483920
  B-FK1 3 of 15 badged harbours over 23 m (5 by streets and buildings alone; the harbour works themselves stand over
  23 m from the drawn sea in 10 of 15, the raster-to-drawn-shore offset), B-FK2 0, unreasoned 12 (11 past the cap);
  on the owner's world B-FK1 2 of 5, B-FK2 1 (#5, whose "sea" is the estuary the map draws as river), unreasoned 0.
- **The town census** (`_towncensus_probe.gd`; every Ruling IX switch off against all on, and the on arm again on
  the final build with the same summary and gate lines): at 2 048 x 1 536 (483920) housed p10 98.8 and 98.8, at the owner's world 98.3 and 98.3, and every gate
  count equal in both arms. Both arms exit 1 for reds that are `main`'s: two ungated wall runs over the drawn river
  (483920), one wall run over the drawn river (#35) and hamlet #26 housing 20 % of its switch-off layout (owner's
  world). Filed in `OUTSTANDING_WORK.md` (Towns). The gates and bars above were measured on the tree at `c2579124`,
  before `main` turned karst and carve on for new worlds (GF-9, `7b091d22`), which makes other worlds.
- **After the rebase onto `main`'s GF-9 worlds: a tighter guard on coarse grids, and the re-measure.** On the new
  seed 483920 at 384 the walk took housed p10 from 95.0 to 92.3 % (three of 17 walked hamlets housed less, one of them
  the p10 town), past research 3.7's one point. So on a coarse grid a set-back layout is now kept only where it houses
  at least as many as the layout without the rule (`cartalith_urban::setback::housing_keep`: 1.0 there, 0.9 on a fine
  grid as before; rules version 17). With it: 14 walk, 4 are refused, no town houses less than with the walk off, and
  p10 reads 95.0. Town census on the new worlds, every Ruling IX switch off against all on: housed p10 95.0 and 95.0
  (483920), 91.0 and 92.3 (83744), 84.5 and 84.5 (912345), 89.8 and 91.0 (246371) at 384, and 100.0 and 100.0 at
  2 048 x 1 536 (483920); every other gate count equal in both arms. Hazard census, 483920 at 2 048 x 1 311: 66
  coastal towns, 17 recorded, B-FK2 0, B-FK1 restated 2 of 10, unreasoned 11 (9 past the cap), 103 landings, 0 hards,
  longest walk 6.0 minutes. The reds both arms share on these worlds are in `OUTSTANDING_WORK.md` (Towns). The twelve
  ignored `fh_r2_baseline` and `g1_baseline` tests pass on the rebased tree in release (0 pins moved). `cargo test
  --workspace`: 10 255 passed, 0 failed, on the final tree. 4 more named mutants killed.
- **Ruling HU's three edge cases** (`OUTSTANDING_WORK.md` 2a): their towns are other settlements on today's worlds.
  (c) a press at the drawn point finds 83744 #3 and #85 at 384 (closed); (d) 83744's housed p10 is 93.5 % against
  HN's 91.0 (closed); (b) the town with no ferry landing pair was not re-traced and stays open.

### Ruling IU item 4: scoria cones whose floor exceeds 5 km are not stamped (2026-12-05)

`volc.cinder_floor_cull` (hidden; on in `params::defaults`, off in `WorldParams::defaults` and for a save without the key; inert
without `volc.morphometry` and `volc.cinder_grid_law`). `cartalith_terrain::cinder_floor_culled(cell_km)` is `2.5 x cell_km > 5`
(`CINDER_CULL_FLOOR_KM`); `place_sized_volcano` sets `bare` for a scoria cone under the grid law and `stamp_one_volcano` then records the
table row and returns: no height, no `volcanic_field` claim, no trace winner. The row (so the pin, mark and `VolcanoIndex` colour) and every RNG
draw are as before. Measured on 71077345 on the tree after GF-9 (`docs/evidence/cinder-cull-iu4-2026-12-05/`): 800 km and 3 000 km are
byte-identical between arms (floors 0.98 and 3.66 km); at 40 075 km (19.6 km a cell, floor 48.9 km) all 15 scoria cones are culled, the whole
volcano table is identical, `volcanic_field` differs only inside scoria discs, and the height field differs by a median 0.000 m (p90 0.017 m,
max 2 365 m at a culled cone). Frames at fit and x4 opened: no visible change at fit, a few pixels at the vent at x4. Mutants red: the
`cinder_floor_cull &&` gate, the 5.0 constant (to 12.0), `>` to `>=`.

**Pins.** On the tree after `7b091d22` with the switch forced off all 12 ignored `fh_r2_baseline` and `g1_baseline` tests held on the old pins;
with it on, 20 of 20 rows of each table moved (these worlds' grids are coarse enough to bind the cull at 800 km; roster and governments on none)
and are re-recorded with each old value in the row's comment, plus `ea0`'s pins: standing verdicts (142, 12, 136) to (132, 14, 144), `eco_above_one`
114 to 113, the industrial standing verdict (252, 0, 38) to (249, 0, 41) and the six ag-tech sweep hashes (every ordered count still 290). Two lib
tests were restated: `the_live_classification_equals_a_civ_pass_at_the_new_level` now hands the live side the volcano table as `keep` (the civ pass
already did), and `recovery_keeps_every_road_on_the_settlements_it_joined`'s seed search kept the cull off until the road fix below (2026-12-06)
restored it to the app's defaults. JS goldens untouched.

Road fix found by the cull, no switch (merged-road pipeline only, like `join_cut_end`): a network node whose road edges all run
inside a busier edge's path (every cell claimed, so each emits only a hidden way) was served by that trunk alone, and the trunk's
smoothing (`civ_smooth_path`, RDP at 1.5 cells, pin up to half a cell diagonal off its cell centre) could draw it past the node:
256 x 192 seed 2's hamlet Ushabedsar 1.58 cells from the drawn road (phase II recovery, and phase 0 without villages), seed 6's
Hurnvragkragcairn 1.53 (phases I and II). `consolidate_ways` now inserts each node's pin as a vertex into the trunk that first claimed
its cell (`pin_node_onto_trunk`) unless that trunk already passes through it; inserting only past 1.5 cells left seed 6 missed,
since the renderer's re-spline bows a line off its segments. Survey (`params::defaults`, cull on and off, villages on and off, phases
0-II, polyline distance from every road-edge settlement to the drawn ways as `way_render_polyline` draws them): before, the two
settlements above (7 of the 144 runs) at 256 x 192, all with the cull on; none with it off, and none at 384 x 288 or 512 x 384 either
way, so the mechanism is generic but was only seen on cull-moved coarse worlds; after, 0 at all three sizes, seeds 1-12. The
test's seed search uses the app's defaults again. Mutants red: the call dropped (`recovery_keeps_every_road_on_the_settlements_it_joined`),
the on-line guard widened to 1.5 cells (`pin_node_onto_trunk_tests`). The reference's consolidation is untouched; JS goldens untouched.

### GF-9: karst and carve on for new worlds; B1′ and B2′ measured (2026-12-05, Ruling IU items 1 and 2)

- `params::defaults()` sets `geology_karst` and `geology_carve` on (processes off); `WorldParams::defaults` and saves
  without the key keep them off; both added to `params::NOT_OFFERED`. A New World on an older save restores them
  (`restore_new_world_rules`). Engine, civ and erosion comments that said "the app ships karst off" corrected.
- **Attribution:** on `565b83b4` (both off) every pin held (`fh_r2_baseline`, `g1_baseline`, knowledge fixtures). With
  both on, re-recorded with old values beside: `AT_CURRENT` 20 of 20 rows (relations, belief, urban; roster none),
  `G1_0` manpower 20 of 20 (governments none), EA-0 (standing 135/15/140 → 142/12/136, E > 1 115 → 114, six sweep
  hashes, industrial standing 246/1/43 → 252/0/38, industrial mobilization 289/1/0 → 290/0/0, capped 15 → 12), the
  three knowledge fixtures. JS goldens untouched.
- **Effect** (`tests/render_it/gf9_karst_carve.rs`, seed 810621 at 40 075 km and 71077345 at 800 km): B8 holds on both (ocean
  on paths 0; lake share +0.43 pp at most; 1-3-cell lakes 1.07 x at most); karst moves 7 586 and 2 998 river path
  cells; the 800 km world goes from 51 to 55 lake bodies (16 578 → 19 475 lake cells); the carve changes no cell at
  40 075 km and 737 at 800 km. Frames at x1, x4, x16 opened: lakes merge or shift and rivers re-route; the karst
  depressions themselves are not legible as pits in the render, and the carve shows no visible change at x16.
- **B1′/B2′** (the relief-change term is now in `gf0_geology_harness.rs`: `b1_prime`, printed by `gf2_arms`; test
  `b1_prime_reads_only_what_the_treatment_moved`, mutant reading the treatment alone red): five seeds at 800 km on
  today's world, B1′ ρ 0.023-0.114 (bar 0.15; fails 5 of 5; permuted |ρ| ≤ 0.0008); B2′ not measurable on 5 of 5
  (9-76 weak cells off the edifices; with them in, t ÷ c 0.993-1.009). **Ruling IY item 5 (2026-12-06): the processes are judged by B1′ alone; B2′ is informational, not a bar** (the `gf2_arms` verdict line says so; no behaviour change). Processes stay off. B8 passes.
- Harness replay arms (`app_params_world`) hold karst and carve off (the replay models neither); `gf2_arms` takes the
  app's values on `GF0_TODAY=1`. Numbers, tables and frames: `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IU";
  `docs/evidence/gf9-karst-carve-on-2026-12-05/`.
- Verified on the rebased tree (`c2579124` + this change): `cargo test --workspace --no-fail-fast -j 4`, 300 result
  lines, 10 166 passed, 0 failed, 217 ignored; the 12 ignored `fh_r2_baseline`/`g1_baseline` pins pass in release.

### Ruling IU items 6 to 8: export floor 32 px, "Pin icons", MIT OR Apache-2.0 (2026-12-05)

- **Export floor (item 6).** `map_overlay.gd::EXPORT_URBAN_MIN_BOX_PX` is 32.0 (was 75.0), read by `_urban_plan_update`, `_town_layer_zoom_reached`
  (the Ruling FC pin gate) and `export_urban_needs`; the comment cites the ruling and keeps the 75 as the reference crossfade's end. Measured through
  the real `ExportOverlay` copy on a generated 1 200 km world (seed 9137, 384x288, desktop 1600x900, `tools/iu3_export_urban_drive.gd`): the 1.7 km
  site box is 5.8, 11.6, 23.2, 34.8 and 46.4 px at 4096, 8192, 16384, 24576 and 32768 px wide, and the engine is asked for plans for 0, 0, 0, 9
  and 9 towns. So a 1 200 km world gets plans from about 22 600 px wide (the 32K export; 16K stays pins and names), where 75 gave none at any
  width. The 32768 frame draws the picked town as a plan (walls, plaza, field, road: `plan_32768_view.png`) and the 16384 frame of the same ground
  keeps its pin and name (`pin_16384.png`). Mutants: 75.0 asks for no plan at 24576 or 32768 (red), 16.0 asks for plans at 16384 (red), each by the
  drive's own literal checks (they ran on the drive's first version, whose only other failure was a too-high ink floor, since set to 500). Evidence
  `docs/evidence/ruling-iu-items-6-8-2026-12-05/`. `_citylook1_probe.gd`'s comment updated; no probe pinned the 75 as a value, and the older export probes
  were not re-run. At 16K (23 px) a town stays a pin, by the owner's 32.
- **"Pin icons" (item 7).** The `poi` family reads "Pin icons" in `asset_library_window.gd::FAMILIES` (so the Assets ▸ Icon families rows and the
  library rail follow), `pack_report.rs::family_title`, CARTO's Icon tool family list (`cartography_workspace.gd::ICON_FAMILIES`), the right dock's
  `_icon_family_label`, and the two sentences naming it (`command_index.gd`, `landmark_types_window.gd`). Keys, ids and saved names are unchanged
  (`poi`, `PI`); "Pins" is the tool and the Custom pin set `Pins`. Real input on the real shell (`tools/iu3_pin_icons_drive.gd`, scratch APPDATA):
  desktop 1600x900 and phone 393x852 each read exactly one rail row "Pins" and one "Pin icons", and the Icon families list (popup on the desktop,
  MENU rows on the phone) reads "Pin icons"; on the phone both rows are in the scrolled list's view in the frame. Mutant: the title put back to "Pins"
  fails four checks. `tools/ia7_dump_diff.py`'s `RENAMED` row is the older IA-6 dump comparison and is left as history. Not driven: CARTO's Icon tool
  family list and the right dock's icon card line (a one-word label each).
- **Licence (item 8).** `LICENSE-APACHE` (the Apache License 2.0 text) beside `LICENSE` (MIT); `license = "MIT OR Apache-2.0"` was already the workspace
  value every crate inherits; `README.md` gained a Licence section saying so; `PROVENANCE.md` gained "Third-party code", a table ready for
  RustGIS-derived files (none yet), and the Apache-2.0 notice rule.

### Ruling IT item 1: latitude-aware slope cell size measured, no-go (2026-12-05)

Measured before building, as the ruling asked; nothing built, no switch. On seed 810621 (2048 x 1024, 40 075 km) the raw
grid gradient anisotropy `mean|dz/dx| / mean|dz/dy|` on land is 1.04, 0.99, 0.97 and 1.43 at |latitude| 0-10, 40-50,
55-65 and 70-80: the generated terrain is isotropic in **grid cells**, not on the sphere (where it would read `cos(lat)`,
0.50 at 60 degrees). A temporary `1/cos(lat)` on the east-west step in `RenderCtx::shade` and the tile colouriser's
normals therefore manufactured an anisotropy (ratio 1.93 at 60 degrees, 5.6 at 75): frames at x4 and x16 near 48 and 63
degrees darken only north-south ranges' east flanks and streak the amplifier's grain north-south (frame texture ratio
1.08 -> 1.27 at 63 degrees, x16), and the polar rows hit the 0.01 floor. The app's geometry is planar
(`cartalith_spatial::measure`, the measure bar's "flat projection"), so the display slope stays on the isotropic
`sample_bridge::cell_m`. The 800 km region is exempt by construction (frames byte-identical). Harness, patch, log,
frames and the conclusion: `cartalith-native/docs/evidence/slope-cellsize-it-2026-12-05/`.

### Data manager: engine-less routes and the inert Locate button deleted (2026-12-01)

Three OUTSTANDING rows closed. Opened at their symbols first: `DataManagerWindow.ROUTES`, `_checks_locate`, `gen_watch.rs`.
- **The six `kind "gap"` routes are gone from `DataManagerWindow.ROUTES`** (Import ▸ Maps, External Sources, Connected Sources, Source
  Registry, Check Data, Repair / Normalize), with their `PANE_PURPOSE` rows, the Sources group (`GROUP_ORDER` is Import, Export,
  Validation; the bar subtitle says three) and the gap branches (disabled Run chip, gap receipt text, dimmed rail row). `File ▸ Import`
  lost its Maps row with them; `menus.gd::_add_route_rows` lost its `skip_gaps` argument. Route ids are `ROUTES` indices and are not
  pinnable (`command_index.gd::_is_dynamic_id`), so renumbering to 400-408 moves no pin. A `gap` kind can come back only with a new row.
- **The always-disabled Locate button is gone** (header cell, desktop/tablet cell and phone cell): every validation row is a
  definition with no coordinates, so there was nothing to centre on. `CHECKS_COLS` is six columns.
- **The logcat doc comments** in `gen_watch.rs` and `progress_bridge.rs` now say `adb logcat -v time | grep cartalith_godot`.
- Checked with `_dm10_probe.gd` windowed on desktop 1600x900, tablet 1280x800 (`--force-touch`) and phone 393x852 (`--force-touch`):
  OK on all three, frames opened (no Locate, no Sources group). Two literal mutants go red: a Locate chip put back in the desktop row
  (3 buttons found) and in the phone row, and a `val_check` gap row put back (`_dm10_probe` and `_storymenus_probe`). The probe had six
  stale checks from the copy pass (pure-check tooltip, asset-dash and coverage wording) and no phone handling; both fixed.
  `_datapane_probe.gd` desktop OK (pattern routes 12 -> 6). Already red before this change and still: `_storymenus_probe`'s Journey
  planner accelerator check, and `_datapane_probe`'s `Browse…` size on touch forms (44 against 24).

### New World's Settlements and Routes reuse Generate's civ layer (2026-12-01)

- **Why.** Measured on the OnePlus 6T (build v.26.12.01-001, a default New World region, auto-populate at its
  defaults, logcat): terrain stages 1-10 31.1 s, `absorb: compute_civilisation` 17.6 s, warm 6.7 s, main-thread
  `generation_finished` handlers 6.4 s, then the "generating roads…" busy step ran the whole civ pipeline twice more,
  about 18 s (`CivilizationWorkspace._populate_world_now`, `bridge.civ_populate`) and 11 s
  (`InfrastructureWorkspace._generate_roads`, `bridge.civ_auto_routes`), over a civ layer `WorldGen::absorb` had
  already computed on the same generate.
- **Identical first, then skipped.** Before any change, an engine-level measurement (`WorldGen` alone: generate, then
  `civ_populate`, then `civ_auto_routes`, hashing `get_settlements`, `get_roads`, `get_sea_routes`, `get_provinces`)
  gave equal digests at every step: seed 4242 at 192 and 1 024 cells, seeds 1 and 77 at 512. Desktop cost of the
  re-run that is now skipped: 0.82 s + 0.56 s at 512 (generate 3.3 s), 3.68 s + 1.94 s at 1 024 (generate 6.2 s).
- **What changed.** `auto_populate.gd`: with `REUSE_GENERATED_CIV` (true), the Settlements and Routes passes keep the
  layer Generate made and do only what their handlers do around the engine call (mark the world unsaved, refresh the
  civ views and the ways); their rows carry `"reused": true`. `run` is called only straight after a successful Create
  (`NewWorldDialog._on_created_world`), so nothing can have edited the civ layer in between. Landmarks and Names still
  run. No engine change, no switch: the product is byte-identical, only the wait goes.
- **Proof.** `_autopopulate_probe.gd` `full` leg compares Create with all four on against a terrain-only Create plus
  `civ_populate`, `civ_auto_routes`, `landmark_run` and the labels pass by hand (digests of settlements, ways, provinces,
  landmarks, labels and `edit_state_digest`), and now checks both rows say reused: desktop 1280x900 and phone 1080x2340 (touch) `--legs plan,full` 22 / 0 each, and every leg (plan, form, full, off, master) on desktop 82 / 0; in the log the all-on Create runs the civ pipeline once (absorb) where the by-hand sequence runs it three times. Mutant `REUSE_GENERATED_CIV := false`: every digest still equal (the re-run is identical), the reused check fails, 21 / 1. The probe's Create also now marks the throwaway world saved first: since the unsaved-work question on Create (`confirm_unsaved_world`) its second Create waited forever. Run on the release DLL built from `809a30ee` (no crate changed since). `cargo test --workspace --no-fail-fast -j 4` after rebasing onto GF-9 `85e480fe` (this change touches no Rust): 298 result lines, 10 029 passed, 0 failed, 215 ignored.
- **Logcat command corrected.** STATUS, OUTSTANDING and MISTAKES said `adb logcat -s cartalith-gen`; on a device the
  tags are module paths (`cartalith_godot::gen_watch`, `cartalith_godot::progress_bridge`, `cartalith_godot::bank_site`).
  Read with `adb logcat -v time | grep cartalith_godot` (`MISTAKES.md` preflight row). The Rust doc comments are routed.

### GF-9: karst and carve decoupled from the processes, B1/B2 restated (2026-12-01, Ruling IR items 3-4)

- `geology_karst` and `geology_carve` act whenever the world has a rock column, no longer only with
  `geology_processes` (`RockContext::karst`, `RockContext::runoff`, `RockContext::carve_widths`; `KarstView::for_world`
  follows). Both stay off in `params::defaults()`: default worlds byte-identical (workspace pins and goldens green).
  Tests `geology_gf5.rs` / `geology_gf6.rs` `with_the_processes_off_the_*_switch_still_acts_*`; mutant restoring the
  gate turns each red. **Measured processes-off on the five seeds (2048 x 1311, 800 km): karst passes B5 and B8 on 5
  of 5, carve passes B8 on 5 of 5** (weak-rock carved cells grow on 1 of 5; they shrink less than strong rock on all
  five). Not switched on: the owner's call. The restated B1′ (the only bar since Ruling IY item 5; B1′ fails 5 of 5 on the 2026-12-05 readings, B2′ informational): `GEOLOGY_FIRST_SCOPE.md` §7 "GF-9 after Ruling IR".

### The colour texture's inputs warmed on an open's worker (2026-12-01)

- **The 2.1 s split by cause** (temporary timers, removed: each `world_loaded` handler timed in turn, and steps inside
  `build_color_texture`; seed 123, 40 075 km at 2048 x 1024, release extension, single runs with nothing else running).
  In the real shell `ViewportHost.refresh` took 1 850 of the handlers' 2 039 ms on the desktop (1 846 of 2 029 on the
  phone); `CivilizationWorkspace._on_world_changed` about 100 ms, `CartographyWorkspace` about 45 ms, the rest under
  25 ms each. Inside it the open's first `build_color_texture` (`tools/hang_repro.gd`, 1 669 ms): the drawn water 253,
  the valley shading 34, delta fans 24, the river network and its colour field (with the river field texture) 521, the
  RR-3/RR-4 detail field 430, the volcano index 201, the render and upload 206. After a generate the same call took
  502 ms, because `warm_render_caches` had built the first five on the generation worker; an open warmed none of them.
- **What moved.** `WorldGen.warm_open_caches` (`bank_site.rs`), on `EngineBridge.load_save_warmed`'s worker, now runs a
  generate's warm after the town origins: `warm_render_caches`' body is `warm_render_inputs(markers)`, and an open
  passes `false`, leaving out the markers' table (an open builds it on its own job after `world_loaded`, never on the
  main thread; with it the warm took 3.3-4.4 s and the open 5.3 s). Logged (logcat: `adb logcat -v time | grep cartalith_godot`) in the "open warm"
  run, as the `warm:` steps. No shell change.
- **Same answers.** `hang_repro.gd` (now also timing the open's `build_color_texture` and digesting its detail
  texture): every DIGEST line equal, base `801e29c9` against new, on seeds 123, 810621 and 4242 (boxes, colour and
  detail textures, roads; after the open the roads, colour and detail textures and boxes).
- **Main thread, before and after** (single runs). Headless, the open's first `build_color_texture` 1 669 / 1 965 /
  1 887 ms to 506 / 560 / 554 ms (seeds 123, 810621, 4242); the worker's warm 0.87-0.91 s to 2.0-2.3 s. In the real
  shell (seed 123, through `DccApp.open_project_busy`): the `world_loaded` handlers 2 039 to 853 ms on the desktop and
  2 029 to 879 ms on the phone (`ViewportHost.refresh` 1 850 to 694 ms); the longest frame while the open ran 2 154 to
  967 ms (desktop) and 2 359 to 1 217 ms (phone); the open itself 3 396 to 3 399 ms and 3 517 to 3 550 ms. What is left
  is OUTSTANDING's Performance row.
- **In the real shell** (`tools/main_thread_drive.gd`, desktop 1600 x 900 and phone): `RESULT PASS`, with a new check
  that the open's valley shading was built off the main thread (`valley_shade_stats().main_thread` false). Frames
  opened after the open: map, rivers, roads, markers and labels on the phone, and on the desktop from the first build
  of the change (the same warm plus the markers' table; the drive's desktop capture after the open did not save in
  three later runs, its checks all passing). Mutant: the warm line in `warm_open_caches` commented
  out, KILLED by that check (`main_thread: true`).
- **Tests.** `cargo test --workspace --no-fail-fast`: 298 result lines, 10 029 passed, 0 failed.

### An opened world warmed on a worker, as a generate is (2026-12-01)

- **What moved.** The shell's opens (`DccApp.open_project_busy`: both pickers, Recent worlds, Revert) go through `EngineBridge.load_save_warmed`: after `project_open` decoded the world, a worker runs `WorldGen.warm_open_caches` (`bank_site.rs`: the drawn river index, the town water and every settlement's town origin, i.e. `warm_town_origins`, into the caches the first live road read uses) while `generating` holds every caller off the engine and the busy overlay stays up; `world_loaded` waits on `open_warmed`. `load_save` itself is unchanged and synchronous (`_open_decode` + `_open_publish`, the probes' path); `busy_run` now awaits its work. Logged under `cartalith-gen` as the run `open warm`. No output moves, no section 7p switch, no golden touched.
- **Same answers.** `tools/hang_repro.gd` (release extension, 40 075 km at 2048 x 1024, GPU on), base `1fcaa9ec` against new: every DIGEST line equal on seeds 123, 810621 and 4242 (boxes, colour and detail textures, roads, and after the open the roads, texture and boxes).
- **Main thread, before and after** (this PC, single runs, a workspace `cargo test` compiling alongside). Headless, the open's first `get_roads_live`: 995 / 1 066 / 1 261 ms to 7 / 8 / 8 ms (seeds 123, 810621, 4242); the worker's warm takes 1.06 to 1.17 s instead. In the real shell (seed 123, desktop), the open's `world_loaded` handlers 2 758 ms to 2 124 ms and the longest frame while the open ran 3 304 ms to 2 247 ms; the colour texture in those handlers had been tracing the river network, which the warm now builds first. The rest of that frame (the colour texture and the handlers) is left: `OUTSTANDING_WORK.md`, Performance. Not measured on a handset.
- **In the real shell** (`tools/main_thread_drive.gd`, now opening through `open_project_busy`): desktop 1600 x 900 and phone 450 x 975 (touch), `RESULT PASS`: the warm built all 57 origins on the worker, and after the open the map's roads are the engine's exact ones (59, none pending), its town boxes are `urban_layout_boxes()` (26), every settlement is on the map with labels. Frames opened on both forms: map, roads, markers and labels. Mutant: the warm skipped in `load_save_warmed` (`if false and ...`) KILLED (`-1 origins warmed`).

### UI copy pass, fourth, and `DCC_SHELL_SPEC.md` §11.1 (2026-12-01)

Two OUTSTANDING rows closed, documentation and user-visible text only (no logic).
- **UI copy, fourth pass.** 174 string edits in 23 shell `.gd` files (plus two pinned literals in
  `_newworld_rules_probe.gd`) made plain: no section signs, ruling or backlog ids, document or crate names, "this build" or
  "binding" talk; a missing feature reads "not available in this version of Cartalith". Surfaces: the landmark context card
  (`right_dock.gd`), Data manager notes, Journey planner and Travel library tips, CIVIL, CARTO and WORLD workspace notes, New
  World, Place editor, menu tips, Name styles. Checked by a script that each changed `.gd` equals `HEAD` outside string
  literals (24 of 24) and that every old text occurs once, and by `godot --headless --check-only` on all 24 (clean). Not run:
  the windowed probes (strings only; one probe pin re-pointed). Left, with reasons: `engine_bridge.gd` and `viewport_host.gd`
  (held by another lane), the diagnostic report, the `view3d_*` and undo-group reasons, two whole-paragraph gap notes.
  Before and after: `cartalith-native/docs/evidence/ui-copy-2026-10-26/COPY_CHANGES.md`, "Fourth pass".
- **`DCC_SHELL_SPEC.md` §11.1.** The 50 code comments (21 files, method stated) that still cite a replaced canvas, each
  with a verdict: 18 parity rows (screens only `Cartalith DCC Shell.dc.html` draws: Open project, Select folder, the Asset
  library and Data manager windows), 15 history, 7 dead paths (`archive/design/`), 7 superseded by the mobile shell or the
  radius ruling, 3 already agreeing with the current canvas. A supersession note follows the spec's Reference mockup table.
  No code comment was edited.

### Ruling IQ items 1 and 2: the glacial snowline in metres, irregular gullies (2026-12-01)

Two hidden §7p generation switches, on for new worlds (`docs/evidence/gully-snowline-iq-2026-12-01/README.md`).
`passes.glacial_ela`: the glacial pass forms ice above the real-world equilibrium-line altitude for each row's
latitude, in metres (`cartalith_erosion::ela_m_at_latitude`: 4 500 m at the equator, 2 900 m at 46°, 0 m from 72°),
not 0.65 of the peak. On the owner's 40 075 km world the line falls from 5 413 m to 4.5-5 km in the tropics, so the
glaciated share of land grows from 2.4 % to 15 % by area (the belts are 5-8 km high across their width). The drawn
snow is by temperature and barely moves. `tect.orogen_gully_irregular`: where the 6-cell lattice clamp binds, each
gully point and each 3 x 3 block of points take their own spacing, turn and strength from the seed. The final-field
crest-spacing CV goes 0.508 to 0.529, and on the gully term alone 0.313 to 0.411. No byte moves on an 800 km world from
256 cells. Re-baselined (with both switches forced off every old pin held): `fh_r2_baseline` 17 of 20 rows, `G1_0` 20 of 20, the
EA-0 diagnostic and the knowledge fixtures. The drawn glacier layer and the glacial-feature landmark then still read
the share; Ruling JQ item 4 moved them ("Ruling JQ item 4", below).

### Ruling CO items 2 and 4: volcano gullies by kind built and left off; the radius floor measured (2026-12-01)

`docs/evidence/volcano-gullies-co2-2026-12-01/README.md`. **Item 2** is built behind the hidden `volc.gully_by_kind`
(off at both boundaries and for a save without the key; inert without `volc.morphometry`): `cartalith_terrain::Edifice::by_kind`
spaces flank gullies in km by kind (`gully_spacing_km`: strato 1.5, shield 6, cinder 0.3, labelled judgements),
fades them below 4 cells at mid-flank and by their converging spacing toward the summit, and cuts them only downward,
capped at 0.5 of the cone's height (`EDIFICE_GULLY_CONE_CAP`), from a bearing profile with a monotone meander, so on a
flat plane the gully term leaves 0 hollows (shipped law 529). On today's worlds (`tests/render_it/co2_volcano_gullies.rs`) the
hollows on edifices went 90/2328/556/92 -> 236/2325/261/72 on four 800 km seeds, and 71077345's big stratocone draws
straighter spokes at x4/x16, so it is **not switched on**; no app world and no pin moves (the switch is off). Twelve
literal mutants red (`gully_spacing_km` x3, the fade, the cap x3, the ramp, the meander, the 1.3 relief, the summit
fade, the engine wiring). **Item 4** (measure only, behaviour unchanged): at 40 075 km every scoria cone stands at the
2.5-cell cinder floor (48.9 km, H/W 0.009) and every stratocone and shield at the 2-cell floor (39.1 km, H/W 0.045).
Both owner questions with numbers are in `OUTSTANDING_WORK.md`.

### Volcano gullies by kind: the 71077345 hollows located and fixed; still off (2026-12-06)

`docs/evidence/volcano-gullies-co2-2026-12-06/README.md`. The by-kind law's extra hollows on 71077345 (90 -> 236) were
not the lump term (removed, 245): every one sat inside the summit zone the final pit fill never touches
(`edifice_pits::SUMMIT_T`, 0.4 of the recovered radius), 199 of them on the 157-cell stratocone's upper flank, where the
gullies ramped in from the rim (0.24). `cartalith_terrain::Edifice::add_at` now starts the capped gullies at
`max(rim, SUMMIT_T)`, ramp width unchanged. Hollows gully_off -> by_kind on the four 800 km seeds: 90 -> 83, 2423 -> 2400,
570 -> 235, 92 -> 59 (3 000 km 20 -> 14; 40 075 km 2 -> 2): the bar clears on every seed. The frames show the by-kind
stratocones less dissected than the shipped law (the big cone's fan weak at fit and x4), so **`volc.gully_by_kind`
stays off** at both boundaries; switching it on is an owner question in `OUTSTANDING_WORK.md`. The harness now splits
each hollow count by the fill's mask. New test `capped_gullies_begin_below_the_fill_summit_zone`; four literal mutants
killed. No pin moves.

### Queue 5a leftovers, touch census coverage and the landscape Stylus tester (2026-12-01)

Three OUTSTANDING rows closed, each with real input on the real shell and a named literal mutant (`tools/ia_leftovers_mutants.py`).
- **Shift+J is the Journey planner row's accelerator** (D-5, Ruling IK). `menus.gd::STORY_PLANNER_ACCEL` on Story > Journey planner,
  so it is rebindable and the Keyboard reference lists it; `shortcuts_dialog.gd::UNLISTED` lost its row, and `_on_story` keeps the old
  text-field guard. `app.gd::_unhandled_key_input` answers Shift+J on the PHONE only (its menu bar is a hidden model node where no
  accelerator fires; a second answer on the other forms would keep the old key alive after a rebind). Drive `tools/ia_leftovers_drive.gd`
  (L1), a real Shift+J press: desktop 1600x900 opens the planner window, tablet 1700x1000 swaps the view, a bare J opens nothing, and on
  those two forms the `app.gd` handler called directly does not answer; the phone (450x975 and the 1080x2340 host) answers through it.
  `_structmove_probe.gd` and `_vfy_batch0905_probe.gd` called that handler on the desktop; they were already red there since PC-8 (the
  desktop planner is a window), and their Shift+J step now goes through the viewport.
- **The icon card's Show settlement / Show landmark** (`global_tools.gd::_icon_source_rows`, found by the icon's `floori` cell as the dock's
  `_build_icon` finds it): only a GENERATED icon of the settlement or poi family whose source still stands has one; a hand-placed icon
  (stub bridge, since arming one needs an asset pack), a scatter icon or a vanished source has none. L2 selects the right settlement
  (31 at 197,133) and landmark (67) on seed 4242.
- **A bookmark star on the phone's selection sheet header** (`DccShell.right_dock_star`, `RightDock._refresh_sheet_star`): shown for a
  `ContextNote.BINDABLE` subject, hidden for a culture, 44 dp or more, a real tap bookmarks and a second removes it, the glyph follows
  (L3, both phone forms; the card's, the panel's and Edit's doors refresh it through `refresh_bookmark_star`).
- **Touch scroll census coverage.** `tools/shell_batch_b_census_drive.gd` now drives, with real touch drags: the Journey planner (a route
  committed through `commit_waypoints`, opened with `open_journey_planner_with_route`; the tablet's view swap and the phone's sheet and
  centre panel), every Context panel tab for a settlement (the three core tabs and each module that fits), World data, the Faction
  roster (faction 0) and the Place editor tab by tab, and four windows that need a world state it never built (two authored conflicts, a
  saved journey, a label for the undo history). Each such state starts `X:` and must measure something and hold 0 blocked. **Found and fixed:**
  on the tablet the planner's centre panel (stage list, inspector, matrix) was never arbitrated, because it is parented under the map's
  region and not a dock: 10 of 12 measured controls blocked (Button, CheckBox, OptionButton, SpinBox, plain rows). `DccShell._on_tablet_node_added`
  and `_run_tablet_dock_arbitrate` now include `JourneyPlannerView.center_panel()`; 2 of 2 pass after it. Tablet 0 failures (53 ok), phone
  450x975 0 failures, the 1080x2340 host 0 failures (the census read the form from the pixel width, so the host ran as a tablet; it now uses
  `DccTheme.is_phone()`). A control covered at its centre by another is named and skipped, not counted: the phone planner's centre panel and five of its
  SpinBoxes sit under the sheet, so the phone's planner centre measured 0. **Out of reach, not driven:** the native file pickers, the desktop
  planner window and the Context module windows (desktop-only, a pointer form), a window that needs a connected vault or a live assistant reply. The
  City Viewer has no tabs (one side column), covered by its existing state.
- **The landscape Stylus tester** (569 x 341 dp, `tools/stylus_landscape_drive.gd` through `vp_drive.py` at 1600x960 and 2.8125): the rows ran
  to 1568 of 960 px. Two causes: the readout rows are now a grid, two columns when the window is wider than 1.3 times its height (live, on
  `resized`), and the tester was left 127 x 0 dp after the full-screen window popped (`_ready` anchored it against the 560 x 600 default), which wrapped
  the column narrow and made the pen canvas a zero-height strip; `open_in_window` anchors it again after `phone_fit`. Now the worst row ends at 776 of 960 px, Reset and Close
  are at least 44 dp and a real tap on each works; the portrait host (1080x2340) is green.
- **Mutants, each KILLED against a green control:** the accelerator off, the handler on every form and on none, no icon rows, the wrong settlement, a
  hand icon given a row, the star hidden, shown for every kind, not toggling; the planner not arbitrated (tablet census: 12 measured, 10 blocked);
  one column; no re-anchor. Evidence: frames under `C:/cw/census_out` (planner, star on the sheet, landscape tester) were opened and read.

### Probes red before `e81da68d` (2026-12-01)

Four probes were red on origin/main; in each the SHELL was right and the probe stale, so only `.gd` probes changed (no shell, no Rust). Run windowed under a scratch APPDATA on desktop 1600x900, tablet 1280x800 and 1100x700, phone 393x852 and the 1080x2340 host (`--force-touch`).
- `_storymenus_probe`: Story > Journey planner is now `STORY_PLANNER_ACCEL` (Shift+J, D-5, `91776eb3`); the probe expected 0, and now also checks it rebindable and listed by the Keyboard reference. Found beneath it on touch and phone: the tablet's short bar is only below `DccTheme.TABLET_WHOLE_BAR_DP` (MS-7), so the tablet checks apply at `vw < 1180`; the short bar's World menu opens with File's WORLD band (IA-7, `menus.gd::_world`), so `TABLET_WORLD_HEAD` was stale; on the phone the Political and Note rows open the right sheet and the vault window (`app.open_context_tab`, `_phone_open_note`), not the docked Context panel.
- `_datapane_probe`: `data_manager_window.gd::_pattern_destination` withholds the `--ctl` (24) override on touch, so Browse... stands at the 44 tap floor; the probe now expects 24 on desktop and 44 on tablet and phone.
- `_structmove_probe` and `_vfy_batch0905_probe` (left red by `91776eb3`'s Shift+J step): beneath that, both predated PC-8, which opens the planner in its own window on the desktop (`app.planner_in_window()`), so nothing is armed or swapped there; each swap check carries its window-form equivalent. `_structmove_probe` also read a Nil rail button on the phone (no rail) and hung without quitting; the phone now goes through `_on_rail_node_pressed`.
- **Green** on desktop and tablet for all four; `_storymenus_probe` and `_datapane_probe` green on every form. The phone-only reds this left (`_structmove_probe` 2b, `_vfy_batch0905_probe` A2 and C states 2 and 3) are closed by "Phone pills are upper case" below.
- **Mutants, KILLED against green controls:** `STORY_PLANNER_ACCEL` set to 0 (`_storymenus_probe`, `_structmove_probe` on desktop and tablet, `_vfy_batch0905_probe`); the Browse override applied on touch (tablet), never applied (desktop), `PHONE_TAP_MIN` 30 (phone). The override applied on touch survives on the phone: a second floor (the phone's own walk) holds Browse at 44 there. No frames: the checks read the node tree and properties, no pixel claim is made.

### Phone pills are upper case: the "missing" phone actions were not missing (2026-12-01)

The phone does offer `Bake ALL levels & finalize` (`world_workspace.gd::_build_finalize`, built on every form into the Generate category's foot, which is the phone sheet's body since Ruling EH item 1) and the vault window's `Generate local` / `Regenerate local` / `Generate local again` (`vault_window.gd::_build_snapshots`). No shell change: `DccShell.phone_fit()` hands every `DccWidgets.action()` button to `DccWidgets.phone_pill()`, which sets `b.text = b.text.to_upper()` (the phone canvas's own rule, `design/Cartalith Android Phone.dc.html`), so the phone draws `BAKE ALL LEVELS & FINALIZE` and a mixed-case search found nothing. Found by dumping the phone's tree after generate (the button was there, `vis=false` only because the sheet sits at its half detent and the dock is scrolled).
- **Probes** (`.gd` only): `_structmove_probe` 2b, `_vfy_batch0905_probe` A2 and C states 2 and 3, and `_vaultgone_probe` (red the same way on the phone, six checks; not on the old row) now expect the upper-case literal on the phone through `_form()` (`_exact()` in `_vaultgone_probe`); desktop and tablet keep the mixed-case literal.
- **Reachability by touch**, new `_phonebake_probe` (phone only): real `ScreenTouch`/`ScreenDrag` plus the emulated mouse into the `--vp` host `SubViewport`. WORLD: tap the domain tab, drag the dock to the pill (3 drags at 393x852), 48 px against a 43 px floor (126 px against 114 at 1080x2340, density 2.8125), tap it with bake depth 0, the world finalizes ("Baked 1 ... 1 chunk"), UN-FINALIZE replaces it. Vault: the pill sits two folds down (`More`, then `Map snapshot`, which closes again on every rebuild), both opened by taps; tap `GENERATE LOCAL`, the PNG appears under `.cartalith/maps`, the pill reads `REGENERATE LOCAL`, delete the PNG, it reads `GENERATE LOCAL AGAIN`; each at the 44 dp floor, measured on `get_screen_transform()` (the vault window is an embedded `Window` with a content scale, so `get_global_rect()` is not a click position). 29 checks pass on both hosts; frames opened (`bake_reached`, `bake_done`, `vault_regen`).
- **Green:** `_structmove_probe`, `_vfy_batch0905_probe` on desktop 1600x900, tablet 1280x800, phone 393x852 and the 1080x2340 host; `_vaultgone_probe` on all four; `_phonebake_probe` on both phone hosts. **Mutants, KILLED against those green controls:** Finalize foot not built (`_build_generate_foot` body `pass`, 2 red), `_on_bake_all` returning at once (3 red), `H_PHONE_PILL` and `PHONE_TAP_MIN` both 20 (5 red), `_form()` returning its argument (`_structmove_probe` 1 red, `_vfy_batch0905_probe` 4 red); `_vaultgone_probe` was red (6) before its fix. **Survivor:** `H_PHONE_PILL` 30 alone survives, because `phone_fit()`'s 44 dp floor holds the pill; that is a second floor, not a hole.
- **Findings, not changed:** after a bake the pill's caption is rewritten mixed-case (`_on_bake_all` writes `"Baking N tiles…"` and restores `"Bake ALL levels & finalize"`, which `phone_pill` never re-uppercases); it only shows on a failed bake, since a good one hides the pill. The vault's `Map snapshot` group closes on each `_rebuild`, so the person who just pressed Generate local sees the section fold away under the result (every form).

### Planet look, render-only fixes (2026-12-01)

Built behind five appearance fields, all `0.0` in `js_reference()` (no golden moves) and no-ops by control flow on a map whose cells are no coarser than the 800 km / 2 048 anchor's, except `ramp_relief_only`: `land_grain_km` (the grain's lattices at the anchor's kilometre wavelengths, `grain_lattice_km`), `zoom_detail_floor_km` (the km law's lowland floor per kilometre, 0.002, `zoom_detail_km_law`), `snow_cell_spread` (snow averaged over the cell's height spread, `material_weights_spread`), `land_data_tint` (ramp position from moisture and drainage where the grain is sub-pixel) and Ruling IQ item 3's `ramp_relief_only` (the default colour-relief ramp contributes brightness, not colour; presets keep theirs). Item 5, the dropped LOD tile: `_reconcile_lod_pending` now re-requests a dropped chunk (bounded by `LOD_REDROP_MAX` 2); probe `_lodredrop_probe.tscn`.

Measured on the owner's world and three more seeds (`docs/evidence/planet-look-2026-12-01/README.md`): the planet's lowland at a region's ground scale has 0.27 % flat fill at 2.1 km/px and 2.73 % at 0.70 km/px (was 19.5 % and 67.8 %; bar 5 %, met); texture is within 2x of the region's fit at 2.1 km/px (12.2 against 23.5) and not at 0.70 km/px (4.6 against 22.1, was 13x); colour levels 2.4x and 8x short (was 3.9x and 9.4x). What is left is in `OUTSTANDING_WORK.md` ("Planet look"). `ramp_off()` zeroes the new fields, so pinned hashes keep their meaning; the one re-baseline is the fingerprint column of `adjust_census_tests`. Mutants all killed (ten Rust, three shell).

### Planet look findings (2026-11-30)

Findings only, no code changed (`docs/evidence/planet-look-2026-11-30/README.md`). The owner's 40 075 km world (seed 810621, 36 plates, `peak_m` 8 327 m) was reproduced in the desktop shell. The climate rulings are on at that width. The regression against v.26.11.24-003 (`4bf29521`) is four changes, verified complete: with all four off, today's tree draws the old tree's frame (0.00-0.01 % of pixels differ). The four are:

1. the peak laws (Ruling IC item 8 and Ruling IE);
2. `ramp_strength` 0.3;
3. the IH/II/IL remap;
4. the ecotone blend.

The flat look of a planet against a region is older than 11-24. At the same km per pixel, a planet's lowland has 4-9x fewer colour levels and 7-13x less texture than a region's fit. What is left is in `OUTSTANDING_WORK.md` ("Planet look").

### The main thread after a generate or an open of a 40 075 km world (2026-12-01)

- **What was measured, at the symbols** (`tools/hang_repro.gd`, release extension, 2048 x 1024, 36 plates, no villages, GPU on; temporary phase timers, not kept). After a generate: `urban_layout_boxes` 0.4 to 0.9 s, all of it in its candidates' layout contexts (`um_place_context_with`, 10 of 46 towns on seed 123, about 60 ms each, one after another); `build_color_texture` 1.1 to 1.9 s, of which about 0.58 s was RR-3/RR-4's river detail field (`river_detail_field`, cached on its own key but never warmed) and its serial RGBA8 loop; the first `get_roads_live` **10 to 26 ms**. The "1.3 to 2.7 s in the first `get_roads_live`" of the entry below was the repro's misattribution: its timer started before `urban_layout_boxes` and the texture (`MISTAKES.md`, "Attribute a number to a cause"); the repro now times the call alone. After an open: `project_open` 0.33 s, then the first `get_roads_live` 1.0 to 1.5 s in `town_anchors`: the drawn river index (`bank_index`, the network's trace) 0.76 s, the town water 0.26 s, the 46 origins 0.02 s (seed 123, logged).
- **What moved.** (1) `urban_layout_boxes` judges its candidates on rayon's threads (`urban_bridge::judged_boxes`, with `drawn_box_in` reading the verdict table under one borrow taken first; the extras, overrides and rules are gathered on the calling thread, since `WorldGen` is not `Sync`). (2) `warm_render_caches` warms the river detail field on the generation worker (`warm: river detail field`), under the same gate as the texture less the shore-texture test, and the texture's RGBA8 conversion is row-parallel. (3) `town_anchors` fills every settlement's origin at once, built on threads (`bank_site::WorldGen::warm_town_origins`), logged under `cartalith-gen` as `town origins: N built in … (drawn river index …, town water …, origins …)`. No output moves, no section 7p switch, no golden touched.
- **Before and after** (this PC, single runs, the load is the CPU % sampled just before each run with other lanes active; base = `70b8c23c`'s extension): urban_layout_boxes / build_color_texture / open's first `get_roads_live`, ms. Seed 123: 623 / 1148 / 1176 to 348 / 551 / 1042 (load 16 % and 20 %). Seed 810621: 928 / 1852 / 1349 to 238 / 615 / 1261 (57 %, 94 %). Seed 4242: 395 / 1291 / 1224 to 176 / 627 / 1250 (43 %, 85 %). Seed 31337: 467 / 1626 / 1515 to 234 / 579 / 1468. After a generate the three main-thread reads went from 1.1 to 2.8 s to 0.6 to 0.9 s; the worker's warm-up grew by about the detail field (4.0 to 5.5 s to 4.5 to 6.4 s, noisy). The open is unchanged (its cost is the drawn river network and the town water, which the colour texture needs next anyway): left, see `OUTSTANDING_WORK.md`, Performance. Not measured on a handset.
- **Same answers.** `hang_repro.gd` prints an MD5 of each read (`DIGEST`: the boxes, the colour texture's bytes, the detail texture's bytes, the roads after the markers' job landed, and after the open the roads, texture and boxes again): base and new extension equal on all four seeds. Test `urban_bridge::tests::the_boxes_judged_on_threads_are_the_ones_judged_in_place` (seed 483920 at 128 cells: every settlement judged on threads and in place against a verdict table with plain verdicts, controls: a stretched town exists and the boxes are not all one); mutant: judging against an empty verdict table KILLED.
- **In the real shell** (`tools/main_thread_drive.gd` through `fennara_drive.py`): seed 123, 40 075 km at 2048 x 1024, generated through `EngineBridge.generate` and reopened through `EngineBridge.load_save`, on the desktop (1600 x 900) and the phone (450 x 975, touch): after each, the map texture is up, the map's roads are the engine's exact `get_roads()` entry for entry with none pending (54), the map's town boxes are `urban_layout_boxes()` (30) and the map holds every settlement (56) and draws labels (52); `RESULT PASS` on both. Frames opened: map, roads, markers and labels present on both forms after the open. The generate and the open are driven by the bridge calls the dialogs make, not by clicks on the dialogs.

### The 004 "hang at stage 10" and the slow open: a river band walked past its raster (2026-11-30)

- **The report.** Build v.26.11.30-004 on the OnePlus 12, a 40 075 km world at 2048 x 1024, populations off: generation "hangs around stage 10", and "loading saves also seems to hang". A world from the same phone and defaults (seed 810621) did finish, so the cause had to depend on the seed.
- **What stage 10 is.** `cartalith_engine::progress` ticks `Resources & soils` as the last act of `generate_terrain` (`progress::finish`); everything after it reports nothing and the readout stays on 10: `WorldGen::absorb` (`compute_civilisation`), then `warm_render_caches` (drawn water, valley shading, river colour field, and `settlement_points`, i.e. the markers' table), then the main thread's `generation_finished` handlers.
- **Off-device, the engine is bounded.** `device_stage_bench` at the owner's parameters (whole world, 2048 x 1024, 36 plates, no villages, the plate-derived peak: new env `SNAP_PLATES`, `SNAP_VILLAGES=0`, `SNAP_APP_PEAK=1`): 32 runs (16 seeds, GPU on and off) took 7.7 to 11.9 s for terrain plus civilisation; 1, 2 and 8 rayon threads took 20 to 30 s, 14 to 18 s and 8.6 to 10.7 s. No panic, no unbounded loop in stages 1 to 10 or the civilisation layer.
- **The cost is in the warm-up's per-town contexts.** `tools/hang_repro.gd` (headless, the release extension, `generate_sized`, `warm_render_caches`, then an open of the saved world) put 8.9 of the warm-up's 10.5 s into `market_table`, which builds every settlement's layout context (`um_place_context_with`) one after another, and the same table is the open's background job (8.6 s) and, built in place, the main-thread cost of the exact roads. Per town the cost has a heavy tail: seed 123, town 26, took 28.7 s (38 to 40 s under load) while the median town took 0.1 s; the warm-up as a whole 38 to 52 s against 5 to 12 s for other seeds. Phase timers (not kept) put all of it in `finish_water_ctx`'s river-band stamp.
- **Cause (symbol: `cartalith_civ::urban_adapter::stamp_band`, was a closure in `finish_water_ctx`).** The stamp walks a `(2r + 1)^2` window of 22 m raster cells at every step along each drawn river stroke and tested each cell against the raster *inside* the loop. A town's raster is about 77 x 57 cells; a river the map draws at 40 075 km is kilometres wide (a cell is 19.5 km), so the window was thousands of cells a side: tens of billions of tests for one wide stroke. At 800 km the width is metres and nobody saw it. A phone core is several times slower, so a 30 to 40 s town is minutes: the "hang", intermittent because it needs a wide river through a town's box (a seed property).
- **Fix.** The window is clipped to the raster before it is walked (`dj`/`di` ranges); a cell outside was always skipped, so no mask cell, water count or layout moves (no section 7p switch, no golden touched). After, 15 seeds: warm-up 3.2 to 7.0 s (seed 123: 50 s to 5.5 s, seed 810621: 10.5 s to 5.2 s), slowest single town 1.4 s (was 28.7 s); the open's markers job 10.2 s to 5.1 s. Not re-run on a handset.
- **Tests.** `urban_adapter::tests::the_clipped_river_band_marks_the_cells_the_unclipped_walk_marks` (the clipped walk equals an unclipped oracle, cell for cell and in water count, on five strokes at four widths) and `a_river_band_wider_than_the_raster_costs_no_more_than_the_raster_a_step` (a 35 km band over a 40 x 30 raster visits at most `steps x raster` cells). Mutant: restoring `-rr..=rr` is KILLED (256 302 549 cells visited for 100 steps over 1 200).
- **Diagnostics for the device** (`cartalith-godot/src/gen_watch.rs`, `progress_bridge.rs::gen_log`, `engine_bridge.gd::gen_log`). Every step of generation (`generate`: terrain, `absorb` and 14 steps of `compute_civilisation`), the warm-up (`warm`, with the markers' snapshot split into water, ore, drawn runs, bank index and table) and an open (`open`) is logged under the tracing target `cartalith-gen` (on Android the logcat tag is the module path, `cartalith_godot::gen_watch`, `cartalith_godot::progress_bridge` or `cartalith_godot::bank_site`, measured on the 6T 2026-12-01), and a watchdog thread writes `STILL IN '<step>' for N s (... engine stage N name ...)` every 5 s while one step holds on. A town whose context takes a second or more is named (`urban_bridge::town_batch_in`, `CARTALITH_SLOW_TOWN_MS` overrides). The shell logs when the worker returned, how long the `generation_finished` and `world_loaded` handlers took, and a markers poll or labels wait still going after 5 s. Read it with `adb logcat -v time | grep cartalith_godot` (`-s cartalith-gen` matches nothing: corrected 2026-12-01, `MISTAKES.md`). Tests: `gen_watch::tests::a_held_step_is_reported_and_a_finished_run_is_cleared`; mutants (the watchdog never reports; an inner guard takes the outer run's place) both KILLED.
- **Still slow, and measured.** After the fix the main thread still spends, on this PC, about 0.7 to 0.9 s in `urban_layout_boxes`, 1.3 to 1.7 s in `build_color_texture` and 1.3 to 2.7 s in the first `get_roads_live` after a generate or an open (about 1.3 s on a reopened world); a phone is several times that. Not a hang; left. (Corrected and taken up 2026-12-01, the entry above: after a generate that `get_roads_live` figure was the repro timing three calls.) The reopened world's markers job still runs about 5 s in the background and the labels wait for it. The headline owner report is **not** device-verified: `OUTSTANDING_WORK.md`, Device passes.
- **Not found, and checked.** An unbounded retry (`RC_ENGINE_CHANGES.md` 6r.5: `PARCEL_GRANT_MAX_SPIN` bounds it), a deadlock or a swallowed worker panic (no join waits on a lock the worker holds; `market_points_poll` restarts a job for a moved key and answers 2 for a panicked one), a GPU readback after stage 10 (the civilisation layer is CPU, Ruling EZ item 3), and a slow path in `hypsometry_il`, `civ.jp_river_current_im` or `improved_agrarian_levy` (none is read in generation or in an open).

### Ruling IP: the river hull table rebalanced (2026-11-30)

`HULL_TABLE_SCOPE.md` HT-1 to HT-5 at its defaults plus the Raft, behind the hidden `civ.jp_hull_table_io` (on in
`params::defaults`, off in `WorldParams::defaults` and absent on load; `NOT_OFFERED`, `EXCLUDED`), copied into each new
journey as `JpPlan::hull_table_io` (written to the save only when on), so no saved journey moves.

- **The table** (`cartalith_civ::jp_ship_stats_io`, `jp_hull_io`): the Longship rowed at 5.5 km/h on river stages (11 at
  sea, said in the trace's base row); drafts Longship and River Galley 0.8 m, Keelboat 0.9, River Barge 1.2, Flatboat
  0.7, Raft and Dugout 0.3; the Keelboat's hold 12 t; the River Barge 3 km/h with 6 crew, upstream only on the tow line
  at `TOW_KMH` 3 km/h over its sailing window, the trace saying there is no towpath model; the new Flatboat (1 km/h
  steering, 40 t, 4 crew), Raft (0.5, 3 t, 3) and Dugout (5 paddled, 600 kg, 3), listed only for a journey with the
  switch (`river_stretch::jp_hulls_for`). Sea hulls still never work a river (HQ7).
- **Depth gate** (`DRAFT_MARGIN` 1.5): a river stage carries `JpStage::depth_m`, `river_class::depth_m` of the
  **largest** discharge among the channel points that gave its current (`JpWorld::channel_current`). Not the smallest:
  on the map's network a channel cell's own discharge is not monotone along the river (seed 246371 at 384: the offered
  stages' points read 0.03-253 m3/s, p10 0.04, p50 4.5), and a smallest-discharge gate refused every hull on every
  offer ("about 0.1 m deep"). A labelled judgement, gentler than a true shallowest point. Refusal: "Too shallow for the
  Keelboat: about 0.9 m deep here, and it draws 0.9 m (it needs 1.35 m)." Depth exists only where Ruling IM measured a
  current; it is a planner number, never drawn on the map (owner).
- **One way**: the Flatboat and Raft sail only a stage whose measured current runs with them, drifting
  `DRIFT_HOURS` 16 h a day (73.6 km on a 1 m/s river); upstream, on still water or with no measured current they are
  refused with the reason.
- **HQ5**: `jp_rank_river_vessels` adds group size x days x `JP_COST_WAGE_DAY` to a hull's cost with the switch.
- **Shell** (`journey_planner_view.gd`): the offer note prints "depth ~1.5 m", the hull menu "draft 0.9 m" and
  "downstream only" (sent only for the table's river hulls with the switch, `jp_hull_rows`), the trace a factor-1 "depth
  vs draft" row. **Trace fix**: the reconciliation closes within 1e-9 relative (the current factor is `daily / (v_w x
  hours)`, so the chain's product was a few ulps off and printed "-0.000000 d ... does NOT close").
- **Bars** (`measure_current_model_im6` with `HT_HULLS=1`, the census's 4-person Walking party with no cargo; logs
  `docs/evidence/river-leg-current-2026-11-30/ht_384_800km.txt`, `ht_2048_800km.txt`): offers fall from 51 to 14 at 384
  and 13 to 3 at 2048 (the rowed Longship saves less than walking on most stretches; no upstream offer is left at 384).
  Hull mix by (direction, discharge): 384 Downstream Q<100 Dugout 6; Downstream Q100-1000 Dugout 5, Raft 3; 2048
  Downstream Q100-1000 Dugout 1, Upstream Q100-1000 Longship 2. **H1 not met**: the Dugout is recommended on 11 of 14
  at 384 (79 %), the Longship on 2 of 3 at 2048 (one sample). **H2 partly**: Dugout, Raft and Longship recommended;
  Keelboat, River Galley and Flatboat on none: for a party this small the Dugout has the Galley's speed with a tenth of
  the crew, and the Flatboat is often fastest but not cheapest. **H3 met**: 0 of 26 (384) and 0 of 24 (2048)
  recommended-hull leg stages under draft x 1.5; refusals name depth and draft. **H4 met**: no Flatboat or Raft upstream;
  the Raft recommended on 3 downstream offers. **H5 met** (unit test: 73.6 km a Flatboat day at 1 m/s; the Keelboat's
  tracked day 18 km). **H6 met**: switch off, `measure_current_model_im6` identical to `io_384_800km.txt` on all 103
  measurement lines (`ht_off_384_800km.txt`) and `measure_river_leg_current` to `run4_384_800km.txt` on all 560; JS
  goldens untouched; a saved journey keeps `hull_table_io` absent (off).
- Tests: `cartalith-civ/tests/ruling_ip_hull_table.rs` (six tests at the scope's literals). Mutants (exact literal,
  restored, 15 of 15 killed): the Longship's 5.5, `DRAFT_MARGIN`, the gate's `<`, the one-way `vc > 0.0`,
  `DRIFT_HOURS`, `TOW_KMH`, the towed branch, the Keelboat's hold and draft, the river speed read, the Flatboat's speed,
  the Raft's and Barge's upstream rules, the party-days cost, the new hulls listed.
- Real input: `_htriver_probe.gd` (new) on this tree's debug dll: desktop 1600 x 1000 HTRV PASS (offer "depth ~1.5 m",
  the hull menu with drafts, the Dugout starred, opened with a real click; "use river"; the trace's depth row and "The
  chain closes"), phone 450 x 975 (density 1.094, real touches) HTRV PASS; frames `frames/htrv_{desktop,phone}_*.png` opened. Shell
  mutant (`if o.has("depth_m"):` made false): HTRV FAIL "no offer note prints the depth", restored. Tablet not run.
- `cargo test --workspace --no-fail-fast` on the tree of this entry, after the last rebase: 297 result lines, 9 380 passed, 0 failed, 213 ignored.

### Phone menu scaling (2026-11-30)

Owner report 2026-11-30: "some menus don't scale properly anymore". **Cause: `0cac4b6c` (Ruling IC item 5, 2026-11-29,
after build v.26.11.24-003), not the menu restructure.** It sized a `DccWidgets.slider()` row's phone `-`/`+` at 44 x
`phone_scale()` real pixels, and then `DccShell.phone_fit()` (docks, sheets) or a phone window's content scale scaled it
again: 302 x 302 px buttons on a 1080 x 2340 handset at density 2.8125 (115 units), so every surface holding a slider row
was laid out wider than the screen and the app bar's `⋮` and the MENU tab went off the right edge: the CARTO sheet, the
Layers popover (its Opacity row; also opened by Window ▸ Layers… since IA-4) and Records ▸ Generation rules… (on the
phone's MENU since IA-3, before that only behind the Place editor). A 450 px window at density ~1.1 hid it (44 x 1.09²
is 52 px), which is why the 2026-11-29 probes passed. Fixed at the cause: `slider()` passes unit 1.0 (scaled once by
whoever scales the row), `_step_button` gives the glyph `FS_BODY` so it scales with the button, and on the phone the
row's label takes the slack instead of a spacer (the landscape side sheet is 315 units; the row was 344). Fixed while
auditing (the timeline row, the tester and the long title measured the same on the v.26.11.24-003 tree, so they are
older; Generation rules was not on that tree's MENU): the CIVIL timeline row's type (`app.gd::
_fill_phone_timeline_row`, `_pfont`; 9 px before), the Stylus tester (`StylusTester.open_in_window` through
`phone_present`, a column that fills the window, Reset and its own Close under the title so landscape reaches them; a
560 x 600 px desktop window with 13 px text before), Generation rules on the phone (presets wrap in an `HFlowContainer` and are floored after each rebuild, the tables scroll
sideways instead of widening the window, the status line wraps), and the MENU sheet's long screen titles end in an
ellipsis (`phone_menu.gd`; "FALLBACK WHEN VRAM FULL   CPU TILE PASS" had pushed its ✕ off screen). Desktop and tablet
unchanged: every changed line is behind `is_phone()` or a phone-only function, and `tools/own_slider_step_drive.gd` is
green on all three forms (no step buttons off the phone; on the phone `+`/`-` move one step).

Probe `godot-project/tools/phscale_audit_drive.gd` (finger taps through MENU, its eight menus, every submenu and "…"
window, the docks, popovers, drawer, fans, the card per kind, the reading sheet and the timeline; SMALLFONT, SMALLTAP,
OFFSCREEN, POPUP and STEPSIZE checks), at 1080 x 2340 density 2.8125 through the new SubViewport host
`tools/phscale_vp_host.tscn`, and in real windows at 450 x 975 density 1.171875 (384 x 832 dp) and 1600 x 960 density
2.8125 (landscape). Before (`19a33ca7`): the CARTO sheet 17 defects at its top and 28 scrolled, its steppers 302 px; the Layers popover's
rows 1 347 px wide; Generation rules 9; the v.26.11.24-003 tree had none of these. After, on all three forms: 0 on the
CARTO sheet, the Layers popover, Generation rules, the Stylus tester and the long-title screen, every stepper
43.9-44.2 units wide (136, 128 and 102 measured). Mutants (`tools/phscale_mutants.py`, graded by `tools/phscale_mutant_delta.py` against a control
run): 10 of 10 literal mutants killed, one per fix (the step unit, the step glyph, the timeline type, the tester's
`phone_present` and its column, the preset wrap, refit and table scroll, the title ellipsis, and the row label in
landscape). The tester's top buttons were checked by a headless size dump (on screen at both sizes, 44 units tall). Frames and run summaries: `docs/evidence/phone-scaling-2026-11-30/`. Left (older, not regressions):
`OUTSTANDING_WORK.md`, "Phone scaling, left by the 2026-11-30 audit". Only `.gd`, `.tscn`, `.py`, `.md` and evidence files changed.

### Ruling IO: current capped, one river network, hull table scoped (2026-11-30)

Ruling IO items 1, 2 and 4 behind Ruling IM's own switch (`civ.jp_river_current_im`, read per journey from
`JpPlan::river_current_im`); item 3 (the carve-levelled beds) needs no code: the planner keeps reading round them.

- **Item 1, the cap** (`river_class::CURRENT_CAP_MS` = 4.0, applied in `current_ms`, a labelled judgement at the owner's
  "about 4 m/s"; Grant 1997 and the recalled large-river velocities named at the constant).
- **Item 4, one network.** `JpWorld::drawn_net` is the map's network (`WorldState::stream_order` along `channels`'
  receivers, `cartalith_godot::map_river_net`, the pair the drawn rivers are traced from); `JpWorld::for_journey`
  swaps it in for `river_net` when the journey's switch is on, at every planner entry point (`jp_plan_full`,
  `jp_derive_stages_core`, `jp_river_offers_bounded`, `jp_apply_river_legs_with`), so River Transport stages, the
  offered stretches, the legs and their current read one network. The `Mixed` router (`RouteInputs::build`'s new
  `map_rivers`, passed `params.civ.jp_river_current_im` by `route_commit`, `way_commit`, the way drag, `jp_reroute` and
  the journey re-snap) discounts the same `stream_order`. A loaded save (no traced network) keeps the rebuild.
- **IO bars** (`measure_current_model_im6`, now walking the journey's own network and printing each offer's hull
  choice; logs `docs/evidence/river-leg-current-2026-11-30/io_*.txt`): B1 met (0 km at or below 0). B2 met (0.56-0.99
  per bin). **B3 met** in every bin at both widths (0.62-0.98 at 384, 0.67-0.96 at 2048; IM-6 had two negative bins).
  **B4 p90 met** (2.74-4.00 at 384, 3.61-4.00 at 2048); p50 0.84-1.39 at 384 (246371's 2.75 is now 1.31), but **0.51
  and 0.35 at 2048** (bar 0.5-2.5: seed 912345 fails, and the widths' p50 now differ 2.2-4x): the map's network is the
  carved one, so 31-36 % of its navigable km at 2048 read the floor slope (25-29 % on the rebuilt network). B5 **not
  met**: 64 of 64 offers recommend the Longship (the hull table, `HULL_TABLE_SCOPE.md`). B6 met (100 % of leg points
  on the drawn line, arc within 1e-13 km). B7 p50 1.00-1.05. **B8 met**: the switch-off harness is identical to IM-0's
  `run4_384_800km.txt` on all 553 lines. Attribution (`io_*_rebuilt_net.txt`, the cap alone on the rebuilt network):
  p90 3.72-4.00 at 384 and 4.00 at 2048, B3 still negative in two 1e-5 bins, 2048 p50 2.04-2.11. So the cap meets the
  p90 bar, the one network fixes B3 and moves 2048's p50 below its bar.
- **Item 2, scope only:** `HULL_TABLE_SCOPE.md` (measured: the Keelboat is the cheapest hull on all 64 offers and the
  Longship the only one within `RECOMMEND_MARGIN` of the fastest on all 64; the Longship's 11 km/h is a sailing speed;
  no hull has a draft). Owner questions HQ1-HQ7.
- Tests: `current_reads_discharge_and_slope_at_literals` (the cap rows), `ruling_im_river_current.rs::
  a_journey_with_the_switch_rides_the_map_network`, `infra_tools_bridge::tests::
  mixed_route_inputs_read_the_map_network_with_the_switch`. Mutants (exact literal, restored, all killed): the cap
  4.0 -> 5.0, dropping the `.min`, `for_journey` always swapping and never swapping, the router's `map_rivers` gate
  forced false and true.
- Real input: `_imriver_probe.gd` on this tree's debug dll, desktop 1600 x 1000 and phone 450 x 975 (density 1.094):
  IMRV PASS on both, frames opened (`frames/io_imrv_*.png`). The offered stretch is now an upstream lowland one on the
  map's network (Calm River and River Delta stages, currents -0.0 to -0.7 km/h, its first stage 100 % on the floor
  slope); its trace shows a -0.000000 d "does NOT close" residual (`OUTSTANDING_WORK.md`). No shell file changed, so
  the probe's shell mutant was not re-run. Tablet not run.
- `cargo test --workspace --no-fail-fast` on the tree of this entry, after the last rebase: 296 result lines, 9 371 passed, 0 failed, 213 ignored.

### Ruling IM: river current as a speed, legs on the drawn river (2026-11-30)

IM-1 to IM-6 built at `RIVER_LEG_CURRENT_SCOPE.md`'s defaults (Ruling IN item 2). Behind the hidden
`civ.jp_river_current_im` (on in `params::defaults`, off in `WorldParams::defaults` and on load without the key;
`NOT_OFFERED`, `EXCLUDED`), which a **new** journey copies into its plan (`JpPlan::river_current_im`, written to the save
only when on): a saved journey plans with its own value, so no saved journey's figures move.

- **IM-1, the model** (`river_class::current_ms`, `JpWorld::cell_current` / `channel_slope`): Manning with downstream
  hydraulic geometry, `v = (0.27 Q^0.4)^(2/3) S^0.5 / 0.035`; `n` and `f` checked against Chow (1959) Table 5-6 and
  Leopold and Maddock (1953) as quoted by Wohl (2004), `c`, the 0.01 m3/s/km2 runoff, the 20 km reach and the 1e-5
  floor labelled judgements. **Q8 answered** (`measure_level_flats`, 2048 x 1311, seeds 483920 and 912345): every exactly
  level step of the navigable network is a **carved** cell, 39-44 % of navigable km at the carve's land floor
  (`sea + CARVE_LAND_MARGIN`, where `carve_channel_network` holds a bed its per-point `drop` walked down) and 2-19 % at
  another carved level, 0 % uncarved; with Ruling IH's remap off the same worlds read 25-28 % flat instead of 56-62 %. Read
  round it (Q8's default): the slope ladder is the 20 km reach, then the reach on the bank beside the carved bed, then
  the slope to the river's mouth, then the floor.
- **IM-2, ground speed** (`jp_calc_water_ex`): `v_g = v_h + v_c cos θ` with every other term in `v_h`; against a current
  that beats the hull it is tracked at 1.5 km/h on a 12 h day, but only where that day is shorter than the hull's own
  still-water day; a hull too slow for that (the River Barge) cannot make the stage. The trace's `route` row reads
  "river current" with the km/h; labels are the current over the sailing hull's speed, banded at 0.25 / 0.60 (re-banded
  for a leg's own hull). A hand-set condition keeps the table's factor.
- **IM-4, legs on the drawn river** (`river_stretch::JpDrawnRivers::leg_line`, `jp_apply_river_legs_with`): an accepted
  leg's points are the drawn (smoothed, meandered) river's vertices, clamped into the grid box; its km are that arc.
- **IM-5, the planner**: offers print each stage's current in km/h and "tracked from the bank"; the leg stage's
  inspector footer shows "current"; a leg no drawn river covers says it is measured on the traced cells.
- **IM-6, bars** (`measure_current_model_im6`, the IM-0 worlds; logs in `docs/evidence/river-leg-current-2026-11-30/`):
  B1 met (0 navigable km with a current `<= 0`; every hull's upstream day under its still-water day on the fixture);
  B2 met (Spearman of the current with the slope read 0.83-1.00 in every order x discharge bin of 50 km or more; 0.51-1.00
  against the bare 20 km reach, one 2048 bin with no spread); **B3 not met** in 2 of 24 bins (the 1e-5 slope decade at
  384 on seeds 483920 and 83744: -0.10, -0.12; the other 22 are 0.27-0.85); **B4 partly met**: p10 0.12-1.43 m/s and the
  two widths' p50 within 3 % and 17 % of each other (IM-0's single-step reading differed 13-16x), but p50 2.75 on seed
  246371 at 384 (bar 0.5-2.5) and **p90 3.7-6.1 at 384 and 5.7-7.6 at 2048 against the 4 m/s bar** (steep reaches;
  the floor slope is read on 0.1-11 % of km at 384 and 25-29 % at 2048); **B5 not met**: 47 of 47 offers still
  recommend the Longship (11 km/h downstream offers dominate; the scope's risk "Longship dominance is partly the hull
  table"), though two upstream offers at 2048 have a Keelboat tracked; B6 met (100 % of leg points on the drawn line,
  leg km equal to the drawn arc within 1e-13 km); B7 per-leg drawn / grid km p50 1.05-1.15 (p10 0.81, p90 1.31);
  B8 met (`measure_river_leg_current` on this tree byte-identical to IM-0's `run4_384_800km.txt`); B9 met (a journeys
  document in the prior shape plans with the switch off and saving it writes no key; one made with it on keeps it);
  B10 met (the 12 ignored `fh_r2_baseline::` / `g1_baseline::` tests pass, release, 2026-11-30; JS goldens untouched).
- Tests: `river_class::tests::current_reads_discharge_and_slope_at_literals`, `cartalith-civ/tests/
  ruling_im_river_current.rs` (six), `a_journey_made_with_ruling_im_keeps_it_through_a_save` and the IM lines of
  `a_pre_departure_pre_fingerprint_document_loads_unchanged_and_resaves_stably`. Mutants (exact literal, restored):
  each of the eight new constants, the sign of `v_w + vc`, the tracking guard, the km/h conversion, the per-stage
  override clearing the current, and `leg_line`'s in-between vertices and back-walk rule each turn a test red.
- Real input: `_imriver_probe.gd` (seed 912345, 1 024 x 656, 1 200 km), desktop 1600 x 1000 and phone 450 x 975
  (density 1.094, `is_phone` asserted): a new journey carries `river_current_im: true`, the offer note reads "River with
  Shallows · Strong Downstream +10.9 km/h", "use river" pressed with a mouse click and a screen touch lays the leg on
  the drawn river (`on_drawn`), the leg stage's footer reads "current +10.9 km/h" and the trace "river current" with a
  closing reconciliation; frames opened (`docs/evidence/river-leg-current-2026-11-30/frames/`). The probe's shell mutant
  (`currents_kmh` never read) fails it. The phone's inspector footer is on another sheet, so its stat is found, not
  framed. Tablet not run.
- `cargo test --workspace --no-fail-fast` on the tree of this entry, after the last rebase: 296 result lines, 9 369
  passed, 0 failed, 213 ignored.

### Ruling IN item 4 and the phone-scaling leftovers (2026-11-30)

**Pins folder (a).** The vault's folder for a placed pin's note is `Pins` (`cartalith_vault::template::POI_FOLDER`, `suggested_path`
for `EntityKind::Poi`); it was `Points of interest`. Opening a vault migrates an existing one: `VaultSession::migrate_pins_folder`,
run by `connect` and `connect_provider` (so the picker, the restore at launch and an Android grant all pass through it), renames
the old folder to `Pins` with one `folder_rename` (the folder moves first, the links other notes held to it are rewritten, this
project's entity links follow, all under the rename's own hash guard) when it holds notes and no `Pins` folder does. It never
merges and never overwrites: a vault holding notes under both is left exactly as it is and says so; a vault the provider refuses
to move in says why; a project whose links still name `Points of interest/` while the vault was already renamed (another device)
has the links, and only the links, re-pointed where the `Pins` note exists. The sentence is `vault_info().pins_status` (the key
is absent when there was nothing to say) and the vault window draws it at the top (`VaultPinsStatus`). The history rows' noun is
"pin" (`poi_bridge.rs::NOUN`: "Place pin", "Move pin") and the pack report's family label "Pins" (`pack_report.rs`; "Pin icons" since Ruling IU item 7). Not touched:
the `town_layout_bridge` noun "point of interest" and doc comments. Tests: `cartalith-vault` 3 new
(`connecting_a_vault_renames_the_old_pins_folder_and_everything_that_named_it`, `a_vault_with_both_pin_folders_is_left_alone_and_says_so`,
`a_stale_pin_link_is_repointed_only_where_the_new_note_exists`) and the literal `Pins/Gilded Mug.md` in
`suggested_paths_follow_v3s_convention_for_every_kind`; four literal mutants (the call in `connect`, the both-folders arm, the
re-point guard, the folder constant) each turn them red. Drive `godot-project/tools/vault_pins_drive.gd` on scratch vaults only
(`user://`): P1 a vault with the old folder and a linking note (renamed on disk, the link rewritten to `[[Gilded Mug]]`, the status
in `vault_info` and in the window), P2 both folders (byte for byte, status), P3 the suggested path; desktop, tablet, the real
450 x 975 phone window and the 1080 x 2340 host, all green. Android: the connect now lists the vault once through the SAF
handler (a connect on the Pad or 6T with a real vault is a device check, not done here).

**Disabled Save grey on the phone (b).** Cause: `DccWidgets.phone_pill` gave the `disabled` state the same box as `normal`, so
every disabled primary button on the phone kept the amber fill (the read-only generated timeline's Save, the one the owner saw);
the desktop's `button_box` uses `sunken`. A disabled primary pill is now `sunken` with the ghost ink; a secondary keeps its
outline. `vault_pins_drive.gd` S1: Save on a generated (read-only) timeline note is on screen and disabled, the pixels under its
left pad are `sunken`-grey (distance under 0.12 of the palette's own) and not the accent (over 0.4), with a positive control
(the same pixels with the button enabled are the accent). Reverting the line (mutant `pill_disabled`) paints the pad accent and
turns S1d and S1e red on the phone. Frames in `docs/evidence/ruling-in-item4-2026-11-30/`.

**The town plan's title on the Label tool (c), and the defect behind it.** The title ("THE CITY OF ...", CL-8) **never drew on the
live map**: the town layer is drawn in the overlay's local space, which the camera scales, and `_draw_map_title` judged its screen-px
gate (`TITLE_MIN_BOX_PX` 480), its size range and its offsets in local px (a town's box measured 8 local px at x64 on a 100 km
world, 5 at x160 on the 2048-class default). `layout["title_k"]` (the camera zoom; absent means 1.0, the City Viewer, the ink look
and the export copy, which keeps `_camera_zoom` at 1) now carries the scale: the width is judged `* k`, the size is screen px, the
text is drawn through a `1 / k` transform and `urban_layout_look.gd::map_title_place` returns the box in local units. Titles are
therefore visible on the map for the first time, once a town's box is 480 screen px wide (a narrow world's towns at the zoom
ceiling; on the 2048-class default no town reaches it: the zoom ceiling is `width_km / 5`).
The edit is the settlement's own name row (`settlement_name_rows`, Ruling IF; the title already followed its text and Hide):
`MapOverlay._town_title_layout` turns the row into `title_center` (a name moved with the Label tool is drawn centred where it was
dropped, the convention of a generated label's drag) and `title_px` (a size set with the slider, screen px, `fixed`), and
`town_title_key_at` is the pick (the title's drawn box, `map_title_place`'s own, above the pins' names in
`generated_label_key_at`). The edit lives in the label store (`auto_overrides`), so it survives save, reopen and regeneration like
every name. Drive `tools/town_title_drive.gd` (a 100 km world through the engine's generate, 40 km on the 450 px phone window; the
zoom to the town is setup, everything else is real input): T1 a click selects the name and not the pin (no New label), T2 a drag
moves it centred where dropped without panning, T3 the size slider resizes it (its height follows), T4 Hide removes it and Show
brings it back where it was, each with cream-lettering pixel counts and a frame, T5 File > Save project, then R1-R3 reopen: the
title centred at the saved point, at its size, and picked again. Desktop 26 + 12 checks, tablet 26 + 12, phone 450 x 975 27 + 13,
1080 x 2340 at 2.8125 27 + 13, all green; six literal mutants (`tools/town_title_mutants.py`: the pick, the move, the size, hide,
the layout keys, the camera zoom) each turn their named check red. The City Viewer's own title (`draw_title`) is not on the Label
tool. Leftover: touch resize for icons (Ruling IN) and the title's own rotation or arc (a name's arc and angle are not applied).

**Phone scaling, the 2026-11-30 audit's left rows.** Each fixed at its cause through the phone helpers, once:
- (a) the map's zoom readout, cursor readout and context chip were 11 px (4.2 units at a unit of 2.62): `ViewportHost._scale_hud_label`
  gives all three the scale bar's font, scrim padding and radius at the HD-03 device scale (`_apply_safe_insets`, phone only).
- (b) Edit > Search...'s close glyph (13 px) and the timeline strip's close: `_pfont(13)` where the control is built outside every
  `phone_fit()` walk (the search overlay, the sim strip).
- (c) **CIVIL's bottom nav 49 px below the screen** (101 px at the full detent, 32 after a first cut): the sheet's detent height is
  read off the bottom chrome including the timeline bar (`_phone_nav_reserve`), the bar appears with CIVIL after the sheet was
  seated, and the sheet kept the old height. `DccShell._reseat_phone_sheet` (on the bar's `resized` and `visibility_changed`)
  seats it again, cutting a still-running snap short (its target had been read before the bar was laid out).
- (d) the timeline ladder: `ChronosItems._fs()` is the phone's own type in the compact form, the search field, the menus' popup rows
  and "Open as document" take it, and the L2 sheet is no longer a bare AcceptDialog on the phone: borderless, with a header in the
  phone's type and a 44-unit close, not content-scaled (everything in it is already in phone units).
- (e) **the tool fan**, opened with a real press and slide up on both hosts (`tools/phone_nav_drive.gd`): it opens, every slot circle
  is inside the screen (computed from `ToolFan.FAN`, not from its bounds method; the audit's check used the full circle of a half
  fan and now uses the half), and its drawn labels (slot names, "BACK", the caption) were unscaled `FS_MICRO`/`FS_SMALL`: 3.4 units
  at 2.62. `_Overlay._fs` now scales them (`phone_font`).
- (f) landscape (569 x 341 dp): the two rows 10 px past the sheet (the Journeys door, "› Coastal settlements") were only full-width
  children of a column the sheet's own header had made 745 px wide against 735: its subtitle ("settlements · territory · ways ·
  conflicts", 553 px) now ends in an ellipsis (`_phone_sheet_subtitle`). Found by dumping the minimum width of every ancestor, not
  by clipping the rows (a first cut that clipped them did nothing and was reverted).
Audit (`phscale_audit_drive.gd`, `PHS_PASS=other`, run in `tools/phscale_vp_host.tscn`): at 1080 x 2340 and 2.8125 **0 BAD**
(on this tree before the nav fix: 32, the nav's four buttons on each of eight CIVIL surfaces; the earlier runs also had the
readout and chip at the base, Search's close and the ladder's L1 and L2 on 8 controls); landscape 1600 x 960 at 2.8125 **0 BAD**
(before: the Journeys row on every CIVIL surface and the strip's close at 5.6 units). The audit's fan check now judges the half fan
it draws. New drives: `tools/phone_nav_drive.gd` (nav and gesture inset on screen for domain x detent in seven steps, then the fan
with real touch events; the 6T host and the 450 x 975 window, both green), `tools/drive_vp_host.tscn` with
`cartalith-native/tools/vp_drive.py` (any `run(ctx)` drive at 1080 x 2340). Mutants, each against a control of 0 BAD, by
literal: `tools/phscale_mutants.py` `hud_scale`, `search_close_font`, `ladder_font`, `ladder_search_font`, `ladder_doc_font`
(portrait) and `strip_close_font`, `sheet_subtitle_clip` (landscape, `PHS_VP=1600x960 PHS_PASS=other`) all KILLED; the nav drive's
`_reseat_phone_sheet` unwired and its tween guard put back (the 32 px first cut) and the fan's type unscaled all turn it red.
Frames and run summaries: `docs/evidence/ruling-in-item4-2026-11-30/`. Left: the landscape Stylus tester's readout rows
(`OUTSTANDING_WORK.md`).

### Context panel drops every world-bound context on a new world (2026-11-30)

The BK batch 37 defect is fixed: route, faction, measure, conflict, region, wildlife, history and culture no longer survive
a regenerate or a project open holding an index into the replaced world. `right_dock.gd` `_WORLD_BOUND_CONTEXTS` (with
river, landmark, icon, label and pin) is read by both `setup()` handlers (`generation_finished`, `world_loaded`), which
fall back to `CTX_SAMPLE`. Probe `tools/ctx_world_reset_drive.gd` (route, faction, measure, conflict, region; real-input
File > New world, New seed, Generate world), desktop and tablet (2026-11-30, 30 checks each, frames opened); mutant (the list cut back to its old five) turns 14
checks red. The selection is made through the dock's public `show_*` entry, not a row click, and the test world has no
conflicts, so the conflict case shows the "no longer in this world" card for id 0. Only `.gd`/`.md` changed.

### Ruling IM: river-leg current measured and scoped (2026-11-30)

IM-0 only; no product code changed. `RIVER_LEG_CURRENT_SCOPE.md` (milestones IM-1 to IM-6, bars B1-B10, owner questions
Q1-Q8 with defaults); harness `cartalith-godot/src/river_leg_current_census.rs` (`measure_river_leg_current`,
`#[ignore]`, pins nothing); logs `docs/evidence/river-leg-current-2026-11-30/`. On the default worlds (seeds 483920,
912345, 246371, 83744, 51203 at 384 x 246, and 483920, 912345 at 2048 x 1311, 800 km): a channel stage's current
comes from discharge (`JpWorld::channel_score`), not slope, and reads Strong on 81-93 % of navigable km and Neutral on
0 km; slope plays no part; 51 of 51 offers recommend the Longship. The drawn curve is 0.98-1.00 of the grid length
smoothed and 1.02-1.06 with the meander, and the planner walks the drawn rivers a cell to the side: 55-66 % of its
navigable cells are a drawn river's cell, 95-100 % within one cell of one. At 2048 wide 56-62 % of navigable km steps
onto a cell no lower (mostly exactly equal field values, none from the sea-level clamp) and 31-43 % is still level over
a 100 km reach, so the scope's slope is a ladder (reach, then to the run's mouth, then a labelled floor) and the flats'
cause is IM-1's first question.

### TL-5's arm64 town: inputs at stored precision (2026-11-30)

The 6T's one differently drawn town (Ruling GZ's device leg) has its mechanism found off-device: the town generator is
chaotic in its world-derived inputs, and `site_hash` rounds them. One ulp on every town's road paths, river path,
river width or water shares re-lays 8, 18, 10 and 9 of the seed 483920 world's 36 towns as "changed" with every digest
agreeing (`docs/evidence/vault-rows-2026-11-30/tl5_context_1ulp_sweep.txt`); each machine recomputes the drawn river
network on open with its own `libm`. Built: `town_freeze::snap_world_inputs` behind the hidden `urban_snap_inputs` (on in
`params::defaults`, off in `WorldParams::defaults` and on load without the key; recorded in each frozen town's
recipe), which rounds every such real to the digest's quanta before the layout; rules version 12 with a thirteenth
fixture. With the switch on the same one-ulp nudges (road paths, river path, river width, either way) leave 36 of 36
unchanged; with it off they give 26/25, 17/19 and 4/4 unchanged, as before (`tl5_snap_verify.txt`). Tests: `one_ulp_either_way_lays_out_the_same_town_once_snapped` (mutant: the river path left
unrounded, red) and `snapping_keeps_the_site_hash_and_is_idempotent`. Which arm64 call differs is not pinned (no
emulator here); the device re-check is open (`OUTSTANDING_WORK.md`).

### ET-D4 commit cost: one grid per commit, windowed legs (2026-11-29)

A guided road drag no longer rebuilds the whole-map cost grid and searches the whole map for every leg.
`civ_join_dijkstra_segs_guided` builds the unguided grid once per commit and routes each leg through
`tools::civ_route_leg`: a guided leg is searched only in `civ_guide_window` (the union of its guide segments' boxes,
the corridor and a one-cell pad included, plus the two end cells; outside it the guided grid is impassable, so the
heap sees the same keys in the same order), with the x-wrap used only by a full-width window; and every search stops
when the target is popped (`road_dijkstra_until`, `road_dijkstra_multi`'s new `stop_at`, with the proof at the
check: popped f32 distances never decrease, so a popped cell's `prev` is final; used only when no cost is negative).
No result moves: the old body is kept as `civ_dijkstra_path_guided_whole_map`, the oracle. `tests/route_leg_window.rs`
compares 3 816 legs to the bit (fixture worlds at routing scale 1 and 0.5, quantised heights for exact ties, lakes,
all four edges, the seam, full-width guides on wrapped worlds, Land/Mixed/Water, guided and unguided) plus a whole
guided join; `way_drag_window_census` (ignored, release) compares 3 362 legs of shell-shaped drags on the three main
worlds and the owner world wrapped. Mutants killed: window without the corridor, with half of it, full-width window
without wrap, trace without the window origin, stop at the source, stop when the target is first reached; one
equivalent survivor (narrow window with wrap) is explained in the test. The planner's way join (`way_join.rs`) still
searches the whole map. **Measured** (`_rendtime_probe.tscn --drag`, release DLLs, 2048x1312, 200 waypoints; today's
world keeps no row fully guided on either build, so the probe now times its fewest-relaxed row, 2 relaxed legs): median
1.08 s (0.52 to 1.33) against 5.18 s (4.89 to 6.98) before, 7 runs each on a machine loaded by other lanes' builds;
on lighter load per row 0.50 to 0.53 s against 4.10 to 4.27 s, and 0.66 to 0.83 s against 5.21 to 5.80 s for a row with
161 relaxed legs. Real input: `tools/etd4_long_drag_drive.gd` (desktop and tablet) commits a 241-sample drag across a
512x328 world in about 0.8 s, ends on the drag's ends; mutant (no press) red. Evidence
`docs/evidence/etd4-commit-cost-2026-11-29/`.

### Timeline ladder L2 tab and read-only L3 (2026-11-29)

Ruling GT's last two leftovers (`design/timeline-designs-2026-11-22/timeline_designs.html` option C). **Desktop L2 is the
Context panel's EVENTS tab** beside the live map, not the right-edge sheet: the ladder lends its filter bar, note line and
table to `RightDock.host_events` (one table, moved, never copied); the tab shows Year and Event; it survives strip rebuilds
and selections (`ChronosItems._s_docked`), and its ✕, Esc or the chevron step down to L1 and restore the panel's previous
tab (`release_events`). The tablet's 560 px sheet and the phone's sheet stay, as the design draws them. **L3** opens in
Write like every note; Ruling GT makes it read-only, so `MdEditor.set_read_only` keeps Save and Revert on screen but
disabled with the reason, kills the formatting toolbar and its shortcuts, and `VaultWindow._save_note` refuses Ctrl+S.
Also fixed: the ladder's per-device level was written by its own `ConfigFile` and overwritten by the next settings save
(read back "unset" after the vault opened); it now goes through `DccSettings.timeline_level`. Drive
`tools/ladder_drive.gd` (desktop, tablet 1700x1000 at density 1.0, phone 450x975 at 1.171875): green on all three (desktop 112 checks,
tablet 98, phone 100, 0 failed, no script error); it now also checks where L2 lives per form, one table, L2 across a
rebuild and a selection, the tab switch and its ✕, the saved level through L2, and on L3 Write, disabled Save and Revert,
a live Find, and that Ctrl+B and Ctrl+S change nothing. Four mutants each turn it red on the desktop: no dock host (L2
back in a sheet), no resume after a rebuild, Save left enabled with the Ctrl+B guard off, and the old direct
`ConfigFile` write. The phone's disabled Save keeps the accent fill of `DccWidgets.action`'s primary style (dim text):
disabled, but louder than the desktop's grey. `cargo test --workspace --no-fail-fast`: 292 suites, 9 346 passed, 0 failed.

### Menu reorganisation IA-6 and IA-7 (2026-11-30)

Ruling IK's seventh and eighth milestones (`MENU_REORGANISATION_PROPOSAL.md` sections 4, 6.7 and 8). Grouping, names and
placement only; no graphics from the mockup. Every menu row keeps its id. Read at the symbols:
- **IA-6, one name "Pins" (P-12).** The CARTO tool ("Pins (P)", IA-5's key kept), its Context panel section and title fallback, the card's rename and
  delete lines, the strip hint, the place-search and vault fallbacks, the right dock's icon-family label, the Asset
  library's family (`asset_library_window.gd`, "Points of interest" before) and the status line (`app.gd::tool_word`:
  "Pins armed", never "Poi armed") and IA-5's two Bookmark tooltips all read Pins; the hand-placed icon rows of the landmark filter read "pin icons".
  "Point of interest" and "POI" are search aliases that arm the Pins tool (`command_index.gd::EXTRAS`); "Find on map"
  stays IA-3's alias of Search…. `actions.rs` already called the tool Pins, and no menu title changed, so the
  assistant's catalogue is unchanged.
- **D-6.** The WORLD dock's Travel library button and the journey planner's two notes read the live key of Story ▸
  Travel library… (`DccMenus.travel_library_key_suffix`, " (Shift+L)" or nothing on touch, rebinds followed) instead of
  a literal "(⇧L)".
- **T-1 to T-10.** Each stale path in a user-visible string is rewritten: Assets ▸ Import asset pack .zip… (CARTO's
  three, the Asset library's export line), Story ▸ Travel library…, Records ▸ Markdown vault…, the vault window's Refresh
  index button, "Export this region…" (the right dock's region action), CARTO ▸ Colours ▸ Colour management, and "WORLD
  dock ▸ Generate" for every "World ▸ Generate" (seven strings). The Run pipeline alias's blurb names the short bar's
  World menu.
- **IA-7, the short tablet bar.** World is File's WORLD band built by the one function File uses
  (`menus.gd::_build_world_band`: New world…, Generate world, Reset generation parameters, Reset one stage ▸, New world
  from selection…) plus Generation pipeline, Sculpt and Seed & size…; File leaves the band out on that bar. ☰ has **Fit
  world** (Ctrl+0) at its top level (`_build_fit_world_row`), and its Window submenu leaves Fit world out, so id 67 is one
  row per bar. The World popup routes 10, 18 and 600 through `_on_file` (not `_on_edit` as well: both answer 600).
- **IA-7, the phone.** The phone's menu exceptions are one table, `menus.gd::PHONE_ABSENT` (4.3's seven groups) and
  `PHONE_ONLY` (Gesture reference…), asked through `_phone_omits(key)` by every builder that drops a row; no menu builder
  tests `is_phone()` to drop a row any more.
- **Documents (risk 8).** `FEATURES.md` (Search, Pins, File ▸ Reset one stage, the Conflict tool, CARTO ▸ Style),
  `DESIGN_HANDOFF.md` and `TABLET_UI_SPEC.md` (the short bar as built), `ANDROID_UI_SPEC.md` (the exceptions table) and
  a dated-cut note at the top of `MENU_FUNCTION_AUDIT.md`.
- **Bars.** `tools/ia6_string_scan.py shell`: **0** user-visible literals naming an old path or name (the T table's
  Today column, "Point of interest", "POI", "Find on map"; it found 61 on `2355d260`); its self-test sees a planted hit.
  `tools/ia0_menu_dump.gd` on the four forms (desktop 1 600 x 900; wide tablet 1 700 x 1 000 and short tablet 1 100 x
  950 at density 1.0; phone 450 x 975 at density 1.171875): menu rows 341, 383, 392, 363 (unchanged), IA-0's bars PASS
  on each (0 shared `menu:` keys, every pinnable key resolves to its own row). `tools/ia7_dump_diff.py` against IA-3's
  dumps: RESULT PASS: 0 command-id changes on every form; the only path changes are the short bar's literal three (New
  world… and New world from selection… File -> World, Fit world ☰ ▸ Window -> ☰); the only text change the Pins family's
  Icon families row; accelerators unchanged (38, 36, 36, 34); the short World equals File's 15-row band plus the three
  rows; the phone equals the desktop minus exactly the 18 rows of 4.3, plus only Gesture reference… and the touch rows
  (Handedness, UI scale, the pen link). `tools/ia3_dump_diff.py` against IA-2's: PASS on desktop, wide tablet and phone;
  on the short tablet its two failures are exactly IA-7's moves of ids 10 and 18.
- **Real input** (`tools/ia7_menu_drive.gd`, extending IA-3's drive): each form opens every menu of its bar by a real
  click or finger, one frame each, opened and looked at (desktop 8, wide tablet 8, short tablet 5, phone 8 through
  MENU); the index holds the tool as "Pins", and "Point of interest", "POI" and "Find on map" once each as running
  aliases, the first arming the Pins tool; on the desktop the status line reads "Pins armed". Short tablet: File has no
  New world… row, World ▸ Reset generation parameters put a moved parameter back, World ▸ New world… opened the dialog,
  ☰ ▸ Fit world returned the zoom to `reset_view`'s (1.57913 vs 1.57913 after 2.87796). 0 failed on each form (the two
  tablet runs were made before the status-line check and the Asset library family rename were added; the desktop and
  phone runs are on the final tree).
- **Mutants** (exact literal, restored in a `finally`), each KILLED: the "Point of interest" alias retitled (the drive:
  found 0 times); `tool_word` returning `id.capitalize()` (the drive: the status line reads "Poi armed");
  `_phone_omits` returning false (the dump diff: 18 phone ids gained, 5 failures); World's `_build_world_band(p)` call
  deleted (the dump diff: 14 ids lost on the short bar); the right dock's "Export this region…" put back to "Send to
  Data ▸ Export" (the scan: HITS 1).
- **Probes updated and re-run:** `_pc9menus` (the short bar's World and File, ☰ ▸ Fit world): desktop 105/0, short
  tablet (1 024 x 768) 93/0, phone 9/0; `_fl2` (the tool's index title is Pins) 63/0; `_sessionmode` (New world… and
  New world from selection… are World's on the short bar) desktop 53 checks, 1 failed, the same "kept: the Journey
  planner opens" failure IA-3 recorded on `origin/main` (not this change). Not re-run: the IA-3 set's other probes,
  whose rows IA-6/IA-7 do not move.
- **Not done, done by Ruling IN item 4 (2026-11-30):** user-visible Rust strings said "point of interest" (`poi_bridge.rs::NOUN`
  in the history rows, `pack_report.rs` family label, the vault template folder `template.rs`); all three now say "pin"/"Pins",
  and the vault folder has the migration the owner asked for (see "Ruling IN item 4 and the phone-scaling leftovers").
- **Rebased onto IA-5** (`052fba23`; conflicts in CARTO's tool label, `STATUS.md` and row 5a, merged by hand). Re-run on
  the rebased tree: the scan (0), the four dumps and `ia7_dump_diff.py` (which allows exactly IA-5's one new command
  row, Bookmark the selection, id 1300, Ctrl+B), the drive on desktop, short tablet and phone, and IA-5's own drive on
  the desktop (its P key arms the tool now labelled Pins): scan HITS 0; dump diff PASS, menu rows 344, 386, 395, 366 and
  accelerators 39, 37, 37, 35 (IA-5's Bookmark rows and Ctrl+B); the three drives 0 failed each; IA-5's drive 0 failed;
  results in `rebased_*.txt`. `cargo test --workspace --no-fail-fast` on the rebased tree: 293 suites, 9 348 passed, 0 failed.
- Evidence: `cartalith-native/docs/evidence/menu-reorg-ia7/`.

### Menu reorganisation IA-5 (2026-11-30)

Ruling IK's sixth milestone (`MENU_REORGANISATION_PROPOSAL.md` 3.1 to 3.3, section 8 row IA-5; Q6, Q7 and Q13 at their
defaults). Grouping and placement only; no mockup graphics.
- **Ring.** Lasso joins CIVIL's Territory sub-ring (`CivilizationWorkspace.ring_slots`: Add · Subtract · Lasso, arming
  `territory_lasso`). Ring slot ids per domain, dumped from `ContextBroker.ring_collect` on origin/main and on this tree:
  WORLD 37 = 37 and CARTO 33 = 33 identical; CIVIL 25 -> 26, the one added id `NE/Lasso`. No slot moved (Q7). (The IA-0
  dump carried no ring ids, so the before-picture is this tree's own origin/main run.)
- **Keys.** C arms Conflict (CIVIL) and P arms Point of interest (CARTO), bound through their TOOLS labels
  (`DccWidgets._tool_entry`). Checked free first against `GLOBAL_TOOL_ENTRIES`, every workspace `tools_block` (V M R B
  S T ⇧T W ⇧R I L) and every bare-letter key handler in `shell/`; in WORLD both keys arm nothing. Tools reachable from a
  ring slot or a key: **14 of 14** (Conflict and Pins by key, Lasso by the ring and ⇧T).
- **Card (3.2).** Select culture moved to OBJECT; "Start conflict here" in CIVIL's PLACE HERE (arms Conflict and places
  its first point through the tool's own click handler; Q6); "Delete conflict" while a conflict is the selection;
  "Make this sphere a faction" on a city-state seat (the right dock's `promote_sphere` call); "Political history of
  <faction>" on a claimed cell; the INFO section's ☆ Bookmark / ★ Remove bookmark (`ContextBroker.bookmark_rows`, one
  bindable hit, every `ContextNote.BINDABLE` kind). Not built: the icon card's Show settlement / Show landmark, and
  Region's renamed Export row (left for IA-6/IA-7).
- **Province pick: dropped.** No per-cell province answer reaches the shell: `sample_cell` (`sample_bridge.rs`) carries
  no province key and no `#[func]` returns a cell's province (`provinces()`, `province_cell_counts()` and the boundary
  texture are whole-world). Per section 3.2's rule, only engine-backed rows ship, so the Province row is not offered.
- **Delete conflict: 3 doors** (today 1), one implementation, `RightDock.delete_conflict`: the Conflict context's
  button, the card row and a Delete on each Conflicts window row. Deleting the selected conflict clears the selection
  (found by the drive: the card kept offering Delete for a conflict already gone).
- **Bookmarks: four doors** to `DccApp.toggle_bookmark`: the Recent & bookmarks module (as built), the card row, a ☆ / ★
  in the Context panel header (desktop and tablet; `RightDock.refresh_bookmark_star` re-reads it after any door), and
  Edit ▸ Bookmark the selection (Ctrl+B, checked free; typed into a field it stays the field's) with Edit ▸ Bookmarks ▸
  listing them (`DccMenus._build_bookmark_rows`, ids 1300 / 1301 and list block `ID_LIST_BOOKMARKS`, so its rows are
  unpinnable like every data list). The phone has no panel header (`RightDock._panel_chrome`), so its selection sheet
  has no ☆; the phone reaches bookmarks by the card row and MENU ▸ Edit.
- **Phone peek card, settlement with every row** (Sevjuniana, seed 24601, 450 x 975 at density 1.171875): the sheet at
  its half detent is 466 px against a 585 px cap (0.60 of 975), so it stays within the detent; its row list does not fit
  without scrolling, before or after: 19 rows, 1 013 px of content in 415 visible on origin/main; 22 rows, 1 163 px
  after (Political history, Start conflict here, Bookmark).
- **Assistant catalogue.** `cartalith-llm/data/action_static_sources.json` regenerated: three new card ids and the
  `territory_lasso` tool (the ring's `arm_tool` literal). `actions.rs` describes each: the lasso in `TOOL_REVIEW`,
  `civ.start_conflict` in `CONTEXT_REVIEW` (a draft point only, like `civ.start_way`), `civ.promote_sphere` in
  `DESC_ONLY` (an engine write, listed but not proposable); `civ.conflict_delete` is refused by the guard's "delete"
  word. `tests/params_it/ac2_actions.rs` pins move with them: tools 14 -> 15, context entries 26 -> 28 (34 scanned, 6 refused).
Checked with real input: `tools/ia5_ring_card_drive.gd` (right-click on desktop, a finger hold on tablet 1700 x 1000 at
density 1.0 and phone 450 x 975 at density 1.171875; real key events for C, P, ⇧T and the rest, Ctrl+B and the Edit bar
menu on desktop) green on all three forms. Six mutants (`tools/ia5_mut.py`, desktop, applied to a scratch copy) each
turn their named check red: no Lasso child, no "(C)", no Bookmark row, no Conflicts window Delete, no card Delete
conflict, no Ctrl+B. Re-run on the tree rebased onto IA-3 (`2355d260`): green on all three forms; `cargo test
--workspace --no-fail-fast` 293 suites, 9 348 passed, 0 failed. Evidence `cartalith-native/docs/evidence/menu-reorg-ia5/`. Left: the Journey planner's Shift+J as
a row accelerator (D-5, from IA-3's note) was not taken up.

### Menu reorganisation IA-3 and IA-4 (2026-11-29)

Ruling IK's fourth and fifth milestones (`MENU_REORGANISATION_PROPOSAL.md` section 2, section 8 rows IA-3 and IA-4; owner
answers Q2 to Q6 at their defaults). Grouping and placement only; no graphics from the mockup. Every moved row keeps its
id. Read at `menus.gd`:
- **File** has three bands. WORLD: New world…, Generate world, Reset generation parameters and Reset one stage ▸ (from
  Edit, Q4; ids 600 and 610-619; the short tablet bar keeps them in its World menu, as it keeps Generate world), New world
  from selection…. PROJECT: Open project… to Share project…. FILES IN AND OUT: Import ▸ (from Records, Q2; route ids
  400-404, node `WorldImport`) and Export ▸. The STORAGE LOCATIONS band (Change locations…, the four readouts) and both
  signposts are gone (Q3): `Preferences ▸ Storage locations…` is the dialog's one menu door. Export lost Print sheet and
  VTT battle map (Q5).
- **Edit**: Find on map… is **Search…** (id 23, Ctrl+F; the dialog is titled Search too). No reset rows.
- **Assets**: the Marker style submenu is gone (D-20); CARTO ▸ Style holds the choice and the index lists it as a dock row.
- **Records**: no signposts; World data tables… and Name styles… close RECORDS; a **RULES** band with Settlement types…
  (739, `app.open_settlement_types()`) and Generation rules… (740, the window's `open()`; IA-2's declared CIVIL row for it
  went); TECHNICAL is **TOWN LAYOUTS**; SOURCES & VALIDATION is Definitions alone (the five gap routes left the menu, Q5).
- **Story**: Draw a conflict is gone (Q6); the CIVIL palette's Conflict tool is its home.
- **Preferences**: Lighting rig defaults **for new worlds**, Relief exaggeration **for new worlds**, Clear caches **(all
  worlds)…**; Anti-aliasing · anisotropy, 3D viewport defaults and the three disabled GPU radios are gone (Q5).
- **Window** has three bands. MAP VIEW (IA-4): **Fit world** Ctrl+0 (`reset_view`), **Zoom in** Ctrl+= and **Zoom out**
  Ctrl+- (`zoom_step` by `ZOOM_BUTTON_STEP`), **Layers…** (the map button's own signal), 3D view, 3D capability ▸,
  Diagnostics overlay. REGIONS: Left dock, **Show Context panel**, the Context panel ▸ submenu, **Timeline strip**,
  Status bar, Domain rail. WORKSPACE: Workspace ▸, Session mode, Open windows ▸, Layouts ▸, Reset layout. The MAP VIEW
  rows ignore their key when a text field has focus (`_typed_into_field`).
- **Search keeps the old names** (`command_index.gd::EXTRAS`): "Zoom to fit" (X-11's pointer) now runs Fit world, "Find on
  map" runs Search…, "Change locations" runs Storage locations…, "Draw a conflict" selects CIVIL and arms the Conflict
  tool; "Records ▸ Import" points at File ▸ Import. An alias row runs the row it names and is never pinnable.
- **Pins** (`DccSettings.PIN_KEY_MOVES`): `menu:17` reads as `menu:56`, `menu:727` as `tool:conflict`,
  `dock:civilization.generation_rules` as `menu:740`. Rebinds and the assistant's catalogue key by id or constant name,
  which did not change; `actions.rs` is unchanged (the retired constants `ID_STORAGE`, `ID_STORY_DRAW_CONFLICT` stay
  defined so their ids are never reissued).
- **Bars.** The IA-0 dump re-run on all four forms and diffed by `tools/ia3_dump_diff.py` against IA-2's, which
  classifies every command id as unchanged, moved, renamed, dropped or added against literal tables written from
  section 2: RESULT PASS on desktop, wide tablet, short tablet and phone. Menu rows 363 -> 341, 405 -> 383, 414 -> 392,
  385 -> 363; 0 id changes among command rows; accelerators 35 -> 38 on the desktop (Ctrl+0, Ctrl+=, Ctrl+- added, none
  used twice; 33 -> 36 on the tablets, 31 -> 34 on the phone). IA-0's own bars hold on every form (0 shared `menu:`
  keys, every pinnable key resolves to itself). File's popup on a touch tablet at density 1.0: **954 px** tall uncapped (1 700 x 1 000; the
  audit measured 951), so not shorter: the four rows that left (net) are paid back by three band labels. X-19's
  misfire is held by the placement cap (`dcc_shell.gd::_fit_popup_below`, `14ad8908`): on its repro (1 600 x 900
  `--density=1.0`) 10 mouse clicks on File ran **0** rows (popup window at y 31 under the press at y 26, capped at 849
  and scrolling), a finger likewise, and Down and Enter reach the last row, Export (`tools/x19_file_drive.gd`).
- **Real input** (`tools/ia3_menu_drive.gd`; a bar entry opened by a mouse click, the row taken with Down and Enter,
  since a hover walk never focused a bar-menu row in this shell): desktop 1 600 x 900, 36 checks, 0 failed. File ▸
  Reset generation parameters and Reset one stage ▸ 01 Planet put a moved parameter back; File ▸ Import ▸ Heightmaps
  and Records ▸ Definitions open the Data manager; Edit ▸ Search… opens the dialog titled Search; Records ▸ Settlement
  types… and Generation rules… open their windows; Preferences ▸ Storage locations… opens its dialog; Window ▸ Zoom in
  and Zoom out step the zoom by 1.35000 and Fit world returns it to `reset_view`'s (1.20442 vs 1.20442); Ctrl+= and
  Ctrl+- through `Input.parse_input_event` step by 1.35000, Ctrl+0 returns to the fit within 1e-3, and Ctrl+- in the
  focused search field leaves the zoom alone; Layers… opens the popover; Show Context panel and Timeline strip toggle
  their regions; ". zoom to fit" typed into the real field draws the row, which runs Fit world; the five old titles
  are found once each. Wide tablet 1 700 x 1 000 (density 1.0) and phone 450 x 975 (density 1.171875, fingers): File ▸
  Reset generation parameters runs and Window ▸ Fit world frames the world, 0 failed each. Frames opened: the File,
  Records and Window menus open, the search row, Ctrl+0, Layers, and the tablet and phone after their rows.
- **Mutants** (`tools/ia3_mut.py`, exact literal, restored in a `finally`), each KILLED: Reset generation parameters
  built on id 607 (the dump diff: "id 600 is gone but is not in the drop table"); the "Find on map" alias line deleted
  (the drive: found 0 times by title); Fit world built with no accelerator (the drive: Ctrl+0 left the zoom at 1.62596
  against the fit's 1.20442).
- **Probes updated** for the moves (risk 2): `_pc9menus`, `_storymenus`, `_fileedit`, `_sessionmode`, `_xcheck`,
  `_pinmoves`, `_cl11` (G9), `_ms1swap` (the dialog title), `tools/x18_pin_drive.gd` (an old `menu:17` pin opens the
  storage dialog through the move), `tools/x19_file_drive.gd` (ten mouse legs; the last row is Export now),
  `tools/ia2_dock_drive.gd` (Generation rules is a menu row). Re-run on this tree: `_pc9menus` desktop 105/0, tablet
  (1 024 x 768, the short bar) 93/0, phone 9/0; `_storymenus` desktop 97/0; `_cl11` desktop 116/0; `_pinmoves` 19/0;
  `_fileedit` 40 checks, 0 failed (headless; it exits 0xC0000005 at teardown after its PASS line); `x18_pin_drive` 0
  failed (an old `menu:17` pin draws "Storage locatio…" and opens the storage dialog); the IA-0 dump's own bars on all
  four forms. Stale checks found and fixed on the way, each failing on `origin/main` too: `_pc9menus`' phone row count
  (five; three since IA-1), `_storymenus`' export presets (no `coast`, since `1d00869f`), `_fileedit`'s loop over a
  MenuButton freed by a generation. Still failing on `origin/main` and here alike, not this change's: `_sessionmode`'s
  "kept: the Journey planner opens" (armed tool stays inspect; 53 checks, 1 failed on both trees) and `_xcheck`'s three
  old literals (7 MenuButtons, 18 accelerators, Delete disabled with nothing selected).
- `cargo test --workspace --no-fail-fast` on the rebased tree (`d1b23630` + this): 293 result lines, 9 348 passed, 0
  failed, 208 ignored. No `.rs` changed here.
- Left for IA-5: Edit ▸ Bookmark the selection (Ctrl+B) and Bookmarks ▸, and the Journey planner's Shift+J as a row
  accelerator. Left by Q5's list: the Data manager's Locate button (a window internal). Evidence:
  `cartalith-native/docs/evidence/menu-reorg-ia3/`.

### Menu reorganisation IA-2 (2026-11-29)

Ruling IK's third milestone (`MENU_REORGANISATION_PROPOSAL.md` section 8 row IA-2, 6.4; audit G-7): every dock action
6.4 lists is a command-index row now, `kind: "dock"`, keyed `dock:<domain>.<slug>`. A dock call site marks its control
with `DccWidgets.as_command(button, slug, title, why_not)`; `Workspace.command_rows()` walks the built dock for marked
controls (CIVIL's walk includes the composed Infrastructure panel, CARTO's the Render panel and the colour paint
tools), and `CommandIndex._add_dock_commands()` turns them into rows. A press (search or chip) runs the control itself
(`_fire_dock()`: its `pressed`, a toggle's `button_pressed`, or, for a choice, `DccShell.reveal_dock_control()`, which
opens its category and its list), so nothing is implemented twice. Declared rows for commands whose only control is
outside the dock: the WORLD pill's PIPELINE and SCULPT (`WorldWorkspace.command_rows`, the segment's own
`_on_mode_switch_pressed` binding) and Generation rules… (`CivilizationWorkspace.command_rows`, the window's `open`).
Settlement types… is its CIVIL dock button. Q11: plain actions and toggles are pinnable; a choice (Bake depth, Marker
style), a style preset (its variants are tile chips), Save / Load look (the name field, the Saved pick), Place this
family, Apply base, the Commit / Discard draft rows and the per-family Arm all / Arm none rows are not, each with its
reason. Availability is the control's: disabled gives its tooltip, hidden (Un-finalize on an unfinalized world) says
the dock does not offer it now.
- **Counts.** With a generated world: 91 dock rows (WORLD 21, CIVIL 34 with 6 landmark families x 2 arm rows, CARTO
  36 with the 18 presets). The IA-0 dump re-run (no world): index rows desktop 504 -> 587, wide tablet 536 -> 619,
  short tablet 540 -> 623, phone 517 -> 600, N = 83 on every form; menu rows unchanged (363, 405, 414, 385) and every
  ROW line identical apart from the live Working set readout's value; every IDX line of the before-picture still
  present, the 83 added all `dock:`; pinnable 113 -> 146. The fixture pins re-store byte-identically (desktop).
- **Bars.** All 59 listed actions (6.4 as written, presets once) found by a `.` search of their exact title (New seed,
  Generate roads, Settlement types also typed into the real field: Ctrl+F on desktop and tablet, the Search button on
  the phone); 55 dock rows fired through `CommandIndex.run_search`, each moving a counter on its own control by exactly
  one (not fired: the 2 choices, the 3 declared rows, rows the dock does not offer now, and 13 that rewrite the world, open a file dialog or take over the screen; those are listed and searched); Show fauna, Settlement
  types and SCULPT / PIPELINE give the same side effect from the control and the row; Q11 checked on 6 plain and 9
  refused rows, and the Customise window's refusal sentence for an argument row.
- **Fixes found by real input.** A desktop star in the Find dialog stored the pin but drew no chip until the next
  domain change (`_toggle_star` refreshed only the phone's bar; it now refreshes `DccApp._quick_bar` too). Dock rows
  read "WORLD dock" in the search list, the phone MENU Quick row and the drawer (not "WORLD dock menu"). A title is
  taken when the control is marked: the phone draws dock buttons in capitals, and the first phone run indexed "NEW
  SEED".
- **Assistant.** `cartalith-llm`'s action catalogue reads only `kind == "menu"` rows (`llm_actions.gd::facts`); no
  title or key it reads changed, so `actions.rs` is unchanged.
Checked with real input: `tools/ia2_dock_drive.gd` on desktop 1600 x 900, wide tablet 1700 x 1000 (density 1.0) and
phone 450 x 975 (density 1.171875), 0 failures each (search, run, pin by the star with a finger on the phone, run the
pin from the bar chip or MENU ▸ Quick). Mutants (`tools/ia2_mut.py`, desktop): Generate roads' mark deleted (row not
registered) KILLED by 3 checks; both pill rows bound to mode "a" (a different callable) KILLED; the new bar refresh
replaced by `pass` KILLED (a first form deleting the line was a BUILD_ERROR, recorded). `_ms9_probe` gains a dock arm
(runnable from search exactly when available; `--only dock`, desktop: 115 checks, 0 failed). `_cmdindex_probe` fails one check ("13 registered toggles", got 11) on
`origin/main` too. Runs, dumps, frames and the launcher copy: `cartalith-native/docs/evidence/menu-reorg-ia2/`.

### EF-9 discrete-model bridge removed (2026-11-29)

`ef9_bridge.rs` re-opened at each `#[func]` and the callers searched in Rust, `godot-project` (`.gd` and probes) and
tests. **Live** (the viewport's continuous model, `viewport_host.gd::_ef9_plan`, `view3d_quadtree.gd::_sync_boost`):
`lod_continuous_level`, `lod_ef9_gain`, `lod_ef9_plus_one_threshold`, `lod_ef9_boost`, `lod_ef9_boost_texture`,
`lod_ef9_boost_tiles`. **Probe-only, kept**: `lod_synthesize_tile_conformed` (`_lodsweep_probe.gd` times a tile
conformed on all eight sides). **Removed, zero callers**: `lod_ef9_select` and `lod_request_tile_conformed`, their
`engine_bridge.gd` wrappers (themselves called by nothing), `ef9_ensure`, `basis_name` with its test, and the
`Ef9Cache` fields they alone filled (importance field, Q2 policy inputs, tile scores). The cache key string is
unchanged, so rebuild timing is too. The engine functions they called (`subdivision::select_tiles` and
`conform_plan`, `importance::PolicyField`) and `lod_worker`'s non-zero conform mask now have only tests and
`cartalith-civ`'s `ef9_mixed_edges` as callers; they stay until the owner says to drop the discrete model's engine
half. **EF-9.5** (incremental importance refresh) has no function, and no ruling drops it, but the cache it would have
refreshed is gone: the boost field is rebuilt whole off the main thread (Ruling CL item 4).

### Annotation-pass defects and `tile_rivers`' ease (2026-11-29)

Each row of `OUTSTANDING_WORK.md`'s two lines, verified at the symbols:
- **`GF11_*` constants** (`tests/params_it/gf0_geology_harness.rs`): already closed by `876ae9c7`
  (`gf11_constants_agree_with_the_rule_text` reads each number out of `GF11_RULE`); the row was stale. Mutant
  `GF11_B4_RATIO` 2.0 to 2.1 turns it red.
- **`lod_d4`'s `the_glacier_field_stays_inside_its_budget`** (`tests/render_it/lod_d4_ice_and_snow.rs`): the literal
  10 739 712 was asserted against `2048 * 1311 * 4`. Now the budget half builds the real field at 2048 x 1311
  (`build_glacier_potential`) and measures `size_of_val` of what it returns; the `TileFields::bytes` accounting half
  is kept.
- **`landmark_dict_tests`** (`cartalith-godot/src/lib.rs`): they were `#[ignore]`d because `VarDictionary`/`GString`
  panic without a Godot engine. They now run: each reads the key literals out of its builder's `dict!` block and
  compares them with the contract's key list; the `class` and `limit` tokens are asserted on the plain-Rust `as_str`.
  No longer covered: that `caps` is a Dictionary of per-kind entries (a value-shape claim). Mutant: renaming
  `"rejected_cap"` turns one red.
- **`export_session`**: the module-wide `allow(dead_code)` is gone. Deleted `ExportSnapshot::appearance`,
  `ExportSessionCore::plan` and the never-read `Parts::map_width_km`; `begin` and `terrain_thread_name` are
  `#[cfg(test)]` (production uses `begin_with`); `BandFeed::rendered_on` has a named `cfg_attr(not(test), allow)`.
- **`tile::tile_rivers`' ease**: "the reference ease" is `channel_threshold`'s `(1 + 8*slope_n)^(-|ln density|)`
  factor, which the world pass drops on the integrated-drainage path (the river-comb fix, 2026-10-05). `tile_rivers`
  took the reference path unconditionally, so a tile at a density other than 1 would bring the comb back. It now
  takes `integrated: bool` (the world's existing `integrate_drainage` §7p switch, so no new switch) and calls
  `build_channels_core` with it; `false` is the reference path, bit for bit. It has no non-test caller
  (`ZOOM_REFINEMENT_SCOPE.md` EF-1), so whoever wires it passes `WorldState::integrated_drainage`. Test
  `tile_rivers_integrated_drops_the_slope_ease_away_from_density_one`; passing `false` always turns it red.

### Menu reorganisation IA-0 and IA-1 (2026-11-29)

Ruling IK's first two milestones (`MENU_REORGANISATION_PROPOSAL.md` section 8), no menu moved:
- **IA-0, ids.** The last 7 shared `menu:` keys are gone: every popup built from data or a ladder (Recent worlds, Icon
  families, Texture sets, Render quality, Undo history, Devices, Multi-GPU mode, CPU worker threads, VRAM budget,
  Fallback when VRAM full, Window ▸ Workspace, Open windows) numbers its rows from its own block,
  `DccMenus.ID_LIST_FIRST` (200 000) + n x `ID_LIST_SPAN` (1 000), and its handler subtracts the base to get the index it
  always read. `CommandIndex._is_index_popup` reads an id in `[ID_LIST_FIRST, ID_LIST_END)` as the mark id 0 was, so
  those rows stay unpinnable. No pinnable key changed (113 on the desktop, the same keys and titles as before), so
  `DccSettings.PIN_KEY_MOVES` stays empty. Before-picture, `cartalith-native/docs/evidence/menu-reorg-ia0/dump_*.txt`
  (`tools/ia0_menu_dump.gd`, every row with id, kind, state, accelerator, and every command-index row with its pin key):
  menu rows desktop 363, wide tablet 405, short tablet 414 (known density 1.0 at 1700 x 1000 and 1100 x 950), phone 385
  (450 x 975 at 1.171875); on `origin/main` the same walk gave 363, 405, 414, 388, the proposal's counts, and IA-1's three
  phone rows are the difference. Shared `menu:` keys 0 (7 before), pinnable rows resolving to another row 0, list rows
  pinnable 0; the 28-pin `[quick_bar]` fixture written by the shipped writer on `origin/main` reads back with every pin
  resolving to its stored title and re-stores byte-identically. Each list popup's handler, fired with its row's own
  id, still sets what the row names (workspace, quality, threads, VRAM, fallback, undo budget, icon families).
  Not given ids: submenu parent rows (`add_submenu_item` without an id still takes its index; the index does not key
  them, so no pin can meet one, but on the phone Stylus and Diagnostic trace moved 34 to 33 and 37 to 36 with X-9's
  row gone) and the counter ids of rows that run nothing (positional by build order). IA-3's "0 id changes" bar should
  read command rows, or give those stable ids first.
- **IA-1, phone.** G-16: MENU's root always shows Quick; with nothing pinned it is one line ("Nothing pinned yet.
  Customise… adds commands; a long-press on a MENU row pins it.") and Customise… (`phone_menu.gd::_fill_quick`); the
  drawer grip still mounts only once a pin exists. Q10: a hold of 0.45 s (`DccShell.PHONE_UNDO_HOLD_SEC`) on a MENU
  action row pins it (`_hold_to_pin`, `_pin_row`, `_row_input`'s hold timer) through the same `quick_bar_add` and
  toasts the result; it only adds (a pinned row says so and points at Customise), and the hold does not run the row.
  X-16: `Window ▸ Context panel` on the phone is Inspect, Note, Ask (Pin and Follow not built there). X-9: Preferences'
  edge-slider row is not built on the phone. Desktop and tablet unchanged (row dumps identical apart from ids).
Checked with real input: `tools/ia1_menu_drive.gd` (phone with fingers: the empty Quick, a hold on Help ▸ About pins
it without opening it and a tap still opens it, the 3-row Context panel, Preferences; tablet and desktop with mouse
clicks on Window and Preferences as controls) and `tools/ia0_menu_dump.gd` on all four forms. Mutants, each red: two
list blocks sharing a base (3 shared keys), the index-popup range check deleted (list rows pinnable), a handler's
base subtraction deleted (fallback check), and one per IA-1 item. Probes updated for the new ids or the phone's new
Quick: `_prefwinhelp_press` (0 failures), `_gsw_probe` (339 checks, 0 failed), `_busysync_probe` (93, 0),
`_pc7windows_probe` (140, 0), `_quickbar_phone_probe` (its two Quick checks pass; its two overflow fails at 393 px are
the same on `origin/main`). Runs, frames and the launcher copy: `cartalith-native/docs/evidence/menu-reorg-ia0/`.

### Audit fixes G-15, X-18, X-19 (2026-11-29)

Three shell rows from `MENU_FUNCTION_AUDIT.md`, shaped to Ruling IK (`MENU_REORGANISATION_PROPOSAL.md`):
- **G-15 (IA-1's Q9 item).** On the phone a Measure or Region reading now raises the selection sheet at its peek
  (`right_dock.gd::_show_reading_on_phone`, `dcc_shell.gd::phone_show_right_sheet(true)`, `RIGHT_SHEET_PEEK_DP`): a
  strip above the bottom nav with the header and the lead value, on the second point (not the first, which has no
  reading). Taps from the second point to a visible reading: 0 (was 4). The map above takes the next point; a tap on
  the header raises it full-screen (`_on_right_sheet_head_input`); every other open is full-screen as before.
  Follow-up the same day (verifier): only one sheet shows above the nav. An open domain sheet drops to its peek while
  the strip is up and returns to its detent when the strip closes (`_detent_before_reading`,
  `_restore_detent_after_reading`); the strip stands on its drawn top (`_place_reading_strip`) and is 180 dp, so the
  value and the segment line are whole. Checked for Measure and for Region select (a finger marquee): the two rects do
  not overlap and the labels lie wholly inside; mutant (no collapse) goes red.
- **X-18 (part of IA-0).** Rows that run nothing (`menus.gd::_todo`, `_readout`, `_signpost`) take ids from
  `DccMenus.ID_NO_COMMAND_FIRST` (100 000) up, globally unique, instead of their index; `CommandIndex.find_pin` skips
  readouts; Export atlas moved from 82 (Deselect's) to 89. No pinnable key changed (the 106 before are all present,
  unchanged), so `DccSettings.PIN_KEY_MOVES` (old key to new key, applied in `_scan_pins` on every `[quick_bar]`
  read) ships empty. Pinnable rows resolving to another row: 0 (was 1, Change locations); a pinned Change locations
  chip opens its dialog. Seven real commands became pinnable that a readout or to-do at index 0 had marked as a data
  list (`_is_index_popup`): Help's About, Credits, Keyboard reference, Generation info and Save diagnostic report,
  Re-test 3D, and the lighting rig's Use the engine's own rig (113 pinnable, was 106).
- **X-19.** A bar menu taller than the room below its button is capped there and scrolls
  (`dcc_shell.gd::_fit_popup_below`, on `about_to_popup`), so the click that opens it is never over a row. At
  1600 x 900 `--density=1.0` and the legacy 1280 x 800 touch window, a mouse click and a finger on File open it with
  nothing run, and Down and Enter still reach Change locations….

Checked with real input: `tools/g15_measure_drive.gd` (phone 450 x 975 at density 1.171875), `tools/x18_pin_drive.gd`
(desktop), `tools/x19_file_drive.gd` (both touch windows), `_pinmoves_probe.gd` (headless; a current-format
`[quick_bar]` written by the shipped writer round-trips byte-identically). Each has a literal mutant that turns it red.
Runs and frames: `cartalith-native/docs/evidence/menu-audit-fixes-2026-11-29/`. The rest of IA-0 (the 7 keys still shared by data and
ladder popups, the per-form dump) is "Menu reorganisation IA-0 and IA-1".

### Quick bar glyphs on Android (2026-11-29)

Owner report: the tablet quick bar's `+` did not show on Android. Cause (read at `quick_bar.gd`): the chip was U+FF0B
FULLWIDTH PLUS (and the overflow chip U+22EF), in no bundled face and in no non-CJK Android font; Windows drew it through
Segoe UI Symbol and hid the bug. Now the chips are Plex Mono's own `+` and `…` (and `quick_bar_window.gd`'s two button
labels), with the overflow chip's nudge re-measured (`_nudge(_more, -3)`, the `+` needs none; `_alignment_probe.gd` desktop and
tablet green). **Audit:** 107 distinct non-ASCII codepoints in the shell's string literals; 26 are in both bundled faces, **81 are
in only one or neither** (9 Fira Sans only, 12 Plex only, 60 neither: `▸` x246, `●`, `⧉`, `⇧`, `✓`, `✕`, `⚠`, the
markdown editor's box-drawing). Read from the OnePlus 6T's own `/system/fonts` and `/product/fonts` (adb pull, 2026-11-29, every
cmap read by `cartalith-native/tools/font_coverage.py`, Noto Sans CJK excluded because it holds U+FF0B and the 6T still drew
tofu): **all 81 are carried by a non-CJK system font; U+FF0B was the only codepoint with none.** The Pad's own fonts were not
read (not connected). A bundled subset symbol font was weighed and not added: it needs a download, a subsetter (fontTools is not
installed), a licence file and changes 246 visible `▸` glyphs, against one substituted character; add one (Noto Sans Symbols 2, SIL
OFL 1.1, subset to the 81) only if the Pad run below lists a `NONE`. **Guard:** `godot-project/_glyphcover_probe.gd`
(headless, `--script`; `-- --self-test` injects U+FF0B) fails on any string codepoint that is not in both bundled faces or in
its `SYSTEM_FALLBACK_OK` list (the 6T measurement); mutants: `＋` back in `quick_bar.gd` and in `quick_bar_window.gd`
turn it red, `⋯` (allowed) survives as the control. **Windowed:** `godot-project/tools/quickbar_glyph_drive.gd` on tablet
(1700x1000 touch) and desktop re-fonts the chip with no system fallback (the Android mimic), measures the glyph's ink by
difference (`+` 16 px; the old U+FF0B draws Godot's 88 px "FF 0B" tofu box) and clicks the chip to open Customise; the phone has
no quick bar (CQ-6). Device leg: `OUTSTANDING_WORK.md`, "Device passes".

### Menu reorganisation proposal, Ruling IA (2026-11-29)

`MENU_REORGANISATION_PROPOSAL.md` (queue item 5a) designs Ruling IA from `MENU_FUNCTION_AUDIT.md`: two placement axes (the eight menus for global jobs, one home each; the palette, cartwheel, card and Context panel for what the selected domain, tool or object offers), every audited function's new home in a move table, the card per object kind, the phone's written exceptions, a pin-key migration rule (`CommandIndex._disambiguate_pin_keys`, `DccSettings` `[quick_bar]`), milestones IA-0 to IA-7 with bars, and owner questions Q1-Q14. Interactive mockup: `design/menu-reorg-2026-11-29/index.html` (colours from `dcc_theme.gd`). **Proposal only: no product code changed, nothing built; the owner's answers are pending.**

### Menu and function placement audit, verified (2026-11-29)

`MENU_FUNCTION_AUDIT.md` (queue item 5) maps every user-facing function to its homes on the desktop, tablet and phone. A verifier pass (a Sonnet 5.5 session, not the Opus-high the queue names, with no Fable
advisor) gave each of its 79 table rows a verdict (72 confirmed, 5 partly, 1 wrong, 1 not re-run), added 25 function rows (section 2.16), 2 stale-path and 3 gap
findings, and ran a windowed pass with real input on the desktop (1600 x 900), the tablet (1280 x 800 and 1100 x 800) and the phone (a 384 x 832 dp window). Checked at:
`DccTheme.classify` (a touch window is a tablet only at 900 dp of shortest side), `CommandIndex.build` and `search_block`, `viewport_host.gd::_build_navpad`, `menus.gd`
(`_help`, `_docs_dir`, `_build_context_panel_menu`, the `ID_*` constants). No code changed; frames and run logs are in
`cartalith-native/docs/evidence/menu-audit-verification-2026-11-29/`.

**Verified on Opus (2026-11-29, the pass the queue names; Claude Opus 5.5 at high effort, no Fable advisor available to
the session).** It re-judged the PARTLY and WRONG verdicts at their symbols (P-12 and G-7 now CONFIRMED; X-2, X-10, T-8
upheld; G-15 PARTLY: the phone's Measure reading is four taps away through `MENU ▸ Window ▸ Context panel ▸ Inspect`,
because `right_dock.gd::show_measure` does not raise the sheet), spot-checked 22 CONFIRMED rows (all held), traced both
anomalies windowed (the touch-tablet File one is X-19: a pointer click on a File popup shifted over its button runs
`New world…` below about 1 000 dp of height; a finger through Godot's touch emulation did not), reached the phone's ⋮
popover, quick drawer and tool fan (the undo chip only as a hidden node), and found a dead pin key (X-18: `CommandIndex.find_pin` resolves
`menu:17` to a File readout) and a hidden phone quick-bar door (G-16). It added the selection-scoped actions (section
2.17) and every window's internal actions (2.18). No code changed; runs, frames and the scan script are in
`cartalith-native/docs/evidence/menu-audit-opus-2026-11-29/`. What is left is queue item 5a and three shell rows in
`OUTSTANDING_WORK.md`.

### Zoom regression: the markers' bank points off the main thread (2026-11-29)

The live map's marker call no longer builds every settlement's bank point on a new zoom step (owner report 2026-11-23
(b)). Profiled at `bank_site::bank_points_at`: the per-settlement `bank_point` search was all of it (9 to 84 ms at 2 048
cells, 244 settlements), `appearance()`, `town_water()`, `widest_half` and the keys under 3 ms together. Now
`bank_site::bank_points_marker` answers a step it has built from a per-step cache (`bank_state_key`), builds a new one
on a thread (`BankJob`, landed by `WorldGen.bank_points_poll` through `EngineBridge._market_poll`) and answers the last
offsets until it lands; one body, `bank_points_in`, serves it and the exact path, so a landed table is identical
(`tools/bank_async_drive.gd`, desktop, tablet and phone: 0 of 18 settled steps off; its mutant goes red;
`the_bank_points_job_answers_from_its_snapshots_law_on_any_thread`). `BANK_ZOOM_STEPS` is unchanged. The call per notch
is under 1 ms; `_zoomcost_probe` frames over 16.7 ms: median 61 before, 33 after (`docs/evidence/zoom-regression-2026-11-23/bank_async_2026-11-29.txt`).
What the marker call still cost after a terrain change is the next entry.

### Zoom regression: the terrain-change marker call (2026-11-29)

After a sea-level move or a sculpt the live map's marker call rebuilt, on the main thread, two caches only the towns read:
the drawn water (`town_water`, the flood and the shore field) and the setback's hazard fields (`setback_fields`): in the
markers' job snapshot (`WorldGen::market_snap`) and again in the bank points' snapshot (`bank_snap`). Now a job's snapshot
is taken without them (`bank_site::Cold`, `ColdWater`), the job builds them from the in-place paths' own code
(`town_water::build_town_water`, `SetbackFields::build`; `MarketSnap::warm`, `bank_points_job`) and the main thread stores
what it built when the job lands (`market_warmed_land`, `bank_points_poll`), so the map's other readers find them warm. A
landed table is the in-place one: `warm_builds_what_the_in_place_path_builds` (the forced lake, the lake balance, the two
setback flags and the sea level each carried across, 7 mutants killed) and `the_bank_job_builds_the_drawn_water_it_answers_from`
(a marker the water moves; 4 mutants killed). Measured through the real shell (`tools/marker_async_drive.gd`, `HU_MAPFIRST=1`,
the app's order: the map's colour texture first), 2 048 x 1 311 cells, three alternating runs: the marker call after a sea-level
step 369, 384, 594 ms before and 9.2, 9.6, 9.3 ms after, after a sculpt 361, 364, 603 and 8.5, 8.8, 8.7, the slowest call in a
ten-step drag 662, 370, 472 and 8.0, 7.8, 11.5 (cargo/rustc processes 0 to 18 beside the runs; the loaded ones are the high
befores); at 384 cells 13 to 14 ms before and 1.5 to 1.8 after. In the old order (marker call first, no map rebuild) the call
still pays the river geometry the map would build: 38 to 53 before and 27 to 37 after. `tools/market_terrain_drive.gd` makes both
terrain changes by real input on desktop (mouse), tablet and phone (touch): the Sea level slider pressed, dragged and released,
and a sculpt stroke drawn and committed by its button; after each, no table on the main thread, the settled markers are the exact
ones and the rivers are drawn (PASS on all three; frames opened). Its mutant (`tools/market_terrain_mutant.py`, `_market_poll`
never landing a job) fails four checks. Not moved, and why: the river geometry and the stroke index (the map's own cache, built
first by its colour texture), and the drive's OPEN case (built since: the next entry). Evidence:
`docs/evidence/zoom-regression-2026-11-23/market_terrain_2026-11-29.txt`.

### Zoom regression: the open's markers' table (2026-11-30)

Opening a saved world no longer builds the markers' table (`market_points`) on the main thread (queue item 2a, the drive's
OPEN case). Two readers built it there, found with a temporary backtrace in `market_landed`: the roads (`get_roads` ->
`route_drawn` finishes each end at its town's market, read by `ViewportHost.refresh` and by `InfrastructureWorkspace`'s
readouts) and the generated labels (`labels_generate` -> `settlement_points`, from `CartographyWorkspace._on_world_changed`).
Now the live map reads `WorldGen.get_roads_live`: with the table not built it starts the markers' job
(`bank_site::WorldGen::market_points_ready`, the same `market_job_start`) and answers each way that ends at a town carried
onto it but not finished, marked `pending`; `EngineBridge._market_poll` emits `roads_landed` when the job lands and
`ViewportHost._on_roads_landed` reads them again (`MapOverlay.set_roads`), then `get_roads`' own answer, which is never
finished from any table but the exact one. The infrastructure readouts read the live roads (names, kinds, lengths, point
counts); the labels wait for the table (`WorldGen.market_table_ready`, `CartographyWorkspace._regenerate_labels_when_ready`;
at once when it is warm, as after a generate); an export copy made while roads wait reads the exact ones
(`MapOverlay.set_roads_source`). `get_roads` stays exact for every other caller. A landed table is the in-place one:
`the_markers_table_a_thread_builds_is_the_one_built_in_place` (seed 483920 at 128 cells), and through the shell the map's
landed roads equal, entry for entry, a separate `WorldGen`'s `get_roads()` for the same save (built in place): 237 of 237
at 384 cells, 243 of 243 at 2 048. `tools/marker_async_drive.gd` (desktop, seed 483920; cargo/rustc of other lanes beside
every run): the OPEN case passes (no table on the main thread, the job's table landed; every road pending right after the
open, none after); the open itself held the main thread 1 657 and 1 832 ms before and 602 and 651 after at 384 x 288,
7 142 and 10 601 before and 4 004 and 4 358 after at 2 048 x 1 311 (the job's table 2.5 to 3.0 s off the thread there; the
4 s left is the open's other work, not traced). Real input (`tools/open_roads_drive.gd`, the start screen's row clicked on
desktop and tapped on the phone): PASS on both, 236 roads pending right after the open, 0 after, the landed roads the
separate build's; frames at the fit and at x16 on Zafashkadrest opened (roads meet the markers). Mutant
(`tools/roads_landed_mutant.py`, no `roads_landed`): KILLED, 236 roads left pending. `tools/market_terrain_mutant.py`'s
literal follows the poll's new end test. Evidence: `docs/evidence/zoom-regression-2026-11-23/open_roads_2026-11-30.txt`.


### Zoom regression: the residual attributed (2026-12-08)

Measured, not fixed (no code changed). `_zoomcost_probe` (desktop 1600x900, release DLLs, vsync off, 2048x1311 seed 24601,
24 notches, frames over 16.7 ms; bar 17 or fewer) on a quiet machine, arms interleaved: this tree (`77f8e5e3`) 53, 57, 59;
the September tree (`7063f4d7`) 20, 27, 19; with `--overlays hidden` 7, 7, 8 against 0, 0, 0; this tree with `--bank off`
53, 54, 54. The bar is NOT met. The idle floor gap is gone (8.7 ms here, 10.1 on September; the earlier 10.9-11.8 were
loaded readings). Four measured causes: the map's own frame at notches 1-11 (not traced); `MapOverlay.bank_stale`'s
content redraw, one 38-117 ms frame per notch; the top layer's chunk 0 at 16-32 ms, mostly `_place_river_labels`'
`_river_stretches` (9-15 ms); background-build chunks over the pump's budget at notches 4-11. A `bank_stale` re-key in
place of the content redraw cut the worst frames (deep notches 45 to 16 ms) but not the count (56, 94, 296 against 59,
70, 92) and was reverted. The next measures are in `OUTSTANDING_WORK.md` "Zoom regression". Evidence:
`docs/evidence/zoom-regression-2026-11-23/arms_2026-12-08.txt` and its runner scripts.
Later the same day (`river_stretches_2026-12-08.txt`, not landed either): `_river_stretches` as one native transform and
slices halved the river-name placement (median 11.3 to 5.2 ms; `line_labels_drive.gd` digests identical at x1/x4/x16)
without moving the count (61, 93, 61 against 59, 64, 67); with the re-key on top, 58, 68, 57 at about a third of the
worst frame per notch (70 to 25-30 ms). Kept as `stretches_rekey_unlanded_2026-12-08.patch`.

### Zoom regression: the rest attributed, no fix (2026-12-08, late)

Traced on `27ef1f33` (one run per question, quiet): the render-time counter reports the frame 6 frames earlier
(correlation with wall time 0.97 at that offset, under 0.6 at 0-2), so the earlier "11 ms outside rendering" was the
lag. Aligned, every frame over 16.7 ms is accounted for: 36-51 a run are mostly the canvas rendering on the CPU (median
14 ms at notches 4-11, up to 40 ms at notch 7 while LOD tiles install, draw calls 1 900 -> 3 750); 10-13 are one layer
item's `_draw` of 10-24 ms, almost always the top layer's chunk 0, where `_draw_river_labels` (its `_ensure_river_labels`
placement) took 7.4 ms on average (max 15) and `_label_chunk_bounds` (the live label cull) 2.4 ms. Not fixed: neither
cause has a one-line answer (spreading the river-name placement over frames, or fewer canvas draw calls). Evidence:
`evidence/zoom-regression-2026-11-23/frame_attribution_2026-12-08.txt`.

### Zoom regression: render time and the glyph pre-warm listing (2026-12-08)

Measured with the render-time counters (`viewport_get_measured_render_time_cpu`/`_gpu`): the idle frame at the fit is
the overlay's canvas rendering on the CPU (8.7 of 9.0 ms; 0.6 with overlays hidden; GPU under 1 ms). (The "about 11 ms
outside rendering" first written here for the over-budget frames was the counter's 6-frame lag; corrected in the entry
above.) One frame a notch was the glyph pre-warm
listing (`MapOverlay._list_warm_queue`): `_list_label_glyphs` asked for the live label cull at each of three zooms, so the
cull re-ran three times and once more at the next draw, 5.9-18.2 ms against the 1 ms it is budgeted. Fixed: the listing
takes the cull once at the zoom on screen (2.3-7.4 ms after). Frames over, interleaved: base 56/62/56, fix 39/45/66;
notches 12-24 drop to 0-2 frames with a 9-11 ms worst frame. Checked by `_zoomcost_probe`'s third check (base and the
mutant FAIL, fix ok); labels unmoved (`line_labels_drive` digests equal before and after). The bar is still not met;
the rest is in `OUTSTANDING_WORK.md`. Evidence: `evidence/zoom-regression-2026-11-23/render_time_2026-12-08.txt`.

### Zoom regression: the bank re-key and the river-name stretches (2026-12-08)

Landed on the coordinator's call (the hitch the owner feels is the worst frame): `MapOverlay.bank_stale` no longer
redraws the content; it bumps `_bank_rev`, part of every cached layer's key but the rivers', and the marker layers
rebuild in the background like a zoom's (`_refresh_layers(false)`). `_river_stretches` converts a river once
(`_river_screen_points`, `Transform2D * PackedVector2Array`) and cuts stretches with `slice()`. Measured
(`river_stretches_2026-12-08.txt`, interleaved, 0-3 cargo/rustc, another lane's Godot open): `_zoomcost_probe` frames
over 16.7 ms 58, 68, 57 against 59, 64, 67, 58 before (the bar is still not met); worst frame per notch 24-33 / 26-28 /
16-17 ms at notches 1-3 / 4-11 / 12-24 against 65-72 / 70-76 / 45-46; river-name placement median 11.3 to 5.2 ms.
Labels unmoved: `tools/line_labels_drive.gd` digests identical at x1, x4 and x16 on the real desktop shell. Two checks
in `_zoomcost_probe` (exit 1): `_river_stretches` against the per-point walk on all 902 rows at fit and deep (max
0.0005 px), and 0 content redraws for 24 bank landings. Mutants: re-key back to `queue_redraw()` and a 0.5 px shifted
transform, both red. Cause (d) traced the same evening: not the pump's estimates (see the row).
### Documentation restructure, Ruling IG (2026-11-29)

Applied `archive/DOCS_RESTRUCTURE_PLAN_2026-11-29.md` with the owner's answers: 221 files moved into `archive/` with
`git mv` (77 root documents, the source project's `docs/` tree, the retired port CHANGELOG, `cartalith-native/drafts/`,
superseded design rounds), each listed in `archive/README.md`; `archive/PORT_ONLY_FEATURES.md` merged into `FEATURES.md` and the
ChatGPT review's findings into `WORLD_SCALE_TERRAIN_PLAN.md` §13; GUI_GAP_REGISTER's device-build note copied into
`ANDROID_BUILD_SCOPE.md` §3.15; this file, `LARGE_ITEM_RULINGS.md`, `DECISIONS.md`, `MISTAKES.md` and `CLAUDE.md`
rewritten lean after freezing each verbatim as `archive/<NAME>_2026-11-29.md`. Checked: 0 dangling Markdown links in
the active tree; every ruling letter has a heading; every preflight row is present.

Step 6 (the KEEP-LEAN scope and research cuts) applied the same day: each original is frozen verbatim as
`archive/<NAME>_2026-11-29.md` (listed in `archive/README.md`), and the live file keeps the design still in force, the open
milestones and every section number, milestone id and quoted heading that another document or a code comment cites (a cut
section keeps its heading with a one-line summary and a pointer). Lines before and after: `GEOLOGY_FIRST_SCOPE.md` 5 610 to
2 375, `URBAN_MORPHOLOGY_SCOPE.md` 1 966 to 1 172, `ELEVATION_FIELD_ARCHITECTURE_RESEARCH.md` 1 446 to 863,
`cartalith-native/docs/3D_TERRAIN_RENDER_RESEARCH.md` 1 708 to 745, `EDITING_TOOLS_SCOPE.md` 1 157 to 545,
`COASTAL_SETBACK_RESEARCH.md` 1 134 to 605, `PERFORMANCE_BENCHMARKS.md` 1 457 to 1 080, `MEMORY_OPTIMIZATION_SCOPE.md` 1 255 to
586, `3D_VIEWPORT_SCOPE.md` 1 476 to 1 299, `CUSTOM_QUICK_BAR_SCOPE.md` 660 to 538, `DCC_SHELL_SCOPE.md` 644 to 271,
`DELTA_GEOMETRY_RESEARCH.md` 822 to 621, `MILITARY_MANPOWER_SCOPE.md` 1 401 to 1 228, `ROADMAP.md` 319 to 208,
`STYLUS_HAPTICS_RESEARCH.md` 1 685 to 1 486; `README.md` (reading order by area) 205 to 151 and `SESSION_HANDOFF.md` (the
2026-10-19 in-flight block and the backlog script for the retired OUTSTANDING layout removed) 353 to 305. Five files ended
above the plan's estimate (`PERFORMANCE_BENCHMARKS.md`, `3D_VIEWPORT_SCOPE.md`, `MILITARY_MANPOWER_SCOPE.md`,
`STYLUS_HAPTICS_RESEARCH.md`, `GEOLOGY_FIRST_SCOPE.md`) because what remains is design in force, a verbatim owner
specification or sources that tags in the text point at. Checked with a script (the cited section numbers, milestone ids and
quoted headings of every kept file against the active tree and code comments, and every Markdown link and file name): no
new dangling reference; the nine remaining hits are false positives (a JSON key, a CLI flag, another document's section
number).

### Ruling HO (2026-11-29)

The tablet's cold start is the tablet canvas's full-screen worlds grid (`scrPicker`): `CARTALITH`, `Open a world`, a
note line, then NEW WORLD, OPEN and (with the import binding) IMPORT tiles and every saved world as a card, 3 columns
from 1100 dp and 2 below (`OpenProjectDialog._build_world_grid()`, `_tablet_grid()`). The same cards, worlds and open
paths as the desktop's welcome card, which is unchanged; the phone keeps `PhoneProjectPicker`. `Continue without a
world`, Escape and Android back close it; closing it gives the window back its own size for `File ▸ Open project…`.
The canvas's `LIVE`/`DRAFT`/`ARCHIVE` pill is not drawn (no data). Drive `tools/ho_world_grid_drive.gd` is green at
tablet 1280x800 and 1700x1000 (grid fills the window, tap NEW WORLD, Escape, tap a card opens that save) and on
desktop 1600x900 and phone 450x975 (start screens unchanged); the mutant `_tablet_grid()` -> `false` turns the
tablet run red. Not yet seen on the Pad.

### Probes after Ruling HO, and the Move row (2026-11-29)

The eight probes that read the welcome card were run on the tablet form, with the desktop as control, under a scratch
`APPDATA` (windowed except where noted). `_pc7nav` (89 checks desktop, 6 tablet), `_pickerbtn` (84 and 84) and `_winconform` pass on both; the card
structure `_pickerbtn` and `_winconform` read is still built under the grid, only hidden. `_popout_windows` passes on the tablet
(21 checks); its desktop run fails one check that is not the grid: LM Studio is not serving the model the probe then expected, qwen3-14b, on 127.0.0.1:1234 (it now expects qwen3.8-27b; its
own first-line requirement, 423 other checks pass). Four were updated to the grid's equivalents, each keeping what it
tests: `_openfailgate_probe` gained `--tablet` (1600 x 1000 with `--force-touch`, asserts `DccTheme.is_tablet()` and that
`_wgrid` is the screen), reads the world cards from `_wgrid_cards` and the refusal from `_wgrid_note`, and skips "status hint
not covered" on the grid, which covers the status bar by design (the refusal lands on the grid's note, checked next);
`_welcomepicker_probe`'s `tablet-touch` row is now `_measure_grid()` (all five worlds as cards, the three tiles, the 186 px
floor, 44 px Continue, columns 3 from 1100 dp, page fills the viewport); `_worlddelete_probe` reads `_wgrid_note` on the
tablet (booted with `--density 1.0`, as `--force-touch --vp 1700x1000` alone is a phone) and accepts the can in the lower half
of the 186 px card (it sits 32 px above the card's bottom edge, 30 px was the desktop card's slack); `_vfy_op32_probe` had
two stale strings (`Open project .zip…` is `.ctl…` now, a null button stalled the run) and is desktop-only by construction
(windowed at 1600 x 900: headless clamps the dialog to its 880 x 560 floor, the same before Ruling HO). Mutant
`_tablet_grid()` -> `false` (scratch copy) turns `_openfailgate --tablet`, `_welcomepicker` and `_worlddelete` red.

The OUTSTANDING row's guess that the context card's Move row leaves the Context panel calling the moved icon deleted
(`RightDock._live_icon`) is refuted by real input, not read: `tools/icon_move_drive.gd` selects an icon, presses the Icon
page's Move row (`GlobalTools._icon_rows`, the callable the card carries) with a real click and clicks the map; on desktop
1600x900 and phone 450x975 the page still reads the moved icon (the same click reaches the icon at its new cell, and
`RightDock.on_icon_selected` or `select` re-read the row). No product change; the drive stays as a regression check, and
`tools/icon_move_mutant.py` (removes both re-reads) turns M4 red on both forms.

### River follow-ups (2026-11-29)

The harbour-front sea reach starts on the map's drawn river curve, and a town on a merged `parallel_of` run binds to
the nearest drawn run within `PARENT_BIND_CELLS` / `PARENT_BIND_M` (`urban_adapter` `um_water_ctx_box_smooth`,
`drawn_stretch`; `URBAN_RULES_VERSION` 11, with `urban_river_smooth` on). (RR-T2's "no world with stream towns" was wrong: see
2026-12-19 below.) Evidence `docs/evidence/river-followups-2026-11-29/`.

**2026-12-05, the probe's three failures decided** (`docs/evidence/river-probe-bars-2026-12-05/`). The near-empty City
Viewer frames were the scratch copy missing `fonts/*.ttf.import` (the viewer's look script did not compile); seeded, the
frames draw, and `_rivertown_probe.gd` now fails a frame under 80 colours and stops when the viewer is missing. The two
SMOOTH bars compared the map's drawn curve with the raw trace (64 of 77 corners at 384 are the map's own; at 2 048 the
map's median sharpest turn in the boxes is 54.2 deg); they now read the town against the curve it follows. They also
found a product defect, fixed: where the drawn curve ran past the raw end by less than the splice gap, the reach to the
sea started behind it and the river doubled back (180 deg at seed 483920 #61 and #223); it now joins a raster cell past
the curve's end, forward (`um_water_ctx_box_smooth`; `URBAN_RULES_VERSION` 13, `urban_river_smooth` on only, fixtures
unmoved). Probe PASS at 384 and 2 048 (483920) and on six more worlds.

**2026-12-19, RR-T2: why no world showed stream towns** (`docs/evidence/rr-t2-stream-towns-2026-12-19/`). They
were there all along. The probe found a stream town by its laid width (5 m), and with `civ.bank_sites` on (the app)
Ruling HM floors that width at the map's drawn width plus 8 m. Stream-ranked towns (`u >= 0.5`): 47 of 214 on seed
483920 at 384, 60 of 210 on 912345, 24 of 188 on 483920 at 2 048. They are laid 100 to 320 m wide at 384 and 28 to
56 m at 2 048, so the 12 m port gates pass them, and 29 of the 47 on 483920 have a quay street and 25 a harbour.
**Ruling HE's "no port" does not hold in the app**; with bank sites off it does (56 stream towns, 0 quays, 0
harbours). Not fixed here; owner question in `OUTSTANDING_WORK.md`. `_rivertown_probe.gd --bank-sites-off` counts
the class.

**2026-12-19, RR-T2 closed by Ruling KY and the frames** (`docs/evidence/rr-t2-stream-towns-2026-12-19/`, "Ruling KY and
the second pass"). Ruling KY (owner): the port gates stay on width, so a stream drawn wide enough has a quay and harbour,
and a stream keeps the map's drawn width (no house on drawn water); no generation change. Frames of two stream towns
(seed 483920, 384 cells; #3 and #0, quay streets) on the desktop and the phone form (450 x 975, density 1.094) were opened:
houses, streets and wall stop at the water in every one. `_rivertown_probe.gd` (probe and docs only): the stream CLASS is read
by a bank-sites-off pre-pass and `st >= 2` is now a check (it was a NOTE that could not fail; 56 at 384); NO PORT stays only
under `--bank-sites-off` (the width gate), and in the app state three Ruling KY checks replace it (no stream town laid at 5 m;
no building vertex inside a drawn stroke, 0 of 14 859; stream towns have ports, 37 quay streets and 34 harbours of 56), with
`--mutate ky` (bank sites off: 56 of 56 at 5 m, 12 074 of 15 921 buildings in a stroke) and a class-bar mutant red. SMOOTH
under `--bank-sites-off` is printed, not graded: its 2 corners are the map's own corners laid 30.0 m from the map's vertex. Not
done: a stream frame at 2 048 cells (the debug run did not reach its frames inside the probe's watchdog); a map-edge framing
oddity at town #0 (8 cells from the west edge), cause not traced.

**2026-12-20, RR-T2's leftovers: the 2 048 frames, the map edge and the 30 m corner**
(`docs/evidence/rr-t2-stream-towns-2026-12-19/`, "Third pass"). Probe and docs only; no app code changed. (1) A release dll
brought `_rivertown_probe.gd` to its frames at 2 048 cells (483920): #4 (quay street 52 points, laid 29 m, drawn 21 m) and #6
(laid 202 m), desktop and the phone form (1080 x 2340, density 2.8125), opened; houses, streets and wall stop at the water.
(2) The map-edge oddity is not a mis-centring: at town #0 (8, 49) the camera's `grid_to_view` is the view centre exactly, and
the town stands under the plate border the raster paints over its outer `border_width_cells` (10 cells at 384, 28.7 at 2 048),
where `MapOverlay._interior_rect` draws nothing. The probe now skips stream towns under the frame (8 of 56 at 384, 2 of 35 at
2 048) with a check and a `--mutate frame` mutant; **owner question left in `OUTSTANDING_WORK.md`**: generation places towns in
that band, where the map shows no pin or plan. (3) The 30 m corner under `--bank-sites-off` is the reference's 30 m channel
nudge (`generate`, `ring`) moving the market off a wet box centre, with `Town::pin` following it: a registration offset, the
layout's corner is at the box centre. Also fixed in the probe: the phone-form City Viewer crop was in logical px (a header
patch, 32 to 65 colours on full plans); it is scaled, the phone colour bar is 50, and `--mutate phonecrop` fails the new crop
width check.

**2026-12-20, the owner question answered: Ruling LA (a).** The frame is drawn outside the world, so no town stands under
it; see "Ruling LA (a): the plate frame outside the world".

### Town boxes after a single regenerate; rules revert keeps the stage status (2026-11-29)

Two rows closed, each re-opened at its symbol first. (1) `ViewportHost.forget_urban_layout(index)` now calls
`refresh_urban_boxes()` after dropping the layout, as `forget_all_urban_layouts` does, so the pin claim and culling read the
engine's current box for the regenerated town (`map_overlay.gd`'s `_town_half_km` comment in `_town_pin_membership` now
names the box it reads). Probe `_drawnbox_probe.gd` D4 (a stale box injected for one town; after the forget it equals
`urban_layout_boxes()`'s answer), mutant: the `refresh_urban_boxes()` line removed turns D4 red. (2) `WorldGen::restore_new_world_rules`
keeps a copy of `stages` before marking hydrology and climate changed; `revert_new_world_rules` puts it back (a mismatched
tiling or no copy falls back to the old marking). Free functions `rules_restore_staleness` / `rules_revert_staleness`, tests in
`rules_staleness_tests`, mutants (revert never restores; restore keeps no copy) both killed. "The comb follow-ups" named no item
in `DELTA_GEOMETRY_RESEARCH.md` §14.6 (it lists what moved); nothing was built for it.

### Ruling IF (2026-11-29)

Settlement names drawn by their pins are edited with the Label tool like every generated label, through the label
store (`WorldGen.settlement_name_rows`); the right-click card picks a hand-placed name by its drawn text
(`MapOverlay.hand_label_indices_at`); a world saved with no labels reopens with a label bridge. Drive
`godot-project/tools/settlement_names_drive.gd`. A settlement renamed in the place editor (or re-rolled) or added with
the Settlement tool has its name row at once (`WorldGen::sync_pin_name`, `LabelBridge::sync_pin`; CIVIL re-reads the rows
in `civilization_workspace.gd::_refresh_civ_data`, CARTO's label list on `place_changed`): pickable and editable by the Label tool, and a Label-tool edit made
before the rename keeps its move, size and hide under the new key; edited text follows the new name unless it was retyped
with the Label tool. A labelling pass re-files an edit whose key moved by `tid` (`LabelBridge::remember_pins`). Drive phase
`placeedit`. The town plan's title, the one leftover, is movable, resizable and hideable by the Label tool since Ruling IN item 4
(see "Ruling IN item 4 and the phone-scaling leftovers").

### Ruling IL (2026-11-29)

A gentler lowland remap behind the hidden `hypsometry_il` (read only with `hypsometry_earth` on): every unprotected land cell
keeps `cartalith_terrain::hypsometry::IL_KEEP_SHARE` (0.25) of its own height above the sea on top of Ruling IH's curve
(`remap_land_heights`' `keep`; plateaus, basin depths, coast, crest and order kept). The app's `params::defaults()` turns
Ruling IJ's base shift (`hypsometry_climate`) off with it: re-measured for the gentler remap (the lowland's remapped mean 729 m
against IJ's 302 m), the shift froze the belts again (95-100 % at and above 3 km) and kept savanna near none. The owner chose
keep 0.25 with no shift from the measured table. Five seeds at 800 / 1 200 / 2 400 km
(`peak_refit_harness::measure_lowland_remap_il`): lowland 6.8 / 8.2 / 10.1 C above the remap-off world (II's 9.1-13.4; per
world 15.3-19.1 C); desert and savanna 75-94 % of the way from IJ's world to II's; frozen at and above 3 km 69 / 72 / 76 %
(II 70 / 73 / 78, IJ 99-100); all frozen land 19-33 % above II's; sea temperature as II's; plateau bar held; lake area not
below II's; median land 0.9-1.1 km. On an Earth-width planet (2048 x 1024, five seeds) the global mean is 14.2 C, the land mean 9.3 and the sea 19.5; the first
reading of land below 500 m against Earth's zonal annual means (recalled values) was within 3 C from 80 N to 50 S. **Re-scored
2026-11-30 against cited values** (NCEP/NCAR Reanalysis 1 2 m air temperature, 1991-2020, computed per band by
`earth_reference.py`; NCEP-DOE Reanalysis 2 as a second reading; `earth_reference.md`): against Earth's land below 500 m IL is
within 3 C in 11 of 18 bands and beyond at N0 +3.6, N40 +5.3, N50 +4.1, N60 +3.4, S0 +3.6, S60 +9.0 and S70 +6.7 (R2: the same
but N60 +2.6). The remap-off world sits within 0.6 C of IL in every band, so the offsets are the climate model's, not the
remap's; the planet's sea is 2.6-3.0 C warm; the southern polar bands are the hemispherically symmetric model (Earth's are
Antarctica's). The earlier "within 3 C" sentence is withdrawn. Evidence `docs/evidence/lowland-remap-il-2026-11-29/`; frames
`C:/cw/owner_visuals_2026-11-29/world_seed*_il.png`, `planet40k_seed*_il.png`; what is left is in `OUTSTANDING_WORK.md`.

### Ruling IJ (2026-11-29)

Lowlands keep their pre-remap warmth, behind the hidden `hypsometry_climate` (read only with `hypsometry_earth` on). The
climate model's sea-level base (`climate.equator_temp`, `climate.pole_temp`) is lowered by the lapse times the height the remap
took off the lowland (`cartalith_engine::climate_base_shift_c`: `LOWLAND_SUBSTRATE_SHARE` 0.342 of `peak_m` less
`LOWLAND_EARTH_MEAN_M` 302 m, both measured), read everywhere the engine reads that base (`sea_level_base_temps`: temperature,
weather, currents, the civilisation's coarse wind); the lapse and every climate output stay the simulation's (owner: "climate
should follow the models"). Five seeds at 800 / 1 200 / 2 400 km (`peak_refit_harness::measure_lowland_climate`): lowland mean
temperature -0.29 / -0.17 / +0.17 C from the remap-off world's (per world within 2 C; Ruling II's world was +9 to +13 C);
lowland frozen share +0.3 / -0.4 / -4.4 points; land at and above 3 000 m 99-100 % frozen (51-60 % before); boreal near
the old share, savanna and tropical forest mostly gone (the old warm coastal tail cannot survive a uniform base); the sea 9-13 C
colder; the planet's sea mean -2 C. An imported heightmap keeps the parameters' base. The orange mottle and the hard rims on
the biome bands were the renderer's ramp switches at fixed climate thresholds (`grass_col`, `forest_col`, `sand_col`); the
shipped looks now blend across them (`TerrainAppearance::climate_ecotone_c`, 8 C; `0.0` in `js_reference()`). A band's
straight outline on a flat plain is the rain field's own contour and stays. Evidence `docs/evidence/lowland-climate-ij-2026-11-29/`; what is left is in `OUTSTANDING_WORK.md`.

### Ruling II (2026-11-29)

Ruling IH's follow-ups, behind the hidden `hypsometry_ii` (read only with `hypsometry_earth` on). Why the lakes went,
measured stage by stage: the remap's lowland slope (about 0.05) cut each closed basin's depth under the lake
classifier's fixed `LAKE_DEPTH` (32-55 m), and the carve passes then breached the shallow rest; the water balance and
the sea were not the cause. Now each basin keeps its depth under its remapped sill, with one protection weight per
basin (`hypsometry::spill_and_basin_weight`), and the belt's protection is spread 45 km outward
(`soften_belt_skirt`, `SKIRT_KM`). Five seeds at 800 / 1 200 / 2 400 km (`peak_refit_harness::measure_lowland_lakes`):
lake area 0.58 / 0.63 / 0.64 of the switch-off world's with Ruling IH, 0.76 / 0.82 / 0.82 now; lakes 54 / 34 / 22 ->
78 / 69 / 48 (off 83 / 80 / 65). The skirt band's median slope 62 / 55 / 35 -> 49 / 46 / 33 m/km (off 34 / 29 / 17);
its 95th percentile did not fall. Plateau bar held: belt plateaus keep 0.999-1.002 of their height, 99.6 % or more
still at 3 km. Median land on Earth's 420 m on 14 of 15 worlds (912345 at 800 km: 479 m). The land-mask difference
(sea the switch-off world raised later) is not this change's: seed means 177 / 180 / 189 cells, against Ruling IH's
178 / 181 / 191. Old volcanoes
stay unprotected; the mean is not fitted. Evidence `docs/evidence/lowland-lakes-ii-2026-11-29/`; what is left is in
`OUTSTANDING_WORK.md`.

Road fix found on Ruling II's world, no switch (a fix in the merged-road pipeline): a road cut where it meets a
busier road now joins that road by identity (`consolidate_ways`' `join_cut_end`), not only by distance. On the
256 x 192 fixture (seed 12345) a branch end hung 3.51 cells from its trunk's drawn line, past
`way_merge::JUNCTION_SNAP_CELLS` (3), with a village track 2.04 cells away
(`civ_pipeline_tests::recovery_keeps_every_road_on_the_settlements_it_joined`). The reference's consolidation
(`civ_consolidate_and_smooth_ways`) is untouched.

### Ruling IH (2026-11-29)

Land heights toward Earth's hypsometric curve behind the hidden `hypsometry_earth` (H1 monotone remap, plateaus in
orogen belts protected, one rule at every width, new worlds only; `HEIGHT_DISTRIBUTION_SCOPE.md` HD-0, HD-1, HD-2,
HD-4). Ruling II's follow-ups: the section above. The two civilisation tests that had run with it forced off now run on the
remapped world. `port_candidates_move_onto_the_shore` pairs only the placed towns: a junction hamlet founded later
from the roads moved 9.22 cells after its capital was nudged one cell, which is expected. `carry_provinces` had a real
bug: a seat standing on another faction's land claimed the province under it, so on seed 483920 an unedited grid
re-cut 206 cells. Such a seat now claims nothing (`carry_ignores_a_seat_on_another_factions_land`).

### Ruling IE (2026-11-29)

Earth-summit peaks with volcanic and high-ceiling cones capped, behind the hidden `peak_earth`, with the climate base
re-balanced so high ground stays cold and lowlands keep their warmth.

### Timeline and vault rows 2026-11-29

A junction hamlet appears on the timeline only from its founding year (`adopt_junction_hamlets`); the vault-timeline
prompt says "N duplicates" (`EventsDoc::count_duplicates`, `ChronosBridge::timeline_duplicates`); the vault toolbar clip
did not reproduce. L2 as a Context-panel tab and the L3 document in Write are left (`OUTSTANDING_WORK.md`).

### G1 and phone slider steppers 2026-11-29

An opened save now gets an empty Way/Route editor when it carries no hand-drawn way: `project_open` built one only
from a saved way, so on every other opened world `way_begin` answered false and the Way and Route tools placed no
point (`project_bridge.rs`, after the `hand_drawn` restore). `tools/draft_world_change_drive.gd` is green on desktop,
tablet and phone (the phone clicks fixed on-map spots: `reset_view` frames it at 338 %, so settlement picks fell off
screen); without the fix the open-then-click check reads 0; the epoch mutant in a fresh root turns two keep checks red.
Phone `-`/`+` steppers reach sliders built outside `DccWidgets.slider()` through `DccWidgets.phone_step_buttons`: the
phone's year scrub (`_phone_sim_slider`; `app.gd`'s own two timeline sliders are never built on the phone) and the
asset library's zoom and inspector scale. Drive `tools/own_slider_step_drive.gd`, mutants
`tools/own_slider_step_mutant.py off|year`.

### Civilisation rows 2026-11-29

Minor city-states no longer read "pop 0"; R8 (sea routes) closed; an open Way draft survives a same-world change
(`EngineBridge.world_epoch`, `_redraft_after_world_change`); the different-world check is closed ("G1 and phone
slider steppers 2026-11-29").

### Shore-wall staircase (2026-11-29)

A wall along a lake, sea or river follows the drawn shore instead of the town's water raster's cell edges (Ruling IB's
own row; rules version 10).

### Ruling IC rows (2026-11-29)

`ramp_strength` ships at 0.3, 3D-3's CDLOD position morph is removed, and phone sliders have `-`/`+` steppers
(`DccWidgets.slider()` rows only; other sliders open).

### Generated labels (2026-11-28)

Generated labels can be selected, moved, renamed, resized, hidden and kept on every form; the hit-test reads the box
the renderer draws (`MapOverlay.generated_label_key_at`, `_label_local_box`). Drive
`godot-project/tools/generated_labels_drive.gd`; `MISTAKES.md` #28.

### Vault rows (2026-11-28)

A refused connect is shown in the vault window; the SAF write is atomic through a `.<name>.cartalith-tmp` sibling and
refuses a read-only grant; the vault notices an outside change on focus; Check frozen towns names where a changed
town's stored forms first differ (`town_freeze::diff::summary`). Device checks are owed.

### Ruling HX and Ruling HY (2026-11-28)

CIVIL ▸ Factions has a city-states section (Ruling HX); New World resets numeric rules to the app defaults too
(Ruling HY).

### Parallel streets PS-7 (2026-11-28)

The two lost crossings fixed; `urban_parallel_streets` on for new worlds with no visible switch (Ruling IB;
`params::NOT_OFFERED`, `param_catalogue::EXCLUDED`).

### Roads meet their towns (2026-11-24)

Land roads end at the town's drawn entry on the bank, behind `civ.bank_sites`; every generated way is drawn at cell
centres like markers, towns and rivers (`MapOverlay._attach_route_ends`). What it left (markers versus the laid-out
market, the bank-offset zoom cost, ends left at their own bank, clean-world findings) is in `OUTSTANDING_WORK.md`.

### Sea lanes end on their port's marker (2026-11-24)

Sea lanes end on their port's marker at every zoom (drive `godot-project/tools/sea_lane_ends_drive.gd`).

### Pin size law (2026-11-24)

Landmark, POI, sample and icon pins size by the same law as settlement pins (`_icon_radius`, no floor; probe
`godot-project/_lmsize_probe.gd`). Not device-checked; the icon resize handle's own formula is open.

### Label collision culling, the live half (2026-11-24)

Generated labels are culled for collision live at every zoom on tablet, desktop and phone
(`map_overlay.gd::_ensure_live_label_cull`; drive `godot-project/tools/labels_cull_drive.gd`).

### Ruling HZ (2026-11-24)

Ruling HS's setback guard seeks its town's crossings first (`GenOpts::reseek_crossings`, `setback::reseek_crossing`,
`setback::gate_bridges`); rules version 7.

### Ruling HU (2026-11-23)

The 400 m test counts the whole bridge, the markers' table is built off the main thread (`set_markers_async`), the ferry
losses traced, HN's U19 removed; behind `civ.bank_sites`, rules version 5. Its leftovers are `OUTSTANDING_WORK.md` 2a.

### Ruling HS (2026-11-23)

The coastal and floodplain setback, behind `urban_coastal_setback` and `urban_floodplain_setback`
(`COASTAL_SETBACK_RESEARCH.md` §8); rules version 6. CS-3's landing is not built.

### Ruling HQ, Ruling HN and Ruling HM (2026-11-23)

A town follows the drawn river edge and the marker follows the market's bank (HM); more far bank, ferries past 400 m,
walls along the shore, the markers' table on the worker (HN, HQ); all behind `civ.bank_sites`.

### Ruling HR (2026-11-23)

Provinces follow the nations' border logic, behind `civ.border_friction` (at 0, `civ_generate_provinces`' nearest-seat
split exactly).

### Ruling HV (2026-11-23)

The coast has its own line, and every border and coast line reads its preset ink (render only).

### Labels on touch (2026-11-23)

Existing labels can be selected, dragged and edited with real touch on the phone and the tablet (drive
`godot-project/tools/labels_touch_drive.gd`); the Icon and POI tools' touch drags are open.

### Connecting a vault on Android (2026-11-23)

Connecting a vault failed Android-wide after the picker returned and the grant persisted; fixed off-device
(`vault_saf_android.gd::_query`, `grant_is_held`). The four device checks in
`docs/evidence/vault-pad-2026-11-23/README.md` are owed on the Pad and the 6T.

### CPU by default on every device (2026-11-23)

`EngineBridge.default_gpu_on()` returns false everywhere (Ruling HP); a stored Preferences choice still wins, and a
save carries `use_gpu`, so an old save reopens as made.

### Form determinism (2026-11-23)

Through the real New World dialog on desktop, tablet and phone, the request, the auto-populate plan and every
parameter but `use_gpu` were equal; with CPU the default everywhere, `tools/form_determinism.py` asserts the same world
on every form.

### Town layouts in the save: TL-0 to TL-8 (2026-11-22)

Town layouts kept in the save without graphics: recipe with `URBAN_RULES_VERSION` and a fixture-hash guard,
fingerprint, delta-coded frozen geometry, pin anchors with re-attach (`entities/town_layouts.json`; Rulings GZ, HA;
`TOWN_LAYOUT_SAVE_SCOPE.md`). TL-5's device leg found one arm64 town drawn differently; open.

### Windows installer (2026-11-22)

A per-user Inno Setup installer with a Start-menu shortcut and an uninstaller, upgrading in place
(`cartalith-native/installer/cartalith.iss`, `tools/build_installer.sh`; recipe in `TOOLCHAIN.md`; Rulings HH, HI:
self-signed now).

### Ruling GX and Ruling GW (2026-11-22)

Save format 3: Zstandard rasters, backwards compatible, and the save carries the art its world uses
(`SAVEFILE_COMPAT.md` §3.3, §8.5, §16.5, §18.7).

### Rust annotation pass

Ruling BK's pass over `cartalith-godot`, `cartalith-civ`, `cartalith-io` and `cartalith-engine` (2026-10-11 onward):
every function, type and module documented, tests open with `Protects:`, constants name their sources. Its known
four known defects were closed 2026-11-29 (see "Annotation-pass defects and `tile_rivers`' ease" above); annotating
the rest of the code is its own row, with its live batch log in `cartalith-native/docs/evidence/bk-annotation-batches.md`.
Batch 35 (2026-11-30, comments only, checked by stripping `//` lines against `HEAD` in all 242 touched files):
`cartalith-knowledge`, `-trace`, `-assets`, `-erosion`, `-gpu`, `-hydrology`, `-io` now scan at 0 gaps and `-vault`, `-spatial`,
`-terrain` at false positives and `hypsometry.rs` only; `cartalith-godot`, `-civ` and `-llm` are part-way. The Rust scan
(`cartalith-native/tools/find_gaps.py`, a line heuristic) went from 1083 items / 1259 tests / 225 consts to 710 / 451 / 189;
most of the test drop is the uniform `Protects:` form on existing docs, not new reading (the log says so).
Batch 36 (same day, 169 files, same check): `cartalith-godot`, `-civ` (bar the town-freeze and urban-adapter paths and the generated
goldens), `-llm`, `-llm-loopback`, `-spatial` and `-vault` now scan at or near 0; the Rust scan went to 108 items / 258 tests / 54
consts. Left on purpose: `cartalith-urban`, the frozen-town files, `cartalith-engine`'s hypsometry lane, generated files.
Batch 37 (same day, 63 files, comments only, no `.rs` touched so no `cargo test`): the GDScript shell's 388 undocumented `func`s are documented
(scan: 388 to 0); checked by stripping `#` lines against `HEAD` in every touched `.gd` and by a Godot 4.7.2 `--check-only` parse of each plus `shell/app.gd`.
The scan counts only a `func` with no comment above it, not shell constants or whether a comment is right; the Rust figures are as after batch 36.
Batch 38 (2026-12-07, comments only, 71 `.rs` files and one `.gd`, stripped-comment check against `HEAD`, `cargo check --workspace --tests` clean): `cartalith-urban`, `-engine`, `-terrain` and `-vault` now scan at 0; the Rust scan went from 124 items / 335 tests / 75 consts (measured fresh at `c532a36a`) to 26 / 3 / 22, shell 5 to 0. About 290 of the test gaps were the `Protects:` colon added to an existing sentence. Six docs were found on the wrong item and moved (`refresh_climate`'s among them). What is left is generated files and `town_layout_bridge*`; the log is `cartalith-native/docs/evidence/bk-annotation-batches.md`.
Batch 39 (2026-12-07, comments only plus one moved attribute, `cargo check --workspace --tests` clean): the docs for the three generated golden files (`golden_parity_urban_adapter.rs`, `golden_parity_centrality_feedback.rs`, `tile_biome_fixture.rs`) were written into their capture scripts and the files regenerated by running the scripts (output identical to the committed files apart from the added doc comments); `#[allow(clippy::too_many_arguments)]` moved back above `engine::refresh_climate` (`cargo clippy -p cartalith-engine` no longer warns there). Rust scan 26 / 3 / 22 to 11 / 1 / 2, all in `town_layout_bridge*` (held for TL-5).
Batch 40 (2026-12-13, comments only, 14 `.rs` and 3 `.gd`, stripped-comment check against `HEAD`, `cargo test --workspace` green): the gaps new code had added since batch 39 (label manager, print sheet, river ports, vault fixes, BR-1's coast test); Rust scan 26 / 31 / 4 to 12 / 1 / 2, shell 3 to 0. Three displaced docs moved back (`urban_adapter::drawn_stretch`, `vault_window.gd::_build_browse_preview`, `markdown_highlighter.gd::_get_line_syntax_highlighting`). Left: `town_layout_bridge*` (held for TL-5) and three terrain `mod tests` another lane was editing.

## Milestone index (from the frozen ledger)

Every milestone id the old ledger tracked, by the status it last recorded there, so an id stays findable. **These are
the frozen ledger's words, not re-checked for this rewrite**: where an area block above or `OUTSTANDING_WORK.md`
disagrees, they win; re-open the symbol before relying on one. Milestones defined after the ledger stopped growing
(3D, MS, PC, VE, CQ, AC, LLM, CL, PS, TL, CP, AP, RR, RZ, VA, GF and others) are named in the area blocks. The full
ledger, with each row's evidence, is `archive/STATUS_2026-11-29.md` "Milestone ledger".

- **Phase 1 — Terrain MVP · `archive/MVP_SCOPE.md`.** done: MVP-1, MVP-2, MVP-5, MVP-6, MVP-7, MVP-S6; done*: MVP-3, MVP-4; 4 of 5 shipped: MVP-OOS.
- **Phase 2 — Civilisation layer · `archive/PHASE2_SCOPE.md`.** done: P2-01, P2-02, P2-03, P2-04, P2-05, P2-06, P2-07, P2-08, P2-09, P2-10, P2-11, P2-12, P2-13, P2-14, P2-15, P2-16, P2-17, P2-18, P2-19, P2-20, P2-21; unverified: P2-09i.
- **Journey Planner · `archive/JOURNEY_PLANNER_SCOPE.md`.** done: JP-1, JP-2, JP-3, JP-4, JP-5, JP-6, JP-INT-1, JP-INT-2, JP-INT-3, JP-INT-4, JP-INT-5, JP-REROUTE, JP-06/08, JP-CONF, JP-QC1, JP-QC2, JP-QC3, JP-QC4, JP-CLAIM; declined: JP-PARTY.
- **Travel Library · `TRAVEL_LIBRARY_SPEC.md`.** done: TLS-1, TLS-2, TLS-3, TLS-4, TLS-5.
- **Economy and trade · `archive/ECONOMY_SCOPE.md`.** done: EC-1, EC-2, EC-3, EC-4, EC-5, EC-6, EC-7, EC-9, EC-10; partial: EC-8.
- **Military manpower · `MILITARY_MANPOWER_SCOPE.md`.** done: MM-1, MM-2, MM-3, MM-4, MM-F2, MM-F3; declined: MM-5; done 2026-09-26: MM-6, MM-8; done in ruling aw's form: MM-7.
- **Governments (G1) · `archive/GOVERNMENTS_SCOPE.md`.** done 2026-10-25: G1-0, G1-1, G1-2, G1-3, G1-4, G1-5; not proposed: G1-6.
- **Story planning · `archive/STORY_PLANNING_SCOPE.md`.** done: SP-1, SP-2, SP-4, SP-5; partial: SP-3.
- **Markdown Vault · `archive/MARKDOWN_VAULT_SCOPE.md`.** done: MV-0, MV-1, MV-2, MV-3, MV-5, MV-6; partial: MV-4.
- **Retrieval knowledge base · `RAG_KNOWLEDGE_BASE_RESEARCH.md`.** done: RK-0, RK-1, RK-2, RK-3, RK-4, RK-5, RK-6, RK-7, RK-int; machinery built: RK-8; harness built: RK-9; library bars built: RK-10; rules and hooks built: RK-11.
- **Landmark generation · `LANDMARK_GENERATION_SCOPE.md`.** done: LM-1, LM-2, LM-3, LM-4, LM-6, LM-7, LM-8, LM-9; partial: LM-5.
- **Religion diffusion · `archive/RELIGION_DIFFUSION_SCOPE.md`.** done: RD-0, RD-1; not started: RD-2, RD-3, RD-4, RD-5, RD-6, RD-7.
- **Timeline · `archive/TIMELINE_SCOPE.md`.** done: TL-1, TL-2, TL-3, TL-4, TL-5, TL-6.
- **Phase 3 — 2D terrain appearance · `archive/TERRAIN_APPEARANCE_SCOPE.md`.** done: TA-1, TA-2, TA-3, TA-4, TA-4F, TA-5, TA-6, TA-20s.
- **Sculpt live · `archive/SCULPT_LIVE_SCOPE.md`.** done: SL-0; not started: SL-1, SL-2, SL-4; declined: SL-3.
- **Phase 4 — Asset Library · `archive/ASSET_LIBRARY_SCOPE.md`.** done: AL-1, AL-2, AL-3, AL-4, AL-5, AL-6, AL-7, AL-8, AL-9, AL-10.
- **Phase 5 — Urban morphology · `URBAN_MORPHOLOGY_SCOPE.md`.** done: UM-1, UM-2, UM-3, UM-4, UM-5, UM-6, UM-7, UM-8A, UM-8, UM-9, UM-10, UM-11, UM-12, UM-13, UM-14, UM-15, UM-16, UM-17A, UM-17, UM-17A-G.
- **Tool system · `archive/UNIFIED_TOOL_PLAN.md`.** done: UTP-A, UTP-B, UTP-C, UTP-D, UTP-E, UTP-E2, UTP-F.
- **GPU compute pilot · `archive/GPU_COMPUTE_PILOT_SCOPE.md`.** done: PILOT-1, PILOT-2, PILOT-3, PILOT-4, PILOT-5, PILOT-6.
- **GPU layer integration · `GPU_LAYER_INTEGRATION_SCOPE.md`.** done: GLI-1, GLI-2, GLI-3, GLI-4, GLI-5, GLI-6b, GLI-7, GLI-8, GLI-9, GLI-P2, GLI-D1, GLI-D2, GLI-E, GLI-M, GLI-POOL; declined: GLI-6a.
- **CPU multithreading · `archive/CPU_MULTITHREADING_SCOPE.md`.** done: CPU-1, CPU-2, CPU-3, CPU-4, CPU-5; built elsewhere: CPU-6; declined: CPU-7.
- **Memory optimisation · `MEMORY_OPTIMIZATION_SCOPE.md`.** done: MEM-1, MEM-2, MEM-4, MEM-6, MEM-7, MEM-8, MEM-9, MEM-10, MEM-11, MEM-13, MEM-14, MEM-15, MEM-16; done*: MEM-3; declined: MEM-5; not started: MEM-12.
- **LOD and tiling · `archive/LOD_TILING_BASE_SCOPE.md` + `archive/LOD_TILING_INTEGRATION_SCOPE.md`.** done: LODB-1, LODB-2, LODI-M1, LODI-M3; done*: LODI-M0; declined: LODI-M2.
- **LOD detail · `LOD_DETAIL_SCOPE.md`.** done: LOD-D0, LOD-D1; partial: LOD-D2, LOD-D3, LOD-D4, LOD-D5; done*: LOD-D6; blocked: LOD-D7.
- **Save file and project archive · `SAVEFILE_COMPAT.md`.** done: SF-1, SF-2, SF-3, SF-5, SF-6, SF-7; declined: SF-4, SF-6.
- **Android build and device · `ANDROID_BUILD_SCOPE.md`.** done*: AND-1, AND-2; done: AND-3, AND-4a, AND-4b, AND-4c, AND-4d, AND-4e, AND-5, AND-7, AND-9, AND-10, AND-13; unverified: AND-6, AND-8; declined: AND-11, AND-12.
- **DCC shell · `DCC_SHELL_SCOPE.md`.** done: DCC-1, DCC-2, DCC-3, DCC-T3, DCC-P412; unverified: DCC-T2.
- **GUI feature parity · `archive/GUI_FEATURE_PARITY_SCOPE.md`.** done: GFP-1, GFP-3, GFP-4, GFP-5, GFP-6, GFP-7, GFP-8; partial: GFP-2.
- **GUI replacement, 2026-08-31 · `design/dcc-environment-2026-08-31/spec/00-REPLACEMENT-PLAN.md`.** done: RP-0, RP-S1, RP-S2, RP-S4, RP-S7 (2026-11-29); superseded: RP-S3, RP-S6; built but for the desktop toast: RP-S5 (re-opened 2026-11-29, see "GUI replacement stages 3, 5, 6, 7" above).
- **Map context · `MAP_CONTEXT_SCOPE.md`.** done: CM-1; done 2026-09-26: CM-2, CM-3, CM-5; verified 2026-09-26: CM-4; done 2026-09-27: CM-6; built 2026-09-28: CM-7.
- **Superseded desktop shell · `archive/GUI_SHELL_SCOPE.md`.** declined: GSS-1, GSS-2, GSS-3, GSS-4.
- **Export · `EXPORT_SCOPE.md`.** done: EXP-E1, EXP-E2, EXP-E3; built: EXP-E4; partial: EXP-E5.
- **Gap register · `archive/GUI_GAP_REGISTER.md`.** done: GGR-10, GGR-49, GGR-58, GGR-CA19, GGR-EXIT, GGR-BULK; partial: GGR-53, GGR-50, GGR-51; blocked: GGR-DS03; partly built: GGR-DS13; stale: GGR-RELIG; unverified: GGR-05.
- **Options kept open · `ROADMAP.md`.** not started: OPT-STORE, OPT-WASM.

## Known gaps in the record

- **The reference has drifted.** `reference/Cartalith v2.71 DCC test.html` has no function index and no drift file
  yet, so scope line ranges still resolve against v2.10 (held: no HTML work).
- **Archived scope documents still carry their milestone prose**; they define history only. A row that needs one of
  them is in `OUTSTANDING_WORK.md` and names its own symbol.
- The old file's list of documents that contradicted themselves is in `archive/STATUS_2026-11-29.md` "Known defects in
  the project record"; the documents it named are archived.

## Maintaining this file

- **Update it in the same change that changes its answer** (CLAUDE.md, rule 3). Edit the area block so it describes the
  app as it now is, and name the symbol to check it at.
- **When a landing is cited by name elsewhere**, give it a heading under "Landings cited by title" (newest first), a few
  lines of what it built and its evidence folder. Measurements, mutants, probe counts and frame lists go in the commit
  message and `cartalith-native/docs/evidence/`, not here: this file must not become a changelog again.
- **Re-verify, never copy.** A status written here is one you saw at its symbol in that edit; a moving figure (a test
  total, a build version) appears once, in Orientation, with its date.
- **Prefer a symbol to a line number.** Line numbers drift within a day.
- **Delete, do not strike.** When something stops being true, change the sentence; history is `git log -p` and the
  frozen copy.
