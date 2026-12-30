# Crate graph: today and target

> **Design reasoning, not the plan.** The plan of record is `REFACTOR_PLAN.md` (2026-12-21): its §4.1 supersedes this document's §3 move table, and §2's dependency lists are short (render needs civ; app needs hydrology, jsmath, urban, climate and the crates its files name).

Written 2026-12-21 with `REFACTOR_DESIGN.md` (the R1 design). Today's graph was read from every
`cartalith-native/crates/*/Cargo.toml` at the frozen baseline `C:/cw/r0` (`926d06b9`). This document defines the
target and the rule a test checks; it does not track progress (`cartalith-native/docs/STATUS.md` does).
Step ids (T1, T9 and so on) are those of `REFACTOR_DESIGN.md` §8.

## 1. Today

Workspace dependencies only (external crates left out, except where a rule names them). "dev" = a
`[dev-dependencies]` edge.

| Rank | Crate | Depends on | dev |
|---|---|---|---|
| 0 | `cartalith-jsmath` | none | |
| 0 | `cartalith-noise` | none | |
| 0 | `cartalith-rng` | none | |
| 0 | `cartalith-trace` | none | |
| 0 | `cartalith-vault` | none | |
| 1 | `cartalith-spatial` | jsmath | |
| 1 | `cartalith-urban` | jsmath, rng | |
| 1 | `cartalith-assets` | jsmath, noise | |
| 1 | `cartalith-llm` | vault | |
| 1 | `cartalith-knowledge` | vault | |
| 2 | `cartalith-llm-loopback` | llm | |
| 2 | `cartalith-io` | spatial | |
| 2 | `cartalith-terrain` | jsmath, noise, rng, spatial | |
| 3 | `cartalith-climate` | jsmath, noise, terrain | |
| 3 | `cartalith-hydrology` | jsmath, terrain | |
| 3 | `cartalith-erosion` | jsmath, noise, rng, terrain | |
| 4 | `cartalith-gpu` | jsmath, noise | terrain, climate, hydrology, **engine, civ** |
| 5 | `cartalith-engine` | jsmath, terrain, climate, hydrology, erosion, spatial, io, assets, gpu | |
| 6 | `cartalith-civ` | jsmath, engine, hydrology, rng, terrain, erosion, urban, vault, noise | spatial |
| 7 | `cartalith-godot` | engine, io, noise, civ, hydrology, assets, climate, jsmath, terrain, spatial, rng, gpu, vault, trace, llm, knowledge | erosion |

**What is wrong with it.**

1. **A dev-dependency cycle:** `cartalith-gpu` dev-depends on `cartalith-engine` and `cartalith-civ`, both of
   which reach `cartalith-gpu` through normal edges. Its `Cargo.toml` calls it deliberate. The users are two
   integration tests (`tests/affordance.rs`, `tests/multi_gpu.rs`) and two examples
   (`examples/affordance_gpu_compare.rs`, `examples/flow_downstream_settlements.rs`); the crate's library code
   names neither crate. **Gone since T9 (2026-12-28).**
2. **`cartalith-godot` is the only home for product logic that needs both engine and civ:** the civilisation
   driver, render and export, the save documents, the parameter table. About 56 000 Godot-free lines
   (`census_godot_small.md`).
3. **`cartalith-engine` carries the application's parameter structs** (`WorldParams` with its urban and civ
   switches, `CivParams`, `WorldState`), which is why civ depends on engine. That edge is a true data dependency
   (the civilisation layer reads the world) and stays.
4. **Tests include another target's source by `#[path]`** (`cartalith-godot/tests/coast_detail.rs` includes
   `src/params.rs`), a sign the module wants to be in a library.

## 2. Target

| Rank | Crate | Depends on (workspace) | Change |
|---|---|---|---|
| 0 | jsmath, noise, rng, trace, vault | none | jsmath gains `JsMinHeap` (H1); rng gains `hash` (M1) |
| 1 | spatial, urban, assets, llm, knowledge | as today | llm gains `keystore` (T5); spatial gains the paint-stroke simplifier (T6) |
| 2 | llm-loopback, io, terrain | as today | terrain makes `d8_table`, `bil_c`, `box_h`, `box_v` public (X1) |
| 3 | climate, hydrology, erosion | as today | each loses a duplicate |
| 4 | gpu | noise; dev: terrain, climate, hydrology | **loses the dev edges to engine and civ** (T9) |
| 5 | engine | as today | gains `params` (T1), `plates_for_km` (T6); `generate_terrain_inner` becomes stage functions (T8) |
| 6 | civ | as today; dev: spatial, **gpu** | gains `pipeline` (the driver, `CivData`) and the water-body wrapper from `render.rs` (T2); `lib.rs` split into modules (T7); takes gpu's two tests and two examples (T9) |
| 7 | **`cartalith-render`** (new) | civ, engine, terrain, climate, hydrology, erosion, spatial, noise, jsmath, io, assets | render, river stroke, export, the LOD worker (T3) |
| 8 | **`cartalith-app`** (new) | render, civ, engine, io, assets, spatial, terrain, rng, vault, knowledge, llm | the session (`WorldSession`), save documents, undo, knowledge and asset glue (T4, T5). Stands since T5-a0 with engine as its one dependency; each step adds the crates its code names |
| 9 | `cartalith-godot` | app, render, and the crates whose types it converts; `godot`, trace | `#[func]` forwarding and Variant conversion only |

**Why two new crates and not more.** Render and the session change for different reasons and render is the
larger compile, so they are two. Everything else has a home that already exists: the driver belongs with the
civilisation layer it drives; the parameter table names only engine types; the keystore names only `cartalith_llm`.
A separate crate for parameters, for save documents or for a "world types" layer under engine and civ was
considered and rejected as a crate for one file, or as an inversion with no caller that needs it.

**Why civ still depends on engine.** `WorldState`, `WorldParams` and `CivParams` are defined in
`cartalith-engine/src/lib.rs`, and the civilisation layer reads them. Moving the three types under a new bottom
crate would touch every crate for no caller's benefit. `ARCHITECTURE.md`'s sentence "`cartalith-engine`
orchestrates; it does not compute" stays true after T8 in a stronger form: the driver is a list of stage calls.

## 3. Every move

| Step | Move | From | To |
|---|---|---|---|
| X1 | `d8_table`, `bil_c`, `box_h`, `box_v` become one public definition each | erosion, hydrology, climate, `cartalith-godot/src/render.rs` | `cartalith-terrain` |
| T1 | `params.rs` | `cartalith-godot/src/` | `cartalith-engine/src/params.rs` |
| T9 (in) | `tests/affordance.rs`, `examples/affordance_gpu_compare.rs`, `examples/flow_downstream_settlements.rs`; of `tests/multi_gpu.rs` the one test that generates a world | `cartalith-gpu` | `cartalith-civ` (which gains a dev edge to gpu: downward, no cycle); the one test to `cartalith-engine/tests/integrated_gpu_8192.rs` |
| T9 | the layering test of §4 | new | one integration test in `cartalith-engine/tests/` (it only reads `Cargo.toml` files) |
| T7 | `jp_*`, water bodies, roads, sites, names | `cartalith-civ/src/lib.rs` | modules of `cartalith-civ`, re-exported from `lib.rs` |
| T2 | first `render::water_bodies_floored_balanced` with `LakeBalanceInputs`, `apply_forced_lakes`, `keep_maar_lakes`, `playa_mask` (the driver calls them through `sea_live_bridge::water_bodies_at`, so they must sit below the renderer); then `compute_civilisation`, `CivData`, `KeptCiv`, `coarse_ocean_wind_fields`, `civ_roster_bridge` (it names no Godot type), the driver's free helper functions, `SettlementExplanation`; the harnesses `device_stage_bench`, `fh_r2_baseline`, `g1_baseline` and the censuses | `cartalith-godot/src/` | `cartalith-civ` (`pipeline` module; ignored tests) |
| T3 | `render.rs`, `export_session.rs`, `export_stream.rs`, `export_options.rs`, `lod_worker.rs`, the Godot-free parts of `river_stroke.rs`, `export_raster.rs` and `lod_bridge.rs`; the codec dependencies (`png`, `tiff`, `jpeg-encoder`, `pdf-writer`, `moxcms`) | `cartalith-godot` | `cartalith-render` |
| T8 | the body of `generate_terrain_inner` and `tectonic_substrate` | one function each | stage functions in `cartalith-engine` (a `stages` module), same order |
| H1 | the JS min-heap | erosion `MinHeap`, civ `MinHeap` and `DijkstraHeap`, urban's copy | `cartalith_jsmath::JsMinHeap<P, V>` |
| T4 | the serde `*Doc` structs, `civ_from_project`, `geology_save.rs`, `substrate.rs`; one slot list | `cartalith-godot/src/project_bridge.rs` and siblings | `cartalith_app::project` |
| T5 | session state, `undo.rs`, `knowledge_service.rs`, `asset_store.rs`; `llm_keystore.rs` | `cartalith-godot` | `cartalith_app`; `cartalith_llm::keystore` |
| T6 | `plates_for_km`; the paint-stroke simplifier; the shell-owned document map; the auto-populate sequence | GDScript | `cartalith-engine`; `cartalith-spatial`; `cartalith_app` |
| M1 | FNV-1a 64; the "seed zero becomes one" helper | civ, `cartalith-godot` copies | `cartalith_rng::hash`, `cartalith_rng` |

No move renames a `#[func]`, changes a public path that an outside crate uses without leaving a re-export, or
edits a body beyond what `REFACTOR_DESIGN.md` names for that step.

## 4. The layering rule (a test checks it)

One integration test, added at step T9, reads every `crates/*/Cargo.toml` under the workspace (found from
`CARGO_MANIFEST_DIR`) and holds a rank table in its own source: the table of §2. It asserts:

1. **Every crate is in the table**, so a new crate cannot appear without a rank.
2. **Normal dependencies go strictly down:** for every workspace entry under `[dependencies]`,
   `rank(dependency) < rank(crate)`.
3. **Dev-dependencies go strictly down too:** the same inequality for `[dev-dependencies]`. This is the rule
   that removes today's cycle and keeps it out. (`cartalith-gpu` at rank 4 may dev-depend on terrain, climate and
   hydrology at ranks 2 and 3; it may not name engine or civ.)
4. **The leaves stay leaves:** `cartalith-jsmath`, `cartalith-noise`, `cartalith-rng` have no workspace
   dependency.
5. **Only `cartalith-godot` depends on the `godot` crate.**
6. **Only `cartalith-gpu` depends on `wgpu`.**
7. **Only `cartalith-render` depends on the export codecs** (`png`, `tiff`, `jpeg-encoder`, `pdf-writer`,
   `moxcms`), from step T3 on. (`image` stays where it is today, in assets and vault.)
8. **No test includes another target's source:** no file under any `tests/` directory contains
   `#[path = "../src/`. From step T2 on.

Rules 7 and 8 are added to the test in the step that makes them true; until then the test lists them as pending
with the step id, so the test never asserts something the tree does not yet satisfy.

The rank table in the test is the single place the layering lives. This document explains it; if they disagree,
the test is right and this document is stale.

## 5. What this does not decide

- Whether `cartalith-terrain`'s dependency on `cartalith-spatial` should stay (the census flags it; nothing in
  the design needs it changed).
- A Rust GUI (`POST_REFACTOR_DECISIONS.md` item 4): out of scope by the owner's 2026-12-20 decision. The target
  above is what such a study would start from, since `cartalith-app` is the API a second front end would call.
- Dependency versions. Upgrades are never part of a structural step (`REFACTOR_DESIGN.md` FX-09 schedules the
  advisory-flagged ones in R1.5, by Ruling LC item 4).
