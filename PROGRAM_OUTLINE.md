# Cartalith — program outline

> **Describes the working branch at commit `9e8e37ca`** (2026-12-20; `main` was at `42f2b1a6`, and the branch carries four
> commits beyond it, marked **branch only** below). The first draft and its gap read were made at `8b2fc431`; section 3's
> causal-belt text, section 4.6's write-safety text and the export symbol cap were re-checked at the symbols of this
> commit. Everything else is as of `8b2fc431` and was not re-read. It is a map of what the program is and where each part
> lives, not a status file: how far anything has got is `cartalith-native/docs/STATUS.md`'s answer, and where this outline
> and `STATUS.md` disagree, `STATUS.md` wins.
>
> **Belt text refreshed for CB-9 (2026-12-21).** CB-9 has turned the causal mountain belts (`tect.belt_causal` with
> `tect.belt_sheets` and `tect.belt_rock`, milestones CB-0 to CB-9, Rulings KK, KM O4, LA (am), (ap)) on in
> `params::defaults`; they stay off in `WorldParams::defaults` and for a save without the keys. **Ruling LA (aq)** keeps
> CB-6's `fill_own` unchanged for CB-9; high belt basins wet end to end is after the refactor, so this outline describes
> `fill_own` as it is.
>
> **Generation refreshed for the causal order (2026-12-23, refactor R1.5).** Section 3's stage list, steps 3 to 10, section 2.3's switch
> notes and the changed fields of section 3.1 were read again at `3125d187f` on `claude/codebase-refactor` (not on `main`): the stages are
> named functions (`cartalith_engine::stages`), the order of the last ones is `tails::tail_causal`, and the land of a planet goes
> over the date line. `tests/stage_graph.txt` lists every stage with what it reads and writes and the reason of every order.
>
> **Generation refreshed for the sediment cover (2026-12-23, docs pass 10).** Section 3's steps 3, 5, 6 and 8 and section 3.2's order were read again at `602401a29` (the third go-live, `claude/codebase-refactor`, not on `main`): the platform cover (S4l), the caldera floors under the sea (S13 and S24), the column that reads the cover (S14), the rebound that lifts the beds (S19a) and the rock a town reads. The stage ids are those of `tests/stage_graph.txt`, which holds 47 order rules for the reference order and 72 for the causal one. Which of these switches is on is `STATUS.md`'s answer.
>
> **Code moves of the refactor (2026-12-29).** Sections 2.1, 3.2, 4.3 and 4.6 and the module table name the crates and
> files as they are after the moves up to `9cee3fd61` (R2 steps up to T3-a and T2-c): where a thing lives was checked,
> not what it does. The other claims keep the date of their own read.
>
> **Gap read applied (2026-12-20).** A Fable read found the first draft too thin to serve as the refactor's functional
> baseline (`CODEBASE_REFACTOR_PROPOSAL.md` §3.2 items 1-6). Sections 2.4, 2.5, 3 (stage list, 3.1 output contract, 3.2
> civilisation pipeline, 3.3 editing subsystems), 4.6 (the two save paths) and 4.8 (workflows) were added or rewritten, each
> claim re-opened at the code of `8b2fc431` in a read-only worktree (the refresh above re-opened its own additions at `9e8e37ca`). What was read and what was not is in sections 5 and 6.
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
| `cartalith-engine` | `generate_terrain_inner`, the stage driver, plus whole-world ops (erosion, rock paint, export, LOD sources) and the app's parameter table (`params`) |
| `cartalith-civ` | factions, territory, city-states, ways and routes, the journey planner, landmarks, lakes, the timeline; the layer's data (`pipeline::CivData`), the faction roster, the keep rules of a rebuild and the water classification |
| `cartalith-render` | the picture without Godot: the renderer and its looks, the icon packs, the export writers and options, the print sheet |
| `cartalith-urban` | the town layout generator, standalone: "no gdext, no civ types" (its `Cargo.toml` description) |
| `cartalith-spatial` | generic tiling, dirty-tracking and geometry pieces (its `lib.rs` header), including colour paint |
| `cartalith-io` | the `.zip` save format (read and write), legacy reading, the atlas tile store, GeoJSON import, slippy tiles |
| `cartalith-gpu` | optional `wgpu` compute (its `lib.rs` header) |
| `cartalith-assets` | asset packs: manifest, import, placement, line-art tools |
| `cartalith-vault` | the Markdown Vault, engine half: "a new feature, not a port" (its `lib.rs` header) |
| `cartalith-knowledge` | retrieval over the Vault and the world's data: BM25, no model, no socket (its `lib.rs` header) |
| `cartalith-llm` | the assistant's protocol half: no Godot types and no network use; the wire is Godot's `HTTPClient` in `shell/llm_wire.gd` (its `lib.rs` header) |
| `cartalith-trace` | opt-in JSON-lines tracing (`cartalith_trace::{NUM_KEYS, is_name}`) |
| `cartalith-llm-loopback` | test-only: drives `cartalith-llm`'s gate, request builders and decoders over a real loopback TCP socket against an in-test mock server; "ships no code", nothing depends on it (its `Cargo.toml` description; its `src/lib.rs` is empty). It exists so `cartalith-llm` itself can stay socket-free (`cartalith-llm/tests/llm_it/no_network.rs`) |
| `cartalith-godot` | the `gdext` boundary: the `WorldGen` class (`lib.rs`, its `#[func]` surface, spread over many `impl WorldGen` blocks in the bridge files; section 2.4), the civilisation pass, and Godot-free modules for LOD, rivers, the export session and the bridges |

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
golden baseline, so JS goldens never move) and **on in `cartalith_engine::params::defaults`** (new worlds in the app).
Each switch in `params::defaults` carries a comment naming its ruling.

- **Hidden switches.** `params::NOT_OFFERED` lists a subset of the keys with no GUI control (for example `peak_earth`,
  the `hypsometry_*` keys, `tect.planet_window`, `tect.belt_zones`, `tect.belt_folds`, `tect.belt_sheets`,
  `tect.belt_rock`, `volc.gully_by_kind`, `geology_karst`, `geology_carve`, `lake_inflow_fill`, `passes.glacial_ela`). It is not the whole
  hidden set: other keys (`tect.belt_causal`, `geology_model`, `geology_processes`, `relief_model`) have
  `params::ParamSpec` entries instead.
- **On in the app since CB-9, hidden** (`params::defaults`, `NOT_OFFERED`): `tect.belt_causal`, `tect.belt_sheets` (Ruling
  LA (e)) and `tect.belt_rock` (CB-7, Ruling LA (r)), read only together with `belt_folds`; they move together
  (`params::BELT_PIPELINE`: `belt_causal`'s `set_fn` writes all three, `rules_behind` offers them as one group; Ruling
  LA (ap)). The "New mountain ranges (early version)" toggle (Ruling KV) is gone.
- **The fixes of the refactor, on in the app and hidden** (`params::R15_FIXES`): `gen.causal_tail`, `crater.own_age`,
  `volc.age_weathering`, `gen.seam_fit`, `gen.largest_sea_open`, `gen.geology_cover`, `gen.rebound_lifts_beds`, `gen.collapse_below_sea`,
  `civ.rock_column`, `gen.relief_reads_rock`, `volc.young_after_ice`, `volc.height_limit`, `volc.lava_course`, `civ.crater_keep_out`,
  `gen.sea_floor_earth`. They are the exception to the rule for old saves: they are on after
  opening any project, whatever its save says, and act at the next regenerate; opening never moves the stored land.
- **Built but off in the app** (`params::defaults`): `geology_processes`, `relief_model`, `hypsometry_climate`; `volc.gully_by_kind`
  is documented there as built, not yet switched on.
- **On in the app:** among them `hypsometry_kq` (Ruling KQ (d); it does not run under `belt_causal`, section 3 step 5),
  `geology_model`, `geology_karst`, `geology_carve`, `lake_inflow_fill`,
  `passes.glacial_ela`, `climate.rain_bspline`.
- **The tuning surface.** `params::ParamSpec { key, group, kind, min, max, step, get_fn, set_fn }`. The setters of
  `world_structure.enabled` and `ws_tect_editable` also call `cartalith_engine::apply_world_structure_derivation`.
- **GPU off by default.** `WorldParams::defaults` sets `use_gpu` false, and `cartalith-godot`'s `lib.rs` sets
  `use_gpu = false` at boot ("off at boot since Ruling HP"). The full switch list with rulings is in `STATUS.md`
  ("Switches on in the app").

A save without a key: `params::LOADS_WHEN_ABSENT` holds the keys that then load off, `params::R15_FIXES` those that are on whatever the save
says (`params::apply_saved_state`).

### 2.4 The name-reached surface

The shell calls the engine by name: `EngineBridge` guards most calls with `_has("name")` and routes others through
`world_gen.callv("name", [...])` (for example `engine_bridge.gd::export_session_begin`), so a rename of a Rust function is
not a compile error in GDScript. The surface, counted at `8b2fc431` over `cartalith-godot/src` with a line-anchored
`#[func` match (comment mentions excluded): **929 `#[func]`s in 47 files**.

- **`WorldGen`** (`#[class(base=RefCounted)]`, `lib.rs`): **867**, of which 496 are in `lib.rs` itself. The rest sit in
  secondary `#[godot_api(secondary)] impl WorldGen` blocks in the bridge files (the largest: `vault_bridge.rs` 87,
  `river_stroke.rs` 19, `export_raster.rs` 18, `project_bridge.rs` 17, `colour_paint_bridge.rs` 17, `bank_site.rs` 15,
  `poi_bridge.rs` 14, `chronos_bridge.rs` 14). The count is by subtraction: 929 minus the 62 on the classes below.
- **Other classes, 62:** `WalkingSkeleton` (`lib.rs`, a `Node`, 1; its own doc says nothing in the shell calls it),
  `LlmStream` (`llm_stream.rs`, 31), `LlmBridge` (`llm_bridge.rs`, 11), `LodSweepMetrics` (`lod_sweep.rs`, 7),
  `LlmModels` (`llm_models.rs`, 5), `Trace` (`trace_bridge.rs`, 5), `GenerationProgress` (`progress_bridge.rs`, 2). Only
  `WorldGen`'s functions share one object; the other six classes are separate `RefCounted` objects.
- **The one autoload** in `project.godot` is `_fennara_game_capture` (`addons/fennara/runtime/game_capture_helper.gd`),
  an editor-MCP helper that, per the comment above it, frees itself at runtime unless `FENNARA_RT_SPEC` is set; it is not
  part of the app. There is no game-logic autoload: the shell is a scene tree built by `app.gd::DccApp`.
- **`cartalith-native/docs/evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json`** is not part of the surface. It is
  AC-0's 30 labelled assistant tasks (`about`, `tasks`), an input fixture that `tests/params_it/ac2_actions.rs` and
  `ac4_live.rs` read with `include_str!` or `fs::read_to_string` to score the action catalogue's search reach. It cannot
  move or be renamed without turning those tests red (`CLAUDE.md` says so too).
- **Not checked:** how many of the 929 the shell actually reaches (the 2026-09-06 comment on `WalkingSkeleton` records
  "468 `#[func]`s ... one of eight nothing reaches"; that census was not repeated): **UNVERIFIED**.

### 2.5 Thread owners

Only one thing may use `WorldGen` at a time; the rest of the threading is separate pools.

- **The generate worker.** `engine_bridge.gd::generate` starts a Godot `Thread` that runs `_worker` (`generate_sized`, or
  `generate_world_structure_sized` for an archetype, then `warm_render_caches`), and `_finish` joins it on the main thread.
  While `generating` is true no `#[func]` may be called from the main thread (the file says so and the wrappers refuse).
  The same pattern, other workers: `_import_worker` (`import_heightmap`), `load_save_warmed`'s `_open_warm_worker`
  (`warm_open_caches`), `region_new_world`, `landmark_run` and `landmark_refine_view`.
- **`LodWorker`** (`lod_worker.rs`): its own `rayon::ThreadPool` whose threads are named `cartalith-lod-<i>`, spawned by hand
  so the `JoinHandle`s are kept for shutdown; `spawn_tracked(name, f)` is the counted `std::thread` spawn for jobs that can
  outlive the `WorldGen` that started them (users: `bank_site.rs` twice, `ef9_bridge.rs`).
- **The Rayon pool** for engine maths: `cartalith_engine::ensure_thread_pool` builds it, sized from settings, and
  `set_configured_thread_count` only *records a preference and applies it immediately if it is the call that builds the
  pool*; otherwise it is inert until the next launch (its own comment, which records that the first version of the return
  value was wrong). Any `par_iter()` before `ensure_thread_pool` builds Rayon's implicit global pool, which is why
  `load_save` calls `ensure_thread_pool` itself.
- **`llm_stream`** owns no thread and no socket. The wire thread is `shell/llm_wire.gd`'s Godot `Thread`
  (`_thread.start(_run...)`), which only polls `HTTPClient` and queues raw bytes; the main thread drains the queue into
  `LlmStream` (gdext here is built without `experimental-threads`, so a Godot type touched off-thread panics).
- **`knowledge_service`** runs on the main thread only, inside a shell call and only while no generation holds the engine;
  a cold index build of a very large Vault is synchronous (its module doc: 2.7 s at 10 000 notes).
- **Export writer.** `export_session_close` is polled because the writer finishes on its own thread (section 4.6).

## 3. The generation pipeline, stage by stage

One Generate call is `cartalith_engine::generate_terrain_inner(p: &WorldParams, force_precarve_flow, keep, tail)` → the `WorldState`, and with
`keep` what the head's stages use up (`stages::HandDown`, for the zoom tiles to come; no caller asks yet).
It is private; a public entry wraps it and passes the tail, and `force_precarve_flow` is a test flag. It is a port of the reference's
`generate()`.

**Progress.** `cartalith_engine::progress` defines ten stages, `PLANET` = 0 to `RESOURCES_SOILS` = 9, named in
`STAGE_NAMES`. `progress::begin_run` starts at 0 (Planet has no tick of its own), then `advance` ticks `EXTENT_SCALE`,
`WORLD_STRUCTURE`, `TECTONICS`, `VOLCANISM`, `EROSION`, `HYDROLOGY`, `CLIMATE`, and at the end `ECOLOGY_BIOMES` and
`RESOURCES_SOILS` back to back with no work between: biomes and soils are computed by the civ layer after generation.
In the causal order (the app) `EROSION` ticks at the start of the tail, `HYDROLOGY` before the rivers and `CLIMATE` before the closing refresh, with
or without a river carve. Only in the reference's order do the three tick together when `p.carve_rivers` is false.

**Stages and drivers.** Every stage is a function in `cartalith-engine/src/stages/` (`substrate`, `relief`, `surface`, `carve`, `passes`, `late`): it
holds what it does and whether the user asked for it. Where it runs is the driver's: `generate_terrain_inner` runs the head (S1 to S18), then one of
the two tails in `tails.rs`, `tail_causal` with `WorldParams::causal_tail` (the app) or `tail_reference` (the JS goldens' order). The S and K numbers
below are the ids of `stage_graph.txt`; they are names, not an order. Both orders are held by `tests/stage_graph.rs` and `tests/stage_reference.rs`.

The stages, in the order an app world runs them (steps 8 and 9 are `tail_causal`; the reference's tail stands at the end of step 9):

1. **Set-up.** `cartalith_engine::ensure_thread_pool` (the CPU worker pool), `progress::begin_run`, then the
   `EXTENT_SCALE` tick. (The GPU is not opened here; see step 3.)

2. **World structure** (optional, `p.world_structure.enabled`, off in the engine defaults). Builds
   `cartalith_terrain::generate_continentality_field(gw, gh, world, seed, continentality, fragmentation)` and passes it
   to the tectonic stage as a `WorldStructure { ocean_depth, continental_field }`. `cartalith_engine::world_structure_derived`
   forces plate count, velocity and volcano count from the archetype unless `ws_tect_editable` (the reference's
   `deriveFromWorldStructure`). Whether the shell turns it on at boot: **UNVERIFIED**.

3. **Tectonics.** The `TECTONICS` tick, then `cartalith_engine::open_gpu_set(p)`, which returns `None` unless `p.use_gpu` and
   `cartalith_gpu::gpu_allowed_for_grid(gw, gh)` (`gpu_stages_used` records what ran); it runs **after** the tick and
   before the substrate is built. Then `cartalith_engine::tectonic_substrate` (crate-private) builds plates, plate id, stress, age, the base
   height field and, where drawn, the belt rock and belt envelope. Its doc says it must never call `progress::*` or
   record a GPU backend, because the New World preview also calls it (`cartalith_engine::preview::preview_params`, whose
   module doc repeats the rule). Its order, S4a to S4k and S4l (`stages::substrate`): warp, plates, plate id, window crust, stress, flexure, base field, crust
   age (`build_age_field`), heterogeneity (`compute_heterogeneity`), **the platform cover (S4l, `stages::substrate::platform_cover`, which runs before S4j)**, orogeny, height. **On a whole planet the last column meets the first**
   (`seam_fit`, LC-32): the age is measured across the date line and the noise fades into itself over the last eighth of the way round (`on_the_circle`).
   After it, in `generate_terrain_inner`: `relief::arc_islands_sea` (S5), `relief::resistance` (S7, the rock's strength, before any relief is cut into
   it), then `relief::orogen_relief` (S6).
   - **The platform cover (C-10, S4l; Rulings LC items 43, 49, 53).** With `gen.geology_cover` (and `geology_model`, so a rock column) `cartalith_terrain::geology::cover::lay(&CoverInputs) -> Cover`
     lays sandstone, limestone and shale on the continents' basement, thick in basins and thin on arches, from noise in planet kilometres, the plates' margins and the latitude. It is made before
     S4j because the belts rise through it; S4k rewrites it with how far each cell was lifted (`stage_graph.txt`: `S4k` rewrites `cover`). `Cover::deep_m` and `Cover::rock_at` say which bed lies at a depth;
     `WORN_PER_LIFT` wears the beds off an arch by how far its belt lifted it. S14 (`build_geology`) reads it. Off (`WorldParams::defaults`, the parity path, an older save) it is `None` and nothing of it runs.
   - **Planet window (BR-1, Ruling KC D1).** `cartalith_terrain::planet_window::{window_plates, window_crust}`: a region
     map is a window onto a whole planet's plates (`MOUNTAIN_BELT_REALISM_STUDY.md`).
   - **Belts in kilometres (BR-2, LB-2; Rulings KC D2, KE, KF).** `cartalith_terrain::belt::build_belt(&BeltInputs) -> Belt`.
   - **Foreland rock column and fold field (LB-1, BR-3; Ruling KE).** `cartalith_terrain::foreland::{column_at, beds_at}`
     are pure functions of planet kilometres and seed, so zooming never re-rolls them (Ruling K).
   - **Orogen relief and dissection (Rulings CU item 1, DB item 3, IQ item 2).** `cartalith_engine::orogen_relief_stage`
     drives `cartalith_terrain::orogen::apply_orogen_relief`.
   - **Causal belts (on in the app since CB-9, 2026-12-21; Rulings KK, KM, LA (am), (ap)).** With `tect.belt_causal` on (and
     `belt_zones`, a planet frame, and `tect.belt_folds` for the folded stages) the belts are rebuilt in causal order inside
     `tectonic_substrate` and the relief stage, in this order:
     1. the belt's envelope in metres, `cartalith_engine::belt_envelope` / `cartalith_terrain::belt::{build_belt, join_envelope}`
        (CB-2), the ground it stands on (`belt::ground_under`, `ground_field`);
     2. **the land is levelled here, once**: `level_land` over the ground, with no belt protection, passing
        `remap_land_heights_on`'s `basin_ref` (read with `hypsometry_ii`) set to the surface with the envelope joined
        (`ee86f99b` and its fix `75d5ef06`, Ruling LA (an)): that argument makes the levelling keep the depth of a hollow the
        belt rims, which the levelling had flattened (`hypsometry::remap_land_heights_on` documents `basin_ref`);
     3. the envelope is joined to the levelled ground (CB-3) and **nothing levels it again**;
     4. `cartalith_terrain::belt::structure::build_structure` (CB-6): stage 3's own basins filled by `fill_own`, then the
        folds (`belt_folds`) and the thrust sheets (`belt_sheets`);
     5. with `tect.belt_rock` (CB-7) and the folds and `orogen_relief`: stage 6,
        `cartalith_terrain::geology::beds::BeltBeds` (a bed stack per cell from `foreland`'s column, moved by
        `foreland::warp_km`, intersected with stage 5's surface), and the zones and `E` themselves are read through the same
        warp (`belt::Causal::warp`). The finished geology reads it through `geology::{BeltRock, Cb7Rock}` and the erosion
        through `belt::dissect`, whose per-rock coefficient is averaged over the network's blocks (`RockNet`);
     6. `cartalith_engine::orogen_relief_stage` (CB-8) dissects the ground inside the drawn zones only, never below sea, on a
        `NET_KM` grid (`belt::dissect`), before volcanism; the late breach (step 8) is widened by `late_breach_cells`.
        Outside the zones, with `relief_reads_rock` (C-4, on in the app since 2026-12-26), `cartalith_terrain::country::wear` wears each hill by the rock of
        the same stage 6 column (`BeltBeds::erosion`) and lets the land rise again by four fifths of what went.
     Volcanoes are stamped after step 6, on the dissected field (checked at `generate_terrain_inner` for CB-9). **After the
     refactor:** high belt basins wet end to end (Ruling LA (aq)); fine belt detail on tiles (BR-6, Ruling LA (s)).
     CB-7's tests are the unit tests in `geology/beds/tests.rs`, `belt/dissect/tests.rs` and `belt/structure/tests.rs` and
     the `mrb_belts.rs` harness in `cartalith-render/tests/render_it`; each says its mutants. Off (Classic, the parity defaults, an older save), none of it runs.
   - **Arc islands.** `cartalith_terrain::belt::arc_islands(&b.raw0, &field, &b.arc, b.sea, ...)`, computed in
     `generate_terrain_inner` when belts are drawn in km (empty off the front tier); the sea-level solve
     (`world_sea_level_without`) then leaves those islands out of its pool.

4. **Volcanism and craters.** With `volc.height_limit` or `gen.sea_floor_earth` (C-11 and C-13, on in the app since 2026-12-27) first `stages::relief::frame_as_drawn` (S6b), which settles the sea level and the land
   curve on the volcanoes as they were drawn, so that a lower one moves no other ground, and brings the sea floor to Earth's depths (`cartalith_terrain::sea_floor`). The `VOLCANISM` tick, then `stages::relief::volcanism` (S8): `cartalith_terrain::stamp_volcanoes_provinces_traced` or
   `stamp_volcanoes_simple_traced` stamp the edifices (a `VolcanoTrace` records each one when `geology_model` is on). With `volc.age_weathering`
   (C-5) each volcano is lower, rounder, gullied and filled in **by its own years** (`cartalith_terrain::volcano_age`); a lava dome is at most 300 m high.
   With `volc.height_limit` no volcano stands over the highest of its kind (`cartalith_terrain::height_limit_m`), and overlapping ones share that height (`volcano_piles`).
   Then `relief::craters` (S9): `cartalith_terrain::auto_crater_count` sets the count and `cartalith_engine::stamp_craters_on` stamps them. With `crater.own_age`
   (C-6b, `cartalith_terrain::crater_age`) a crater starts at the measured depth for its size and wears by its own age and the ground it struck, faster in
   a mountain belt. On a planet a volcano or crater over the date line is whole. With `volc.young_after_ice` (C-7, on in the app since 2026-12-27) `relief::land_before_ceiling` (K9) keeps
   the land as it stands here, and `relief::ground_under_young` (K10, after S13) makes from it the ground without the volcanoes under 10 000 years. Then `relief::ceiling` (S10): with `tect.orogen_relief`
   `cartalith_terrain::orogen::soft_ceiling_to(v, top)` over the whole field (the cap is `EARTH_CONE_HEADROOM` with `peak_earth`, else
   `HIGH_CEILING_HEADROOM`), then the clamp to 0..1; and `relief::settle_sea_level` (S11), which solves the sea level **once and never again**. The
   volcano-kind switches are listed in `STATUS.md`.

5. **Earth-like heights** (`relief::remap_land`, S12; `p.hypsometry_earth`; Rulings IH, II, IL, KI, KQ). `cartalith_engine::level_land` calls
   `cartalith_terrain::hypsometry::remap_land_heights`, a monotone remap of land heights toward Earth's curve
   (`HEIGHT_DISTRIBUTION_SCOPE.md`). It runs after the volcanoes, the craters and the ceiling, and before the old volcano kinds, the geology column,
   erosion, rivers, lakes and climate. Each crater's relief is taken off first and put back on the levelled ground (`crater_age::level_under_craters`).
   **With a causal belt drawn this site levels nothing:** the substrate already levelled the land (step 3, causal belts, item 2), so the
   `hypsometry_kq` refit (`level_land`'s `refit_free`, passed only from this site) does **not** run under `belt_causal` (Ruling LA (an), KW (d),
   `cartalith-native/docs/evidence/kw-d-heights-2026-12-20/`). Either way it remembers which cells were land (`land_at_remap`) for the coast hold of step 8.
   Its constants were not re-opened: **UNVERIFIED**.

   **Old volcano kinds (VA-6), still before geology** (`relief::old_volcano_kinds`, S13). With `p.volc.kind_caldera` (and `edifice_model` and `morphometry`)
   `cartalith_terrain::volcano_kinds::reprofile_calderas`; with `kind_supervolcano` a site from `supervolcano_site` and
   `volcano_kinds::stamp_supervolcano` (its table row is written after the geology column has read the stamped rows). **With `gen.collapse_below_sea` (C-9; Ruling LC item 51)** `volcano_kinds::calderas_below_the_sea` finds the caldera floors that fell under the sea, each with its height before; they go out of `land_at_remap` and into the product `caldera_floors`, which S24 reads (step 8).

6. **Geology (Rulings BH, BJ; `GEOLOGY_FIRST_SCOPE.md`).** `stages::surface::geology_column` (S14): `cartalith_terrain::geology::build_geology(&GeologyInputs) ->
   GeologyColumn`, a per-cell rock type and column from pre-erosion causes. **With the cover (S4l) it reads the beds' rock instead of the old granite interior:** the rock a cell has at its depth is `Cover::rock_at(i, Cover::deep_m(i, cut))`; S14 also takes the volcanoes off the column whole except where cones overlap (a remnant stays on 0.6 % of the cells beside volcanoes). A sunken caldera under the cover is andesite. `surface::rock_context` makes the `RockContext` every later rock step reads
   (`on` = `geology_processes` with a column present; off in the app). `surface::construction` (S15), with `relief_model` on, shapes relief by rock
   (`cartalith_erosion::construction::construct_relief`); the geological clock is `cartalith-engine/src/geo_clock.rs`. Both are off in the app.

7. **The first drainage and climate.** `surface::priming_drainage` (S16) and `surface::priming_climate` (S17): `cartalith_climate::compute_temperature` and
   `simulate_weather_with` (the weather grid; `climate.rain_bspline` on in the app) on the uncut land. It stands for the old climate that drives the erosion of
   step 8 and is not kept. **Every accumulation is `compute_flow_with`** over `routing_view_with(...)` (Ruling EZ item 3; `stages::Routing`, made once in S3), and
   with `p.integrate_drainage` that surface is depression-filled, taken fresh at each call. `surface::precarve_discharge` (S18) runs only for the reference's order
   without a carve.

8. **The long past: erosion, ice, repairs** (`tails::tail_causal`). In this order, each before the ones that act on its result:
   - **`carve::light_block`** (with `p.carve_rivers`): S19a stream power and rebound (`RockContext::{stream_power, rebound}`; **with `gen.rebound_lifts_beds` (C-8) the rebound lifts the column's bed boundary by the same increment, `cartalith_erosion::lift_column`**; not when relief was constructed or
     `streak.skip_light_pass`; the uplift is the belt's envelope with a causal belt, `relief::uplift_envelope`, but `stream.uplift` is 0 by default),
     S19b `threshold_hillslope` (only with the rock processes), S19c `karst` (with `geology_karst` and a rock column; it runs in the app, Ruling IR
     item 3), S19d `dynamic_lithology` (only with `tect.dynamic_lithology`). With the rock processes off, `RockContext` falls through to the plain kernels
     (`stream_power_kernel`, `isostatic_rebound`, `glacial_kernel_to`, `coastal_process_to`).
   - `passes::velocity_pass` (S20a, off in the app).
   - **`passes::climate_on_eroded`** (K1, on every world): the climate of the eroded land, and at once **`passes::glacial_pass`** (S20b; on in the app, Ruling AU),
     so the ice lies where that climate allows it.
   - `carve::coastal` (S19f), `passes::{hillslope_pass, evolve_cycles, sediment_fill, tidal_flats}` (S20d to S20g): user passes, all off in the app
     (`ErosionPassParams`; `params::defaults` sets only `glacial` and `glacial_ela`). Then `erode_finish_clamp`.
   - **The repairs and the young volcano forms**, on ground that only the rivers will still touch: `late::edifice_pit_fill` (S21, Ruling CO);
     `late::open_sea` (S21b, `cartalith_terrain::open_sea::open_sea`: what touches a pole on a planet or a side on a region, and the largest sea);
     `late::late_belt_breach` (S22, `orogen::breach_belt_valleys`: opens the belt's closed hollows, never the open sea or a summit depression);
     `late::supervolcano_row`; `late::water_sites` (K2, where the rivers will run, for siting maars); `late::late_kinds` (S23b, domes and maars);
     `late::dry_active_craters`; `late::lava_benches`; and `late::coast_hold` (S24, Ruling IH), which sets land that has sunk to the sea since step 5
     one metre above it, **and lets the caldera floors of `caldera_floors` stay under the sea, at their depth** (`volcano_kinds::settle_calderas`, at most 300 m under; a bay where the rim is open and a lake where it is closed). Each volcano-kind step is behind its own switch.

9. **Today's rivers, then today's climate.**
   - **The rivers are the last to move the land** (with `p.carve_rivers`). `carve::river_trace` (S19g1): `rock.runoff`, `compute_flow_with`, the network
     (`cartalith_hydrology::build_channels_routed_with`, §7o), its polylines (`trace_river_polylines`) and the rock-aware widths (`rock.carve_widths`, GF-6). It reads
     the land as it was before a dome or a maar came (`late::land_to_trace`), so a vent sited beside a river does not turn it. `carve::river_carve` (S19g):
     **`cartalith_hydrology::carve_graded_network`** (LC-31): a bed falls by the river's discharge and the distance, lies a river's depth under its banks, and a
     valley is as wide as its river is there. Filled depressions stay lakes rather than being trenched. On a planet a valley has both its sides at the date line.
   - **`passes::closing_refresh`** (K6, on every world): `refresh_climate_routed`, that is temperature, weather, discharge, the moisture correctors and, with
     `climate.currents`, the ocean currents, on the finished land. After it nothing moves the land. This is the climate the world keeps.
   - `late::flood_basalt_row` (S23c): the plateau's table row; it moves no cell.

   **The reference's tail** (`tails::tail_reference`, `causal_tail` off: `WorldParams::defaults`, so the JS goldens) runs the same stages in another order: the light
   block, the rivers traced and carved by a fixed share of the height scale at every cell (`carve_channel_network`), `postcarve_refresh` (S19h), then the passes with
   the ice, the repairs (`orogen::breach_belt_pits`), the late volcano forms and the coast hold, all after the rivers. Neither the flow nor the
   climate is computed again after those last repairs.

10. **Ecology and soils ticks, then the result.** `ECOLOGY_BIOMES` and `RESOURCES_SOILS` tick back to back, then
    `progress::finish` and the `WorldState` of section 3.1. The work for both stages is in `cartalith-civ` (section 3.2).

### 3.1 The output contract: `WorldState`

`generate_terrain_inner` returns `cartalith_engine::WorldState`; it carries no civilisation. Fields (types as declared):
`sea_level: f64`; `field: Arc<Vec<f32>>` (height, 0..1); `plate_id: Vec<u16>`; `boundary_mask: Vec<u8>`;
`stress_field`, `shear_field: Vec<f32>`; `boundary_type: Vec<u8>`; `age_field`, `resistance_field`, `crust_field`
(the pre-edit substrate heights, `base_raw`), `volcanic_field`: `Arc<Vec<f32>>`; `impact_field: Vec<f32>`; `temperature`,
`rainfall`, `flow_discharge: Arc<Vec<f32>>`; the routing record `integrated_drainage: bool`,
`routing_roughness: Option<i64>`, `basin_routing: bool`; the carve outputs `channels: Option<ChannelResult>`,
`stream_order: Option<Vec<i16>>`, `river_mask: Option<Vec<u8>>`, `river_floor: Option<Vec<f32>>` (all `None` without
`carve_rivers`); `gpu_stages_used: Vec<String>`; `geology: Geology` (the column or its absence);
`volcanoes: Option<Arc<Vec<PlacedEdifice>>>`; and `volcanoes_aged: bool` (whether they were stamped by their own years, which the
zoomed tiles and exports read).

`flow_discharge` is the closing refresh's (step 9), over the finished land; in the reference's order it is the last refresh's, before the late
repairs. The public entry is
`cartalith_engine::generate_terrain(p)`, which calls `generate_terrain_inner` with the tail the world asks for; it returns a world and cannot
fail, so "refuse and say why" lives in the shell (`engine_bridge.gd::generate`'s VRAM check) and in `WorldGen`
(section 3.3, error contracts).

**Whole-world and local re-runs.** `cartalith_engine::erode_op::erode_op(ws, p, &ErodeOpts)` is a separate whole-world
erosion op over a `WorldState` (the reference's droplet-erosion button). `cartalith_engine::rock_paint` re-erodes a painted
area through `cartalith_erosion::tile::tile_erode_rock` (with `uniform_area_seed`); `cartalith_erosion::tile` also has
`tile_erode`. Köppen climate is computed on demand from the sample path: `cartalith_godot::sample_bridge` imports
`cartalith_climate::koppen::{KOPPEN_KEYS, KoppenParams, compute_seasons_with, koppen_color}`.

### 3.2 After the terrain: the civilisation pipeline

**Entry.** `WorldGen::generate` calls `generate_sized(seed, width_km, grid_w, grid_h)`: it refuses (prints, returns `false` and
leaves the previous world) when `bake.check(Mutation::Generation)` fails because the world is finalized; otherwise
`call_params`, `resolve_peak`, `release_world`, `generate_terrain(&p)`, then **`WorldGen::absorb(ws, &p, seed,
ORIGIN_GENERATED)`**. `absorb` stores the world, computes `coarse_ocean_wind_fields`, and calls
**`compute_civilisation(&ws, ...)`** itself, so every generate yields a civilisation layer with no separate call. It then
builds the editors (`SculptEditor`, `IconEditor`, `CivTools`, `PaintEditor`, `LabelBridge`, `InfraTools`), the stage graph
(`pipeline_stage_graph`), clears the undo stacks and the Vault's links and timelines, and records "Generate world" in the
ledger as a floor entry.

**Order inside `compute_civilisation`** (read from its progress marks and calls; the function is private in
`cartalith-godot/src/lib.rs` and hands the pass, `compute_civilisation_with`, `gen_watch::mark` as its progress hook):
1. Water bodies (`cartalith_civ::water::water_bodies_at`, which classifies with `build_water_bodies` and balances with
   `lake_balance` when `p.lake_balance`), `build_biome_raster`, `build_lithology` (**with `civ.rock_column` (C-8) the rock is the world's own column, `cartalith_civ::civ_lithology(ws, sea, peak_m, rock_column)`, the same rock as the Lithology panel; `cartalith_civ::pipeline::CivData::rock_column` keeps the switch's value with the layer, so a kept civilisation is read by the rock it was placed on, never by the live switch**), `build_soil_fertility`,
   `build_water_access`, the wetland mask, `build_carrying_capacity`.
2. `build_resource_potentials`; then corridors, landmass quality, coast reach and the flood field.
3. The river network and the river terms for siting (`build_river_reach`, `build_river_front`, `build_river_on`,
   `build_river_confluence`).
4. `build_settlement_suitability`, `find_settlement_seeds`, **`place_settlements_on_rivers`**.
5. **`civ_iterative_network_with`** (the auto-populate road network), `civ_select_metropolises`, then
   `way_merge::civ_merge_network_paths`.
6. `build_travel_cost`, `name_and_populate_settlements_with_rng`, `junction::civ_junction_settlements`,
   `civ_seed_villages_on_rivers`, the way consolidation, `tools::civ_connect_village_addons`,
   `timeline::civ_apply_recovery`, `way_merge::{civ_snap_junction_ends, civ_join_tracks_to_network}`.
7. Trade balances (`civ_resource_trade_balance`), coast SDF and settlement explanations.
8. Territory: `border_terrain::assign_territory_terrain` and `provinces_terrain` (cost-distance, with
   `opts.border_friction`), or `assign_territory` when that path is not taken; provinces fall back to
   **`civ_generate_provinces`**.
9. Continents (`civ_continents_with_cultures`), river ports (`river_port::river_port_mouth`), sea routes
   (**`civ_sea_routes_lanes`**), tid assignment, agrarian density and the place extras.

`cartalith_civ::place_settlements`, `build_road_network` and `civ_sea_routes` exist in `cartalith-civ` but
`cartalith-godot` does not call them; the app path uses the three bold names above (the source comment says the real
auto-populate network is not `build_road_network`). Whether other crates or tests still call the older three was not
checked: **UNVERIFIED**.

**Re-entry.** `WorldGen::civ_rebuild(CivRebuild)` is the one path every rebuilding stage shares, and it needs a
`WorldSource::Generated` world (a terrain-only loaded one is refused with `full_world_refusal`). `recompute_civilisation`
is `Downstream` (keeps the settlement list and its tids, re-derives the rest), `civ_populate` is `Replace` (everything
new), `civ_auto_routes` is `Routes` (refuses an empty settlement list), and `civ_seed_villages_now` is `Villages`. The shell
runs them after New World's Create through `auto_populate.gd::AutoPopulate.run`, whose comments say Generate, `civ_populate`
and `civ_auto_routes` agree digest for digest.

**The civilisation modules `cartalith-civ` holds that this outline's section 4.2 does not describe** (opened for their
header line only; behaviour is **UNVERIFIED**):

| Module | What its header says it is |
|---|---|
| `trade` | trade flows: who trades with whom, over what water, along which way (`GUI_GAP_REGISTER.md` IN-13) |
| `military` | fortification and defensive strength (CV-25) |
| `manpower` | what a polity can put and keep under arms (`MILITARY_MANPOWER_SCOPE.md`) |
| `garrison` | per-settlement garrisons, derived by splitting each faction's standing army (Ruling AW) |
| `conflict` | the drawn-conflict overlay entity: a front, arrow, siege or battle (SP-4) |
| `campaign` | war campaigns read for one year of the timeline cursor (Ruling AW) |
| `belief`, `religion_library`, `religion_profile`, `religious_policy` | culture and religion as quantitative traits with diffusion; custom religions as named variants; the profile table of structural axes; a per-faction religious policy (FH-R2) |
| `currency` | per-faction currencies (Rulings R, AR, AU) |
| `relations` | pairwise faction relations (CV-26) |
| `poi` | user-placed points of interest (CL-11, Ruling EW item 4) |
| `wildlife` | the wildlife layer: trophic guilds, ecoregions, richness, assignment |
| `sea_lanes` | sea lanes that call at ports and share trunks (F16, F39, Rulings GR and GS) |
| `pipeline`, `faction_roster`, `regen_keep`, `water`, `journey` | moved in by the refactor: the layer as the app holds it, the faction roster and place-editor rows, what a rebuild keeps, the water classification, the journey planner |
| `naming`, `name_style` | name shaping for things the reference does not name; name styles from CSV (Ruling FZ) |
| `labels` | region-name labels, the Label tool's engine half |
| `travel_library` | the Travel Library data model (`TRAVEL_LIBRARY_SPEC.md`) |
| `tools` | the Civilization tool group's engine half: Place settlement, Draw route/way, Territory/faction |
| `river_class`, `river_stretch`, `journey_progress`, `timeline_items`, `way_join` | present in the crate; not opened (`city_states` is in section 4.2) |

### 3.3 Editing subsystems and error contracts

All are `WorldGen` `#[func]`s unless noted, and all need a generated world; opened at their doc comments and signatures.

- **Sculpt.** `sculpt_bridge::SculptEditor` (built by `absorb`) holds the draft; `sculpt_commit(reason)` applies it through
  the water hooks of `cartalith_engine::sculpt_commit`, marks `PipelineStage::Height` and calls the staleness path below.
  Refused when finalized (`Mutation::HeightEdit`).
- **Staleness.** `cartalith_engine::staleness` holds the stage graph (`PipelineStage` Height, Hydrology, Climate, Civ) and
  `recompute_stale(g, p, ws)`, which re-runs **Hydrology and Climate only**, through `refresh_climate`; Civ and the
  carve-time river network (`channels`, `stream_order`, `river_mask`, `river_floor`) are reported in `still_stale`, not
  re-derived. `WorldGen::recompute_stale_stages` returns `{recomputed, still_stale, ms}`.
- **`import_heightmap(path, seed, width_km, grid_w) -> bool`** (`cartalith_engine::import::{decode_heightmap,
  import_heightmap, infer_tectonics}`): a DEM in, a substrate inferred under it; `grid_h` follows the image's aspect
  (`get_grid_size()`). **`center_landmasses() -> dict`** (`cartalith_engine::center::center_landmasses`) shifts the grids;
  its doc discloses that paint layers and ways are not shifted. **`carve_fjords() -> dict`** marks Height and recomputes
  through the staleness path; it does not re-extract the river network.
- **Undo.** `undo.rs` is the global heightmap undo (`undo_last`, `redo_last`, `undo_label`, `redo_labels`), and the ledger
  is `undo_ledger() -> Array<dict>`, `undo_revert_to(seq) -> int`, `undo_stats`. Separate stacks (`way_undo`,
  `anno_undo`, `sphere_undo`) and `undo_group_bridge.rs` sit beside it; `absorb` clears them all. How they reconcile with
  the ledger on a revert was not read: **UNVERIFIED**.
- **Territory paint, icons, measure.** Settlement and Territory tools: `civ_tools_bridge::CivTools` (built with the
  territory as its `territory_base`; `recompute_civilisation` re-derives computed borders and does not restore erased
  paint). Biome, terrain and splat paint is a different editor: `paint_bridge::PaintEditor`, `paint_commit`. Icons:
  `icon_bridge::IconEditor`, `icon_place(gx, gy)`. Measure: `measure_begin`, `measure_add_point`, `measure_result`,
  `measure_section`, `measure_area`, `measure_radius`, `measure_vertical`, `measure_clear` in `lib.rs`, the world-reading
  half in `measure_bridge.rs`, the ruler in `infra_tools_bridge.rs`.
- **Finalize and bake.** `set_finalized(on) -> bool`; `cartalith_engine::bake::Mutation` classes a change as `Generation`
  or `HeightEdit` (both refused while finalized) or `Presentation` (always allowed). `bake_estimate(max_z)`,
  `bake_visible(z, x0, y0, x1, y1)` and `bake_all(max_z)` bake the deep-zoom tile pyramid (`bake_all` is synchronous,
  parallel across a level's tiles, skips already-baked chunks, returns `ok, baked, skipped, failed, total, seconds, error`).
- **Timeline years.** `civ_add_year(year)`, `civ_goto_year`, `civ_remove_year`, `civ_year_diff`, and
  `civ_run_collapse_simulation(request) -> dict` (`timeline_bridge::run_collapse_simulation`): it reports a clobber as
  `{ok: false, needs_confirm: true, clobber_years}` instead of blocking, to be re-sent with `confirm_overwrite: true`, and
  leaves the cursor at `end_year`.
- **Error contracts.** `generate`/`generate_sized` return `bool` since `4c5357cd`: `false` when the finalize refusal
  generated nothing (the previous world intact), `true` otherwise; `engine_bridge.gd::_worker` turns a `false` into `ok =
  false` (an older library that returns nothing is not a refusal), and `_finish` then reports `finalize_check("generation")`
  as the summary instead of a bare failure. `generate_world_structure*` and `import_heightmap` return `bool`.
  `engine_bridge.gd::_finish` turns a false or a `get_width() <= 0` into `generation_finished(false)` and restores the
  new-world rules; the VRAM refusal is decided in the shell before the worker starts. `load_save` returns **`false` and
  leaves the previous `source` untouched** on a finalize refusal, an open failure or a parse failure (its doc says it matches
  `generate`'s fail-quietly shape); it drops the outgoing civ, sculpt, icons, POIs, pins and frozen towns only after the file
  read. `save_project` returns `false` with no world or on a serialise or write error. `project_save*` and `project_open`
  return `{ok, error, ...}`.

## 4. Features by domain

The shell groups work into domains (WORLD · CIVIL · CARTO on the touch forms, `MOBILE_SHELL_PROPOSAL.md`); the sections
below follow that grouping, then the Vault, the assistant, export and saves, and devices.

### 4.1 WORLD — making and editing the terrain

- **Generate world.** `menus.gd::ID_WORLD_RUN_PIPELINE` (Ctrl+R), built by `_build_world_band` in File's WORLD band and in
  the tablet's World menu (`menus.gd::_world`). Its comments say it uses the guarded `world_workspace.gd::_regenerate_live`,
  not `app.gd::_run_pipeline` (the tool options' RUN button); owner ruling 9. That `_regenerate_live` prompts before
  discarding hand-authored work comes from comments only: **UNVERIFIED**.
- **New World preview.** `cartalith_engine::preview::preview_params` shares `tectonic_substrate`.
- **Parameters.** `cartalith_engine::params::ParamSpec` (`GENERATION_PARAMETERS.md`).
- **Rock paint and local re-erosion.** `cartalith_engine::rock_paint` (section 3).
- **Sculpt, import, centre, fjords, paint, icons, measure, undo, finalize and bake, timeline years.** Section 3.3.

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

- **Colour picture.** `cartalith_render::render::cell_color` (and `cell_color_river`) colours a cell from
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
  MAX_LEVEL}`); the added relief's floor is per cell on every map (`amplify::ZOOM_DETAIL_KM_RELIEF_FLOOR`). Tiles are re-synthesised by
  `lod_bridge::synthesize_tile_rgba_rivers` (and `synthesize_tile_rgba_rivers_conformed`), off the main thread in
  `lod_worker::LodWorker` under a `LodBudget`.
- **EF-9 refinement** (Ruling CL). `LodBudget::ef9_refine` is off on Performance and on elsewhere; the shell override is
  `viewport_host.gd::set_ef9_refine`; the background boost is `ef9_bridge.rs` (`ef9_boost_inputs`, `ef9_boost_poll`).
- **Info-view tiles.** `LodWorker::{request_info, take_ready_info}` and `info_tile.rs` (Ruling AV).
- **Tile cache.** `cartalith_io::atlas::AtlasStore` stores baked tiles by `world_key`, which holds a digest of the heights
  (`bake_bridge::field_digest`). The live map does not read them (`DccWidgets.bake_offered` hides the bake); eviction is coldest first by `last_access`. `project::lod_source_key` keys the source; `LodWorker::seed` loads a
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
- **Export symbol size (Ruling LA (al), `e3ca4ec9`/`f22f26d9`, on main).** Past 8K the symbols stop growing: a 16K or 32K
  export shows more map around names, pins, icons and marks of the size an 8 192 px export of the same grid gives them.
  `export_overlay.gd::symbol_cap_w(layout)` is the rect width of an 8 192 px export on that grid (`SYMBOL_CAP_EXPORT_W`), and
  `symbol_gain` holds the gain at it; `map_overlay.gd::prepare_export` stores the cap as `_sym_w_cap`, and `_sym_w(rect)` is
  what the tier pin size and the "zoom" label size read instead of the rect's width (`0.0` = no cap: the live overlay and
  every export at or under 8K are unchanged). Strokes (`_way_scale`) take the capped gain too.
- **Print sheet** (Ruling JV): `print_sheet::build(jpeg, sheet) -> SheetOut`; the gamut warning is
  `print_gamut::{check, ciede2000, IN_GAMUT_MAX_DE00}` (ET-E3).
- **Saves** (`SAVEFILE_COMPAT.md`; `DECISIONS.md` §7h, the save is a tree). `cartalith_io::project`:
  `PROJECT_FORMAT_VERSION` = 3, zstd at `RASTER_ZSTD_LEVEL` for raster entries only (JSON and README stay deflate;
  Ruling GX), `coerce_integral_floats`; older saves through `cartalith_io::legacy::read_legacy`. Embedded art comes back
  with `world_art::restore_art` (Ruling GW). There are **two save paths**, and they are not equivalent:
  - **`WorldGen::save_project` / `load_save` (flat, terrain only).** `save_project(path) -> bool` writes the six field
    entries plus the generation parameter table through `cartalith_io::write_save`, readable by the HTML app; its doc says a
    save written here "reopens as terrain only" (no civilisation, labels, icons, ways, paint, sculpt drafts). `load_save`
    reads either layout through `cartalith_io::read_project`, installs a `WorldSource::Loaded` world and restores a flat
    archive's settlements, territory and icons (Ruling AU, `legacy_import`). The shell calls `load_save` only as the fallback
    for a binary without `project_open` (`engine_bridge.gd::_open_decode`).
  - **`project_bridge::{project_save, project_save_with_documents, project_open}` (the tree).** `project_save(path)` is
    `project_save_with_documents(path, {}, empty preview, false)`; the shell's File ▸ Save goes through
    `app.gd::_write_project` and `EngineBridge.save_project`, passing the caller's documents, a preview PNG captured from the
    frame and, optionally, the stored LOD pyramid (`include_lod_tiles`, off by default, owner rulings 28 and 29). Returns
    `{ok, error, entries, bytes}`.
  - **What travels in the tree** (read from `project_save_with_documents`): the rasters (the six fields plus the civ
    rasters and the forced-lake mask); the world **substrate** (`substrate::write_substrate`, only for a generated world, so
    a reopened world rebuilds its `WorldState`) and the **geology column** with painted rock (`geology_save::write_geology`,
    only with the substrate); `history/territory/` per-year grids; the engine-owned documents of
    `project_bridge::ENGINE_OWNED_SLOTS` (settlements, factions, ways, provinces, continents, timeline, events, labels,
    icons, POIs, regions, appearance, vault, landmarks, journeys, conflicts, religions, belief, colour paint, name styles and
    the town layouts); the caller-owned documents (`project_document_slots()`, which lists `cartalith_io::DOCUMENT_SLOTS`;
    the assistant's conversation, measurements, bookmarks, the asset and travel libraries, appearance overlays, drafts); the
    preview and the stored art; and foreign entries a newer build wrote (`carried_foreign`). A slot the engine owns is
    refused if the shell supplies it (`caller_slot_refusal`); an unregistered slot refuses the whole save.
  - **`entities/town_layouts.json`** (`SLOT_TOWN_LAYOUTS`, TL-2, Ruling GZ): the frozen towns, written only when a town is
    frozen (`town_layout_bridge::save_text` returns `None` otherwise), so older archives stay byte-identical.
  - **Write safety (atomic since `4c5357cd` and `5068848d`, both on main).** One shared Rust writer,
    `cartalith_io::write_atomic` (and `write_atomic_with`, which takes a fill closure), serves every overwrite of a user file:
    the bytes go to `cartalith_io::temp_sibling(path)` (`<path>.<pid>.<n>.tmp`, unique per process and per write, in the
    target's own directory), `sync_all`, then `rename` over the target; the temporary is removed on any failure, so a crash or
    a full disk leaves the old file or the whole new one, never half (a parent-directory fsync is deliberately not done: a
    power cut may lose the rename, never produce a half file). Callers read at their symbols: `project_save*` (the archive is
    built whole in memory by `project::write_project` into a `Vec<u8>`, then written), `WorldGen::save_project`,
    `save_appearance_preset`, the raster and PDF exports in `export_raster.rs`, the asset store (`asset_store.rs`) and the
    Android key store (`llm_keystore_android.rs`). The streamed 16K/32K exports do not buffer: `export_stream::export_banded`
    and the incremental writer the export session drives (`export_stream.rs`, its `finish`) stream into a `temp_sibling`,
    `sync_all`, and rename it over the image only when the last band is written; a failed or abandoned run removes it. The shell side is GDScript and uses its own writer,
    `DccSettings.write_text_atomic(path, text)`: `<path>.tmp` beside the file, flushed, then `DirAccess.rename_absolute`, with
    the old file untouched on a failed step. Its fixed temp name is deliberate (one process, one writer), and because Godot's
    rename on Windows removes the target before moving, `DccSettings._recover_tmp` (called from the settings load when the
    file is missing and a parseable `<path>.tmp` stands) promotes that temporary. `write_text_atomic` carries the settings
    file and the Vault's backlink index, device-local write preferences and link store (`vault_store.gd`); the shell's small
    flag stores (the Chronos layer toggles and the coach marks) go through `DccSettings.shell_flag` / `set_shell_flag` over an
    allow-list of sections, so they share the one cached `ConfigFile` instead of a second writer on the same path. The Vault
    provider's note writer (`cartalith-vault`'s `provider.rs`) repeats the same temp, `sync_all`, rename recipe with its own
    `.cartalith-tmp` name, because that crate does not depend on `cartalith-io`. The shell also checks free space before a
    project save (`app.gd::_save_blocked_by_space`). On `Ok` the ledger's committed boundary moves (`mark_saved_now`). Other
    small shell writes are listed in `OUTSTANDING_WORK.md`, not here; `DccSettings._save` does not check its result
    (documented there as a silent failure on an unwritable `user://`).
  - **Open.** `project_open(path)` reads both layouts, calls `load_save` first, then rebuilds the full `WorldState` when
    the archive carries the substrate and restores each document; it returns `{ok, documents, layout, warnings,
    restored, ...}`. A tree archive's Zstandard raster entries cannot be read by Godot's `ZIPReader`, so the gallery
    thumbnail comes through `project_height_samples`. The flat-to-tree conversion is one-way: the build reads both and
    writes only the tree (`engine_bridge.gd::_open_decode`).
  - **`DccSettings`** (`shell/dcc_settings.gd`) is machine state, not world state: one `ConfigFile` at
    `user://cartalith_settings.cfg` (or the path in the `CARTALITH_CONFIG_PATH` environment variable, the probes' seam)
    holding the four storage roots, the recent-projects list (`remember_project`, `MAX_RECENT`) and the performance
    settings. It is never written into a world `.zip`; a config that fails to load is backed up first
    (`UNREADABLE_BACKUP_PATH`).
  - Autosave is `app.gd::_autosave_tick`; its target and cadence were not read: **UNVERIFIED**.
- **GIS.** `cartalith_io::geojson_import::parse_geojson` and `geojson_bridge.rs`; slippy tiles in
  `cartalith_engine::slippy_export` and `cartalith_io::slippy`.
- **Asset packs** (`ASSET_PACK_TOOLS_PROPOSAL.md`). `cartalith_assets::placement::place_map_icons_ruled` places map
  icons; `cartalith_assets::lineart::clean_ink` is one of the authoring tools; `pack.rs` in `cartalith-render` loads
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

### 4.8 End-to-end workflows

New world, generate, civilisation, save, reopen, export. The symbols are the ones driven; the forms differ in the
containers, and which container each form uses is what was verified. Behaviour of the per-form layouts beyond that is
**UNVERIFIED**.

1. **New world.** `app.gd::open_new_world` shows `new_world_dialog.gd` (on a phone `DccWidgets.phone_present` makes it
   fill the screen); the picker route is `app.gd::open_project_picker` (desktop and tablet: `open_project_dialog.gd`; phone:
   `phone_project_picker.gd`). Create calls `new_world_dialog.gd::_generate_then_populate` and then
   `EngineBridge.generate(request, true)`.
2. **Generate.** `EngineBridge.generate` snapshots the parameter table, sets `generating` and starts the worker thread
   (section 2.5); the worker runs `WorldGen.generate_sized` or `generate_world_structure_sized`, which run
   `generate_terrain` and `absorb` (sections 3 and 3.2), then `warm_render_caches`. `generation_finished(ok)` returns to
   the main thread.
3. **Civilisation.** Already computed inside `absorb`. For a Create, `new_world_dialog.gd::_on_created_world` then runs the
   populate switches through `auto_populate.gd::AutoPopulate.run`, whose handlers call `civ_populate` and `civ_auto_routes`
   (and remove what Generate made for every switch that is off).
4. **Save.** File ▸ Save and Save as call `app.gd::save_project` / `save_project_as`, then `_write_project_busy` under the
   busy overlay: `_project_documents()`, the free-space check, a preview PNG, `EngineBridge.save_project`, which calls
   `WorldGen.project_save_with_documents`; success sets `current_project_path` and `DccSettings.remember_project`.
5. **Reopen.** `app.gd::open_project_busy` awaits `_load_project`, which drives `EngineBridge.load_save_warmed`:
   `project_open` (decode), a worker running `warm_open_caches` while `generating` is true, then `world_loaded`.
6. **Export.** File ▸ Export opens `export_dialog.gd` (`app.gd::open_export_dialog(preset, kind)`); a map image takes the
   session route, driven by `export_overlay.gd::run`: `export_session_begin`, per band `export_session_poll`, the overlay
   tiles rendered in a `SubViewport` and sent with `export_session_submit_tile`, then `export_session_finish` and a polled
   `export_session_close` (the writer finishes on its own thread). The print sheet is `WorldGen.export_print_sheet(jpeg, pdf,
   opts)` after `print_sheet_plan`, and sizes are asked of `export_image_estimate` and `export_raster_widths`. The estimate
   functions need no session; the gating by the shell's `_export_session_gate` was not read.

## 5. What this outline did not read

The readers opened symbols, not every function body. Not covered here: the GDScript halves of the 3D view, the quick
bar, stylus input and the right dock; the internal order of `tectonic_substrate`; the erosion passes' bodies; the
assistant's consent and retry flow; the assistant's write paths and the Vault's provider beyond its note writer; `sea_live_bridge` (live sea level, Ruling AQ); the bodies of `compute_civilisation`'s sub-steps
and of the civilisation modules in the table of section 3.2; the per-form layouts in section 4.8. For any of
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
7. Causal-belt specifics: thrust sheets, whether the late breach reaches every zone cell, and CB-7's constants (the bed
   stacks, the warp reach, the band widths). (The `basin_ref` levelling, `ee86f99b`, landed with its fix `75d5ef06` and
   was verified; CB-9's volcano order was checked at `generate_terrain_inner`, 2026-12-21.)
8. The erosion kernels' numerical behaviour. (The order of the stages is verified in section 3, steps 8 and 9.)
9. Biome classification symbols (`classify_biome`, `build_biome_raster`).
10. `TerrainAppearance`'s replaced-constant count and the `get_appearance`/`set_appearance` names; per-tier feature drops
    other than the Android cap; `LOOK_PRESETS`, `RAMP_PRESETS`, `ElevationRamp::preset`.
11. The 3D view's GDScript half, the gate's warm and timed frame counts and `classify()`.
12. `viewport_host.gd` pan, zoom and touch figures; `LayersPopover` and its layer ids; tool handler registration.
13. Context broker, radial ring, quick bar, stylus, pen link, right dock and settings files.
14. `world_workspace.gd::_regenerate_live` prompting via `_authored_inventory`.
15. `export_dialog.gd` output formats; `export_session.rs` struct names; colour paint internals; other asset modules.
16. `sea_live_bridge`; `cartalith_trace` beyond its two symbols; the Rust label bridge and route maths.
17. The assistant's consent, gate order, retry and profiles; the Vault provider's write paths other than the note writer;
    `PhoneMenu::_fill_root`;
    the Chronos read model's code.
18. How many of the 929 `#[func]`s the shell reaches (the 468-function census recorded in `WalkingSkeleton`'s comment was
    not repeated).
19. `load_save`/`project_open` back-compat when a failure hits mid-way. (The failed-write question this item asked is
    closed: saves are atomic, section 4.6; only the unchecked `DccSettings._save` result and the shell's other small writes
    remain, in `OUTSTANDING_WORK.md`.)
20. (Closed: `generate_sized` now answers `false` on a finalized world and the worker reports it, section 3.1.)
21. Whether `cartalith-godot`'s tests or other crates still call `place_settlements`, `build_road_network` and
    `civ_sea_routes`; the bodies of the civilisation modules in the table of section 3.2.
22. `autosave`'s target and cadence; the reconciliation
    of the ledger with the separate undo stacks on `undo_revert_to`.
23. The per-form layouts of the New World, picker and export flows in section 4.8, and the shell's export session gate.
