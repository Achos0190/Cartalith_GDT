# R0 similarity input, lane C: `cartalith-godot` and the small crates (`llm`, `llm-loopback`, `assets`, `vault`, `knowledge`, `trace`)

Tree: `C:/cw/r0` (detached at main `926d06b9`), `cartalith-native/crates/`. Read-only; nothing built, nothing committed.
Purpose: for each family, list every implementation I found and describe the differences. **This file does not judge sameness**; a
later run does. Where I write "same" I mean "I read both and the cited feature matches"; it is not a verdict on mergeability.
Author: Sonnet 5.5 census lane C, 2026-12-21. Companion: `census_godot_small.md`.

How to read the columns.
- **callers**: a measured token count, `grep -rn -w -E '<name>' --include=*.rs . | grep -v -E '^\S+:[0-9]+:\s*//' | grep -v -E 'tests?\.rs|/tests/|_tests\.rs' | wc -l`
  run from `crates/` (workspace-wide, comment lines and test files excluded, **definition lines and inline `#[cfg(test)]` mods included**). So it
  over-counts by the definition and any inline tests, and a common word (`smoothstep`, `fnv1a`, `content_hash`, `sample_arr`, `gauss_blur`) over-counts by homonyms
  and by other crates' own same-named functions. I measured it once per name, not per implementation, so two implementations that share a name share a count ("shared"). "n/m" means not measured.
- **element, precision**: the element type and the arithmetic width I read in the body.
- **tie-break / visit order**: for hashes and blurs this column holds the algorithm's fixed choices (initial value, prime, boundary handling, order of passes).
- **NaN**: what I read the code do; `not read` where I did not look.
- **parity-bound**: `JS golden` = ported from the reference and pinned by a golden or hash; `7p` = behaviour behind a deliberate-change switch;
  `free` = this port's own, no JS to match; `UNVERIFIED` = not established.
- Symbols opened are named in the implementation column; line numbers are at `926d06b9` and drift. A line number marked "~" came from a grep.

---------------------------------------------------------------------------------------------------------------------

## F1. Hash helpers (FNV and relatives)

Counts (shared, same command): `fnv1a64` 6, `fnv1a` 36, `fnv1a_from` 20, `fnv1a32_hex` 6, `content_hash` 35, `weak_sig` 2, `hash_bytes` 13.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `cartalith_godot::asset_bridge::fnv1a64` (451) | shared 6 | bytes, `u64`, offset `0xcbf29ce484222325`, prime `0x100000001b3` | plain FNV-1a, byte at a time | n/a | free (keys) | the reference form of the 64-bit hash |
| `cartalith_godot::asset_store::fnv` (154) | shared with `fnv1a64`'s row (token `fnv`: n/m) | bytes, `u64`, same constants | same | n/a | free | same as `asset_bridge::fnv1a64` as I read it; a separate copy in the same crate |
| `cartalith_godot::undo_group_bridge::fnv1a` / `fnv1a_from` (66 / 61) and `field_digest` | shared 36 / 20 | bytes or `f32` bit patterns, `u64`, same constants | length first for `field_digest`, then FNV-1a over bits | NaN has a bit pattern and hashes as that pattern (not read in detail) | free (undo identity) | has a published-vector test (`fnv1a_matches_the_published_vectors`); `fnv1a_from(h, iter)` takes a running state |
| `lib.rs` inline `feed` closure in the rock/field/contact/regolith digest (~18153) | n/m | 4 interleaved FNV-1a hashes in one closure | byte order of the four fields | not read | free | inline, not a function |
| `sample_bridge.rs` inline hash (~3451) | n/m | FNV-1a over bytes, `u64` | | not read | free | inline |
| `cartalith_godot::{device_stage_bench::fnv + fnv_f32, lod_tile_bench::fnv, export_raster tests fnv}` (61, 72, 36, 3437) | n/m | `u64` FNV-1a | | | free (bench and test only) | three more copies, in bench/test code |
| `cartalith_knowledge::gate::fnv(seed, bytes)` (284) | in the 36/20 shared count: not separable | bytes, `u64`; the seed is folded as `^ seed.wrapping_mul(0x9e3779b97f4a7c15)` | seeded variant | n/a | free | the only FNV here with a seed |
| `cartalith_vault::provider::content_hash(&str) -> String` (559) | shared 35 | text, `u64` FNV-style, returns `{:016x}` | | n/a | free | returns a hex `String` (vault conflict detection); not a `u64` |
| `cartalith_civ::town_freeze::fnv1a64` | shared 6 | `u64` | | | free (`entities/town_layouts.json` fingerprint) | **persisted**: its value is in a save, so changing it breaks `town_layouts.json` |
| `cartalith_civ::name_style` inline (~781) | n/m | `u64` FNV-1a | | | free | inline |
| `cartalith_urban::rng::fnv1a(label) -> u32` (JS parity) | shared 36 | UTF-16 code units, `u32`, `0x811c9dc5` / `0x01000193` | | n/a | JS golden | 32-bit and UTF-16, not bytes |
| `cartalith_io::atlas::fnv1a32_hex(&str) -> String` (73) | shared 6 | UTF-16, `u32`, same constants as urban's, `{:x}` | | n/a | JS golden (`worldKey`) | **persisted** (atlas key); same algorithm as urban's `fnv1a` with a different return type |
| `cartalith_godot::asset_store::content_hash(&DecodedImage)` (98) | shared 35 | 8 bytes per step, multiply-xorshift (`0x9E3779B97F4A7C15`, `^ >>29`), mixes `w` and `h`, final `^ >>32` | | n/a | free | **persisted**: the image file name `<16hex>-<w>x<h>.png` |
| `cartalith_godot::asset_store::weak_sig` | 2 | 64 sampled words, `>>31` | | n/a | free | a cheap change-detection signature, not an identity |
| `cartalith_godot::sample_bridge::hash_bytes(seed, b)` (1631) and `hash_f32` (1689) | shared 13 | `par_chunks(1 MiB)`, `rotate_left(5)` mix | chunk order fixed | | free | parallel; result depends on the chunking |
| `cartalith_godot::lod_worker` `Digest` / `digest()` (198 SLOC) | n/m | multi-field digest of the snapshot | | not read | free | the largest hash-like function |
| `std::hash::DefaultHasher` sites: `bank_site.rs` ×3, `context_pick_bridge::hash_pts` (203), `story_bridge::{hash_debug,hash_pts,hash_usizes,hash_saved_plan}` (117..146), `knowledge_service::hash_world` (54), `civ::urban_adapter` (~4043) | n/m | `u64` from SipHash | order of the `hash` calls | | free | **`DefaultHasher` is not stable across Rust versions**; whether any of these values is persisted I did not establish (UNVERIFIED); `story_bridge` hashes `Debug` output |
| `cartalith_godot::river_meander::mix(u64)`, `sample_bridge::mix(h,w)` (75, 1624) | n/m | SplitMix-style integer mixers | | | free | name collision with the colour `mix` of F3; they are RNG mixers |

Observation (not a verdict): at least five distinct constants/algorithms (FNV-1a 64 over bytes, FNV-1a 32 over UTF-16, multiply-xorshift, SipHash, a seeded FNV) are in use, and three of them feed values that end up in a save or a file name.

## F2. Bilinear and grid samplers

Counts (shared): `bil_c` 24, `sample_arr` 57, `bilin` 14, `bilinear` 25, `sample_bilinear` 2.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `cartalith_terrain::bil_c` (lib.rs ~160) | shared 24 | `&[f32]` read, `f64` arithmetic | lerp the two rows `(top, bot)` then across; clamped coordinates | not read | JS golden (`bilC`) | the reference form |
| `cartalith_climate::bil_c` (lib.rs ~208) and `sample_arr` (~300) | shared | `&[f32]` -> `f64` | same `(top, bot)` form | not read | JS golden | a second copy of the same function in a sibling crate |
| `cartalith_godot::render::sample_arr` (~11010) | shared 57 | `&[f32]` -> `f64` | lerp-then-lerp row form, but the `(1-tx)(1-ty)` grouping differs from terrain's | not read | UNVERIFIED (a re-write for render) | **may differ in the last ulp from `terrain::bil_c`**; not tested by me |
| `cartalith_erosion::passes::bilin` (265) | shared 14 | four-weight sum | weights multiplied out, not lerp-of-lerps | not read | JS golden | a different arithmetic order, so a different float result in principle |
| `cartalith_terrain::planet_window::bilinear` (163) | shared 25 | | clamp is `x0.min(gw-2)` | not read | UNVERIFIED | a different clamp at the right and bottom edge |
| `cartalith_assets::lineart::bilinear` (954) | shared 25 | `f64` field | scipy "nearest" border | not read | free (matches scipy) | border rule is not the grid clamp |
| `cartalith_godot::pack::sample_bilinear` (571) | 2 | RGBA bytes | texel-centre convention `u*w - 0.5`, clamped at 0 | n/a | free | the pixel-centre convention, unlike the cell-corner convention above |
| `cartalith_engine::continuous_lod::sample` (345) | n/m | | texel-centre convention | not read | free | same convention as `pack::sample_bilinear` |
| `cartalith_godot::river_stroke::sample_at` (113) | n/m | 1-D linear | | not read | free | one-dimensional |

Note for the reader: there are at least two **conventions** (cell-corner vs texel-centre), not just several copies. I did not run any of them against each other.

## F3. Blur and box filters

Counts (shared): `gauss_blur` 43, `box_blur` 4, `blur_once` 8, `blur_coarse` 5, `gaussian_blur` 2. `box_h`/`box_v` are private; definitions listed.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `cartalith_terrain::gauss_blur(src, r, w, h, wrap_x)` (lib.rs 780) | shared 43 | `&[f32]` | `r < 1` returns an unmodified copy; `pr = round(r/1.6).max(1)`; three passes of `box_h` then `box_v` | not read | JS golden | the reference Gaussian-as-three-boxes |
| `cartalith_terrain::box_h`/`box_v` (lib.rs 652 / 720) | private | `f32`, running-sum | row then column | not read | JS golden | has `box_h_reference` / `box_v_reference` test twins at ~5821 |
| `cartalith_terrain::analysis::blur` with `box_h`/`box_v` (analysis.rs 124, 72, 101) | n/m | `f32` | one separable pass at `radius.max(0)`; arg named `world` not `wrap_x` | not read | UNVERIFIED | **a second copy of `box_h`/`box_v`** in the same crate, different parameter names |
| `cartalith_godot::render::{box_h, box_v, blur_once}` (3982, 4015, 4057) | `blur_once` shared 8 | `f32` | same shape: `blur_once` = `box_h` then `box_v` at `rad` | not read | UNVERIFIED (a render-side copy) | **a third copy** of `box_h`/`box_v`, in the boundary crate |
| `cartalith_climate::blur_coarse` (lib.rs 314) | shared 5 | `&mut [f32]`, in place | 3-tap box read directly (no running sum), `passes` times, `wrap_x` | not read | JS golden (`blurCoarse`, reference line 5543) | not a running-sum form; row-parallel |
| `cartalith_civ::border_terrain::box_blur` (207) | shared 4 | `f32` in, `f64` summed-area table | `(2r+1)^2` window clamped at the edge, `into_par_iter` | not read | free | a summed-area table, a 2-D window, not separable passes |
| `cartalith_assets::refine::box_blur` (309) | shared 4 | `f64` | one horizontal and one vertical pass, zero outside the field | not read | free | zero padding, `f64` |
| `cartalith_assets::lineart::gaussian_blur` (1057) | shared 2 | `f64` | true Gaussian, radius `int(4*sigma + 0.5)`, `reflect` boundary (scipy) | not read | free (matches scipy) | exact Gaussian kernel |
| `cartalith_gpu::gpu_gauss_blur_grid_cpu` (2954) and `gauss_blur_grid_gpu_with` (3243) | n/m | | the CPU twin of a GPU kernel | not read | principled equivalence (owner memory: GPU judged by equivalence) | a CPU copy kept as the GPU's oracle |
| `cartalith_engine` `plate_base_blur_r`, `rain_upsample` | n/m | | | not read | | named only, not opened |

## F4. Tile caches and stores

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `lod_worker::LodSnapshot::plain_rgba` cache (`Mutex<VecDeque<((i32,i32,i32), Arc<..>)>>`, `PLAIN_TILE_CACHE = 8`) | n/m | RGBA `Vec<u8>` per tile | FIFO of 8 | n/a | free | the only bounded tile cache I found |
| `lod_worker::StoredPyramid` (`BTreeMap<ChunkId, Vec<u8>>` + producer string; `LOD_TILE_PREFIX`) | n/m | PNG bytes | ordered map | n/a | free | seeded from the project's `cartography/tiles/`; tiles are stored, not computed |
| `lod_worker::LodWorker` ready queues (`ReadyTile`, `ReadyInfoTile`, `ReadyRelief`) and the generation counter | n/m | | drop stale generation on landing | n/a | free | three separate queues for three tile kinds |
| `lib.rs::LodCtxCache` (8336) | n/m | `grid_rgb` | keyed by context | n/a | free | a cache of the per-world context |
| `cartalith_io::atlas::AtlasStore` (219) | n/m | PNG per tile; key `fnv1a32_hex` | | n/a | JS golden (the atlas) | persisted tile atlas |
| `cartalith_engine::bake::PyramidTile`; `cartalith_spatial::pyramid::PyramidDims` | n/m | | | | | the pyramid geometry, in two crates |
| `ef9_bridge::Ef9Cache` | n/m | | | | free | continuous-LOD boost cache |
| `info_tile.rs` info views | n/m | RGBA per view | | | free | a third tile family (info views) |
| `asset_store::LibraryStore` (disk, content-hash keyed `img/<16hex>-<w>x<h>.png`) | n/m | PNG | | | free | on-disk, atomic |
| `cartalith_knowledge::embed::VectorCache` | n/m | vectors | | | free | a cache of a different kind |
| `bake_bridge::AtlasStatus`; `world_art`; `story_bridge::{JourneyPlanCache, JpRiverCache}`; `city_state_bridge::SphereCache`; `sample_bridge::WildlifeCache` | n/m | | | | free | memo caches |
| `WorldGen` `RefCell<Option<(String, Arc<..>)>>` caches: `river_*`, `bank_index`, `town_water`, `setback`, `valley_shade`, `drawn_water`, `prewarm_*` | n/m | 32 `RefCell`s in the struct | each keyed by a string fingerprint | | free | **one idiom copied about thirty times**, no shared cache type |

I did not read the bodies of these; I list them so a later run can compare keying and invalidation.

## F5. JSON document stores (`annotations/`, `entities/`, `history/`, `library/`, `drafts/`)

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `project_bridge.rs` `SettlementsDoc` (~320), `FactionsDoc`, `WaysDoc`, `ConflictsDoc`, `ReligionsDoc`, `BeliefDoc`, `JourneysDoc`, `ProvincesDoc`, `ContinentsDoc`, `TimelineDoc`, `LabelsDoc`, `IconsDoc`, `AppearanceDoc`, `LandmarksDoc`, `RegionsDoc`, `PaintDoc`, `SculptDoc`, `TravelDoc` (about 21 serde structs) | n/m | serde, `f64` JSON numbers | field order per struct | not read: how a NaN serialises | free (the port's own save) | the boundary crate owns the schema; civ has 0 serde derives |
| `poi_bridge::PoisDoc`, `name_style_bridge::NameStylesDoc`, `StyleDoc`, `town_layout_bridge` | n/m | serde | | not read | free | the same shape as the `project_bridge` docs but defined beside their own bridge |
| `cartalith_spatial::colour_paint::ColourPaintDoc` (~256) | n/m | serde, kilometres | | not read | free | defined in `spatial`, not in the boundary: the one document with its schema in an engine crate |
| `cartalith_vault::timelines::EventsDoc` (~942) | n/m | serde | | not read | free | vault timelines are a separate document from `history/timeline.json` |
| `cartalith_assets::{AssetDB, LibraryFile}`; `asset_store::LibraryStore` index | n/m | serde | | not read | free | per-device, not in the project |
| `geojson_bridge::GeoJsonDoc` | n/m | | | | free | export format |
| `cartalith_io::project::DOCUMENT_SLOTS` | n/m | the slot list | | | free | the authority; `project_bridge::ENGINE_OWNED_SLOTS` is a second list that must agree with it |
| restore functions: `restore_layers`, `*_restore_document`, `restore_art`, `town_layout_bridge::restore` | n/m | | | | free | restore is scattered, no common trait |

Writing: `cartalith_io::write_atomic` (tmp name `.<name>.<pid>.<counter>.tmp`, in `cartalith-io/src/atomic.rs`) is used by `asset_store.rs`, `export_raster.rs` (945, 1234, 1668) and `lib.rs` (~12112); `cartalith-vault::provider::FsVault::write` uses its own `<note>.cartalith-tmp` sibling recipe (provider.rs ~426); `export_stream.rs` writes through its own encoder thread. Two atomic-write recipes with different temp names.

## F6. Colour, blend and hillshade helpers

Counts (shared): `srgb_eotf` 4, `srgb_oetf` 4, `smoothstep` 178, `smoothstep01` 6, `hsv_to_rgb` 6, `rgb_to_hsv` 6, `composite_premul_over` 4, `blend_px` 5.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `render::{srgb_eotf, srgb_oetf}` (10603 / 10613) | shared 4 / 4 | `f64` | piecewise sRGB | not read | free (the display transfer) | the render copy |
| `print_gamut::srgb_eotf` (558) | shared | `f64` | | not read | free | a second EOTF in the print-gamut module |
| `colour_import::{srgb_oetf (356), srgb_trc (91)}` | shared | `f64`; `srgb_trc` builds a `ToneReprCurve` for an ICC profile | | not read | free | a third copy; the ICC code path |
| `adjust::{eotf (569), oetf (576), srgb_to_oklab (583), oklab_to_srgb (590), hsl_oklch (618)}` | n/m | `f64` | | not read | free | named `eotf` / `oetf` without the `srgb_` prefix: the same transfer under a different name, UNVERIFIED |
| `cartalith_assets::refine::{rgb_to_hsv, hsv_to_rgb}` | shared 6 / 6 | `f64` | | not read | free | HSV for the asset refine tools |
| `paint_bridge::hsv_to_rgb` (1392), `sample_bridge::hsl` (1004) | shared | | | not read | free | HSV and HSL in two more places |
| `lerp` / `mix`: `render::{lerp (3926), mix (3931, on Rgb)}`, `sample_bridge::lerp (944)`, `terrain::tile_render::{lerp, mix}` (81 / 87), `terrain::sculpt::lerp (96)`, `terrain::volcano_kinds::lerp (376)`, `urban::geom::lerp (123)`, `hydrology::rough::mix (82)` | n/m | `f64` | `a + (b - a) * t` form read in `render`; not read in the others | not read | `terrain::tile_render` is `JS golden` (ports `renderHeightTileRGBA`) | at least eight private `lerp`s |
| smoothstep: `jsmath::smoothstep(a,b,x) (209)`, `engine::continuous_lod::smoothstep01 (130)`, `lod_bridge::smoothstep01 (415)`, `river_field::smoothstep (476, f32)`, `colour_paint` curve at ~1170 | shared 178 / 6 | `f64`, one `f32` | `jsmath::smoothstep` substitutes `1e-6` for a zero or NaN width (its test name says so, "the way JS truthiness does") | `jsmath` handles it; the others not read | `jsmath` is `JS golden` | the `jsmath` version has the JS NaN rule, the others do not (UNVERIFIED: whether any of them is fed a zero width) |
| premultiplied "over": `export_session::composite_premul_over (71)`, `pack::blend_px (631)`, `render` composite (~1325), `spatial::colour_paint` blends | shared 4 / 5 | `u8` or `f64` per implementation | | n/a | free | four composites |
| hillshade: `render::hillshade_raster (10717)`, `terrain::tile_render` (the `renderHeightTileRGBA` port, which uses the reference's `shadeFactor` normal-from-height formula) | n/m | | | not read | `tile_render` JS golden; `render` UNVERIFIED | I did not compare the two formulas |

## F7. Slope helpers

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `cartalith_civ::slope_at` (278) and `build_slope_field` | shared 22 | grid, `f64` | | not read | JS golden | the reference's |
| `cartalith_climate::windthrow::slope_at` (87) | shared | | | not read | UNVERIFIED | a copy in climate |
| `cartalith_erosion::passes::slope_at` (984) | shared | | | not read | JS golden | a copy in erosion |
| `cartalith_godot::pack::slope_at` (522) | shared | | | not read | free | a copy in the boundary crate |
| `cartalith_terrain::analysis` slope magnitude `hypot(dz/dx, dz/dy) * gw` (central differences, edge clamp, `js_hypot`) | n/m | `f64` | | | JS golden | the one with an explicit libm note |

Four crates each have a `slope_at`; I did not compare them.

## F8. Polyline and segment utilities

Counts (shared): `civ_catmull_rom_sample` 23, `uniform_catmull_rom` 2, `point_segment` 2, `seg_dist2` 6, `seg_dist` 21, `closest_on_seg` 2, `resample` 5.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| point-to-segment distance: `context_pick_bridge::point_segment (805)` returns `(dist, nearest point)` with `t` clamped, zero-length segment gives `t = 0` | 2 | `(f64, f64)` | | not read | free | returns the foot too |
| `spatial::colour_paint::seg_dist2 (1190)` | 6 | `[f64; 2]`, squared distance, same `t` clamp | | not read | free | squared, array points |
| `urban::riverbank::closest_on_seg (268)` | 2 | `Vec2`, `t` clamp, returns `a` for a zero-length segment | | not read | free | `Vec2` type |
| `infra_tools_bridge::seg_dist (1977)` | shared 21 | | | not read | free | a fourth copy, a private one inside a module |
| `civ::tools::civ_nearest_on_way (1627)`, `terrain::sculpt::nearest_on_stroke (231)`, `urban::wallhug::nearest_on_ring (2427)`, `civ::sea_lanes::nearest_on (607)` | n/m | | | not read | | nearest-on-curve in four more places |
| `context_pick_bridge::nearest_polyline (777)` | | | | | free | the pick over a polyline |
| Catmull-Rom: `civ::civ_catmull_rom_sample (9992 region of civ lib.rs)`, `infra_tools_bridge::uniform_catmull_rom (2279)` | shared 23 / 2 | `(f64, f64)` | the civ one collapses repeated points | | `civ`: JS golden (`_civSmoothPath`); boundary: free | two Catmull-Rom, one centripetal-ish JS port and one uniform |
| `godot::lib::{way_render_polyline (6534), river_render_polyline (6651)}` | n/m | | `way_render_polyline` splits at the break indices, samples each run, re-asserts endpoints | | free | render-density resampling of ways and rivers, in `lib.rs` |
| arc-length resample at a fixed step: `river_straight::resample (200)` (carry-over form, last point re-added), `pack::area_resample_premultiplied (1138)` (a raster resampler, not a polyline one), `urban::riverbank` resample | shared 5 | | | | free | `river_straight::resample` read |
| `civ::border_terrain::{chaikin (959), border_polylines (608), province_polylines (618), coast_polylines (761)}`; `urban::geom::{chaikin (274), simplify (298), poly_area (159), poly_centroid (172), point_in_poly (196)}`; `spatial::measure::{polygon_area (133), polygon_centroid (150), point_in_polygon (179)}`; `civ::civ_rdp_simplify (9915)` | n/m | | | not read | `urban::geom` JS golden | **polygon area/centroid/point-in-polygon exist in both `urban::geom` and `spatial::measure`; Chaikin in `civ::border_terrain` and `urban::geom`; RDP in civ and `urban::geom::simplify`** |
| `hydrology::{trace_river_polylines (1289), split_river_polylines (1346)}`; `spatial::contour::contour_polylines (139)`; `civ::tools::civ_road_edge_polylines (360)` | n/m | | | | | polyline producers, listed for completeness |

## F9. Settings and configuration readers

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `DccSettings` (GDScript, `dcc_settings.gd`, `user://cartalith_settings.cfg`) | | | | | free | **the only settings store; Rust has no reader** (grep of the Rust crates for `cartalith_settings`, `CARTALITH_CONFIG_PATH`, `ConfigFile`, `user://` found nothing relevant) |
| `std::env::var` sites: `RUST_LOG` (logger), the key-source env var in `llm_bridge.rs`, `bank_site::env(k, d)` knobs, `CARTALITH_TRACE` in `cartalith-trace` | n/m | strings | | n/a | free | four separate env readers, no shared helper |
| settings as arguments: `#[func]` params (`set_params(VarDictionary)`, appearance setters, `set_export_options`) | | | | | free | Rust receives each setting from the shell at the call |
| `cartalith_llm::settings::LlmSettings` | n/m | | | | free | LLM settings are a Rust struct fed from the shell's dictionary |
| presets and "saved look": `export_options::{appearance_preset_document, parse_appearance_preset, read_appearance_preset, parse_preset_style}` and `lib.rs` `save_appearance_preset (13439)` / `load_appearance_preset (13517)` | n/m | JSON text at a shell-chosen path | | | free | a settings-like file written by Rust at a path it is given |

## F10. Duplicated render paths (CPU, GPU, 2D, export, 3D drape)

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| the whole-grid screen render: `render::cell_color`, `cell_color_river`, via `WorldGen::build_color_texture` (lib.rs 13734) | n/m | RGB8 | one `land_color` per pixel | not read | UNVERIFIED (the HTML renderer, ported) | the base view |
| the LOD tile render: `render::render_biome_tile_rgba{,_padded,_rivers,_water}`, called from `lod_worker::LodSnapshot::render_tile` and `lod_bridge::synthesize_tile_rgba*` | n/m | RGBA8 | | not read | free (determinism class) | a second entry point into the same `land_color` material |
| 3D drape tile: `lod_bridge::synthesize_tile_rgba_and_relief` (`LodSnapshot::render_tile_relief`) | n/m | RGBA8 plus a relief grid | | | free | the LOD tile plus a height grid |
| export band: `render::{bake_rect, bake_and_finish, bake_export_band}`; `export_session::ExportSnapshot::render_band`; `export_stream::export_banded` | n/m | RGB8 per band, apron | band order fixed | | free (E1) | a third entry, with its own apron and finishing; "the output does not depend on the band size" is asserted by a test |
| info-view tiles: `info_tile.rs`, `sample_bridge::debug_raster_with` (696 SLOC) | n/m | RGBA8 | | | free | a fourth family: debug/info rasters |
| refined tile: `cartalith_terrain::tile_render` (the `renderHeightTileRGBA` port) | n/m | | | not read | JS golden | the reference's own tile renderer, kept; the boundary renderer is a different one |
| shell GLSL: `lod_tile.gdshader`, `map_shore.gdshader`, `river_under_water`, `view3d_*`; `shore_field.gdshaderinc` shared by `map_shore` and `river_under_water` and **mirrors `render::shore_field`** | n/m | GPU | | | free | a CPU/GPU pair that must agree by hand; no test links them that I found (UNVERIFIED) |
| `cartalith-gpu` | n/m | | | | principled equivalence | **compute only**: no render path; CPU twins `gpu_*_grid_cpu` against `cartalith-terrain`'s originals |
| `render::finish_rgb` | n/m | | | | free | the colour-space stage shared by screen and export (the one deliberately single path) |

## F11. Other families noticed (listed, not opened)

- **Atomic file write**: two recipes (F5).
- **Keystores**: Windows Credential Manager and Android JNI in `llm_keystore.rs` / `llm_keystore_android.rs`; one trait `KeyStore` in `cartalith-llm`.
- **Pin/asset art loaders**: `pack.rs` and `world_art.rs` and `asset_bridge.rs` all decode PNGs; I did not compare the decoders.
- **Undo**: `undo.rs` (the height undo, `NEXT_STEP_ID`), `undo_group_bridge.rs`, `annotation_undo.rs`: three undo mechanisms in the boundary crate.
- **Sphere/territory caches**: `city_state_bridge::SphereCache` vs `cartalith-civ::city_states`.

## Ten families that I would put first (ordered by what I measured, not by importance)

1. Hash helpers (F1): about 20 implementations, five algorithms, three persisted.
2. Box blur (F3): three copies of `box_h`/`box_v` (`terrain` lib, `terrain::analysis`, `render`) plus five other box/Gaussian blurs.
3. Bilinear sampling (F2): at least eight implementations and two coordinate conventions.
4. Colour transfer functions and `lerp`/`smoothstep` (F6): at least three sRGB EOTF/OETF pairs and eight `lerp`s.
5. Render entry points (F10): five CPU renderers over one material and a GLSL mirror.
6. Document stores (F5): about 25 serde document structs in the boundary crate, scattered restore functions, two atomic-write recipes.
7. Polygon and polyline geometry (F8): area/centroid/point-in-polygon in `urban::geom` and `spatial::measure`; Chaikin and RDP twice; segment distance four times.
8. Slope helpers (F7): four crates.
9. Tile and memo caches (F4): about thirty `RefCell<Option<(String, Arc)>>` caches, one idiom, no shared type.
10. Settings and env readers (F9): none in Rust; four env readers.

## What I did NOT read for this file

- Most bodies. For F1 I opened `fnv1a64`, `asset_store::fnv`, `undo_group_bridge::fnv1a*`, `content_hash`, `weak_sig`, `hash_bytes` (their constants), not the callers. For F2 I opened `bil_c`, `sample_arr`, `bilin`, `bilinear`, `sample_bilinear` enough to read the forms named. For F3 I read the head of each blur in the table (the bodies of `box_h`/`box_v` were located, not compared). F4, F5, F6 (apart from `smoothstep`, `lerp`, `srgb_*` located by name), F7, and F10 are lists located by `grep -rn -E 'fn <name>'`, with nothing compared.
- "callers" counts are token counts with the homonym problem stated in the header; none is a call graph.
- No numeric comparison of any pair was run: this file asserts no equivalence and no difference of values.
- The shader sources (`.gdshader`) were located, not read.
- `cartalith-llm`, `-assets`, `-vault` and `-knowledge` bodies beyond the hash and writer helpers named.
