# Review of the R1 refactor design (independent second opinion)

> **Design reasoning, not the plan.** The plan of record is `REFACTOR_PLAN.md` (2026-12-21); it supersedes this document's step list, order, models and gates.

Written 2026-12-21 by the Opus second-opinion run (`CODEBASE_REFACTOR_PROPOSAL.md` §6.2 item 3). It reviews
`REFACTOR_DESIGN.md` and `CRATE_GRAPH_TARGET.md`. Code was read in the frozen worktree `C:/cw/r0`, detached at main
`926d06b9`; evidence was read in `cartalith-native/docs/evidence/refactor-r0-2026-12-21/`. This run changed no code
and built nothing. It defines nothing and tracks nothing: status belongs in `cartalith-native/docs/STATUS.md`.

**How to read a claim.** Each item is graded **confirmed**, **refuted** (or **partly refuted**) or **unverifiable**,
and names the symbol that was opened. A Python check is marked as one: it models Rust's `f64` `%` and
`f64::rem_euclid` with `math.fmod`. It is not a Rust run. The owner's answers in Ruling LC items 7 to 9 arrived
while this review was being written. §8 and §9 hold evidence for them; the full causal order itself is Fable's
`CAUSAL_ORDER_DESIGN.md` (item 9), and this review does not design it.

---

## 0. Verdict: land with changes

The strategy holds: both kinds of refactoring, no rewrite, two new crates, gates first and R1.5 fixes before R2.
Most of the same-or-different verdicts are right at the code, and so are most of the causal-order flags. The
design must not go to R2 as written, though. These are the blockers:

1. **FU-01 is not an edge fix.** `sample_bridge::bil_c` wraps with `fx.rem_euclid(ww)`. `cartalith_terrain::bil_c`
   wraps with `((fx % w) + w) % w`, and that form rounds `fx` through `fx + w`. On wrapped (world) maps the two
   wrapped coordinates differ in their last bits on almost every input: in the Python model, 91 169 of 100 000
   values in `[0, w)` give a different result (for example `0.1` becomes `0.09999999999990905`). That a sampled
   value then changes is not shown; a 1e-13 shift rarely flips an interpolated `f32`. But the bodies are not
   bit-identical, so the design's proof ("equality with the old body elsewhere on a random sweep") cannot prove
   identity. Merging them in X1 would put a possible output change (to `info_tile` and the sample card) inside
   the step the design calls the low-risk one that proves the gates.
2. **The GUI gate (G0-f) is mostly red on the R0 tree itself.** 9 of the 15 recorded probes fail on at least one
   form, not the 3 that FX-12 names (§5a). `newworld_sync` hangs at its second case, so the probe that exercises
   New World generation in the shell checks only `plates=6`. As written, G0-f cannot gate a step, and nothing
   gates export.
3. **The owner's answers turn R1.5 into a re-ordering of `generate_terrain_inner`.** "Carve last" (Q-1), the
   closing refresh (Q-2), the rock-aware relief (Q-9) and the full causal order (items 8 and 9) all move blocks
   inside one 1 440-line function. That is the risk T8 was designed to contain, yet the design schedules T8
   after R1.5. **Recommended:** make T8's identity split, gated by G0-c's stage trace against the R0 digests, the
   first step after R2-0. Then the re-orderings become moved stage calls, and the stage-graph diff shows what
   moved. The owner should confirm this, because T8 is a structural step running before R1.5.
4. **T2 and T3 are not closed at the code.** The civilisation driver also depends on `gen_watch` (14 calls).
   `CivData` has private fields and inherent `impl CivData` blocks in `cartalith-godot`. The render and export
   set also needs `river_field`, `river_delta`, `river_realism`, `info_tile` and parts of `sample_bridge` and
   `export_raster`, none of which the move list names (§4).

Everything else is a change to make to the text, listed in §10.

---

## 1. Causal-order verdicts (Ruling KL flags)

Read at the code: `generate_terrain_inner` from the priming climate to the `WorldState` build,
`orogen_relief_stage`, `orogen_dissect`, `cartalith_terrain::orogen::apply_orogen_relief` (with the doc of
`OrogenInputs::zone`), `cb8_relief_zones`, `refresh_climate`, and the switch dumps
(`baseline/6_dump_app_defaults.txt`, `6_dump_engine_defaults.txt`).

| Flag | Design's verdict | This review | Evidence |
|---|---|---|---|
| a1 | real only outside the drawn zones and in the fade band | **confirmed**; the census's reading is refuted | `apply_orogen_relief` builds the lift weight from `ramp(\|v\| v == NONE)`, so the lift is held off every drawn zone as well as the gullies (the `OrogenInputs::zone` doc says the same). The census wrote "the lift term is applied as before", which is wrong. Under `belt_rock` (on in the app) with `beds::ROCK_C = 1.0`, CB-8 reads rock inside the zones |
| a2 | same extent as a1 | **confirmed** | `orogen_dissect` pins `belt < pin \|\| below sea \|\| causal zone`, and its `StreamPowerParams` has `resist: 0.0`, `climate_k: 0.0`, `uplift: 0.0` |
| a3 | real but dormant | **confirmed** | `rock.stream_power(.., &stress.stress_field, ..)` appears in the light pass, the evolve cycles and the sediment fill. `stream.uplift` is 0.0 in both dumps, but it is an offered slider (`ParamSpec "stream.uplift"`, 0 to 0.4) |
| a4 | real | **confirmed** | `compute_civilisation` calls `cartalith_civ::build_lithology(&ws.field, &ws.age_field, …)`, and its body names no `geology` member |
| a5 | by ruling | confirmed | `rock_on = p.geology_processes && column`; `geology_processes` is false in both dumps |
| a6 | real and wider | **confirmed** | `infer::chamfer_dist(src, w, h)` has no wrap argument. Its callers are in `cartalith-civ` (`lib.rs` ×4, `urban_adapter`), `climate::tides`, `cartalith-godot` (`lib.rs`, `sample_bridge`) and `region_edit` (×2). Some may be test-only; they were not sorted |
| b1 | designed | not re-opened | |
| b2 | real | **confirmed** | The carve block's S19g writes `channels`, `stream_order`, `river_mask` and `river_floor` (`rfloor[i] = field[i]` at carve time). The passes block then runs `rock.glacial`, the only pass on in the app, which rewrites `field`. `refresh_climate` refreshes temperature, rainfall and discharge only |
| b3 | real | **confirmed, one correction** | After the passes block's `refresh_climate` come `fill_edifice_pits`, `breach_belt_pits`, `late_kinds`, `dry_active_craters`, `lava_benches` and the coast hold. **`flood_basalt_row` moves no cell**: it pushes a table row, as its own comment says ("it never moves a cell"). Drop it from RX-01's list of field writers |
| b4 | real | **confirmed** | The coast hold `if let Some(land) = land_at_remap` lifts every cell with `l && h <= sea` and makes no exception for river cells. It does not write `river_floor`, so `field` and `river_floor` disagree on the held cells |
| c1, c2 | real approximations of unknown size | **refuted at app defaults** | The design says `sea0` is "a sea level solved before the relief is added", but at defaults it is not solved at all: `sea0 = if p.world_structure.enabled { apply_world_structure_sea_level(..) } else { p.sea_level }`, and `sea_for_scale` is gated on `cinder_grid_law && world_structure.enabled` in the same way. The final `sea_level` is `early_sea`, which with `high_ceiling` on is `p.sea_level` unless World Structure is enabled; `solve_sea` is called only when it is. `world_structure.enabled` is false in both dumps, so all three values are `p.sea_level` and the difference is exactly zero. The gap exists only on worlds with World Structure on, so RX-06's harness would measure zero on every world that leaves it off. Whether any of "the 15 baseline worlds" turns it on was not checked. (Whether `p.sea_level` agrees with a causal belt's own `b.sea` is a different question, not opened here) |
| c3 | not a defect of the finished world | **partly refuted** | `refresh_climate` runs only under `if p.passes.any()`. `passes.glacial` is an offered `ParamSpec` that loads **false when absent** (`LOADS_WHEN_ABSENT`). So an app world with every pass off, including any old save regenerated without the key, keeps S19h's discharge routed with the priming rainfall. The design's "RX-01 makes `refresh_climate` the last word in every case" is also false as RX-01 is written, because that refresh runs only when a late stage changed a cell. The closing refresh must run on every app world (§8) |
| c4 | real only on the `geology_processes` path | **confirmed at R0; changes under Q-1** | The carve block's `if rock.on && p.passes.glacial` reads the priming temperature, as the comment there says ("the only one computed by now"). On the app path, the passes block's glacial reads S19h's post-carve temperature, and velocity is off. Under "carve last" this stops being true (§8) |
| c5 | resolved | not re-opened | |
| `use_gpu` | false | confirmed | `use_gpu: false` in both dumps |

**Missing from the design's flag table: features placed after the processes that should shape them.** Ruling LC
items 8 and 9 asked for this audit; §9 has it.

---

## 2. Same-or-different verdicts (12 families checked at the code)

| Family | Design | This review | Evidence |
|---|---|---|---|
| D8 table (erosion = hydrology) | merge | **confirmed** | The two `pub(crate) fn d8_table` bodies are byte-identical (diff) |
| `bil_c` terrain = climate | merge | **confirmed** | The two bodies are byte-identical (diff) |
| `sample_bridge::bil_c` → terrain (FU-01) | class-2 fix inside X1 | **refuted (blocker)** | The wrapped coordinates differ on 91 % of in-range inputs and on 23 % of inputs near the seam (Python model). Whether any sampled value then changes is not shown, but identity cannot be proven by the stated sweep. Its callers are `info_tile.rs` (3) and `sample_bridge.rs` (8). The out-of-bounds read at `fx = -1e-20` is real (`rem_euclid` returns `ww`) |
| FU-03 `plates_for_km`, FU-05 slot lists, FU-06 dead code, FU-07 `#[path]` includes | as listed | **unverifiable, not opened** | |
| `box_h` terrain = render | merge | **confirmed** | Same per-row float order. `wrap_index` is exact for any `v`, and the integer `((k%w)+w)%w` equals it. The norms are equal. One difference: render writes into `dst[..w*h]`, while terrain chunks the whole `dst` and only `debug_assert`s the length. Render's two callers (`smooth_sea_h`, `blur_once`) allocate `src.len()`, so it is safe if every source is `gw*gh` long; the step must assert that |
| `box_v` terrain = render | merge | **confirmed** | The blocked form keeps the same per-column order: `acc` is seeded from `k=-r..=r`, then `acc += vi - vo` |
| JS min-heap: erosion, civ `MinHeap` f32, civ `DijkstraHeap` f64, urban `astar` | one `JsMinHeap<P,V>` | **confirmed for NaN-free priorities** | All four stop sift-up at `<=` and sift down on a strict `<` with the left child winning ties. Erosion's branch-light pop picks the same slot as the swap form in every NaN-free case (checked by hand). NaN cannot be pushed in `road_dijkstra_multi` (`nd < dist[j]`) or `astar` (`c < g0[ni]`). Caution: the moved `debug_assert!(!prio.is_nan())` is new for civ and urban, so their debug test builds must not push NaN. Erosion's fixed-size `new(cap)` becomes a growing `Vec`, so H1 must show the timing gate |
| Road step cost: `road_dijkstra_multi` vs `city_states::spheres` | one `road_step_cost` | **confirmed** | Token-identical: `(if dx!=0&&dy!=0 {SQRT_2} else {1.0}) * 0.5 * (cost[i] as f64 + cost[j] as f64)` |
| Road step cost: urban `astar` | listed as a restater | **refuted as a merge candidate** | It computes `dl * 0.5 * (cost[i] + cost[ni])` with an `f64` raster, and it lives in `cartalith-urban` (rank 1), which cannot call a civ helper. It stays separate |
| F15 World Structure formulas | M1 merge | **confirmed** | `world_structure_derived` and `apply_world_structure_derivation` contain the same three expressions token for token (`js_round(4.0 + frag*24.0)…clamp(4,40)`, `energy*2.0`, `js_round(hotspot*60.0)`); only the gates are opposite |
| sRGB EOTF: render = print gamut | merge at T3 | **confirmed** | `render::srgb_eotf` and `print_gamut::srgb_eotf` are the same expression |
| FU-02 shell thresholds 0.03928 / 0.04045 | equal for 8-bit inputs | **unverifiable as stated** | The two sites are `markdown_highlighter.gd` (0.03928) and `overlay_adjust.gd` (0.04045, deleted by FU-04). The 8-bit argument holds only if `markdown_highlighter`'s inputs are 8-bit; Godot `Color` channels are floats. The step must show where those inputs come from, or sweep floats |
| FNV-1a 64 (M1) | one function | **confirmed where opened; the site list is incomplete** | The basis and prime match in `town_freeze`, `asset_bridge` and `asset_store`. Production copies the design does not list: `cartalith-civ/src/landmark.rs`, `landmark/refined_view.rs`, `name_style.rs` (constants written without `_`), `cartalith-godot/src/bank_site.rs` and `engine::gpu_divergence_bench`. `asset_store.rs` seeds the basis with `w<<32 \| h`, so `fnv1a64_from` must reproduce it exactly. Whether each new site's value is persisted (landmark ids?) is not checked |
| FX-05 `consolidate` | "if idempotent" | **real, framed wrong** | It is one pure function called twice, at `ways0` and `ways`, with `settlements` extended in between. `consolidate_ways` reads only `places[a]` and `places[b]` for topology edges (`if a >= n \|\| b >= n {continue}`), which all sit in the pre-village prefix, and its `HashMap`/`HashSet` are used only for lookups. The property to prove is `ways0 == ways`; the fix is to reuse `ways0`. It applies only when `junction_settlements && !keeping` (on in the app) |

---

## 3. R1.5 fixes

| Item | Real? | Gates / overlap | Notes |
|---|---|---|---|
| FX-01 | **confirmed, not infinite** | none | In `spheres`, each `while minor_seats` round pushes `Front(0.0,k,c)` with `best[c]=0` and `label[c]==0`. `sweep` empties the heap, pops that entry and labels `c`, so the candidate set shrinks strictly. Of the seven clippy errors (`7_clippy_errors_as_configured.tsv`), the six `approx_constant` findings are in test modules; this is the seventh |
| FX-03 | real, minor | frames only on ties | The census's claim "may reorder between runs of the same data" is wrong for Godot's deterministic introsort. The actual risk is dependence on the input order. Sites from the census; not opened |
| FX-04 | **confirmed** | the `.pck` listing | `exclude_filter=""` on Windows. Android excludes `_*` and editor addons (`godot_ai`, `fennara`, …) but not `tools/*`. Ruling LC item 5 says "matches the Android one", so whether Windows also drops `addons/godot_ai/*` and `addons/fennara/*` is a decision the design does not state. Besides `load("res://_…")`, the proof should also grep for `class_name` and autoload entries that point into the excluded files |
| FX-02 | the design has none ("the coast-distance wrap is RX-07") | | |
| FX-05 | real, framed wrong | none | §2 |
| FX-06 | **unverifiable, sites not opened** | | One fact checked: the release profile has no `panic = "abort"`, so gdext's catch-at-the-boundary applies |
| FX-07 | **unverifiable, not opened** | doc | |
| FX-08 | real; **the list is incomplete** | G0-d, new probe | Besides `icons`, `labels`, `infra` and `paint`, `release_world` also clears `pois` and `custom_pins` (user-placed points), the frozen town table (`town_install(TownTable::default())`), `vault.store.timelines`, `tl_start`/`tl_end`, `events`, links and snapshots, the sculpt layer (`sculpt = None`), `civ_tools`, and the forced lakes (`reset_forced_lakes`, by Ruling BO's comment there). The design copies the four names from an older doc comment. Which of the others count as "the user's own marks" is an owner question (§7). `release_world` has three callers (two in `lib.rs`, one in `ops_bridge.rs`); the fix must tell a same-seed regenerate from a New World |
| FX-09 | real; **the list is incomplete** | G0-d per member | `7_cargo_deny_summary.txt` lists, besides `zip 8.6.0` and `serde_json 1.0.151`: `ctutils 0.4.2` (RUSTSEC-2026-0385), `zstd 0.13.3`, `zstd-safe 7.2.4` and `zstd-sys 2.0.16`. The yanked list includes `pin-project-lite 0.2.17`, not only serde crates. `zip` appears in `cartalith-godot`, `cartalith-io` and `cartalith-assets`. Add a check that each archive member's compression method is unchanged, because the shell's `ZIPReader` reads deflate only (`MISTAKES.md`, row "Change a file format's codec, names or layout"). Whether a `serde_json` bump changes float formatting in saved JSON is not checked; G0-d per member would catch it |
| FX-11 | it is G0-d (the save re-save gate), listed for mapping | | §5 |
| FX-10 | owner: **switch** (Ruling LC item 7) | every app digest | The reasoning holds on one condition: a golden that passes with std `hypot` stays green only if `js_hypot` is V8-exact on that golden's inputs (not re-checked here). Two costs need naming: the timing gate (a software `js_hypot` in per-cell loops), and a site-by-site classification of which plain `.hypot`/`.exp` sites are parity-bound, which no document enumerates yet |
| FX-12 | **understated (blocker)** | G0-f | §5a |
| RX-01 | confirmed (b3) | lake counts | Under Q-2 it must run on **every app world** (c3), not only when a late stage changed a cell. Drop `flood_basalt_row` from the trigger list. It merges with Q-1 (§8) |
| RX-02 | confirmed (b4) | `coast_metrics.py` | The owner chose "measure, then exempt" |
| RX-03 | confirmed at R0 | | **Its scope changes under Q-1:** once the app's glacial pass runs before the trace, it reads the priming temperature on every default world (§8) |
| RX-04 | confirmed (a4) | `fh_r2`/`g1` | The owner accepted the effect on old saves (Q-3) |
| RX-05 | confirmed but dormant | none at defaults | **Overlaps Ruling BY**, which dropped GF-12, the uplift-driven stage (`GEOLOGY_FIRST_SCOPE.md` §4.15, "Uplift-driven erosion"). The design does not flag it. It only acts when a user raises `stream.uplift`. Flag it to the owner or drop it |
| RX-06 | **premise refuted at defaults** | | §1 c1/c2: measure on worlds with World Structure on, or drop it |
| RX-07 | confirmed | seam test | |
| RX-08 | unverifiable | | `build_travel_cost` not opened |

**Parked-row overlaps the design did not flag:**
- **R3 `Router::route`** is the parked CB-T row (`POST_REFACTOR_DECISIONS.md` item 2: "after the refactor"). The
  design lists it under R3 as an owner question; it should say "parked row, owner's".
- **Q-9's fix region is the parked moat's region.** The fade band past the drawn zones (`belt::dissect::FADE_KM`)
  is exactly where `orogen_dissect` still runs and where item 5's moat is measured (0 to 2 km past the toe).
- **"Carve last" changes the lake counts the parked lake-loss row (item 1) measures**, through the `lake_surface`
  argument `carve_channel_network` takes and through `breach_belt_pits` if the carve moves past it.

---

## 4. Thin layer and the crate graph

| Claim | Verdict | Evidence |
|---|---|---|
| T2 precondition: `render::water_bodies_floored_balanced` via `sea_live_bridge::water_bodies_at` | **confirmed** | `water_bodies_at` is a one-line forward. The balanced body names only `cartalith_civ` and `cartalith_terrain` items plus the local `keep_maar_lakes`, `apply_forced_lakes` and `playa_mask`. `water_bodies_floored` and `water_bodies_floored_keep` must move with them |
| The driver's other dependencies | **incomplete** | Module paths in the body of `compute_civilisation`: `gen_watch::mark` ×14 (not listed), `sea_live_bridge`, `render::LakeBalanceInputs`, `civ_roster_bridge` ×2; free functions `civ_river_network`, `harbour_badge`, `map_river_net(work)`, `recovery_index_map`, `recovery_phase_of`, `remap_after_recovery`. `gen_watch` is pure Rust and `log`-based, but its doc says the owner reads it on the 6T by grepping logcat for `cartalith_godot`, which matches the module path. Moving the calls into `cartalith-civ` changes that tag: route the marks through a callback, or update the instruction |
| "Move `CivData` … `cartalith-godot` re-imports them" | **incomplete** | `CivData`'s fields are private. There are about 486 `.civ.` access sites in the godot crate. `impl CivData` blocks sit in `lib.rs` (one Godot-typed line) and twice in `civ_religion_bridge.rs` (pure Rust: `religion_edit`, `religion_delete`, `religion_users`, `ruler_custom_religion_name`). Inherent impls cannot stay in the Godot crate once the type moves: the pure ones move with it, and the rest become an extension trait or free functions, with public fields or accessors. That is not a byte-for-byte move |
| T3: "render.rs names no other module" | **confirmed for `render.rs`; the T3 set is not closed** | `export_session` uses `export_raster::with_export_rivers` (in a Godot-typed file), `river_field::PaintSource`, `river_stroke` and `lod_worker`. `lod_worker` uses `lod_bridge`, `info_tile`, `river_delta`, `river_field`, `river_stroke` and `sample_bridge::flow_log_max`. `river_field`, `river_delta`, `river_realism` and `info_tile` (about 5 500 lines, Godot-free) are not in `CRATE_GRAPH_TARGET.md` §3, so "about 30 000 lines" is low |
| `cartalith-godot` becomes glue only | **refuted as scheduled** | T5's acceptance explicitly allows "what remains of the mixed 28 539" lines. Godot-free modules that no step places include `geojson_apply`, `colour_import`, `print_sheet`, `param_catalogue`, `valley_shade`, `annotation_undo`, `undo`, `adjust`, `volcano_look`, `substrate`, `geology_save`, and the census harnesses (`town_river_census`, `river_leg_current_census`, `way_census`, `sea_site_census`, `border_harness`, `peak_refit_harness`, `g1_baseline`). Needed: a per-file allocation of all 112 `src/*.rs`, and a ratchet test (lines in `cartalith-godot` files with no Godot type must not grow) |
| Layering rule as a CI test | **works, with three fixes** | (1) Parse the TOML properly: several `Cargo.toml` comments mention `wgpu`, and `cartalith-godot` has `[target.'cfg(windows)'.dependencies]` and `[target.'cfg(target_os = "android")'.dependencies]` tables the test must read. (2) Enforce G0-c's own rule ("no `Cargo.toml` in the workspace may enable" `stage-trace`) in the same test, since that rule is only written today. (3) The rank table cannot see product logic creeping into `cartalith-godot`, so add the ratchet above. `wgpu` is a real dependency of `cartalith-gpu` only today; the other mentions are comments |

---

## 5. Gates: what can still slip through

The R2-0 set (switch dump, per-field digest, save re-save, `#[func]` shape dump, `coast_detail`, GUI probes, the
`lod_worker` tile digest `4a97a55f7595ebf8`) is the right core. These gaps remain:

- **Export bytes.** T3 moves the codecs and FX-09 upgrades `zip` and `zstd`, yet nothing records export bytes and
  `exportdialog` is red. Add a headless, small-size export digest per format (PNG, TIFF, JPEG, PDF, tile
  manifest) in the render tests. `declutter`'s two `*_export_*` frames are byte-stable and cover PNG only.
- **Info tiles.** These come through `sample_bridge::bil_c`. Check whether the `lod` digests cover them; if not,
  add them.
- **`CivData` from the keep path and from project-open** (`civ_from_project`). G0-b covers fresh generation only.
- **Post-generation operations** (`erode_op`, `recompute_stale`, sculpt, live sea level). T5 and T8 move them, and
  no digest reads their results.
- **Town layouts.** `fh_r2_baseline` reads the top three on 20 worlds at grid 384. Frozen towns need a populated
  G0-d fixture; a fixture of empty collections proves nothing (`MISTAKES.md`).
- **G0-e(2) covers only read-only `#[func]`s.** Mutating calls are covered only by probes, and most probes are red.
- **Timing at `world40k`.** The timing gate is the 2048² app world (`4_stage_timing_table.md`). `MISTAKES.md`
  requires the worst case to be timed at 40 075 km.
- **Paths only Android or this PC can see.** The logcat tag, GLES, and the GPU digest, which is valid only on this
  PC's GPU. These are deferred by Ruling LC item 6; say so in each step's report.

### 5a. The frame gate and FX-12's triage, given the recorded GUI baseline

Source: `baseline_gui/README.md` and `logs/*.json`. Green on every form run: `declutter`, `llmpanel`;
`viewerframe` (desktop), `newproj`, `pc1roster`, `savereopen` (headless, 1 s, no frames). `civilcensus` desktop
passes with `script_errors=1`. Red: `lmglyph` (L13), `ctxphone` phone, `townpins` phone (the three expected), and
`newworld_sync` (hangs at `plates=23`, desktop and tablet), `exportdialog` (5 fails, every form), `vault` desktop
(1 fail), `civilcensus` phone (34 fails, one family), `factionhub` (FH9, every form) and `fgui2_walk` (overflow,
desktop and tablet). Most reds were re-run and gave the same failing lines; the README marks which ran once.

**What the frame gate should be:**
1. **Byte gate**, hash for hash against R0: `viewerframe`'s five frames (the a and b runs have equal
   `sha256`), `declutter`'s `*_export_*` frames, the `lod` digest of digests, and the export digests proposed
   above. These are renderer output from fixed inputs, which is what T3 moves.
2. **Shell screenshots are not a byte gate.** They differ run to run in the status line's wall-clock text (y 706
   to 890 on desktop) and the phone's clock (y 26 to 44). Compare them with the moving pixels masked and zero
   tolerance elsewhere. Derive each mask from the pixels that differ between two R0 runs of that probe and
   form, not from fixed row bands (`exportdialog`'s band spans 184 rows; `fgui2_walk`'s difference is a 9 x 11
   box). This needs only the comparator, no product change.
3. **`x4` frames, `townpins` phone and `newproj` are excluded** until what moves them is found. `newproj`
   captures an animated progress card by construction. The `x4` and `townpins` map bands are unexplained, but
   the tile bytes are stable, so capture timing (tile fill, zoom settle) is the likely cause; that is a guess.
   Their gate is the probe's numeric check lines.
4. **For every probe, gate on the check lines, not on PASS/FAIL.** The set of `FAIL` lines per probe and form must
   equal R0's, and no `OK` line may disappear. Lines that print measured numbers (timings, pixel counts) must be
   normalised first. A red probe still gates identity this way, so R2 need not wait for
   every red to be fixed. `newworld_sync` is the exception: a hang hides every case after `plates=6`, so it gates
   almost nothing until it is fixed.

**How FX-12 must triage each red** (one row each, each with evidence at the code, before R2 relies on it):
- **Sort each red as a stale probe, a probe-harness defect or a product defect, by reading the code path; never by
  editing the expectation until it passes.** A stale probe's fix must compute its expectation from the product's
  own inputs (for `exportdialog`: the width from the export's `margin_px`, not a new literal), and a mutant must
  turn the fixed probe red again (`MISTAKES.md`: never assert a constant against itself).
- **Order of triage, by what each red hides from the refactor's gates:**
  1. `newworld_sync`. A hang, which removes the shell's generation-path check. The runner's suspected cause, a
     second Create on a dialog that is no longer open, is a probe-harness reading and is not yet confirmed.
  2. `factionhub` FH9. The status reads "could not open `_factionhub_probe_noterr.zip` -- the engine refused the
     save". A probe-built save the engine refuses is either a fixture defect or a defect in the load path,
     and the load path is what G0-d and T5 rely on.
  3. `exportdialog`. The only shell export check; it is likely stale against the margin (the runner's reading, not
     tested).
  4. `civilcensus` phone. The CIVIL sheet never opens via MORE (`visible_in_tree=false` on every category). That
     looks like a product defect on the phone form.
  5. `fgui2_walk`. Real overflow in the `Stylus tester` and `GENERATION RULES` windows; a product layout defect.
  6. `vault`, `lmglyph`, `ctxphone`, `townpins` phone.
- **Product defects found are R1.5 rows with the owner's knowledge**, because fixing them changes the UI. They are
  not folded into a refactor step.

---

## 6. Order, risk and models

- **X1 is not low-risk as bundled.** Without FU-01 it is (D8, `bil_c` terrain/climate, `box_h`/`box_v`, dead
  code). Move FU-01 to R1.5 as an in-place edge fix that keeps `rem_euclid`, adding a clamp for `fx >= ww`
  (identity elsewhere). This is also an out-of-bounds index, which FX-06's `unwrap` list cannot see.
- **T8 before the R1.5 re-orderings** (§0 item 3). G0-c lands in R2-0 anyway, so T8 can be gated against R0.
- **H1 depends on T7** only for civ's file layout. It is independent in substance.
- **T2 is medium-high risk, not medium:** the `CivData` impls, the field visibility and the 486 access sites.
- **Models.** Generally sensible. Two changes: the carve-last and causal re-orderings should run at Opus xhigh,
  not Opus high, because they change float order across stages and move every app world; and FX-12's triage
  needs Opus high, since it now covers 9 probes and several are likely product defects.

---

## 7. Owner questions: framing under Ruling LC

- Q-1 to Q-9 were framed within Ruling LC's categories. Q-1 was presented as "unclear which is more realistic",
  but the real choice was about method and cost; that is moot now that it is answered.
- **Missing user-data question (FX-08):** do points of interest, custom pins, frozen towns, vault timelines and
  decisions, and the timeline start and end also survive a same-seed regenerate? `release_world` clears all of
  them today.
- **Missing earlier-ruling flag (RX-05):** Ruling BY dropped the uplift-driven stage (GF-12). Patterning uplift on
  the belt envelope comes close to it.
- **Missing export decision (FX-04):** "matches the Android one" read literally would also drop the editor addons
  on Windows.
- **Wrongly named question:** CB-T in R3 is a parked owner row, not a new question.
- **New, from §5a:** product defects found by FX-12's triage change the UI, so each needs the owner's go as an
  R1.5 row.
- **New, from §0 item 3:** running T8's identity split before the R1.5 re-orderings reverses Ruling LC's order
  (R1.5 before R2). That needs the owner's go.

---

## 8. Carrying the owner's answers (Ruling LC item 7) into the design

These are evidence for the design and for Fable's `CAUSAL_ORDER_DESIGN.md` to be checked against. This review
designs no order.

**Q-1 "carve last" (b2): it needs a new RX item, merged with RX-01 (Q-2) and RX-03.**
- **What moves.** On the app path today, only `passes.glacial` runs after the trace. When a user turns them on,
  velocity, hillslope, the evolve cycles, sediment fill, the tidal flats and the clamp also run after it. The
  geology-processes path already runs glacial and coastal ahead of the trace (GF-4, Ruling CH), so "carve last"
  gives both paths one order.
- **The late stages cannot simply come before the carve.** `fill_edifice_pits` exists to run after the carve ("the
  carve cut them again downstream"). `breach_belt_pits` drains hollows "the light pass, carve, glacial leave".
  `late_kinds` reads `chan` to keep domes and maars off rivers, and its `nearest_water` treats `chan: None` as
  "no river cells" (`chan.is_some_and(..)`).
  `dry_active_craters` is "last of the field's shaping steps". The coast hold (Ruling IH) exists to undo the
  carve's sub-sea cuts. The design has to say where "last" is: after the erosion passes and before S21 to S24,
  or after them with each repair stage re-run. Either way the stale-edge allow-list keeps the coast hold (Q-8)
  and, unless it moves, the breach.
- **It changes RX-03's scope.** Glacial ahead of the trace reads the priming temperature, which is the c4 defect
  on every default app world. A `compute_temperature` on the current field must precede it.
- **It is one change with Q-2.** The passes block's `refresh_climate` is what keeps app worlds free of c3. Moved
  ahead of the trace, the stored climate would be S19h's reference-order one, so the closing refresh has to run
  unconditionally on the app path.
- **Golden safety.** `carve_rivers` is on in both defaults. The move is identity on the parity path by control
  flow only because, in `WorldParams::defaults` (`6_dump_engine_defaults.txt`), every pass is off and so is
  every S21 to S24 gate: `fill_edifice_pits`, `kind_dome`, `kind_maar`, `dry_active_craters` and `lava_bench`
  false; `orogen_relief` false, so `orogen_belt` is `None` and the breach does not run; `hypsometry_earth`
  false, so there is no coast hold. A test must assert that; otherwise the move needs a §7p switch.
- **Time.** About neutral: the passes-block refresh is replaced by the closing refresh, plus one
  `compute_temperature`. Measure it against Q-2's 10 %.
- **Interactions.** Lake balance reads the closing refresh's discharge and temperature, so record lake counts
  (parked item 1). CB-8 runs at S6 and is unaffected in order, but the moat's counter-slope measures sit on the
  final field and must be re-measured (parked item 5).

**Q-9 (a1, a2), fix in R1.5.**
- **No rock or fold input exists at S6 outside the zones.** The GF-1 column is built at S14 and
  `resistance_field` at S7, both after S6. CB-7's beds and BR-3's folds exist only in drawn zones, and `NONE`
  cells are by definition where no belt was drawn (island arcs, rifts, transforms; `gully_zone`'s doc).
- **So "fold-aware" has nothing to read outside the zones.** "Rock-aware" needs either S7 moved before S6 or the
  stand-in dissection moved after S14. S7's comment says the resistance field is a pure function of
  `plate_id`, `plates` and `age_field` (in a window, `resistance_from_crust(&base_raw, &age_field)`), all final
  before it, and that nothing in the substrate reads it. Either way it is a stage
  re-order, which belongs in `CAUSAL_ORDER_DESIGN.md`.
- **Overlaps.** The parked moat row (the fade band) and the lake-loss row (the hollows `orogen_dissect` leaves,
  which `breach_belt_pits` drains). BR-6 ("x16 detail": fold wavelengths and flank gullies in the tile path)
  overlaps only in the gully term.

**Others.**
- Q-3: Accepted (RX-04 as written).
- Q-4 (U+202F): S1's helper, one test of the exact code point.
- Q-5: Answered yes.
- Q-8: Measure, then exempt (RX-02).
- FX-10: Switch, with the timing gate and the site enumeration of §3.

**Order of the R1.5 realism items given these answers:**
1. R2-0 gates, with §5a's frame gate.
2. T8's identity split, gated against R0 (§0 item 3).
3. RX-07 and RX-08 (wrap: independent and small).
4. FU-01's in-place edge fix.
5. FX-10, one crate per commit.
6. The causal-order batch from `CAUSAL_ORDER_DESIGN.md`, which takes in Q-1 (carve last), RX-03, RX-01 and Q-2 as
   one change, then Q-9's relief re-order, then the item 8 and 9 feature placements.
7. RX-02's measurement and exemption (it reads the carve's final placement).
8. RX-04 (civ reads rock, which should come after the terrain stops moving).
9. RX-05 and RX-06 only after their flags are resolved.
10. Re-record every baseline.

---

## 9. Ruling LC items 8 and 9: features placed after the processes that should shape them (audit only)

Read at the code: `stamp_one_volcano`, `PlacedEdifice::{age, years}`, `stamp_craters` with
`crater_degradation_tau`, `late_kinds` (doc and selection), the `level_land` call and its protect mask, and every
`volcanic_field` use in `generate_terrain_inner`. `REFACTOR_DESIGN.md` covers none of this. This is the
evidence `CAUSAL_ORDER_DESIGN.md` should be checked against.

| Stage | Before or after erosion (S19a light pass, S19g carve, S20 glacial) | Age handling at the code |
|---|---|---|
| S8 volcanoes | before | Each edifice's own `age` draw (`rng*volc.age`) shapes its stamp (height `*(1-age*0.5)`, profile `powf(1.6-age*0.8)`). Erosion reads no age and no `volcanic_field`, so active and extinct cones are eroded alike |
| S9 craters | before | Morphological `age = rng*crater.age`. Under the physical model, `tau = crater_degradation_tau(diameter, surface_age_myr, diffuse_d)` uses the **surface age for every crater**, never the crater's own age. No crater relaxes by its own age, and none is fresh by diffusion |
| S12 `level_land` | (remap) | Called only when `causal_sea.is_none()`. Its protect mask is `max(belt skirt, volcanic_field)`, so volcanoes are shielded from the remap and craters are not. With `belt_causal` on (the app default) and a belt drawn on the world, `level_land` runs inside `tectonic_substrate` instead, before S8 and S9, so neither is remapped |
| S13 `reprofile_calderas`, `stamp_supervolcano` | **before** erosion (after S12, ahead of the carve block) | The coordinator's premise ("after erosion") is wrong at the code. Erosion acts on them, without regard to age |
| S21 `fill_edifice_pits` | after | Applies to every edifice's flank (`volcanic_field`), whatever its age, so it removes erosion hollows from old cones too |
| S22 `breach_belt_pits` | after | A numerical drain of hollows, not a landform |
| S23 `late_kinds`: domes | after | Only on arc stratocones that are not `Activity::Extinct` (younger than 500 ka); fresh is plausible |
| S23 `late_kinds`: maars | after | **No age or activity gate**: one beside every wet cinder cone. The stamp's depth and ring come from hashed draws (`MAAR_DEPTH_M`, `MAAR_RING_M`), with no age term; the parent's age is only recorded in the row (`age: p.age`). Old maars are stamped pristine |
| S23 `flood_basalt_row` | (none) | A table row that moves no cell |
| S23 `dry_active_craters` | after | Active volcanoes only (its call-site comment) |
| S23 `lava_benches` | after | Flows younger than `BENCH_MAX_YEARS` (its doc); body not opened |
| S24 coast hold | after | Not a feature |

**Pristine or age-blind at the code:** maars (no age gate), every crater's diffusion (surface age, not its own),
erosion (uniform over all ages) and `fill_edifice_pits` (all ages). **Young and fresh by design:** domes,
`dry_active_craters`, `lava_benches`. Not opened: craters, calderas or lava placed anywhere else, the substrate's
own stamps, and the civ-side landmarks.

---

## 10. Changes the design needs

1. Take FU-01 out of X1. Make it an R1.5 in-place fix that keeps `rem_euclid` and clamps `fx >= ww`, with a test at
   `fx = -1e-20` and identity elsewhere.
2. Rewrite G0-f and FX-12 as in §5a: a byte gate for renderer frames, masked shell frames, check-line equality
   per probe, and triage of all 9 red probes in the stated order, `newworld_sync` first.
3. Put T8's identity split before the R1.5 re-orderings (an owner confirmation), and raise the re-ordering lane
   to Opus xhigh.
4. Add a new RX item, "carve last", merged with RX-01 and RX-03 (§8). Make the closing refresh unconditional on
   the app path. Remove `flood_basalt_row` from RX-01's list.
5. Re-scope Q-9 as a stage re-order (S7 before S6, or the stand-in after S14), and flag its overlap with the
   moat and lake-loss rows.
6. Rewrite RX-06 (zero difference at defaults; measure on worlds with World Structure on) or drop it. Flag RX-05
   against Ruling BY.
7. Re-frame FX-05 as reusing `ways0` (a prefix-equality proof). Turn FX-08's full list into an owner question.
   Complete FX-09's crate list (`ctutils`, `zstd`, `zstd-safe`, `zstd-sys`, `pin-project-lite`) and add a member
   compression check. State FX-04's decision on the addons.
8. T2: add `gen_watch` (and the logcat tag), the `CivData` impls and field visibility, and
   `water_bodies_floored` and `_keep`.
9. T3: add `river_field`, `river_delta`, `river_realism`, `info_tile`, and the parts of `sample_bridge` and
   `export_raster` the moved modules call.
10. Allocate all 112 `cartalith-godot/src` files to a crate. Add to the layering test: the Godot-free-lines ratchet,
    real TOML and target-table parsing, and G0-c's `stage-trace` rule.
11. H1: drop urban `astar`'s step cost from the restaters; note the new debug NaN assert for civ and urban.
12. M1: complete the FNV site list (`landmark.rs`, `refined_view.rs`, `name_style.rs`, `bank_site.rs`) and check
    which of them are persisted.
13. Gates: export-byte digests, info tiles, `CivData` from the keep path and from project-open, post-generation
    operations, a populated G0-d fixture, and timing at `world40k`.
14. Re-file R3's `Router::route` as the parked CB-T row.
15. Use §9 as the check list for `CAUSAL_ORDER_DESIGN.md`: maars, crater diffusion by age, age-aware erosion and
    `fill_edifice_pits`; S13 is already ahead of erosion.
