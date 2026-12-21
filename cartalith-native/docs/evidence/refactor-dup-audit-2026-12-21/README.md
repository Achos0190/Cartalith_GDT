# Duplicate audit (Ruling LC items 15 and 16), 2026-12-21

Read-only. Tree: worktree `C:/cw/dupa` at `c096a431`. Code drift since the census tree `926d06b9`:
`git diff --stat 926d06b9 c096a431 -- cartalith-native/crates` lists 14 files. They are the R2-0 gates
(`tests/layering.rs`, `tests/resave_gate.rs` and fixtures, `export_digest.rs`, `gate_world.rs` and
`info_tile_digest.rs`, which `lib.rs` declares as `#[cfg(test)] mod`, its only change), plus `device_stage_bench`'s
`SNAP_WORLD` reader. No product function changed, so every census symbol still names today's code. Symbols are cited, not line numbers, wherever a symbol exists.

Classes (the brief's four, one per row):
- **TRUE**: same inputs, same job, same output by construction. The evidence names what makes the inputs equal.
- **SEPARATE**: same or similar code on different data or at a different causal place, or (to close a census
  family) a different algorithm that shares only the family's name. Kept; the code should say so.
- **NEAR**: almost the same, with a real difference stated exactly. Not judged here; goes to Fable, then the
  owner (OG-11). Marked *deliberate* only where a comment, ruling or commit says so; otherwise *accidental-looking*.
- **UNSURE**: what would settle it is stated.

Dead code is not a duplicate class; it has its own reached / not reached column (section 5).

Scripts and outputs are in `evidence/`: `repeat_calls.py` (callees a driver calls twice or more),
`fn_body.py` (one function's text, for `diff`), the saved diffs (`x1_*.diff`, `fu01_*.diff`,
`s1_shell_diffs.txt`), the FNV site dump (`fnv_basis_sites.txt`, `fnv_sites_context.txt`) and the dynamic-call
scans (`dyn_calls_shell.txt`, `dyn_names_shell.txt`).

---

## 1. Summary

| Family | Rows | TRUE | SEPARATE | NEAR | UNSURE |
|---|---|---|---|---|---|
| Lakes (L) | 21 | 7 | 5 | 9 | 0 |
| X1 sweep, samplers and blurs (X) | 12 | 7 | 1 | 4 | 0 |
| Priority floods and ocean seeding (F) | 14 | 0 | 9 | 5 | 0 |
| H1: heaps, step cost, searches (H) | 5 | 3 | 1 | 1 | 0 |
| M1: FNV and hashes (M) | 7 | 2 | 1 | 4 | 0 |
| Noise (N) | 5 | 0 | 4 | 1 | 0 |
| Distance transforms (D) | 4 | 0 | 2 | 2 | 0 |
| S1: shell (S) | 5 | 1 | 0 | 4 | 0 |
| Other families (O) | 12 | 4 | 6 | 2 | 0 |
| **Total** | **85** | **24** | **29** | **32** | **0** |

Dead code (section 5): 8 Rust symbols not reached; of the census's 14 unreferenced `#[func]`s, **13 not reached and
1 reached** (`town_frozen_count`, by `_resavefix_probe.gd`); all 22 GDScript functions of the census not reached.

Headlines:
- **Lakes.** One classification body (`render::water_bodies_floored_balanced`), reached by every production path
  through `water_bodies_at` or directly, and by the tile builder chain, which gives the same output. Three
  production callers pass different arguments from the drawn map (no forced lakes or no maar exemption: L-05,
  L-06, L-07). The lake *label* floods and one harness counter ignore the world seam (L-13, L-14). The shore is
  drawn by three bilinear forms in two precisions (L-18).
- **Two "duplicate" families the census filed are not one function:** `lake_balance::inflow_fill_level` is a
  one-step f32 rounding helper, not a flood (L-10), and `landmark::drainage_basins` walks receivers, not a heap
  (F-12). In M1, `landmark_seed` and `asset_store::content_hash` are not FNV-1a (M-02, M-03).
- **X1 can take three more identity merges** the design left out (X-05, X-06, X-07). `box_h` merges only with a
  length assertion (X-03).
- **H1 is identity only for NaN-free fields.** One push site, `build_water_bodies`, has no NaN guard (H-02).
- **The plan's FNV table (§4.7) misfiles four sites.** Two are persisted where the plan says "cache key" or "may
  be" (section 4, M1).

---

## 2. Full table

Plan step: the `REFACTOR_PLAN.md` step the row touches, or "new" if no step names it.

### 2.1 Lakes (L)

| Id | Class | Members | Evidence | Step |
|---|---|---|---|---|
| L-01 | TRUE | `sea_live_bridge::water_bodies_at` ; `render::water_bodies_floored_balanced` | The first is one line: it passes its nine arguments through unchanged. The census asked whether the drawn map and civ use the same function. They do: both `WorldGen::drawn_water_bodies` and `compute_civilisation` call `water_bodies_at` | T2-a |
| L-02 | TRUE | `render::water_bodies_floored`, `water_bodies_floored_keep` ; `water_bodies_floored_balanced` | Wrappers that pass `None` for `keep` / `balance`. No production caller outside the wrappers themselves; 19 test call lines in 9 test files use them (`grep -rn "water_bodies_floored(\|water_bodies_floored_keep(" crates`), so they are a test API, not dead | T2-a |
| L-03 | SEPARATE | `WorldGen::drawn_water_bodies` ; `compute_civilisation`'s `water_bodies_at(&ws.field, …, ws.sea_level, forced_lakes, ws.volcanoes, balance)` | Same body, different time. Civ's copy is a snapshot taken at absorb or recompute and stored in `CivData::water_bodies`; the drawn copy is rebuilt under `drawn_water_key`. Two writers keep the copies together: `set_sea_level_live` writes both `self.sea_level` and `ws.sea_level` and copies the drawn classification into `civ.water_bodies`, and `erode_bridge`'s force-lake op runs `force_lakes(&mut civ.water_bodies, …)`. Writers that move the drawn copy away from civ's: sculpt commits (the field), and the `lake_balance` / `lake_inflow_fill` setters. Absorb passes `forced = None` after `reset_forced_lakes`; recompute passes `forced_lake_mask()`. **Purposes:** the civ copy is what settlements were scored against; the drawn copy is what the map shows now | T2-a |
| L-04 | TRUE | `TileFields::new` (`water_bodies_floored_balanced(…, None, None, balance)`) then `.with_maar_lakes(ctx, table)` then `.with_forced_lakes(mask)` (only production caller: `lod_worker`, the `TileFields::new(&ctx, grid_rgb…)` chain) ; `water_bodies_floored_balanced(…, forced, keep, balance)` | **Equal by construction.** (1) Maar restore and forcing each only set cells to `2`, so their union is order-free. (2) `with_maar_lakes` rebuilds `build_water_bodies` from the same `water_height`/`rainfall`, which is the `before` the function clones (determinism). (3) The tile's playa, `old==2 && mid!=2`, cleared under every final lake by `clear_playa_under_lakes`, equals `playa_mask(old, final)`, because final lakes ⊇ mid lakes. (4) The tile's table is the world's: the production snapshot (`lib.rs`, `lod_worker::LithoSource { …, volcanoes: ws.volcanoes.clone() }`) carries it for a generated world, and a loaded save has none on both paths (`drawn_water_bodies` passes `None` there too). The census's "same function? UNVERIFIED" is settled | new |
| L-05 | NEAR | `export_raster::AtlasFields::build` (`forced = None`) ; `compute_civilisation` (`forced = WorldGen::forced_lakes` on recompute: `lib.rs` `recompute_civilisation`) | The atlas's doc says *"Same call order and arguments as `compute_civilisation`"*, but it passes no forced-lake mask. **Effect:** on a world with forced lakes, the atlas's biome, soil and suitability fields treat forced-lake cells as land, while the civ layer treats them as lake. **Accidental-looking:** the comment *"no forced-lake mask, as before"* was added with the floor (`6f36b146`); no ruling | new |
| L-06 | NEAR | `project_bridge::WorldGen::loaded_water_mask` (paint gate on project open, `forced = None`) ; the paint gate at generate (`absorb`: `CivData::water_bodies`, forced included) and after a force-lake op (`erode_bridge::apply_force_lake` → `paint.set_water_mask`) | **Effect:** after opening a project with forced lakes, paint dabs land on forced-lake cells until the next force-lake op refreshes the mask. **Accidental-looking:** *"no mask, as before"* | new |
| L-07 | NEAR | `render::grid_biome_boundary_dist(…, forced, None /*keep*/, balance)` (both callers, `render.rs` ~5219 and `RenderCtx` ~5536) ; base map classification (`keep` = volcano table) | The biome edge band is built from a classification without Ruling DJ item 2's maar exemption. **Effect:** a maar lake that the floor dropped and the map restores gets no water-edge band. **Accidental-looking:** the band leg predates DJ (`586718b0` forced lakes; DJ is `1153bbee`), and no comment mentions maars | new |
| L-08 | NEAR (test) | `export_digest::with_ctx` (GT-export gate: bare `build_water_bodies` + `shore_field_forced`, rain-gated) ; live `export_session` (`water_bodies_floored_balanced` with forced, keep, balance; `shore_field_forced_with(lakes_rain_gated(balance))`) | The gate's doc says it transcribes the live call order. It omits the floor, the balance and the maars. **Effect:** GT-export does not exercise the classification the live export uses (gate coverage only; no product effect) | R2-0 GT-export |
| L-09 | TRUE | `cartalith_civ::apply_force_lake` (forces the prefix of a short mask) ; `render::apply_forced_lakes` (ignores a wrong-length mask) ; `erode_bridge::force_lakes` (core + counts) ; `TileFields::with_forced_lakes` ; `WorldGen::merge_forced_lakes` | One core. The short-mask rules differ, but no production caller can reach the difference. `merge_forced_lakes` refuses `len != n`; `erode_bridge`'s `#[func] apply_force_lake` refuses `before.len() != mask.len()` before calling `force_lakes`; `apply_forced_lakes` and `with_forced_lakes` check length themselves | new |
| L-10 | SEPARATE | `lake_balance::inflow_fill_level` ; census F1 (filed as a flood) | **Not a flood.** It returns the largest f32 whose `fill - LAKE_DEPTH` (in f64) is not above `level`: the inverse of `render::shore_margins_with`'s surface. It pairs with that function by design (Ruling JN) | — (census correction) |
| L-11 | SEPARATE | `lake_balance::lake_pools` (BFS, `nb4` left/right/up/down, seam wrap when `wrap`) ; `build_water_bodies`' flood | Reads the flood's output `fill_level` (cells deeper than `LAKE_DEPTH`) after it is built. Same adjacency as `wb_visit` | — |
| L-12 | SEPARATE | `apply_lake_area_floor`'s depression flood and lake-body flood ; `build_water_bodies` | Run after the balance on `wb.basin` and `wb.classification`. `nb4` wraps on worlds, "`wb_visit`'s adjacency" (its comment) | — |
| L-13 | NEAR | `labels::lake_features_styled` (4-neighbour, no x wrap) and `label_bridge::line::lake_cells` (4-neighbour, no wrap) ; the classification's own adjacency (`wb_visit`, `apply_lake_area_floor::nb4`, `lake_pools::nb4`: wrap on worlds) | **Effect:** on a world map, a lake straddling the seam is two lakes to the labeller, so it gets two names and two label lines. **Accidental-looking** (no comment on the seam) | new |
| L-14 | NEAR (harness) | `peak_refit_harness::lake_components` (4-neighbour, wraps, over `water_bodies_floored_balanced(…, None, table, None)`) ; `tests/render_it/gf9_karst_carve.rs::lake_bodies` (no wrap) ; `tests/params_it/lake_floor_measurement.rs::bodies` (wrap flag) ; `tests/civ_it/integrated_drainage.rs::lake_cells` (cells, over **bare** `build_water_bodies`) ; `sea_live_bridge::water_counts` (cells of a given classification) | The counters differ in two ways: seam handling, and which classification they count (bare, floored without balance, or drawn). **Effect:** "lake counts" moves by counter choice alone, which matters for Q-2 and C-2 (section 4) | C-2, Q-2 |
| L-15 | TRUE | `WorldGen::drawn_lakes_rain_gated` ; `render::lakes_rain_gated(LakeBalanceInputs::when(…))` | Wrapper with the world's own inputs (Loaded / no world → `true`, which is `when(..)` = `None` there) | — |
| L-16 | TRUE | `shore_field`, `shore_field_forced`, `shore_field_forced_with`, `shore_depth*`, `shore_margins*` | One body (`shore_margins_with` → `shore_depth_with` → `shore_depth_forced_with` → `shore_field_forced_with`). The others pass `rain_gated = true` / `forced = None`. Every production caller uses `_with` + `lakes_rain_gated(balance)` (`export_raster` ~555, `export_session`, `town_water`, `town_river_census`, tiles), except the gate of L-08 | — |
| L-17 | TRUE | `render::bake_lake_at` ; `render::is_lake_pixel` with `fill_ok == false` | Same clamp (`gw - 1.001`), same corner count, same nearest-cell rule (`round().clamp`). `bake_lake_at`'s doc names it as this rule | new |
| L-18 | NEAR | shader `shore_field.gdshaderinc::shore_value` (f32, texel-centre UV `uv*size-0.5`, `mix(mix(s00,s10,f.x),mix(s01,s11,f.x),f.y)`, clamp, no x wrap) ; CPU `BakeFields::shore_cover` (f64, `(s0(1-tx)+s1 tx)(1-ty)+(…)ty` over the stored f32 shore field, clamp, no wrap) ; `is_lake_pixel` smooth arm (f64, `(1-tx)(1-ty)d00+tx(1-ty)d10+…`, each corner **recomputed** by `shore_depth_forced_with` in f64 rather than read from the f32 field) | Same convention: cell centres at integers, clamped edge. They differ in precision and in grouping. **Effect:** a pixel whose bilinear value lies within rounding of zero can be water in one and land in another (tile against base map against export bake). The docs claim *"a tile draws exactly the water the base map draws"*; the code is equal only up to rounding. **Accidental-looking** | new |
| L-19 | NEAR (test, deliberate) | `tests/civ_it/golden_parity_settlement_suitability.rs::legacy_build_water_bodies` (+ `LegacyMinHeap`) ; `build_water_bodies` | A frozen pre-Ruling-Q/T oracle. Its doc: *"Must never call through to `cartalith_civ::build_water_bodies`, or be updated for later rule changes."* Confirm-keep | — |
| L-20 | NEAR (deliberate) | `cartalith_civ::civ_lake_flooded` (five civ callers: placement and village sites) ; the drawn shore (`render::shore_margins_with`: wet where `fill - LAKE_DEPTH > h`) | Not a classifier: it reads the classification and `fill_level` it is given. It calls a land cell flooded when an 8-neighbour lake's **`fill > h`**, with no x wrap. The map draws water only where `fill - LAKE_DEPTH > h`, with wrap. **Effect:** civ refuses a band of land up to `LAKE_DEPTH` above the drawn shore, and on world maps it ignores a lake across the seam. Deliberate: its doc names the reference `_civLakeFlooded` (line 20737) | — |
| L-21 | SEPARATE | `landmark::pool_lake` | Reads `CivData::water_bodies` (`inputs.water`, `lib.rs` landmark inputs), 4-neighbour through `Ctx::nb`, which wraps on worlds. One candidate per lake body at its deepest cell. It counts the civ snapshot, not the drawn copy (see L-03) | — |

GDScript holds no lake algorithm (`grep -rlnE "func [a-z_]*lake"` outside probes and tools finds two UI builders,
`new_world_dialog.gd::_build_lake_balance` and `world_workspace.gd::_build_force_lake_row`). Lake-named Rust
functions: `grep -rnE "fn [a-z0-9_]*(lake|water_bod)[a-z0-9_]*\s*[<(]" --include=*.rs crates | wc -l` → 203
definitions (tests included) in 63 files.

### 2.2 X1 sweep, samplers and blurs (X)

| Id | Class | Members | Evidence | Step |
|---|---|---|---|---|
| X-01 | TRUE | `cartalith_erosion::d8_table` ; `cartalith_hydrology::d8_table` | `diff` empty (`evidence/x1_d8_table.diff`); no helper calls; `hypot` of 0/±1 is exact | X1 |
| X-02 | TRUE | `cartalith_terrain::bil_c` ; `cartalith_climate::bil_c` | `diff` empty (`x1_bil_c_terrain_climate.diff`); no helper calls | X1 |
| X-03 | TRUE (with a condition) | `cartalith_terrain::box_h` ; `render::box_h` | Same per-row float order (`x1_box_h.diff`). `jsmath::wrap_index(k, w)` (opened: fast arms for `-w <= v < 2w`, else `rem_euclid`; its doc: "Exact for any `v`") equals `((k % w) + w) % w` for every integer and `w > 0`. `1.0/(2.0*r as f64+1.0)` equals `1.0/(2*r+1) as f64` while `2r+1` is exact in f64. **Condition:** render writes `dst[..w*h]`, while terrain writes every chunk of `dst` zipped with `src` (only `debug_assert`). They are equal only when `src.len() == dst.len() == w*h`. Render's callers `blur_once` (allocates `src.len()`) and `smooth_sea_h` must assert that | X1 |
| X-04 | TRUE | `cartalith_terrain::box_v` (blocked) ; `render::box_v` (column at a time) | Same additions in the same order per column (`acc` seeded over `k=-r..=r`, then `acc += vi - vo`). Terrain's own test `box_v_matches_the_column_at_a_time_form` pins it | X1 |
| X-05 | TRUE | `render::sample_arr` ; `cartalith_climate::sample_arr` ; `cartalith_terrain::bil_c(…, wrap_x = false)` | Same clamp (render's hand-written clamp is `clamp` for finite input; NaN gives NaN in both), the same `x1 = x0+1` or `x0` rule, and the same grouping `top*(1-ty)+bot*ty`. The census's *"may differ in the last ulp"* is refuted at the code | new (X1) |
| X-06 | TRUE | `cartalith_civ::slope_at` ; `cartalith_climate::windthrow::slope_at` ; `cartalith_erosion::passes::slope_at` | The neighbour selection is written three ways but picks the same cells for `gw, gh ≥ 1` (`x+1<gw` ≡ `x<w-1`; wrap `(x+gw-1)%gw`, `(x+1)%gw`). All three end in `js_hypot((r-l)*0.5, (d-u)*0.5)`, and the three imports resolve to `cartalith_jsmath::js_hypot`. Design §6.3's "not merged; needs an equivalence test" is settled by reading | new (X1) |
| X-07 | TRUE | `render::blur_once` ; the body of `cartalith_terrain::smooth_orogeny` | Both are `box_h(src→tmp, r, wrap)` then `box_v(tmp→out, r)`; after X-03 and X-04 they are the same two calls. `smooth_orogeny` only derives `r` first | new (optional) |
| X-08 | NEAR | `sample_bridge::bil_c` ; `cartalith_terrain::bil_c` (`fu01_bil_c_terrain_samplebridge.diff`) | Wrap: `fx.rem_euclid(ww)` (exact; returns `ww` for a tiny negative `fx`, so the read is out of row) against `((fx % ww) + ww) % ww` (rounds through `fx + ww`, the JS form). Also a zero-size guard, and `usize` against `i64` truncation (equal for `fx ≥ 0`). Same lerp grouping. Callers: `info_tile` (3), `sample_bridge` (8) | R1.5 FU-01 (already there) |
| X-09 | NEAR (deliberate) | `cartalith_erosion::passes::bilin` ; `bil_c` (no wrap) | A four-weight sum `a00(1-tx)(1-ty)+a01 tx(1-ty)+…` against a lerp of lerps: a last-bit difference. JS golden (mirrors the reference's form) | — |
| X-10 | NEAR (confirm-keep) | `cartalith_terrain::planet_window::bilinear` ; `bil_c` (no wrap) | `x0` is capped at `gw-2`, so at the right or bottom edge it computes `v(gw-2)*0 + v(gw-1)*1`. That equals `v(gw-1)` exactly for finite cells and differs only when the neighbour is inf or NaN | — |
| X-11 | NEAR (deliberate) | `cartalith_terrain::analysis::{box_h, box_v}` ; `cartalith_terrain::{box_h, box_v}` | Edge rule: skips cells outside and divides by the count (no clamp replicate), and sums each window directly. Its doc says the running-sum form "stays refused" because it would change the arithmetic. Used by `analysis::blur` (analysis overlays), not generation | — |
| X-12 | SEPARATE | texel-centre samplers `pack::sample_bilinear` (RGBA bytes, `u*w-0.5`), `continuous_lod::sample` ; the cell-corner family above. Other blurs: `gauss_blur` (3 box passes, JS golden, GPU twin), `climate::blur_coarse` (3-tap in place), `border_terrain::box_blur` (2-D summed-area table, f64), `assets::refine::box_blur` (zero padding), `lineart::gaussian_blur` (true Gaussian, reflect), `gpu_gauss_blur_grid_cpu` (oracle of the GPU kernel) | Different coordinate convention, element type or method; each a different algorithm | — |

### 2.3 Priority floods and ocean seeding (F)

| Id | Class | Member | Discriminating fact | Step |
|---|---|---|---|---|
| F-01 | SEPARATE | `hydrology::build_routing_surface_with` (Breadth / Floor) | Barnes ε fill on std `BinaryHeap<Reverse<u64>>`. Ties go to the lower index; pit FIFO with `next_up`. Seeds below sea, y edges, x edges only if `!world`. The routing surface for drainage | — |
| F-02 | SEPARATE | `erosion::stream_power_routing` ; `erosion::passes::glacial_core` | Same JS `MinHeap`, different job and seeds: the fill order for stream power against ice flux. JS golden | — |
| F-03 | SEPARATE | `erosion::construction::flood4` | 4-neighbour, wraps, plain fill (`f[j] = fi`, no raise), `OrdF32` by `total_cmp` (so −0 orders before +0), seeded mask. Relief construction (GF-11) | — |
| F-04 | NEAR | `edifice_pits::fill_edifice_flank_pits` ; `edifice_pits::dry_active_craters`' own flood | The flank fill **does not wrap x** (`nb` has no `world`) and raises by 1 ULP. The crater flood wraps on worlds and fills flat (`filled[j] = hc`). Different jobs (drain the flank pits against measuring crater water), but the **wrap difference** means a flank pit straddling the seam fills against the map edge. Accidental-looking: no seam comment (`grep -n -i "seam\|wrap" edifice_pits.rs` has no hit at the flood). Introduced by `a0d0d1af`; shipped by `21874074` (Ruling CO) | new (block D wrap) |
| F-05 | NEAR | `orogen::breach_belt_pits` and S22's inline open-sea flood in `generate_terrain_inner` ; the ocean rule of `build_water_bodies` (worlds: largest component) and of `hydrology` (x edges seeded only if `!world`) | Neither S22 flood wraps x. The open-sea seed is `x == 0 \|\| x + 1 == gw \|\| y == 0 \|\| y + 1 == gh` **on world maps too**, so the seam columns count as map edge. **Effect:** on a world map, a below-sea hollow touching the seam is "open sea" to the breach mask (left alone) while civ classifies it as a lake. Accidental-looking (no world argument in the block) | new (block D wrap) |
| F-06 | NEAR | `volcano_kinds::fill_new_pockets` | 4-neighbour, `_gh` unused, x not wrapped, bits key, 1-ULP raise: the same no-wrap rule as F-04 | new |
| F-07 | SEPARATE | `hypsometry::spill_pour_and_basin_weight` | Wraps; returns a pour level and a basin weight, not a filled surface | — |
| F-08 | SEPARATE | `belt::dissect::Router::route` | f64; ties by push count (FIFO); re-floods every step (the R3 hot spot) | — |
| F-09 | SEPARATE | `belt::structure::graded_fill` | f64, grade-sloped fill (`FILL_EPS_M`) | — |
| F-10 | SEPARATE | `colour_paint::fill::pour_point` | UI tool: `HeapCell` by `total_cmp` then index, stops at the pour point (`POUR_EPS = 1e-5`) | — |
| F-11 | NEAR (deliberate on both sides) | `civ::build_water_bodies` (JS `MinHeap`, raise `cur + 1e-6`, stored as f32) ; F-01 (1-ULP / ε raise, index ties) | Both fill the same final field. Lakes are drawn from the first; rivers are routed and carved on the second, and the carve's own kept lakes are the second's depressions (`generate_terrain_inner` hands `carve_channel_network` the routing surface as `lake_surface`, Ruling BD). A flat basin can therefore get a lake outline and a river path that disagree by a raise. Each side is documented: JS golden for the first, `DECISIONS.md` §7f for the second. **Question for Fable:** must the two agree, and if so which raise wins (pipeline note, `pipeline_dataflow.md` "Notes")? | — |
| F-12 | SEPARATE | `landmark::drainage_basins` | **Not a flood.** A memoised walk down `recv` to an outlet with along-path km (wrap-aware `step_km`). Census misfiled | — (census correction) |
| F-13 | SEPARATE | `trade::RoadComponents` (union-find), `label_land_components`, `build_landmass_quality` (8-neighbour), `water_body_topology` (wrap by `%`), the urban graph traversals | Components on different data and connectivity (census civ F4) | — |
| F-14 | NEAR (deliberate restatement) | `edifice_pits::dry_active_craters`' pool level ; `civ::build_water_bodies` | A second classifier on purpose: terrain cannot call civ, so its doc restates *"`build_water_bodies`' rule, without its `1e-6` flat-fill step"*. `CLASSIFIER_LAKE_DEPTH` is pinned to `civ::LAKE_DEPTH` by `tests/civ_it/dry_active_craters.rs`. **Difference beyond the doc:** it seeds the ocean as below-sea cells connected to the edge rows (and to the edge columns on flat maps). `build_water_bodies` on a world takes the **largest** below-sea component (Ruling T), which need not touch the top or bottom rows. **Effect:** on such a world, the dry-crater pool level is computed against an unseeded ocean, so the floor a crater is raised to can differ from what the classifier then pools. Accidental-looking (the doc describes the flat-map rule) | new |

### 2.4 H1: heaps, step cost, searches (H)

| Id | Class | Members | Evidence | Step |
|---|---|---|---|---|
| H-01 | TRUE (NaN-free) | `erosion::MinHeap` (moving hole, `(f32,i32)`, `debug_assert!` no NaN) ; `civ::DijkstraHeap` (f64) ; `urban::astar` `push`/`pop` (f64 pairs) | Sift-up stops at `parent <= child`; sift-down takes the right child only if strictly smaller, and moves only if smaller than the sinking element. Checked case by case: equal to the swap form for every NaN-free input. **Guards that keep NaN out:** `road_dijkstra_multi` pushes only under `nd < dist[j]`, `astar` only under `c < g0[ni]`, and erosion asserts. f32 against f64 priority is carried by the generic | H1 |
| H-02 | NEAR | `erosion::MinHeap` ; `civ::MinHeap` (f32, `build_water_bodies`) | `wb_visit` pushes `filled[j]` with **no NaN guard** (`(filled[j] as f64) <= cur` is false for NaN, so the NaN stays and is pushed). With a NaN last element, erosion's `pop` sinks it to a leaf (`e[c].0 >= NaN` is false), while the swap form stops at once (`p[l] < NaN` is false). **Effect:** pop order and lake shapes differ only when the height field holds a NaN. Under H1's moved `debug_assert` it panics in debug builds. Accidental (no guard; NaN-freeness of `field` is not proven by construction: `clamp` passes NaN) | H1 |
| H-03 | TRUE | Step cost `(diag ? SQRT_2 : 1) * 0.5 * (a + b)`: `road_dijkstra_multi` (`a,b = cost[i], cost[j]`), `city_states::spheres` (same), `way_merge::step(ci, cj, diag)` (pre-scaled values), `sea_lanes::search` (`base * 0.5 * (mult(gi) + mult(gj))`, `base` = SQRT_2 or 1), `urban::astar` (`dl * 0.5 * (cost[i] + cost[ni])`) | Same expression and evaluation order, `((d * 0.5) * (a + b))`. Only the source of `a, b` differs. `way_merge::step` already is the shared helper on values | H1 (signature, section 4) |
| H-04 | TRUE | `way_merge::path_cost(cost, path, rw, world)` ; `way_join::path_cost(cost, rw, cells)` | Same step expression. The diagonal test differs only for non-adjacent cells: `way_join` maps any `dx > 1` to 1 whatever `world`, while `way_merge::is_diag` folds `dx` only on worlds. Every caller passes a routed (8-connected) path (`way_join` 523/536/585/603/617/927, `way_merge` 329/429/894, `way_census`). `Iterator::sum` against an `acc = 0.0` loop can differ only for an empty path (±0) | new |
| H-05 | SEPARATE | `way_merge::search` ; `sea_lanes::search` (shares `Key`, `Window`) ; `city_states::spheres` ; `trade::dijkstra` (O(n²) on a graph) ; `urban::setback::bridge_roads` (street graph, f64 bits key) | Different cost models (reuse factor; `mult` with REUSE/THREAD), multi-source labels, and graph rather than grid search (design §5.2 keeps them) | — |

### 2.5 M1: FNV and hashes (M)

Command: `grep -rnE "0xcbf2_?9ce4_?8422_?2325|0x811c_?9dc5|14695981039346656037|2166136261" --include=*.rs crates | grep -v "/tests/\|/examples/\|tests\.rs\|_tests\.rs"`
→ 48 lines in 32 files (`evidence/fnv_basis_sites.txt`; the same 48 with `-i`), each with its enclosing function in
`fnv_sites_context.txt`. **Caveat on that file's `[TEST MOD]` tag:** it marks every hit after the first
`#[cfg(test)] mod x {` in the file, which is wrong in `lib.rs`: `drawn_water_digest` is a production `#[func]`, as
§4.7 already corrected. The table below classes each site by reading it, not by the tag.

| Id | Class | Members | Evidence | Step |
|---|---|---|---|---|
| M-01 | TRUE (the fold) | Byte-wise 64-bit fold `h = (h ^ b) * 0x100000001b3` from `0xcbf29ce484222325` at the sites in the next table | The same fold. What differs is each site's **framing** (what is fed, in what order, with what prefix), which stays at the site | M1 |
| M-02 | NEAR (deliberate) | `landmark::landmark_seed` ; the fold | **Not FNV-1a:** it folds four `u64` words, and after each `^ v; * P` applies murmur3's fmix64 (`^ >>33; * 0xff51afd7ed558ccd; ^ >>33`). It feeds landmark generation. Its doc: *"A plain 64-bit mixer … a stable starting point for a later stream"*. §4.7's "merge if the fold is byte-wise" condition fails, so it stays | M1 (correction) |
| M-03 | NEAR (deliberate) | `asset_store::content_hash` ; the fold | **Not FNV:** a multiply-xorshift with `K = 0x9E3779B97F4A7C15`, 8-byte LE words and `^ >>29`, seeded `basis ^ (w<<32 \| h)`, final `^ >>32`. **Persisted** (picture file names). The review's "`fnv1a64_from` must reproduce the seeded basis" misreads it: no FNV core is inside | M1 (correction) |
| M-04 | NEAR (deliberate) | `knowledge::gate::fnv(seed, b)` | Basis `^ seed * 0x9e3779b97f4a7c15`; its comment: "nothing is persisted" | — (stays) |
| M-05 | TRUE | `urban::rng::fnv1a` (u32 over UTF-16 units) ; `io::atlas::fnv1a32_hex` (same, `{:x}`) | Same 32-bit fold over `encode_utf16()`. Urban's feeds generation; the atlas key is persisted. Different crates with no shared edge | — (stays) |
| M-06 | NEAR (deliberate) | `assets::raster::item_hash` | FNV-1a 32 constants over **every 7th byte** of a 32-px thumbnail, `"{hex}-{w}x{h}"`; its doc: the reference's `itemHash` constants "ported verbatim" | — (stays) |
| M-07 | SEPARATE | `lod_worker` `SnapshotInputs::fingerprint` / `Digest::word` | Word-wise; its own doc says it is a different function. Persisted inside the producer string | — (stays) |

Framing per M-01 site (what a merged `fnv1a64_from` must be fed, unchanged):

| Site | Feeds | Order, prefix | Use (traced) |
|---|---|---|---|
| `town_freeze::fnv1a64` | bytes | as given | **persisted**: `entities/town_layouts.json` fingerprint |
| `asset_bridge::fnv1a64` | bytes | as given | asset ids |
| `asset_store::fnv` | index text bytes; then `fingerprint` continues with `(h ^ weak_sig) * P` per picture (a word step, kept at the site) | text, then pictures in store order | in-process sync check |
| `undo_group_bridge::{fnv1a, fnv1a_from, field_digest}` | bytes; `field_digest`: `len as u64` LE prefix, then each f32's LE bits | length first | undo group identity (in-process) |
| `landmark::refined_view::Fnv` | `u64` LE bytes, `f64`/`f32` bit patterns LE | `gw, gh, world, cell_km, mpu, crop.x0, …` | cache key |
| `name_style::NameStyle::id` | CSV bytes of `export_style` | as given | **persisted**: `style:<id>` keys a saved world uses (`register_style_under` exists because older ids differ) |
| `raised_kinds::pool_pilgrimage` | `religion_label` bytes | as given | feeds generation (group key) |
| `bank_site::bank_sites_offer` (`eat`) | `u64` LE bytes: seed, gw, gh, km bits, sea bits, every 61st field cell's bits | fixed | cache key |
| `lib.rs` `drawn_water_digest` (`#[func]`) | classification bytes | as given | diagnostic string probes compare |
| `lod_bridge::appearance_fingerprint` | JSON bytes of `TerrainAppearance`, then tag bytes `0xB1` (lake_balance), `0xB2` (inflow fill) | JSON, then tags | **persisted**: inside `tile_producer_id`, which a stored pyramid carries verbatim (`lod_worker` `producer = "{tile_producer_id};in=…"`). Returns `0` when JSON fails |
| `region_edit::path_digest` | `boxed` byte, `path_r` bits LE, every point's bits LE | fixed | edit digest (`region_edit_bridge`) |
| `io::project::lod_source_key` | `gw, gh` u64 LE, `seed` i64 LE, sea bits, every height LE | fixed | **persisted** (§4.7 "stays"; no dep on `cartalith-rng`) |
| `knowledge::{embed::text_hash, eval::hash}`, `vault::{backlinks::token_bits, provider::content_hash}`, `engine::gpu_divergence_bench::hash_bits` | bytes; `eval::hash` adds a `0` byte after each path and text | as given | index or content keys; bench |
| harness and bench copies: `device_stage_bench`, `fh_r2_baseline::Fnv`, `gate_world::fnv`, `lod_tile_bench::fnv`, `town_river_census` (two) | bytes | — | digests that gates compare: must stay bit-identical |

`DefaultHasher` sites (design §4.5) were not re-traced; the design's "no write to a document found" stands as a
grep, not a proof.

### 2.6 Noise (N), distance transforms (D)

| Id | Class | Members | Discriminating fact |
|---|---|---|---|
| N-01 | SEPARATE | `cartalith_noise::{vnoise, fbm, ridged, …}` and periodic `p*` | The JS-golden primitives everything below calls |
| N-02 | SEPARATE | `sculpt_fbm`/`sculpt_ridged` (`octave_seed`, its doc: "Deliberately not `cartalith_noise::fbm`"), `foreland::planet_noise` (`pvnoise` in km), `belt::structure::{wander_noise, turn_noise}`, `orogen::gully_noise` (`gpu_hash`), `amplify` (km octaves), `volcano_look::zoom_fbm` (`vnoise`, rotated octaves, seed + 131·o) | The shared primitive with its own octave, seed or coordinate scheme |
| N-03 | SEPARATE | `gpu_hash`, `gpu_vnoise`, `gpu_fbm`, … ; the JS-golden set | Different values by design (a GPU-safe integer hash); the CPU twin of WGSL |
| N-04 | SEPARATE | `hydrology::rough` roughness (`mix`, salt `"RughRout"`) | Own mixer, §7p |
| N-05 | NEAR (deliberate) | `colour_paint::material::{hash2, value_noise, fbm}` ; `cartalith_noise::vnoise`/`fbm` | Its own SplitMix hash and value noise: the same idea implemented again. Free, a UI paint texture. No comment says why not `cartalith_noise`; `cartalith-spatial`'s `Cargo.toml` has no `cartalith-noise` dependency. Confirm-keep |
| D-01 | NEAR (deliberate) | `cartalith_terrain::build_age_field` chamfer (diagonal `1.4142`, golden-pinned) ; `infer::chamfer_dist` (`SQRT_2`) | A truncated constant, parity-bound (design §4.1 F4) |
| D-02 | NEAR | `infer::chamfer_dist` (no wrap) ; `geology::labelled_boundary_distance` (wraps) | Seam handling; already RX-07 |
| D-03 | SEPARATE | `civ::jfa_dist`/`build_coast_sdf` (exact Euclid, JFA), `landmark::natural_kinds::chamfer_km`, `raised_kinds::chamfer` (carries labels), `sea_lanes::land_distance` (BFS, u16), `urban::site::chamfer` (f64), `urban::wallhug::chamfer_grid` (u32), `belt::dissect::nearest_free`, `structure::flank::geodesic` (Dijkstra) | Different metric, type or output |
| D-04 | SEPARATE | `assign_plates` JFA (GPU kernel) ; `gpu::brute_force_nearest_plate` | The oracle of the GPU path |

### 2.7 S1: shell (S)

| Id | Class | Members | Evidence | Step |
|---|---|---|---|---|
| S-01 | TRUE | `_ignore_mouse` ×3 (browse_dialog, open_project_dialog, phone_project_picker), `_pad` ×2, `_popup_full` ×2, `_overwrite_guard` ×2, `_field_h` ×2, `category_expander` ×2, `_gather_menu_buttons` ×2, `_engine_busy` ×2 (`viewport_host._engine_readable` and `app._engine_busy_for_history` return different things: not members), `_write_layers` = `_apply_layer_stack`, `_ramp_metres` ×2 | Diffed **with** signatures (`evidence/s1_shell_diffs.txt`): equal except one blank line and the one renamed function. Free identifiers resolve to the same types: `bridge: EngineBridge` and `app: DccApp` in `RightDock` and the `Workspace` base; `_host: DccApp` in both `AcceptDialog`s; `min_size` and `popup` are `Window`'s; `DccTheme` and `DccWidgets` are statics | S1 |
| S-02 | NEAR (each pair is TRUE inside itself) | `_fmt_thousands` ×2 (float, decimals), `_thousands` (roster, place_search: `absi` then sign), `_thousands`/`_grouped` (export_dialog, view3d_gate: `while len > 3` on `str(n)`) | Each pair is identical; all use ASCII space. **Between pairs:** the `str(n)` form prints `-123456` as `- 123 456`, while the `absi` form prints `-123 456` (negative numbers whose digit count is a multiple of 3). Callers of the `str(n)` form were not checked for negative input | FX-13, not S1 |
| S-03 | NEAR | `command_index.gd::_walk_popup` ; `shortcuts_dialog.gd::_walk_popup` ; `phone_menu.gd` walker (not opened) | Pre-descent rule: `command_index` skips blank-text and separator items **before** checking for a submenu, so it never descends into a blank-titled submenu. `shortcuts_dialog` descends into every submenu and also records an accelerator on a submenu item itself. **Effect:** one walker with one descent rule changes one surface's list | S1 |
| S-04 | NEAR | `city_viewer_window.gd::_fit_box` ; `right_dock.gd::_plan_fit_box` | Same ring, buildings, streets and site order and the same 8 % pad. The dock copy has **no `fit_with_water` step**. **Effect:** a town whose river lies outside its built mass shows the river in the viewer, not in the dock thumbnail (census F14). Its comment says it follows `_fit_box` "in order and for its reasons" | — |
| S-05 | NEAR | WCAG luminance, threshold `0.03928`: `map_overlay.gd::_lin` (→ `rel_luminance`, `contrast_ratio`), `markdown_highlighter.gd::_luminance`, plus `tools/town_save_drive.gd`, `tools/ui_defects_1212_drive.gd` ; sRGB EOTF `0.04045`: `overlay_adjust.gd`, Rust `render::srgb_eotf` | They differ only for `v` in (0.03928, 0.04045], where the linear and power arms differ by about 1e-6. Inputs are float `Color` channels. FX-15c names only `markdown_highlighter` | FX-15c |

### 2.8 Other families (O)

| Id | Class | Members | Evidence | Step |
|---|---|---|---|---|
| O-01 | SEPARATE | `compute_civilisation`'s three `consolidate(&topology, &settlements, …)` calls (`ways0`; `ways`; inside `remap_after_recovery`) | **Writers between them:** after `ways0`, `settlements.extend(junction hamlets)` and `settlements.extend(villages)`; the third runs on the recovery-reindexed `settlements` and the remapped `topology`. **Purposes:** `ways0` is the base network that junction founding reads; `ways` is the kept network that the village connectors route against; the third rebuilds after recovery dropped entries. **Code fact, by the reads opened (for the owner, not a merge):** `consolidate_ways` reads `places` only at topology edge ends (`e.a`, `e.b`, `w.a_idx`, `w.b_idx`, `places.get(e.a/e.b)`); `n = places.len()` is used only to skip ends `>= n`. `name_and_populate_settlements_with_rng` maps placements 1:1, so every edge end lies in the prefix that the appends leave unchanged. Between the two calls nothing writes `topology`, `ws.field` or `wb.classification` (only `settlements.extend`, and `roads` borrows the edges read-only). Its `HashMap`/`HashSet` are lookups only (review §2). So today `ways` equals `ways0` value for value. The additive network round the larger places comes from `civ_junction_settlements` and `civ_seed_villages_on_rivers` and the connector passes after `ways`, not from the second `consolidate`. Ruling LC item 15 keeps both calls | FX-05 (withdrawn), T7, T2 |
| O-02 | SEPARATE | Civ placement passes: initial (`find_settlement_seeds` → `place_settlements_on_rivers`) ; junction hamlets (`junction::civ_junction_settlements` on `ways0`, own stream `JUNCTION_STREAM_SEED ^ n`) ; villages (`civ_seed_villages_on_rivers` on `roads` and rivers) | Different data. They share one spacing rule, `suppression_radius_cells(VILLAGE_SPACING_KM, …)` (`junction.rs`, `lib.rs`), which is already one helper | T7, T2 |
| O-03 | SEPARATE | Repeated calls in `generate_terrain_inner` (`evidence/repeat_generate_terrain_inner.txt`): `compute_flow_with` ×5, `routing_view_with` ×5 (except the S16/S18 pair: O-11), `stream_power` ×3, `compute_temperature` / `simulate_weather_with` / correctors / currents ×2, `refresh_climate` ×2 (last evolve cycle against the tail: `sediment_fill`, `tidal_flats` and the reference clamp may write `field` between them; with those off and the clamp a no-op, the tail recomputes the same climate), `rebound` and `recompute_resistance_after_erosion` ×2 ; exclusive branches: `glacial` ×2 (S19e only if `rock.on`, S20 otherwise), `coastal` ×2 (`carve_rivers` against `!carve_rivers`), `solve_sea` ×2 (`early_sea` old-top field against the final field) | `field` is written between each pair (stage trace S16 to S20, `pipeline_dataflow.md`), except as noted | T8 |
| O-04 | NEAR (deliberate) | S19h refresh (discharge on the old rain, then weather) ; `refresh_climate` (weather, then discharge on the new rain) | `DECISIONS.md` §7p; `refresh_climate`'s doc. Different `flow_discharge` / `rainfall` pair on the same surface | RX-01 |
| O-05 | TRUE | `world_structure_derived` ; `apply_world_structure_derivation` (three formulas) | Token-identical (review §2); only the gates are opposite | M1 |
| O-06 | SEPARATE | `apply_world_structure_sea_level` (2000-bin), exact quantile, `world_sea_level_without` (CB-4b), `belt::sea_of`, `sea_for_scale` | Different fields and questions (design §4.1 F12) | — |
| O-07 | TRUE | `trace_river_polylines(stream_order, channels.recv, gw, gh, 1)` at the S19g carve, `map_river_network`, `lib.rs` ~2988, `sample_bridge` ~2462, `geojson_bridge` | Same stored inputs: nothing rewrites `stream_order` or `channels` after S19g (`pipeline_dataflow.md` S20 "Not rewritten"). The same polylines are recomputed; an R3 cache candidate, not R2 | new (R3) |
| O-08 | SEPARATE | Generation's river network ; `civ::fresh_river_network_with` (only when `civ.map_rivers` is off) | Re-routes the final field (after S20 to S24) against the S19g network | — |
| O-09 | NEAR | "What is the ocean": `build_water_bodies` (flat: boundary-touching components; world: the largest, Ruling T) ; hydrology (x edges seeded only on flat maps) ; `dry_active_craters` (x edges only on flat maps) ; S22 open sea (x edges seeded on worlds too, F-05) | S22 is the outlier. See F-05 | new |
| O-10 | TRUE | `um_site_kind_radius_cells(gw, map_width_km)` ×2 and `recovery_phase_of(opts)` ×2 in `compute_civilisation` | Pure functions of unchanged arguments, computed twice (`evidence/repeat_compute_civilisation.txt`) | — (trivial) |
| O-11 | TRUE | `routing_view_with(&field, …)` at S16 (priming drainage) ; at S18 (pre-carve discharge, only when `!carve_rivers` or `force_precarve_flow`) | Same arguments on the same `field`: S17 (priming climate) writes `temperature` and `rainfall` only. The routing surface is built twice on those worlds (the app and parity both carve, so neither reaches S18) | T8 (or R3) |
| O-12 | SEPARATE | `timeline::civ_assign_tid` ×2 in `compute_civilisation` | One call over `settlements`, one over `ways`, sharing the counter `next_tid` | — |

---

## 3. Near-duplicates: briefs for Fable (OG-11)

Each says what differs, the output effect, the callers, and the history found. The `git log -S` hits are
path-limited to `cartalith-native/crates`.

### 3A. Real questions: a difference reaches output, or a planned step would merge it

1. **L-05 Atlas without forced lakes.** `AtlasFields::build` passes `forced = None` to
   `water_bodies_floored_balanced`, while `compute_civilisation` gets `WorldGen::forced_lakes` on recompute. The
   atlas's doc claims the same arguments. Effect: on a world with forced lakes, the atlas biome and civ inputs see
   land under forced lakes. Callers: the atlas build in `export_raster`. History: the comment came with
   `6f36b146` (lake floor); Ruling BO is the forced-lake ruling. No ruling exempts the atlas.
2. **L-06 Paint gate after project open.** `loaded_water_mask` passes `forced = None`. The gate after generate
   reads `CivData::water_bodies` (forced included), and `erode_bridge::apply_force_lake` refreshes it with the
   mask. Effect: after opening a project with forced lakes, paint lands on them. Callers: `project_open`'s two
   `PaintEditor::new` sites. `project_open` restores the mask (`merge_forced_lakes`) **before** it builds the
   paint editor, so the mask was available and not passed. The only later writers of the paint mask are
   `erode_bridge`'s force-lake op and `set_sea_level_live` (`set_water_mask`). History: introduced in `0bba2f97`;
   *"no mask, as before"*.
3. **L-07 Biome edge band without maar lakes.** `grid_biome_boundary_dist(…, keep = None)` against the map's
   `keep = volcano table`. Effect: a restored maar lake gets no water-edge band. Callers: `RenderCtx`'s band
   builders (two). History: the band leg is `586718b0`, and the maar exemption is `1153bbee` (Ruling DJ item 2).
4. **L-13 Lake labels split at the seam.** `lake_features_styled` and `label_bridge::line::lake_cells` do not wrap
   x, while the classification does. Effect: two names and two label lines for one seam-straddling lake on world
   maps. Callers: civ lake naming, label lines. No comment or ruling. History: `842bab90` (styled naming),
   `7e15203e` (lake label lines along the long axis).
5. **L-18 Three shore bilinears.** The shader (f32 texel fetch, mix of mixes), the CPU `shore_cover` (f64 on the
   stored f32 field) and the tile `is_lake_pixel` (f64, product-weight grouping, depth recomputed in f64). Effect:
   pixels within rounding of the zero contour can differ between base map, tiles and export. The docs claim
   exact agreement. History: the shader is RV-4 (`ea7c6d46`); `is_lake_pixel` is LOD-D1 (`f6d1bd58`).
6. **F-04, F-05, F-06 Late floods ignore the world seam.** `fill_edifice_flank_pits`, `breach_belt_pits`, S22's
   open-sea flood (which also seeds the seam columns as map edge) and `fill_new_pockets` have no x wrap, while
   `dry_active_craters`, `flood4`, `lake_pools`, `apply_lake_area_floor` and `build_water_bodies` wrap. Effect:
   pits, hollows and open sea at the seam are judged against a false edge on world maps. History:
   `a0d0d1af` (flank-pit fill introduced), `21874074` (shipped, Ruling CO), `b9e2db42` (capped breach),
   `782ec8c7` (S22 open-sea flood, Ruling CU item 1), `5cfa2997` (`fill_new_pockets`, VA-6). No seam comment.
7. **F-11 Lake raise against routing raise.** `build_water_bodies` raises by `1e-6` (f64, stored f32) with JS heap
   ties. The routing surface raises by 1 ULP or ε with index ties. Effect: lake outlines and river paths come
   from two different fills of the same field. Both sides are documented (JS golden; `DECISIONS.md` §7f). The
   question is whether they must agree.
8. **H-02 NaN in the water-body heap.** `wb_visit` pushes an unguarded `filled[j]`. Effect: only on a NaN height,
   but H1's moved `debug_assert` would turn that into a panic in debug builds, and in release the pop order
   changes. Decide: a guard at `wb_visit`, or an accepted precondition (field NaN-free) asserted at
   `build_water_bodies`' entry.
9. **S-03 Menu walkers.** `command_index` never descends into a blank-titled submenu and skips separators first;
   `shortcuts_dialog` descends always and records accelerators on submenu items. Effect: S1's "one walker"
   changes one list unless the walker lets each surface veto descent.
10. **S-04 `_plan_fit_box` without the water step.** Visible: the dock thumbnail crops the river that the viewer
    shows. History: `3400b315`.
11. **S-05 Luminance threshold.** `0.03928` (WCAG 2.0 text) in `map_overlay._lin` and `markdown_highlighter`,
    against `0.04045` (IEC) in `overlay_adjust` and Rust. Effect: at most about 1e-6 in a contrast ratio, for
    channel values in (0.03928, 0.04045].
12. **S-02 Thousands helpers.** The `str(n)` form misgroups negatives (`- 123 456`). This goes with FX-13
    (U+202F), which replaces all of them.
13. **L-14 Lake counters.** Seam handling and classification differ between harness counters. This decides what
    "lake counts" means for Q-2 and C-2 (section 4).
14. **F-14 The dry-crater pool level's ocean.** `dry_active_craters` seeds the ocean from the edge rows, but a world's
    ocean is the largest below-sea component (Ruling T). Effect: on a world whose ocean misses the top and bottom
    rows, the crater floor is set against a different pool level from the one the classifier uses. The
    restatement itself is deliberate (terrain cannot call civ). History: Ruling CX item 6.
15. **X-08 (FU-01)** is already a planned R1.5 fix; listed for completeness.

For 3A items 1, 2, 9, 11, 12 and 13, no introducing commit was searched beyond the ones named.

### 3B. Documented differences nothing proposes to merge (confirm-keep, one line each)

- L-08 the GT-export gate's bare classification (test coverage only; see section 4).
- L-19 `legacy_build_water_bodies`: a frozen oracle by its doc.
- L-20 `civ_lake_flooded`: the reference's `_civLakeFlooded` (`fill > h`, 8-neighbour, no wrap) against the drawn
  shore's `fill - LAKE_DEPTH > h`; JS golden.
- X-09 `erosion::passes::bilin`: the JS form's four-weight sum.
- X-10 `planet_window::bilinear`: differs from `bil_c` only beside an inf or NaN cell.
- X-11 `analysis::box_h`/`box_v`: count-normalised edges, analysis overlays.
- M-02 `landmark_seed`, M-03 `asset_store::content_hash`, M-04 `gate::fnv`, M-06 `item_hash`: other functions
  that share FNV's basis or constants.
- N-05 the paint material's own value noise.
- D-01 `build_age_field`'s `1.4142` (golden-pinned). D-02 `chamfer_dist`'s missing wrap (already RX-07).
- O-04 the two climate refresh orders (§7p; RX-01 adds the closing refresh).
- O-09 is the same question as F-05.

---

## 4. Plan corrections

Each names the step and the exact change.

1. **X1** (`REFACTOR_PLAN.md` §3.5; design §4.3):
   - add `render::sample_arr` = `climate::sample_arr` = `terrain::bil_c(wrap=false)` (X-05);
   - add the three `slope_at` copies (X-06; this reverses design §6.3's "not merged");
   - optionally add `blur_once` = `smooth_orogeny`'s pair (X-07);
   - for `box_h` and `box_v`, add `assert_eq!(src.len(), w*h)` and `assert_eq!(dst.len(), w*h)` at render's callers
     (`blur_once`, `smooth_sea_h`) before the merge (X-03);
2. **X1, Q-6, GT-func.** `town_frozen_count` is reached (`_resavefix_probe.gd` line 112 calls
   `g.town_frozen_count()`). Delete **13**, not 14, or rewrite that probe step first. GT-func's gate "differs by
   exactly the 14 deleted names" becomes 13.
3. **H1** (design §5.2): define the step-cost helper on values, `road_step_cost(a: f64, b: f64, diag: bool) -> f64`,
   not `(cost: &[f32], i, j, diag)`. Then `road_dijkstra_multi`, `spheres`, `way_merge::step` (which already
   is this function) and `sea_lanes::search` all call it as identity (H-03). If it lives in `cartalith-jsmath` beside
   `JsMinHeap`, urban's `astar` can call it too. The review refuted it only because urban cannot call civ.
   **H1 is identity only for NaN-free heights:** settle H-02 first (Fable/owner), and state in the H1 brief that
   `build_water_bodies` has no NaN guard.
4. **M1 §4.7:**
   - `landmark_seed`: "stays" (not FNV; M-02), not "merge if".
   - `asset_store`: only `fnv` merges; `content_hash` is not FNV and stays whole. Delete the review's
     seeded-basis note (M-03).
   - `lod_bridge::appearance_fingerprint`: change "cache key" to **persisted** (inside `tile_producer_id`, stored
     with a project's pyramid). It needs a fixed-input test at today's value, like `town_freeze`.
   - `name_style::id`: "may be persisted" becomes **persisted** (`style:<id>` keys in saved worlds). It needs a
     fixed-input test.
   - `asset_store::fingerprint` continues the FNV state with `(h ^ weak_sig) * P` word steps. Keep that at the
     site.
5. **T2-a** (water wrapper): moving `water_bodies_at` with `water_bodies_floored_balanced` is identity (L-01). Do
   **not** fold L-05, L-06 or L-07 into it: each changes output, so each is a block-D world-mover after OG-11.
6. **FX-05 / T7 / T2:** keep all three `consolidate` calls (Ruling LC item 15). Add O-01's code fact to the T7 and
   T2 briefs, so a mover does not re-derive the merge.
7. **S1:**
   - the menu-walker merge must keep each surface's pre-descent rule (a visitor that can veto descent), or it is
     not identity (S-03);
   - `_fit_box` and `_plan_fit_box` are not exact, so S1 leaves them (S-04);
   - the three thousands pairs belong to FX-13, not S1 (S-02), as the plan already says for the separator.
8. **FX-15c:** add `map_overlay.gd::_lin` (and so `rel_luminance` and `contrast_ratio`) to the float sweep beside
   `markdown_highlighter`. The two `tools/` drives use 0.03928 as well (S-05).
9. **Q-2 and C-2** ("lake counts before and after"): name the counter. Use 4-connected components with world wrap
   (`peak_refit_harness::lake_components`) over the drawn classification (`water_bodies_at` with the world's
   forced lakes, maar table and balance), and report cells as well as bodies. Do not use bare
   `build_water_bodies` (`integrated_drainage::lake_cells`) or the no-wrap `gf9_karst_carve::lake_bodies` (L-14).
10. **Block D wrap fixes** (RX-07, RX-08): put F-04, F-05, F-06, F-14 and L-13 to Fable under OG-11 as candidate
    wrap or ocean-rule fixes. They are not in the plan.
11. **GT-export** (R2-0): `export_digest::with_ctx` classifies with bare `build_water_bodies`, so the gate does not
    cover the floor, balance or maar path of the live export (L-08). Either record that limit in the gate's doc,
    or switch the gate to `water_bodies_floored_balanced` (a test-only change, re-recorded once in RR).
12. **T8 or R3:** on worlds with `!carve_rivers`, S16 and S18 build the same routing surface twice (O-11). Note it
    in T8's stage split, so that R3 can reuse the surface; that reuse is identity.

---

## 5. Dead code (FU-06, Q-6): reached or not

Search, per name: `.gd`, `.tscn`, `.tres`, `.json`, `.py`, `.godot`, `.cfg`, `.gdshader` under `godot-project`
and `tools` and the assistant catalogue (`docs/evidence/assistant-actions-ac0-2026-10-31`); quoted forms
(`"name"`) anywhere; Rust tokens in `crates` (tests and examples included). No `#[func(rename` exists in the
workspace.

**Dynamic dispatch:** name-built calls in the shell (`evidence/dyn_names_shell.txt`) are:
- `Callable(self, "build_" + key)` in `context_modules.gd`;
- `callv(op, …)` over the literal `COLOUR_PAINT_LAYER_OPS`;
- `has_method(method)` and `callv(method, …)` in `engine_bridge._has`, `menus.gd`, `export_overlay.gd`,
  `civilization_workspace.gd` and `app.gd`, all fed from literal strings.

None of the names below appears quoted anywhere, and none starts with `build_`.

| Symbol | Result |
|---|---|
| `chronos_bridge::timeline_export`, `timeline_imported_counts`, `knowledge_bridge::knowledge_world_input_json`, `lib::asset_pack_colour`, `name_style_bridge::ns_can_undo_rename`, `river_stroke::set_river_deltas`, `set_river_meander`, `rock_detail_bridge::rock_lod_detail` | not reached (definition only) |
| `geojson_bridge::geojson_inspect`, `ops_bridge::arc_label_line_width` | not reached (comment mentions only: `data_manager_window.gd`, `engine_bridge.gd`, `map_overlay.gd`) |
| `lib::route_join_ways` (getter) | not reached by name; the field `route_join_ways` is live (setter probe-only) |
| `llm_stream::is_cancelled`, `is_finished` (`#[func]`s on `LlmStream`) | not reached: no `.gd` hit; Rust hits are `StreamSession`'s and other types' methods |
| `town_layout_bridge::town_frozen_count` | **reached** by `_resavefix_probe.gd` (probe only) |
| `military::WALL_SPECS`, `trade::CIV_SETTLEMENT_ARCHETYPES`, `urban_adapter::um_primary_paths`, `way_join::spliced_share`, `io::atlas::chunk_len`, `spatial::colour_paint::has_emissive`, `gpu::pool::is_enabled`, `hydrology::rough::Roughness::noise_at` | not reached (one code line each: the definition; `grep -rnw` over `crates`, tests included) |
| GDScript (the census's 22): `pin_marker::fan_lifts`, `llm_assistant_window::_entity_fields`, `colour_paint_tool::_simplify`, `dcc_settings::all_roots`, `pressure_mapping_text`, `dcc_widgets::stale_mark`, `llm_profile_switch::selected_id`, `markdown_editor::insert_note_link`, `workspace::_not_built`, `map_overlay::set_selected_label`, `get_overlay_adjust`, `adjust_panel::current_layer`, `busy_overlay::message_tier`, `context_card::in_submenu`, `info_tiles::tile_at`, `pen_link::device_name`, `phone_menu::peek_grab_rect`, `right_dock::note_dirty`, `view3d_quadtree::node_cap`, `busy_overlay::solid_extent`, `busy_overlay::engine_kind`, `view3d_quadtree::patch_triangles` | not reached (other references are `##` comments only; `tile_at` in Rust is an unrelated closure in `cel_toon.rs`) |

Not searched: names built with `%` formatting or `str()` concatenation beyond the `"…" +` prefix scan, and probe
scripts' own dynamic calls beyond the quoted-name check.

---

## 6. What this audit did not do

- No code was run. Every TRUE row rests on reading the bodies and their callers, not on a test world.
- Not opened: `phone_menu.gd`'s walker (S-03); the `DefaultHasher` sites; the journey planner (`jp_*`); the
  civ component floods beyond their adjacency; Chaikin and point-to-segment copies (the design's verdicts stand).
- `STATUS.md` and `OUTSTANDING_WORK.md` were not edited. The brief limits this commit to the report and its
  evidence; the coordinator records the result.
