# World-scale terrain: pre-analysis against today's code (2026-12-27)

> **Measured since (2026-12-28 merge): read `../ws-tile-timing-6t-2026-12-27/README.md`, section 8, before using the times in section 6.**
> On the 6T one tile takes 3.2 to 5.1 s (512) or 12.4 to 19.5 s (1,024) on one thread, 2.7 to 3.2 times the busy PC and not 7. Two lines
> below are wrong, not only estimates: threads inside one tile do help (2.4x on the 6T, 3.1x on the PC, same bytes), and no public refreshed
> solve takes both `pinned` and `area_seed`, so WS-1 needs a new entry.

## Verdict

1. **The design of `WORLD_SCALE_TERRAIN_PLAN.md` §14 with §15's corrections still holds in its frame**: fixed levels, each tile made from its parent only, 4x a step, trunks pinned, parent means kept, edges first, sea tiles not generated.
2. **§15.4's stage table is not today's pipeline.** The table in section 2 below replaces it. Nine stages are new or changed for a tile.
3. **The code is now nearer to tiles than the plan knew.** A map already knows where it lies on the planet in km (`PlanetFrame`), belts and folds are drawn in km (`fold_relief`'s doc names "the tile path"), and the two hooks a tile needs to take a parent's figure exist: `LandFit::As` and, on the coming branch, `SeaSolver::settled`.
4. **Three assumptions broke.** (a) In drawn belts the gully octaves are held off, so §15.3's "more gully octaves" adds nothing there: the fold term is the structure. (b) The rivers are now cut last and graded from downstream, so the tile's order must be the causal one. (c) The belt record, the land curve, the crater list and the open-sea mask a tile needs are dropped before the world is packed.
5. **The smallest repair for (c) costs no save change**: split the head of `generate_terrain_inner` from its tail and re-run the head when a world first needs tiles.
6. **R2 moves crates, not stages, so it can undo little.** Five requests, section 4. The one that matters: the dead-code step must not delete the tile kernels, which have no shipping caller.
7. **WS-M0 then WS-M1 are still the right first steps**, with new arms, a 512-cell tile arm for speed, and bars for detail, agreement and time. Brief in section 5: 45 cases.
8. **Speed** (owner, 2026-12-27): a tile's cost is the drainage solve, which is serial. Tiles side by side on single threads is the first speed-up, and it keeps a tile the same on every device and thread count.
9. **Expected wait, inferred, not measured**: a fresh 200 km view at 76 m cells in about 10 to 20 s on the PC at 70 % load, a coarser real level in 2 to 4 s; 6T-class phones about 1.5 to 3 minutes, or 306 m cells in under a minute.
10. **The 16k/32k whole-world grid is history** under the owner's words of today. Section 10 lists what to mark.

Nothing was built or run for this. **No figure here is measured by me.** Tags: `[code]` read this session at the named symbol; `[doc]` quoted from the named document, not re-checked; `[inferred]` my arithmetic or reasoning. Code read: `claude/codebase-refactor` at `189c648bb`; the coming state at `C:/cw/pile` `HEAD` (`043101983`, branch `r1.5-volcano-groups`), marked "coming".

---

## 1. The goal as the owner now states it

Owner, 2026-12-27, verbatim:

> "It's not as much a 16k world. But each tile should be able to be regenerated scaled to the pixel density of the zoom on the current map. This should lead to the current world view with its current detail (or lack thereof) and when zooming to a region of 200km end up with the same amount of detailed terrain as a region that's generated at 200km/2k (the higher pixel density)"

> "Well also have to optimise for speed as this is a rather heavy step in the end"

**Against §14.1** `[doc]`:

| | §14.1 (2026-12-05) | Owner, 2026-12-27 |
|---|---|---|
| Whole-world view | not stated | **stays as it is today**, detail or lack of it included. L0 is never changed by a tile |
| Bar at 200 km | native 200 km at 2k, "ideally 4k-8k" | native 200 km at 2k: **about 98 m a cell**. 4k-8k is no longer asked |
| Measure | "looks like" | "the same **amount** of detailed terrain": a measure, section 5.3 |
| What is held | open (§6 still sized 16k and 32k grids) | **never the whole world at fine density**; only tiles in view and their cache |
| Density | fixed levels | "scaled to the pixel density of the zoom": the zoom picks the level |
| Speed | a cost note (§14.5, §15.8) | **a design goal** |

One point to settle with the owner (question 1): "scaled to the pixel density of the zoom" is met here by **fixed levels, the zoom choosing the first level at least as fine as the screen**, and the display resampling it. A tile made at an arbitrary density would differ with the path zoomed by, could not be cached, and would not join its neighbour. `[inferred]`

### 1.1 The density ladder

A level is the parent's cell divided by 4. Real regeneration stops at the first level at or under the bar's 98 m.

| Start (2 048 cells wide) | L0 | L1 | L2 | L3 | L4 | Hops to the bar |
|---|---|---|---|---|---|---|
| Planet, 40 075 km | 19.57 km | 4.89 km | 1.22 km | 306 m | **76 m** | 4 (x256) |
| 6 400 km | 3.13 km | 781 m | 195 m | **49 m** | | 3 (195 m after 2) |
| 3 200 km | 1.56 km | 391 m | **98 m** | | | 2 |
| 1 600 km | 781 m | 195 m | **49 m** | | | 2 (195 m after 1) |
| 800 km | 391 m | **98 m** | | | | 1 |
| 200 km | 98 m | | | | | 0: it is the bar |

`[inferred]` from width / 2 048 / 4^n.

- **Every level in this table is real regeneration.** Below the last one, Ruling FG's render-only amplification goes on as today, to its 10-20 m.
- **What one step may span.** At 4x a parent river cell is 4 tile cells wide and a parent ridge of 3 cells is 12, so the parent still says where each lies. At 8x the tile must invent three octaves a hop and a 1 024 tile sees 128 parent cells; at 64x (one hop) it sees 16 and the parent steers nothing (§15.5 `[doc]`, unchanged). **4x stays the proposal; one 8x arm stays in WS-M1.**
- **A hop is never skipped.** Each level's tributaries become the next level's pinned trunks.

---

## 2. Stage by stage, as the code runs today

Source: `tests/stage_graph.txt` (causal part), `src/tails.rs::tail_causal`, `src/stages/*.rs` doc comments and signatures `[code]`. The app's defaults turn on `causal_tail`, `seam_fit`, `largest_sea_open`, `geology_cover`, `rebound_lifts_beds`, `collapse_below_sea`, `relief_reads_rock`, `tect.planet_window`, `tect.belt_causal`, `volc.young_after_ice`, `crater.own_age`, `hypsometry_earth` (`cartalith-godot/src/params.rs::defaults`) `[code]`. Only the causal order is treated: Ruling LE removes the reference order after the owner's approval of the new worlds `[doc]`.

"Halo" is in tile cells unless said. "Whole-world" names what the stage settles over the whole map. **NEW** = not in §15.4; **CHANGED** = §15.4's row is no longer right.

### 2.1 The head (S1 to S18): a tile runs none of it; it inherits

| Stage (function in `stages/`) | Whole-world input or figure | On a tile | The parent hands down | vs §15.4 |
|---|---|---|---|---|
| S1 counts, S2 `continentality`, S4a `warp`, S4b `plates`, S4c `plate_id` | plate layout, Lloyd, seeded streams | never | `plate_id`, read through a warped lookup | same |
| S3 `devices_and_routing` (`Routing::of`) | roughness lattice of 4 **cells** (`ROUGH_WAVELENGTH_CELLS`), seeded per grid | make the tile's own roughness in the world frame | seed, fill tilt | NEW (Ruling ER) |
| S4d `window_crust` (BR-1, region worlds) | land share re-cut over the map; coast relief in km "down to two cells" (`planet_window` module doc) | inherit the crust; the coast relief's further octaves are a km-keyed term a tile can evaluate | crust, the frame | NEW |
| S4e-S4i stress, flexure, base, age, heterogeneity | blurs of ±33/±102 cells, global maxima (§15.4 `[doc]`) | never; upsample | the fields (`stress_field`, `crust_field`, `age_field` are kept) | same |
| S4l `platform_cover` (C-10) | "noise in planet kilometres" (its doc) | evaluate in the frame, or upsample the depths | `cover` (**dropped at S14**) | NEW |
| S4j `orogeny`, S4k `height` (`causal_height`) | margins traced on the plate map; belt, folds and sheets in km; **the ground levelled once** on the world's curve | never re-level. Inherit zone and envelope; **evaluate `fold_relief` at the tile's `cell_km`**: its doc: "A pure function of planet km, the seed and the section, so a finer grid (the tile path, BR-6) can evaluate the same folds", faded by `FOLD_MIN_CELLS` | the belt record `BeltEnvelope` (`env_m`, `lines`, `structure`, `rise`, `beds`): **dropped at S6** | CHANGED |
| S5 `arc_islands_sea` (`SeaSolver`) | which cells leave the sea solve | never | nothing: the level is settled | NEW |
| S7 `resistance` | none (crust and age per cell) | per cell from upsampled inputs | - | same |
| S6 `orogen_relief` (`orogen_relief_stage`) | gully lattice in km clamped by `MIN_LATTICE_CELLS` = 6; **with a causal belt the gully term is held off every drawn zone**; CB-8 erodes the zones routing over the map; `country::wear` (C-4) outside them; `sea0` estimate | gullies: further octaves **outside drawn zones only**. CB-8 and the wear: replaced by the tile solve | `belt_weight` (**dropped at S12**), zones, the gully term's global mean | CHANGED |
| S6b `frame_as_drawn` (coming; `volc.height_limit`, `sea_floor_earth`) | **the sea level, the land curve and the sea-floor curve, settled once** on the volcanoes as drawn | **never fit**. Take all three | `SeaSolver::settled`, `LandFit::As(curve)`, `sea_floor::FloorCurve` | NEW |
| S8 `volcanism` | sites from global cell lists; the volcano stream | no new site. Re-stamp the table's rows at tile cells. Coming: overlapping volcanoes share height by `volcano_piles::join`, which "must never depend on the order of the rows", so a tile re-stamps every row whose disc reaches it | `WorldState::volcanoes`, `volcanoes_aged` (kept) | CHANGED |
| S9 `craters` | two crater streams; each crater's age and setting | inherit the stamped heights. A finer crater needs the crater list, which **is not kept** (`impact_field` is a raster) | a crater table (new, later) | CHANGED |
| K9, S10 `ceiling` | `world_top`, `early_sea`. "Must never be run twice on one field" (`under_top`) | never. Clamp new relief at `world_top` | `world_top`: not kept, but a function of the sea level and `p` (`under_top`), so derived | CHANGED |
| S11 `settle_sea_level` | the land share over the whole field; invariant I-5: written once | never | `sea_level` (kept) | same |
| S12 `remap_land` (`level_with_belts`) | **the land curve** `LandCurve {gamma, top}`, fitted on all land; `land_at_remap` | never. The tile keeps parent means, so the curve's work is already in them | the curve (**dropped at K10**) for the band's amplitude, section 3 item 5 | CHANGED |
| S13 `old_volcano_kinds` | supervolcano site; calderas; floors under the sea | re-stamp from the table | `caldera_floors`, `super_site` (dropped) | NEW |
| K10 `ground_under_young` | the ground without the young cones, per cell | not rebuilt: pin young cones in the solve, section 3 item 6 | nothing | NEW |
| S14 `geology_column` | none; the bed boundary `contact` is an absolute height | inherit: `contact` upsampled smoothly, `rock_top`/`rock_sub` through the warped lookup | `geology` (kept) | same, but see rebound |
| S15 `construction` | off in the app | skip | - | same |
| S16-S18 priming drainage, climate, discharge | whole-map routing; weather on at most 240 columns (`gw.min(240)` in `cartalith-climate`) | never | the world's closing climate (K6's), interpolated | CHANGED |

### 2.2 The tail (`tail_causal`): what a tile re-runs

| Stage | Whole-world input | On a tile | Halo | vs §15.4 |
|---|---|---|---|---|
| K7 `young_cones_off` | K10's ground | not run; young cones are pinned cells | - | NEW |
| S19a `light_erosion`: `rock.stream_power` then `rock.rebound` | routing over the map; rebound blurs by `tect.blur_r` cells and, with `rebound_lifts_beds`, lifts `contact` | replaced by the tile solve (`stream_power_kernel_pinned_refreshed` / `_rock_refreshed`, `pinned` and `area_seed`, all present in `cartalith-erosion`). No rebound; **any height correction the tile applies also moves `contact`** | margin | CHANGED |
| S19b `threshold_hillslope` | none; off in the app | as the app | 1 | same |
| S19c `karst` | reads rain and the column | run | few | same |
| S20a `velocity_pass` | toggle | as the app | - | same |
| K1 `climate_on_eroded` | weather, currents, discharge on the whole map | **not run.** Rain: interpolate. Temperature: the parent's plus the lapse on (tile height - upsampled parent height), because `apply_ocean_currents` writes `temperature` (`refresh_climate_routed`); a plain recompute would lose the currents | - | CHANGED |
| S20b `glacial_pass` | snowline by row (`glacial_kernel_rows`), counts in iterations | run, rows from the frame's latitude, counts in ground units. Its reach is not known: measured by the margin arm | margin | same |
| S19f `coastal` | its own flow over `routing` | run with inflow as `area_seed`; must not move a sea cell beyond the margin | margin | same |
| S20d `hillslope_pass` | none; `hillslope_extent_scale` already reads km | run | 1 | same |
| S20e-g evolve, sediment fill, tidal flats | climate refresh per cycle; a whole-map tide field | not run (off on most worlds per the graph's own note) | - | same |
| S20h clamp | `world_top` | run | 0 | same |
| K8 `young_cones_on` | the table | re-stamp young rows after the tile's erosion and ice | disc | NEW |
| S21 `edifice_pit_fill` | none beyond the edifice | run | disc | same |
| S21b `open_sea` | **a whole-map flood**: the largest sea, over the date line | never. A below-sea tile cell is open sea if its parent cell is | 0 | NEW |
| S22 `late_belt_breach` | flood over the belt | breach, never fill, every pit the tile solve leaves; never the open sea | margin | same |
| S23a-e, K2, K3: rows, `late_kinds`, `dry_active_craters`, `lava_benches` | sites; K2 is the trace's own network | re-stamp domes and maars from the table; no new site. Benches add shore: only in coastal parent cells | disc | CHANGED |
| S24 `coast_hold` | `land_at_remap` (dropped) | replaced by the tile's coast rule | 0 | CHANGED |
| K4, S19g1 `river_trace` | the network over the map | trunks are the parent's, pinned; new tributaries by a threshold in km² (`river_flow_thresh` already takes `world_gw` and `map_width_km`; `tile_channel_thresh` exists) | margin | same |
| S19g `river_carve`, causal: `carve_graded_network` | **a bed falls by discharge and distance along the whole river** (`RiverGrade`) | trunk beds are the parent's `river_floor` along the drawn line; tributaries graded down to them. **The last writer of the tile (I-1, I-2)** | margin | CHANGED |
| K5 `carve_lithology` | off | skip | - | NEW |
| K6 `closing_refresh` | weather | not run; the tile's discharge from its own routing with the parent's inflow | - | NEW |
| S23c basalt row, S25 | - | - | - | - |

**What the parent hands down, in one list.** Kept in `WorldState` today `[code]`: `field`, `sea_level`, `plate_id`, `stress_field`, `age_field`, `crust_field`, `resistance_field`, `volcanic_field`, `impact_field`, `temperature`, `rainfall`, `flow_discharge`, `channels`, `stream_order`, `river_mask`, `river_floor`, `geology`, `volcanoes`. **Not kept, and a tile needs them:** the belt record (`BeltEnvelope`, `belt_weight`, zones), `cover`, `LandCurve`, the coming `FloorCurve` and `held_curve`, `open_sea`, `caldera_floors`, the crater list. `world_top` is derivable.

---

## 3. Does §14 with §15's corrections still hold?

Yes in its frame. Each broken assumption, with the smallest repair:

| # | Assumption in the plan | What broke it `[code]` | Smallest repair |
|---|---|---|---|
| 1 | §15.3: in belts, the structure band is "the next octaves of the same gully series" | under a causal belt the gully term is held off every drawn zone (`orogen_relief_stage`, rule 1); the belt's relief is `fold_relief`, sheets and beds | in drawn zones the band **is** `fold_relief` (and the sheets) evaluated at the tile's cell size; gully octaves only outside zones. Needs the belt record |
| 2 | §15.3 "not in the first version: folds" | folds exist in the parent, in km | they are the first version, at no design cost |
| 3 | §15.4: erosion, then "channel network and carve", then late repairs | the causal order: ice and repairs first, **the graded carve last**; I-1: nothing writes the field after it | tile order: base, band, solve with trunks pinned, ice, **mean correction**, breach, trace, graded carve. §15.5 put the mean correction "after the solve": it must also come before the carve and leave river cells alone |
| 4 | §15.4: rebound "not run: the low-pass rule holds the mass" | `rebound_lifts_beds` moves the bed boundary with the land | the mean correction moves `contact` by the same amount, or another rock shows on corrected ground |
| 5 | §15.3: the band's amplitude comes from a table by setting and rock | Ruling IH's curve (S12) squeezes lowland relief on native maps after their noise was added | WS-M0's amplitude table is measured **after** the remap and keyed by height above the sea too (three classes) |
| 6 | §15.4: volcanoes "inherit the stamped heights" | young cones are lifted off before the erosion and laid on after the ice (K7, K8); K10's ground cannot be rebuilt after the ceiling (its doc: "16 km off") | pin the cells of young rows in the tile solve; re-stamp their finer shape after it. No K10 on a tile |
| 7 | a block "takes the parent's sea level" | coming: three settled figures, not one (level, land curve, floor curve) | the tile reads `SeaSolver::settled`, `LandFit::As`, `FloorCurve`; it calls no `solve`, no `fit`. The coming branch's own check says "the settled floor must be stored with the world" (subject of `6b01d9618`) |
| 8 | §15.4: "temperature: recompute per cell" | currents write the temperature | parent temperature plus lapse on the height difference |
| 9 | §15.7, §15.11: `powf` may differ per device | the stream power calls `js_pow` (`cartalith-jsmath/src/libm/pow.rs`, V8's own port), the carve `power` = `js_exp(e * js_log(x))` (Ruling LE) | risk withdrawn for these calls. The digest gate on three devices stays, for new tile code |
| 10 | §15.6: the sea is known by sea level alone | `open_sea`: the largest sea is open, inland hollows are not | hand down the mask; one bit a parent cell |
| 11 | §15.10 WS-1: "behind a switch, off at both boundaries" | Ruling LE: no new switch designed to outlive approval for parity | a tile changes no L0 world, so one feature gate until go-live is enough; no `WorldParams` key in saves |
| 12 | §15.2: what a native 200 km map is | a native map is now a **window onto a planet** (BR-1): one or two margins as long arcs, coast detail in km, causal belts | WS-M0's ablations use today's switches (section 5.1). §15.3's first table is history |

**Whole-world figures a tile must take and never fit:** sea level; land curve; sea-floor curve; `world_top`; `normalize_field`'s range and the stress, age and heterogeneity maxima (already inside the inherited fields); the gully term's global mean and the belt's percentile (§15.4 `[doc]`, not re-read); the open sea; a volcano group's shared room (`volcano_piles`); the channel threshold's world anchor.

**Still holding, not redesigned:** parent-only tiles on a global grid; 4x; trunks pinned inside on `river_stroke`'s line; parent means; edges first; the all-sea tile as a pure function; civ on L0; content-keyed cache; CPU kernels.

---

## 4. What R2 and R3 should do or leave alone

R2 moves files between crates (`REFACTOR_PLAN.md` §3.5 `[doc]`); the engine's stages were split by T8. Of §15.10's four requests: **3 is done** (`stages/`, `tails.rs`). **1 exists in erosion** (`stream_power_kernel_bounded`'s `pinned` and `area_seed`; `tile_erode`, `tile_flow`) but not in the fill and flow of `cartalith-hydrology` (`build_routing_surface_with`, `compute_flow_routed_with` take no seed or outlet). **2 is partial** (`PlanetFrame` for belts, cover and coast; not `Roughness`). **4 is not in the plan** (R7 is parked with world-scale).

| # | Step | Symbol | The change to the step |
|---|---|---|---|
| R-1 | **X1** (duplicates, FU-06 dead code) | `cartalith_erosion::tile::tile_erode`, `cartalith_hydrology::tile::tile_flow`, `stream_power_kernel_pinned_refreshed`, `stream_power_kernel_rock_refreshed`, `tile_channel_thresh`, `cartalith_engine::elevation`, `tests/render_it/zr0_refine.rs` | **keep them.** `tile_erode`'s own doc says "This entry has no shipping caller"; they are the tile solve's boundary kernels. Add them to the step's keep list by name |
| R-2 | **X1** (samplers: `bil_c`, `sample_arr`, `box_h`, `box_v`, `slope_at`) | the merged forms | keep the form that takes `(w, h, wrap)` as arguments; none may read `p.world` or assume the grid is the whole map. A tile calls them with `wrap = false` on a window |
| R-3 | **New identity step, proposed** (beside T2-b, or first after R4): split `generate_terrain_inner` | `fn head(p) -> Head` (S1 to S18) and the existing tail call | the head returns what S6, S12, S14 and K10 take by value today (`belt_env`, `belt_weight`, `cover`, `land_curve`, `caldera_floors`, coming `held_curve`), under a flag that keeps them. With the flag off the memory goes where it went. Gate: `stage_graph.rs` and GT-world. A world then gets its hand-down record by re-running the head: no save change |
| R-4 | **T5-a** (`WorldSession`, single-threaded, `RefCell`) and **R3-3** (data layout) | `WorldState` | a tile job on a worker needs a read-only snapshot. Today `plate_id`, `boundary_mask`, `stress_field`, `boundary_type`, `shear_field`, `impact_field`, the river fields and `geology` are owned, the rest `Arc`. Ask R3-3 to review "every per-cell field behind `Arc`, or the session holds `Arc<WorldState>`", so a snapshot is a pointer copy as `LodSnapshot` is |
| R-5 | **T3-c** (`lod_bridge`, `lod_worker`, `info_tile` to `cartalith-render`), **T5-d** (bake to `cartalith-app`), **M1** | `LodSnapshot`, `plain_cached`, `bake_bridge::field_digest`, `cartalith_io::atlas::AtlasStore` | move as they are. Do **not** build R7's reader in R2 and do not merge the in-memory tile cache with the atlas store: WS-3 builds one store with a rules version. M1 keeping `field_digest`'s value is right; the tile key will be a new key beside it |

**R3:**

- **R3-1 (the serial floor).** For tiles the three serial phases of the stream power are the whole cost (section 6). Take first what makes **one thread** faster and stays exact: scratch buffers reused across the 6 to 10 routings of a refreshed solve; the exact radix heap for the routing surface (`PERFORMANCE_TECHNIQUES_RESEARCH.md` §6.3 `[doc]`, unmeasured); O-07 as planned. **Do not** parallelise inside the fill, the accumulation or the implicit solve in a way whose result or tie order depends on the thread count: tiles get their parallelism from running side by side.
- **R3-1 also**: a `profiling` Cargo profile and one timer per stage function (that document's §1 lists it as unmeasured and needed by R3). WS-M1 reads the same timers.
- **R3-2 (`lod_worker`).** Keep the pool size a setting (the owner's 70 % load) and leave room for a job that takes seconds: a cancel flag and a priority. Building them is WS-4.
- **R3-3.** Take R-4.

**Leave alone:** T1 (`params`), T2, T4, T6, H1, S1, T5-2: none touches what tiles need.

---

## 5. The first measurements

Still the right first steps, in the plan's order: **WS-M0** (what makes a native map native; sets the native range), then **WS-M1** (go or no-go). Harness only, in Rust (`#[ignore]`d, in `cartalith-engine/tests` or a new `ws_m` test target), no app change, no Python prototype. Frames are judged by scripts and by the owner, never read into an agent's context.

### 5.1 WS-M0 (about 20 cases)

- **Worlds:** native 200 km maps at 2 048 cells under `params::defaults`, seeds 24601, 31337, 1200, plus 7106, 483920, 912345 for the seed-to-seed spread (six worlds; any six the suite already uses will do).
- **Ablations** on seeds 24601 and 31337 (10 cases): `tect.belt_causal` off; `tect.orogen_relief` off; `streak.skip_light_pass` on; `passes.glacial` off; `carve_rivers` off. Each scored with 5.3's measures. This gives each term's share of the detail.
- **Metric validation:** each measure of 5.3 must separate a native map from FG amplification of a 19.6 km world at equal km a pixel by more than the spread between two native seeds. One that does not is dropped.
- **The amplitude table:** RMS relief per octave band, by setting (belt zone, foreland, craton, volcanic), rock class and three height classes, from native maps at 3 200, 800 and 200 km (three more worlds, one seed).
- **Count:** all-sea share of tiles per level on three planets (no generation: a scan of L0).
- No go or no-go. Output: the native range per measure and terrain kind.

### 5.2 WS-M1: the brief

**Inputs.** Three planets (40 075 km, 2 048 x 1 024, `params::defaults`, seeds 24601, 31337, 1200). On each, three places chosen by rule from L0 (no eye): **mountain** = the land cell of highest belt weight at least 300 km from the sea; **plain** = the land cell of lowest 5-cell relief at least 300 km from the sea and outside any belt; **coast** = the coast cell nearest the map's land centroid. Each place is a 200 km window. The hand-down record comes from a head re-run in the harness (R-3's split, done locally if R-3 has not landed).

**Arms.**

| Arm | What | Cases |
|---|---|---|
| A0 | today's FG tiles (control) | 9 |
| A1 | §14 literal: upsample, the app's light erosion chain, rivers pinned at the edge | 3 (seed 24601) |
| A3 | the design: base, structure band (folds in zones, gullies and the noise law outside), refreshed solve with trunks pinned inside, ice, mean correction, breach, graded carve; 4x chain to 76 m; **1 024-cell tiles**, margin 32 | 9 |
| A3s | A3 with **512-cell tiles**, margin 32 | 9 |
| A3-8 | A3 over an 8x chain to the nearest level (38 m), scored at 98 m | 3 (seed 24601) |
| A3-m | A3 with the margin doubled | 3 (seed 31337) |
| A3-n | A3's east neighbour tile at the finest level, for seams | 3 (seed 1200) |
| N | native 200 km worlds from WS-M0 | 6, reused |

45 cases. A2 (band without the refreshed solve) only if A3 passes and its solve is the cost that hurts.

### 5.3 Bars

All detail measures are taken on height resampled to 98 m, on land, against the **native range** of the same terrain kind from WS-M0.

**Detail ("the same amount").**

| Measure | Bar |
|---|---|
| D1 Relief by wavelength: RMS height in octave bands 0.2-0.4, 0.4-0.8, 0.8-1.6, 1.6-3.2, 3.2-6.4, 6.4-12.8, 12.8-25.6, 25.6-51 km | every band 0.67 to 1.5 times the native median |
| D2 Slope: median and 90th percentile, in m/m | each within 25 % of native |
| D3 River density: km of channel per km² at 0.5 km² drained | 0.75 to 1.33 times native |
| D4 Slope-area relation along drainage: exponent, and fit | exponent within the native range ± 0.1; R² no more than 0.1 under the native minimum |
| D5 Local relief: max - min in 1 km and 5 km windows, median | 0.75 to 1.33 times native |
| D6 Valley share: geomorphon valley and hollow classes | within 5 percentage points of native |
| D7 Luma gradient of the drawn frame against the native window | 0.7 to 1.5 (an upper bound too) |

**Agreement with the parent.**

| Measure | Bar |
|---|---|
| Parent means | each parent cell's tile mean within 1 % of the tile's relief |
| Coast | no parent cell changes between land and sea except cells on the parent's coast; no new island |
| Main rivers | every parent channel cell has the tile's trunk within 1 tile cell of the drawn line; discharge at crossings within 5 % |
| Mountains | every parent cell that is a local maximum keeps a tile cell at or above the parent's height inside it |
| Towns | every settlement cell stays on land, off a channel cell, and within half a parent cell of the river it was sited on |
| Seams | 0 differing cells on the shared edge (A3-n); step ratio across it at most 1.05; channels continuous at 98 % or more |
| Margin | A3-m changes the kept interior by under 1 % of relief (RMS) |
| Two hops | a tributary born at one level lies within one cell of that level at the next: 100 % |
| Same everywhere | tile digests equal at 1, 4 and 16 threads on the PC; equal on the 6T and the Pad for the 9 A3s cases |

**Speed (a proposal for the owner, question 2).** Recorded from the first run: wall time, processor time and peak memory **per stage** of a tile (base, band, each routing, ice, correction, breach, trace, carve, encode).

| Measure | Bar |
|---|---|
| One land tile, processor time on one thread, PC | 512 cells: median at most 1.2 s; 1 024 cells: at most 4 s |
| One land tile, 6T | at most 8 times the PC's |
| Peak memory of one tile job | 512: at most 80 MB; 1 024: at most 300 MB |
| A fresh 200 km view to 76 m, PC with 5 workers (70 % load), summed from the measured tiles | at most 20 s; the 306 m level at most 8 s; the first finer level at most 2 s |
| The same on the Pad | at most 45 s |
| The 306 m level on the 6T | at most 45 s |
| All-sea tile | no generation |

**Go and no-go.**

- **Go:** A3 or A3s passes every detail and agreement bar on at least two of three places on every seed, **the plain included on at least two seeds**. Build with the tile size and step that passed; if both sizes pass, the faster.
- **Speed never causes a no-go by itself.** A pass on detail with a miss on speed is a go with the speed pass (WS-S) made a condition of WS-4, and the deepest level per device set from the measured times.
- **Only mountains pass:** a second design round for plains; no build.
- **A1 passes too:** build A1; it is simpler.
- **Nothing passes:** stop. FG stays.

**Expected run** `[inferred, not measured]`: 45 cases, about 190 tiles of generation (about 12 tiles a case with ancestors for A3, about 30 for A3s), plus three planets and nine native worlds at about 10 s each on the PC. Under 30 minutes of processor time on the PC with `-j 3`; peak memory under 2 GB (one planet at about 650 MB peak, `PERFORMANCE_BENCHMARKS.md` §13.3 `[doc]`, plus tile jobs). The 6T leg: 9 cases, about 30 to 60 minutes.

---

## 6. Speed

### 6.1 Where a tile's time goes

No per-stage timing exists for today's pipeline: the newest are of 2026-11-14 and 11-16, before the causal order, which runs two climate refreshes on every world. So everything below is scaled, and WS-M1 replaces it.

Sources `[doc]`: `PERFORMANCE_BENCHMARKS.md` §13.3 (PC, 2k world of 2.1 M cells: Tectonics 2.78 s, Climate 1.06 s, Erosion 0.47 s, Hydrology 0.20 s, terrain 4.81 s) and §12.3 (per stage on the 6T and the Pad); `GPU_STREAM_POWER_SCOPE.md` §1 (one call of `stream_power_kernel_bounded` at 1 024²: 330 ms, one sample; fill 25 %, accumulation 35 %, implicit solve 38 %, per-cell parts 1.8 %; the first three serial).

- **A tile skips 80 % of a native generate before any tuning**: Tectonics and Climate are (2.78 + 1.06) / 4.81 of the terrain time and a tile runs neither. `[inferred]`
- **Device ratios**, final builds: Erosion 6T 7.27 s against PC 1.03 s = 7.1x; Hydrology 6.9x; the Pad 1.9x and 2.3x. §15.8 used 5x for the 6T; **7x is the right figure for a tile**, which is all erosion and hydrology.

| Stage of one tile | 1 024 + margin (1.18 M cells), PC | 512 + margin (0.33 M), PC | Basis |
|---|---|---|---|
| Base upsample, band, re-stamps | 0.15 s | 0.05 s | guess |
| **Refreshed solve, 6 to 10 routings** | **2.0 to 3.3 s** | **0.55 to 0.9 s** | 330 ms a call at 1 024² |
| **Ice** | unknown, 0.2 to 0.6 s assumed | 0.05 to 0.15 s | no figure found |
| Mean correction, breach | 0.2 s | 0.05 s | one fill |
| **Trace and graded carve, discharge** | 0.25 s | 0.07 s | Hydrology 0.20 s at 2.1 M, twice |
| Encode and store | 0.05 s | 0.02 s | guess |
| **Total** | **about 3 to 4.5 s** | **about 0.8 to 1.3 s** | `[inferred]` |
| 6T (7x) | 20 to 32 s | 6 to 9 s | |
| Pad (2x) | 6 to 9 s | 1.6 to 2.6 s | |

The solve dominates (about 70 %), then the ice and the trace with the carve. All three are single-threaded today.

### 6.2 The wait after a zoom `[inferred]`

A 200 km view at 76 m needs the tiles under it at L4 and one chain of ancestors, and each level waits for its parent.

| | 1 024 tiles | 512 tiles |
|---|---|---|
| Tiles at L4 under a 200 x 112 km view | 6 to 12 (78 km each) | 18 to 24 (39 km each) |
| Ancestors (L1 to L3) | 3 to 9, each a full 1 024 | 3 to 9, each a quarter of the cost |
| PC, 5 workers (70 % load): first finer level | about 4 s | about 1 s |
| PC: 306 m level | about 11 s | about 3 to 4 s |
| PC: 76 m everywhere in view | about 18 to 22 s | about 9 to 12 s |
| PC, all 8 cores | about 15 s | about 7 to 9 s |
| Pad, 4 workers | about 40 s | about 20 to 25 s |
| 6T, 2 workers | about 4 to 5 min | about 1.5 to 2.5 min; the 306 m level about 30 to 40 s |

**Smaller tiles shorten the wait** because an ancestor has to cover only what its children need: a 1 024 tile at L1 is 5 000 km wide and nearly all of it is never looked at. That is the case for the 512 arm. It costs more margin work (27 % against 13 %) and more edges to solve first.

**Memory and disk per tile** `[inferred]` from §15.7 and §15.8 `[doc]` (127 bytes a cell while solving, about 2 bytes a cell stored): solving, 150 MB (1 024) or 42 MB (512); stored, 2 MB or 0.5 MB; held decoded as `f32`, 4 MB or 1 MB. A fresh 200 km view at 76 m is about 3.9 M cells: **about 8 MB on disk, about 10 MB with ancestors.** Ruling FH's caps then hold about 200 such views on a desktop (2 GB) and about 50 on a phone (512 MB).

### 6.3 What the user sees, and what the code has for it

| Wanted | In the code today `[code]` | Missing |
|---|---|---|
| The coarser level shows at once, finer ones replace it | FG tiles per pyramid level; `LodSnapshot`, `LodWorker`, a rayon pool off the main thread (`lod_worker.rs`) | a tile source that is a stored block, and a morph from FG tile to block |
| Middle of the view first | `viewport_host.gd`: `MAX_LOD_TILES_PER_UPDATE` = 48, nearest to the centre | ancestors-first ordering across levels |
| Work dropped when the user pans away | `LodWorker`'s `generation` counter drops a stale prepare | a cancel flag checked between routings: an FG tile takes 6 to 9 ms, a block takes seconds |
| Next tiles prepared while idle | none found (no "prefetch" in `lod_worker.rs` or `viewport_host.gd`) | idle prefetch of the pan direction and the next level under the cursor |
| Done once, kept | `AtlasStore` with `evict_to` (coldest, then deepest first); the key holds `field_digest` (`bake_bridge.rs`) | nothing reads the store at draw time (R7, open); no rules version (`generation_rules_version` is in no Rust file) |
| Budget per device | `budget_for_tier` | deepest real level per device |

**When one level hands over to the next** (added by the coordinator after the owner's question of 2026-12-27; a proposal, `[inferred]`).
Section 1's rule, "the first level at least as fine as the screen", switches when a cell is 1 screen pixel wide. The next level then has 16
cells under every pixel, about 130 tiles of 512 for a 1 920-pixel view. Proposed instead: the tiles of the next level are made from 1.5 pixels
a cell, and the picture fades from 1.5 to 2 pixels a cell as the zoom moves, not on a clock. That is a quarter of the tiles at the switch.
On a 1 920-pixel view of a planet the fade then runs over these view widths: 19.6 to 4.9 km cells 25 000 to 18 800 km; to 1.2 km 6 300 to
4 700 km; to 306 m 1 570 to 1 170 km; to 76 m 390 to 290 km. A 200 km view is always wholly at 76 m. A level that is not ready keeps its
parent on screen and fades in when all its tiles in view are there. The viewer already has such a zoom-driven fade for its picture tiles
(`viewport_host.gd`, `_refresh_lod_blend`; `lod_tile.gdshader`, `morph`). WS-M1 adds one look at it: pairs of frames at 1.5, 1.75 and 2 pixels
a cell, for a river that shows twice in the fade and for blur.

### 6.4 Speed-ups

| Speed-up | Expected gain `[inferred]` unless cited | Result | Risk |
|---|---|---|---|
| Inherit tectonics, climate, sea level, curves | 80 % of a native generate | part of the design | section 3 |
| All-sea tiles not generated | most tiles from L3 down (count in WS-M0) | exact | the offshore reach check |
| **Tiles side by side, one thread each** | near-linear in workers: 5x at 70 % load | **exact, and the same at any thread count by construction** | memory: workers x 42 to 150 MB |
| Threads inside one tile | about nothing: the parallel part is 1 to 2 % | exact | none; not worth doing |
| 512-cell tiles | wait about halved (6.2) | another rule set, chosen once before go-live | more seams; WS-M1 decides |
| Scratch reuse across routings; exact radix heap for the fill | 5 to 20 % of the solve; more on the 6T (`PERFORMANCE_TECHNIQUES_RESEARCH.md` §1 `[doc]`: an estimate there too) | exact | low |
| Ruling JP's three changes | 13 to 21 % of terrain stages `[doc]` | exact | **already landed** |
| Fewer routings by an analytic or multigrid stream-power solve (Tzathas 2024) | up to 2 to 3x on the solve | changes tiles: a new rules version, no L0 world moves | the paper is not read (`TERRAIN_COMPUTE_METHODS_RESEARCH.md` §1 `[doc]`); WS-M1 arm A4 only if the solve hurts |
| Light path for flat tiles (no channel, low relief): two routings | 2 to 3x on those tiles | changes those tiles | **conflicts with the plain's detail bar** |
| GPU for the solve | large on paper | **differs per device**: WGSL may fuse multiply-adds (`TERRAIN_COMPUTE_METHODS_RESEARCH.md`, findings `[doc]`); the 6T's and the Pad's GPUs already gave different worlds (`PERFORMANCE_BENCHMARKS.md` §12.3 `[doc]`) | breaks "the same on PC and phone". Not for tile heights |
| GPU for integer flow accumulation (FastFlow's rake-compress on integer weights) | unknown against the CPU | exact only with the same receivers `[doc]` | weeks; after go-live |
| GPU for colour and shading of a tile | the plan's 60 ms PC, 189 ms 6T `[doc]` | display only | low |
| Narrower types | storage: 16-bit residual, about 2 bytes a cell. Computing in `f32` moves floats | storage exact; `f32` compute is a rules change | tile code shares kernels with L0, so a second kernel form is real work; later |
| zstd 1 to 3 with byte shuffle for stored tiles | encode about 5x, size about 3x `[doc]`, unmeasured | exact | hours |
| Idle prefetch; deepest level per device | perceived wait | exact | wasted work on a phone: heat |

VROOOM (`rust_performance_repository_audit.md` `[doc]`) is a reference for CPU-side graphics; nothing in it changes a tile's generation.

### 6.5 Where detail and speed pull apart (detail wins)

1. **Routings in the solve.** Fewer is faster and leaves drainage unorganised, which is how ZR-0 failed. The count is set by D3 and D4, not by the time bar.
2. **The flat-tile light path.** Not until the plain passes with the full path.
3. **The ice on a tile.** A native 98 m map has it; skipping it is cheaper and loses the valleys it cuts.
4. **The margin.** Halving it saves about 6 %; the margin arm decides.
5. **8x steps.** Half the hops, three invented octaves a hop.
6. **The phone's deepest level.** A 6T may stop at 306 m; that is a device limit, stated, not a lower bar.

**Heat and load.** Every time above is given at 5 workers because the owner keeps the PC at about 70 %. Worker count is a setting; a tile is the same at any count.

---

## 7. Milestones after a go

| | Milestone | Needs | Can run beside |
|---|---|---|---|
| WS-0 | Head and tail split; the hand-down record by head re-run (R-3) | refactor closed, or inside R2 | WS-M0 |
| WS-M0, WS-M1 | section 5 | WS-0 (or its harness-local form) | WS-3, the frame decision |
| - | **Owner go or no-go** | WS-M1 | - |
| WS-1 | `generate_block` in the engine: a pure function of the parent window, the record and the carried figures; rules version | go | WS-3, WS-4a |
| WS-2 | Edges first, the all-sea rule, the date line and the pole rows, the offshore reach | WS-1 | WS-4a |
| WS-3 | One store: tile record, content key with rules version, **the reader (R7)**, eviction, zstd | a record format; no dependence on WS-1's code | WS-M0, WS-M1, WS-1 |
| WS-4a | Scheduler: priorities, ancestors first, cancel, idle prefetch, on FG tiles and dummy jobs | R3-2 | WS-1, WS-2 |
| WS-4 | On-view on the PC: real tiles through the scheduler and the store; morph | WS-1, WS-2, WS-3, WS-4a | - |
| **WS-S** | **Speed pass** (new): the exact single-thread work, then the solve if still needed | WS-4's timings | WS-5 |
| WS-5 | Rivers and readouts: tributary lines per tile; Inspect and the 3D view read tile heights; finer volcano and crater stamps | WS-4 | WS-S, WS-6 |
| WS-6 | Phone and tablet: workers, memory, heat, deepest level | WS-4, WS-S | WS-5 |
| WS-7 | Save prompt and disk cap (Ruling FH); export reads tiles; Regenerate region from source becomes "new world from this area's tiles" | WS-3, WS-5 | WS-8 |
| WS-8 | Close FG's B1, B4, B5; remove what tiles supersede | WS-5 | WS-7 |

Against §15.10: WS-0, WS-4a and WS-S are new; the store moves forward because R7 needs it whatever WS-M1 says; the rest keeps its content.

---

## 8. The globe (Ruling LD) and spherical plates (Ruling IV)

**Decide before WS-1:**

1. **A tile reads its place only through a frame**, never from cell indices. `PlanetFrame {x0_km, y0_km, cell_km}` is that frame for the flat grid. Every km-keyed term of a tile (folds, gullies, the noise law, cover, coast detail, roughness, latitude for temperature and snow) takes its position from it. A tile on a cube face or another sphere grid is then another frame, not another generator.
2. **A tile reads its parent only through a sampler** (height, the categorical fields, rivers as lines in planet km), never by index arithmetic on `WorldState`'s arrays. If Ruling LD's design moves the world model off the equirectangular grid, the sampler changes and tiles do not.
3. **The tile's address carries its frame kind**: (frame kind, level, column, row) in the store key, so tiles of a later sphere grid cannot be mistaken for today's.
4. **What a tile cell is on the ground near the poles.** On the equirectangular grid a cell at 60° latitude is half as wide east to west as north to south. The 2026-12-05 slope measurement found terrain even per grid cell, not on the globe (§16 `[doc]`). First version, proposed: accept this between 60° north and south and say so; the rows beyond wait for LD's design (question 6).

**Can wait:** the globe view and editing on it; brush footprints; Ruling IV itself, which changes only S4b and S4c in the parent (a tile inherits `plate_id` either way); the planet layout of region windows (`planet_window::planet_plates`), which IV would have to match later.

---

## 9. Memory and storage

**Per tile** is the main answer: section 6.2.

**The world state as the structs stand** (`WorldState`, `GeologyColumn`, `ChannelResult`) `[code]`, bytes a cell:

| Field | B | Field | B |
|---|---|---|---|
| `field` f32 | 4 | `temperature`, `rainfall`, `flow_discharge` f32 | 12 |
| `plate_id` u16 | 2 | `channels.recv` i32, `.chan` u8, `.intensity` f32 (`.slope` released) | 9 |
| `boundary_mask`, `boundary_type` u8 | 2 | `stream_order` i16 | 2 |
| `stress_field`, `shear_field` f32 | 8 | `river_mask` u8, `river_floor` f32 | 5 |
| `age_field`, `resistance_field`, `crust_field` f32 | 12 | geology `rock_top`, `rock_sub`, `volcanic_setting` u8 | 3 |
| `volcanic_field`, `impact_field` f32 | 8 | geology `contact`, `regolith` f32 | 8 |
| | | **Sum** (without `painted`, `construction`) | **75** |

A planet at 2 048 x 1 024 is 2.1 M cells: **about 157 MB of kept state** `[inferred]`; its generation peaked at 647 MB (`PERFORMANCE_BENCHMARKS.md` §13.3 `[doc]`, November's code). The hand-down record adds about 20 to 30 bytes a cell while tiles are in use (envelope, zones, fold section, cover, masks): about 50 MB, in memory only. `[inferred]`

**A phone** holds the L0 world as today, two tile jobs at a time (84 MB at 512), and a decoded tile cache of some tens of MB. Nothing in this design asks more of it than a 2k world does now.

**16k and 32k, for the record:** kept state alone would be about 10 GB and 40 GB at 75 bytes a cell `[inferred]`; the measured peak at 16k was 27 GB and 32k did not complete (§13.3, §13.5 `[doc]`). No longer a target.

---

## 10. What still aims at a large whole grid, and should be marked history

| Where | What |
|---|---|
| `WORLD_SCALE_TERRAIN_PLAN.md` §5 "Direction" item 1; §6 (the 16k and 32k rows, the two-level pipeline as a whole-grid pass); §7; §11 items 1, 2 and 4; §11a | "generate the base height at 16k-32k". Keep §6's rule on global normalisers and its cell-unit list: tiles use both |
| the same, §14.1 | "ideally 4k-8k" |
| Ruling IC item 7 | "16k/32k: 32k waits for tiling": 32k generation is no longer waited for |
| `OUTSTANDING_WORK.md` | the "16k/32k on the PC" line under world-scale, and the blocked row "32k generation on the PC" |
| `CLAUDE.md`, contents row for the plan | "16k-32k tiled design" |
| Ruling GV item 4 | "cell-unit parameters in ground units ... with the tiled-pipeline scope": still wanted, for tiles only; L0 is not touched |

Not affected: the 16K and 32K **image export** (Rulings on `EXPORT_SCOPE.md`); it reads tiles in WS-7.

---

## 11. What in the plan is now wrong

1. **§15.4's stage table**: not today's stages or order. Section 2 here.
2. **§15.3, first table and "in belts: the next octaves of the gully series"**: under a causal belt the gullies are held off the drawn zones; the fold term is the structure. A native 200 km map now takes its plates from a planet window.
3. **§15.3 "not in the first version: folds"**: they are in the parent and written to be evaluated on a finer grid.
4. **§15.2, §15.7, §15.11: `powf`** in the stream power: the code calls `js_pow`.
5. **§15.4 "temperature: recompute per cell"**: loses the currents.
6. **§15.4 "rebound is not run"** is right but incomplete: the bed boundary must follow the correction.
7. **§15.5 "after the solve a smooth correction restores the means"**: it must come before the carve, which is last.
8. **§15.7 "two gaps in `AtlasStore`"**: edit invalidation has `field_digest` in the key now; the rules version is still absent, and nothing reads the store at draw time.
9. **§15.8's 5x for the 6T**: 7x for erosion and hydrology. Its timings and §14.5's predate the causal order.
10. **§15.9's ablation switches and "the app's own pipeline"**: section 5.1.
11. **§15.10 "four requests to the refactor's R1 design"**: section 4 says where each stands; WS-1's "behind a switch, off at both boundaries" is overtaken by Ruling LE.
12. **§14.4 item 2's list of what is inherited** lacks the land curve, the floor curve, the open sea, the belt record and `world_top`.
13. **§6, §7, §11, §11a**: section 10.

Not checked this session, taken from the plan: the gully term's global mean and percentile; the stress and age maxima; `river_stroke` as the trunk line; the 12 % cap on an edifice radius; the 127 bytes a cell while solving; the body of `platform_cover` (its doc was read).

---

## 12. Risks

| Risk | What limits it |
|---|---|
| Plains stay bland | the go rule needs the plain; a second design round is the stated next step |
| The belt record's fold section does not interpolate cleanly from 19.6 km cells | WS-M1's mountain case shows it at once; fallback: gully octaves in zones for tiles only |
| Re-running the head costs 3 s on the PC and about 20 s on a 6T at the first zoom of a session | done once per session, in the background at open; question 4 |
| A world that was sculpted, imported or made by older rules has no head to re-run | such tiles use the generic band outside belts; question 5 |
| The ice's reach exceeds the margin | the margin arm |
| The mean correction makes pits or moves a bed boundary wrongly | breach after it; `contact` moves with it; pit share measured |
| 512 tiles show more edge lines | seam bars on A3s; fall back to 1 024 |
| Speed misses on phones | deepest level per device; "prepare this area" |
| Tiles and LD's globe design collide | the frame and sampler rules of section 8 |
| The coming branch changes again before it lands (`frame_as_drawn`, `FloorCurve`) | this analysis read it at `043101983`; re-read S6b before WS-1 |

## 13. Questions only the owner can answer

Left out: what Rulings IS, FH, GV, IV, LD and LE already answer. §15.12's Q2 to Q5 and Q7 to Q11 keep their defaults and are not repeated, except the two that decide the measurement.

1. **Is a fixed ladder of densities, the zoom picking the nearest finer one, what you mean by "scaled to the pixel density of the zoom"?** Advice: yes; an exact per-zoom density cannot be cached or joined. Default: yes.
2. **Is this the wait you accept: on the PC a coarser real level within about 2 s, the 306 m level within about 8 s, full 98 m-class detail within about 20 s on a fresh area, then instant from the cache?** Advice: accept as the bar for the go, tighten after WS-S. Default: yes.
3. **Does the real detail stop at about 98 m (76 m in practice), with today's zoom noise below it, now that 4k-8k is no longer asked?** Advice: yes; one more level costs 16 times the tiles. Default: yes.
4. **May a world prepare its tile record in the background when it is opened (a few seconds on the PC, about 20 s on a phone), instead of growing every save?** Advice: yes. Default: yes.
5. **Do worlds that were sculpted, imported or made before the new generation order get tiles too, with plainer mountains, or only new worlds?** Advice: all worlds, plainer where the record is missing. Default: all.
6. **Near the poles a tile's detail is stretched east to west until the globe design is done: acceptable for the first version?** Advice: yes, between 60° north and south it is at most a factor 2. Default: yes.
7. **(§15.12 Q2, still open) A plain zoomed to 200 km stays a plain with a plain's detail, not a small continent with its own mountains: agreed?** Advice: yes; it is what "the world map stays true" means. Default: yes.
8. **(§15.12 Q3, still open) May a tile refine the shoreline inside the coastal cells of the world map, making no new island?** Advice: yes. Default: yes.
9. **On a 6T-class phone, is 306 m detail as the deepest real level acceptable, with 76 m on the PC and the Pad?** Advice: yes, as a Preferences setting. Default: yes.
10. **May the 16k/32k whole-world rows be marked as history (section 10)?** Advice: yes. Default: yes.
