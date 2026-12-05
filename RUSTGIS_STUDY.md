# RustGIS and richdem-rs: what to reuse, learn or skip (research, 2026-12-05)

**Research, not a scope; no status column.** From the owner's request (2026-12-05) to study `opengeos/RustGIS`
(cartography; pure Rust) and `opengeos/richdem-rs` (priority flood, D8) "ahead of the refactor". Whether anything below
is built is `cartalith-native/docs/STATUS.md`'s answer; what is left is `OUTSTANDING_WORK.md`'s (the follow-up rows in
section 9 are routed there).

**How to read it.** Every claim carries a tag.

- **[src]** read in the file named, fetched raw from GitHub this session (RustGIS `main` at
  `9d25bd8a02f72d88d9c52e73c5e7778cde5ac99b`, 2026-12-05 18:58 UTC, release v0.9.0 of 2026-11-30; richdem-rs `main` at
  `5acda03b93ad830115c3b66952810a469d6aceae`, 2026-11-24, Cargo version 0.2.1).
- **[api]** read from the GitHub API or a README summary (a PR or issue body, a file tree, a licence field).
- **[ours]** opened in this repository at the symbol named.
- **[inf]** my inference, or recalled and not re-read. Check before relying.

**What was and was not read.** Read in full: the two LICENSE files, both `Cargo.toml`s, RustGIS `ATTRIBUTION.md`, `docs/architecture.md`, the seven PR/issue bodies
named in the owner's row, richdem-rs `NOTICE`, `docs/parallelism.md`, `docs/benchmarks.md`. Read in part: RustGIS
`docs/user-guide/cartography.md` (headings, the Labeling and Layer effects sections), `docs/user-guide/layouts.md` and
`sharing.md` (searched for PDF/SVG statements), the headers and doc comments of `crates/render/src/pdf.rs`, `svg.rs`,
`line_labels.rs`, `area_labels.rs`, `terrain.rs`, `block.rs`, `crates/analysis/src/rasterops.rs` (the terrain
functions), `crates/data/src/raster/mod.rs` (`cell_size_m_on`); richdem-rs `depressions/barnes2014.rs` (head),
`methods/terrain_attributes.rs` (grep). **Not read: the bodies of the label placement, the PDF content stream and the
SVG writers; no code was built or run.** Every performance figure for RustGIS and richdem-rs is the authors' own, on their
hardware [src], and none was measured on this project's data.

The row in `OUTSTANDING_WORK.md` mislabelled some pull requests; the actual subjects are in section 7.

---

## 1. Licences, from the files

| Repo | `LICENSE` file | Cargo `license` | Other notices |
|---|---|---|---|
| `opengeos/RustGIS` | Apache License 2.0 (full text; appendix `Copyright 2026 the RustGIS contributors`) [src] | `Apache-2.0` [src] | `ATTRIBUTION.md`: assets and third-party code each have their own licence; code and data taken from other projects (colour maps, coordinate-system tables, "borrowed code") are listed in `INCLUDED` in `xtask/src/notices.rs` with licence texts under `third-party/` [src]. Test corpora written by QGIS's API are Apache-2.0 files, not QGIS code [src] |
| `opengeos/richdem-rs` | **GNU GPL v3** (full text, 35 KB) [src] | `GPL-3.0-only` [src] | `NOTICE`: a reimplementation of RichDEM (Richard Barnes, GPL-3.0), with the algorithm papers listed; I/O through `terrio` (MIT / MPL-2.0 / Apache-2.0) [src]. Its README says the repository "was created using Google Gemini 4 Neon" and claims "full algorithmic parity with RichDEM" [api] |

**Ours:** the root `LICENSE` is MIT [ours]; `cartalith-native/Cargo.toml` `[workspace.package]` says `MIT OR Apache-2.0` and `publish = false` [ours]. The two
statements disagree (there is no `LICENSE-APACHE` at the root, [ours] `ls`); this study does not settle it.

**What that allows**

- **RustGIS code: reusable with attribution.** Apache-2.0 into an MIT / MIT-or-Apache project is a permissive-to-permissive copy. Keep the copied file's own
  header, say in a header comment that it is adapted and changed ("Adapted from opengeos/RustGIS `<path>` at `<commit>`,
  Apache-2.0; modified: ..."), keep a copy of the Apache text and a `NOTICE`-style entry (Apache section 4), and record the file in `PROVENANCE.md`.
  Before copying any one file, read its header and `xtask/src/notices.rs` `INCLUDED`: RustGIS copies third-party code
  itself, and its label behaviours are described "as QGIS" [src], so a given file may carry a licence that is not Apache-2.0.
  I did not audit any file for that.
- **richdem-rs code: do not copy.** GPL-3.0-only code compiled into the Godot extension that ships in the APK and the
  installer would make the combined binary GPL-3.0, which the project's MIT licence does not allow [inf]. Use it as an *oracle* (run its CLI, compare outputs) or as a reading aid for the published
  papers. This is what `TERRAIN_COMPUTE_METHODS_RESEARCH.md` already says of RichDEM and fastscapelib [ours]. Ideas and
  published algorithms (Barnes 2014, Zhou 2016, Wei 2018, Horn 1981) are not copyrightable and may be re-implemented from the papers.
- The AI-authorship note on richdem-rs matters for trust, not for the licence: its tests run against RichDEM's fixtures [api]; treat its numbers as unverified.

---

## 2. What RustGIS is, in one table

A layered Cargo workspace, L0 to L7 plus apps, each layer depending only downward, checked in CI by `cargo xtask layers` [src: `docs/architecture.md`, `README`].
Version 0.9.0, edition 2024, Rust 1.95 [src]. Crates: `geom` (L0), `data` (L1: formats and rasters), `map` + `analysis` (L2: layers, symbology, labeling, layout model; geoprocessing),
`tiles`, `keychain` (L2), `render` (L3: tiny-skia renderer, label placement, PDF and SVG writers, export), `geolibre`, `plugins`, `engine` (L4: session, undo, command registry), `assistant` (L5), `ui-egui`, `ui-touch` (L6-L7) [src].

It is a desktop GIS (QGIS / ArcGIS Pro class) with a layout designer. Cartalith is a procedural world generator with a map viewer.
**Most of it does not apply**: no attribute tables, SQL, vector features, projections or web services in our world. The
parts that do are cartographic rendering, print output and a handful of raster-kernel practices.

---

## 3. Capability map: RustGIS onto ours

Verdicts: **reuse** (copy or adapt with attribution), **learn** (re-implement from the idea, with our own constants and types), **skip**.
Effort: **S** under a day of agent time, **M** one to three days, **L** more. Families are the refactor families of `CODEBASE_REFACTOR_PROPOSAL.md` section 8 / `CODEBASE_INVENTORY.md` section 5, or an `OUTSTANDING_WORK.md` area.

| # | Capability | RustGIS (evidence) | Ours (symbols opened) | Verdict | Effort | Belongs to |
|---|---|---|---|---|---|---|
| 1 | **Line- and area-following labels** (text bends along a river or a ridge) | `render/src/line_labels.rs`: straight-and-parallel or per-character curved along a polyline, kept upright, 25 degree maximum turn between characters (`MAX_TURN` 0.436 rad, "QGIS's default"), `MIN_SPREAD` 0.8, 200-character cap, 4096 sample cap, `spread_gap` letter-spacing to fill a line [src]. `area_labels.rs`: a polygon's longest centre line, label curved along it (#2262) [src] | `cartalith-civ/src/labels.rs` `arc_label_layout` (port of `drawArcLabel`): one circular bow only, `arc < 0.01` is straight; generated labels are never arched (`generate_labels` leaves `arc` 0) [ours]. No label follows a river polyline or a range spine; none of the four keys of `LABEL_CLASS_LOD` in `map_overlay.gd` (continental, region, water, landmark; settlement is handled separately) is a river [ours] | **learn** (the constants and the three rules: turn limit, spread floor, upright flip). Their code is welded to their `Line` and text types | M | Rendering, labels; the shell's draw is `map_overlay.gd` |
| 2 | **Collision-free placement** | Class weight and priority (0-10), **obstacle weight**, fallback candidate positions around a point, **callouts** (leader line to a crowded-off label), "View Unplaced"; labels hand-moved or locked are fixed and count as obstacles [src: `cartography.md` Labeling section, headings and lines 739-830 sampled] | `map_overlay.gd` `_ensure_live_label_cull`: walks generated rows that pass the zoom-LOD gate in class-then-weight rank order and **suppresses** any whose box lands on a kept one; hand-placed rows are placed first and never suppressed; O(n^2) over a few dozen rows [ours]. `label_cull_rect` in `labels.rs` is the engine-side box [ours] | **learn**: add candidate positions (try 4-8 offsets before hiding) and let pins, markers and drawn icons count as obstacles. Skip callouts (a name offset from its feature would need a leader style the owner has not asked for) | M | Labels; with row 1 |
| 3 | **Label classes by SQL query** (#640) | Up to 64 classes per layer, each with a where clause, own field, symbol, placement, scale range; first match wins, Default last [src: PR body] | Label classes are by *origin* (`continental`, `region`, `water`, `landmark`, `settlement`), with per-class type spec (`halo_em`, `tracking_em`, `italic`) [ours]. There are no attribute tables to query | **skip** | - | - |
| 4 | **Scale ranges** | Per-label-class and per-layer ranges, "Display Filters" (a SQL condition per scale range) [src: `cartography.md`] | `LABEL_CLASS_LOD` floors, `_label_weight_bias` (log-scaled push by weight, 3.0 spread), `_label_fade_alpha` zoom-in fade for big generated labels, `_label_below_lod` [ours]. Owner-judged constants; the zoom-detail requirement (`cartalith_zoom_detail_hard_requirement`) already drives them | **skip** (ours is richer and tied to the importance weight). A *user-visible* min/max zoom per hand-placed label is possible later; nobody has asked | - | - |
| 5 | **Halos and masking behind text** | Halo colour and width in points (0-10), halo grows with scale; a label **background** rectangle; "other labels keep off a halo"; PDF keeps the halo as a copy of the text, SVG as a stroked copy [src: `cartography.md`, `layouts.md` lines 398, 957] | Halo exists: `LABEL_STROKE_COLOR`, `halo_em` in the class type spec, `arc_label_line_width` (`max(1, size*0.16)`), `draw_string_outline` [ours]. No label background box found by search | **skip** (halo is built); a background box is a style option, not needed | - | - |
| 6 | **Raster-range masking with feather** | A layer shows only where another raster is in `[min, max]`, with a feather in that raster's units (a rock texture on slopes above 25 degrees) [src: `cartography.md` Layer effects] | Layer opacity, blend mode and order are per layer (`render_workspace.gd`, `cartography_workspace.gd` Layers); colour paint marks have a per-mark land-only mask (`COLOUR_PAINT_SCOPE.md`); per-layer adjustment stacks are `EDITING_TOOLS_SCOPE.md` milestone C [ours: scope headings; the masks were not opened in code]. I found no "apply where slope is above X" mask by search of `mask` in `map_overlay.gd` (only coast and catchment masks) [ours] | **learn**: a derived-field mask (slope, height, biome class, distance to coast) with a feather on an adjustment stack or a paint mark. The fields exist (`slope_at`, `elevation_m`, `coast_d`) | S-M | `EDITING_TOOLS_SCOPE.md` / `COLOUR_PAINT_SCOPE.md` rows |
| 7 | **Symbology**: single, unique, graduated (7 methods), proportional, pie and bar diagrams (#1048), per-class colour and legend label edit (#359), hatch, gradient and shapeburst fills | `crates/map/src/symbology.rs` 322 KB, `diagram.rs`, `fills.rs`, `symbol_by.rs` [api] | The map is a raster biome and relief render plus icon and settlement layers; `MAP_STYLE_RESEARCH.md` already catalogues render styles and presets [ours] | **skip** (no attribute data to classify). One narrow **learn**: a diagram on a faction or town (a pie of its religions or an army's makeup) is a possible future civ view; not scheduled | - | - |
| 8 | **Legends** | Map and layout legends, nested, with class counts and break labels; diagram categories listed under a layer's classes [api: `render/src/layout/legend.rs`, 95 KB; src: PR #1048 and #359 bodies] | `sample_bridge::legend` / `legend_with` return `(r,g,b,name)` rows for the Sample panel and views, and a test pins that legends only name colours really used (`legends_only_name_colours_that_are_really_used`) [ours]. No printed or exported legend | **learn** (for the Print sheet, row 10): reuse our existing legend rows as the legend element | S inside row 10 | Print sheet |
| 9 | **Layer effects** (shadow, extrusion, blend, swipe) | `map/src/effects.rs`, `shadow.rs`, extrusion with base height, layer blend modes (multiply, screen, overlay, darken, lighten, difference), swipe [api, src: `cartography.md`] | Per-layer blend and opacity [ours]; relief lighting, multi-sun, Tanaka contours in `render.rs` (`multi_sun_from_normal`, `tanaka_*`) [ours] | **skip** (extrusion belongs to the 3D view, `3D_VIEWPORT_SCOPE.md`; blend is built) | - | - |
| 10 | **Page layout, PDF and SVG export** | `crates/render/src/pdf.rs` + `pdf/content.rs`, `embed.rs`, `fonts.rs` (about 120 KB of Rust in all) and `svg.rs` + `svg/vectors.rs` (95 KB), over a `Drawing` item list in `vector.rs` (32 KB). A page is either one rendered picture or a vector `Drawing`; text in faces **embedded as glyph subsets** (crate `subsetter`) or Type 3 fonts, searchable and copyable; pictures Flate-compressed as made (`miniz_oxide`) so a long document never holds them uncompressed; **GeoPDF** `/VP` viewports; layers as optional content groups; a frame whose vectors pass a budget falls back to a picture of that element [src: header of `pdf.rs`, `svg.rs`, `vector.rs`; `layouts.md`]. Layout elements: map frame, legend, scale bar, north arrow, grid, charts, picture, table, text [api] | **No PDF or SVG writer.** `FORMAT_NAMES` in `cartalith-godot/src/export_options.rs` is `png`, `bigtiff`, `jpeg` [ours]. `export_stream.rs` already streams PNG, BigTIFF+Deflate and JPEG one band at a time (`png`, `tiff`, `jpeg-encoder` crates) [ours]. `print_gamut.rs` exists (gamut check for print) [ours: file name only] | **Two steps.** (a) **learn**: a raster-page PDF (page size in mm, one image XObject, Flate or DCT, an `/Info` dict) is a few hundred lines; write it ourselves or adapt RustGIS's picture-page path (the only part of its `pdf.rs` we need), fed by the banded renderer. (b) A vector sheet (text as outlines or embedded subsets, scale bar, legend, north arrow, a title block) is **learn first, reuse only if (a) proves too slow**: it is only worth it with a layout model, which we do not have. Prefer an existing crate (`pdf-writer`, `krilla`, recalled [inf], licences to be confirmed) over copying 120 KB. SVG: **skip** until a vector overlay (rivers, borders, labels) exists as data; our map is a raster | (a) M, (b) L | Rendering, 3D and export: the "Print sheet (PDF) export" row |
| 11 | **GeoPDF georeferencing** | `/VP` + `/Measure /GEO` viewport per map frame [src: `pdf.rs` doc] | Our worlds are fictional or Earth-scaled equirect; no CRS | **skip** | - | - |
| 12 | **raster-dem hillshade and colour-relief from tiles** (#1215) | Horn's method on Mercator-latitude-corrected ground distances; at small scales slope is **steepened up to 32 times** on ground cells coarser than 30 m, "without it seafloor and lowland relief is invisible at world and ocean scale"; one cell of padding so edges are right [src: PR body] | `tile_shade_exag(exag, bounds_w, w)` in `render.rs` scales the exaggeration with the tile's coarseness, clamped at 1, and returns `exag` for an unusable width [ours]. The LOD scopes carry the same idea (`LOD_DETAIL_SCOPE.md`) | **learn** only as a cross-check of our scale-dependent exaggeration; nothing to port | - | - |

---

## 4. Latitude-aware cell size for slope and hillshade (the owner's PR #2896)

**RustGIS [src]** (`crates/data/src/raster/mod.rs`, `Raster::cell_size_m_on`): on a geographic raster the east-west size is
`dx_degrees * 111_320 * max(cos(lat), 0.01)` and north-south `dy_degrees * 110_574`, with `lat` the middle latitude of
the extent given; a projected raster uses its own unit. Slope, aspect and hillshade take an optional `ground` extent
(`slope_on`, `aspect_on`, `hillshade_on` in `crates/analysis/src/rasterops.rs`), so that a **block** of a large raster
measures its cells as the *whole* raster does, not at the block's own middle latitude (#2896). #1122 (the row called it
"caller-passed cell size") is actually a performance fix: the cell size is computed once per operation instead of once per pixel (slope 1.76 s to 1.56 s on a 2500 x 2500 raster,
one run, kernel only) [src: PR body]. Note the design flaw RustGIS accepts: **one latitude per whole raster** (its middle), not per row. IDW interpolation in the same file does use a per-row `cos(lat)` factor (`kx`, `rasterops.rs`) [src].

**Ours [ours]:**

- `RenderCtx::slope_at`, `grad_at`, `shade` in `cartalith-godot/src/render.rs` take central differences in **height units per cell** with the same step in x and y. `shade` multiplies by `appearance.exag` and never reads a cell size: the shaded relief assumes **square cells** and a single scale.
- `sample_bridge::cell_m` says so in its doc: *"`map_width_km / gw` is the only km-cell quotient in this workspace, applied isotropically, so one number covers both axes."* `slope_k` and `slope_rise_k` turn the per-cell gradient into rise over run with that one number, for the Sample panel's `slope_deg`, the Slope and Aspect views and the satellite relief and snow terms (`snow_aspect_shift`).
- `render.rs` `lat_at` maps rows to latitude 90 to -90 in world mode, so the grid is equirectangular (2:1) [ours]. In world mode a cell's east-west ground size is
  `cell_m * cos(lat)` and its north-south size is about `cell_m` (2:1 on a 40 075 km world). So the slope view understates
  the east-west gradient by `1/cos(lat)`: a factor of 2 at 60 degrees, and without bound toward the poles. Shaded relief at high latitudes is correspondingly
  too flat east-west. [inf: computed from the two code facts above; not measured on a render.] **Measured 2026-12-05
  (Ruling IT item 1): false for this engine.** The generator works in grid cells, so its terrain is isotropic on the grid
  (raw east-west/north-south gradient ratio 0.97 at 55-65 degrees, not `cos(lat)`'s 0.50), and the factor manufactured an
  anisotropy and streaked the grain; no-go, nothing built (`cartalith-native/docs/evidence/slope-cellsize-it-2026-12-05/`).
- About a dozen functions are named `slope_at`/`gradient`-like across civ, climate, erosion, godot and terrain in the similarity table
  (`CODEBASE_INVENTORY.md` section 5, "slope / gradient"); none takes a cell size or a latitude [ours: table, and the three bodies I opened in civ, godot `render.rs` and `sample_bridge.rs`].

**Verdict: learn, then make the fix once in the refactor's slope family.** Two separate things:

1. *Display and sampling only* (Sample panel, Slope/Aspect views, render slope terms): pass a per-row ground x-size (`cell_m * cos(lat)`, per row because we have the row and RustGIS does not) into one shared gradient helper. This changes what the Sample panel and views show for world-mode maps away from the equator, so it is a **user-visible number change**, not a generation change; it needs an owner call and a note in `DECISIONS.md` section 7p style (switch, off for saved worlds). Effort S-M.
2. *Generation passes that read slope* (stream power, the glacial and coastal passes, the soil `slope_n`, civ suitability) count in cells and would move generated output if restated: **that is Ruling-level, not routine**. `WORLD_SCALE_TERRAIN_PLAN.md` already says its passes' counts "restated in ground units; latitude from the world frame" [ours: plan line 692-696, table]. Route it there, not here.

**Block-at-a-time lesson (applies to world-scale tiling):** RustGIS reads each block with a one-cell margin so every cell is made from its true neighbours (about 10 % slower on its 83 517 x 78 739 test, 9 min 28 s for a hillshade at 587 MB peak, one Linux run [src: #2896]) **and measures ground size from the whole raster, not the block**. Our banded export (`ExportBandPlan` / `bake_export_band` with an apron, `export_stream.rs`) already has the margin [ours]. For world-scale blocks the equivalent is: every per-block gradient takes the block's *world-frame* row latitudes, never its own centre. Their `in_blocks::affordable` (plan memory against what a job may take, both at plan time and at run time) and "cancel at a spread of checks leaves no file" tests are worth copying as test ideas [src: PR body].

---

## 5. Caller-passed cell size, and richdem-rs

richdem-rs stores the cell length **on the array**: `elevations.get_cell_length_x()` / `get_cell_length_y()` feed Horn's gradient in `ta_slope_*`, `cell_aspect`, curvature [src: `methods/terrain_attributes.rs`]. The caller sets them; there is no latitude logic. So "caller-passed cell size" there means a *constant per raster*, which is exactly the single scalar we already pass (`map_width_km / gw`). It gives us nothing beyond section 4. **Skip.**

### richdem-rs against our priority flood and D8 (the "serial generation floor" row)

| Question | richdem-rs [src unless tagged] | Ours [ours] |
|---|---|---|
| Fill variants | Priority-Flood: Barnes 2014 (improved, original), Zhou 2016, Wei 2018; **Priority-Flood+Epsilon** (`priority_flood_epsilon_barnes2014`, "imposes minimal `next_up` gradients", floating-point DEMs only); max-area filling; Lindsay 2016 breaching; Barnes 2020 depression hierarchy; Barnes 2021 Fill-Spill-Merge | `cartalith-hydrology::build_routing_surface_with(.., FillTilt)`: `Breadth` is "Barnes, Lehman and Mulla (2014)'s Priority-Flood+epsilon with its FIFO pit queue (RichDEM's `PriorityFloodEpsilon`)" with `next_up` on `f32`; `Floor` is the owner-ruled basin-routing tilt (Ruling EV) [ours] |
| Epsilon technique | `next_up` of the cell that reached it | **the same**: "Each raised cell takes `next_up` of the cell it was reached from", exact in `f32`, no real-valued epsilon (`next_up_by`) [ours] |
| Parallelism | "Inherently sequential": the priority-queue passes (all floods, Lindsay, hierarchy, Fill-Spill-Merge, accumulation propagation). Parallel only the per-cell kernels: slope, aspect, curvature, flow directions, flat detection (rayon); results identical across thread counts [src: `docs/parallelism.md`]. It does **not** include Barnes 2016's tiled parallel flood | Same split: D8 receivers in parallel beside a radix sort, accumulation serial (`compute_flow_with`); the flood serial (0.21 s per routing on the PC, one of seven routings in the light pass) [ours: `PERFORMANCE_BENCHMARKS.md` 12.6] |
| Speed claimed | Wei 2018 flood "up to 52 M cells/s" serial; flood+epsilon 13.0 M cells/s; Xeon w7-3445, Perlin-noise f64 DEMs, median of 3 [src: `docs/benchmarks.md`, `parallelism.md`] | 2 048 x 1 311 (2.7 M cells) at 0.21 s is about 12.8 M cells/s [inf: arithmetic from the two figures; different machines and data, not comparable] |
| Float type | Generic `T: DemNum` (f32 or f64); D-infinity proportions stored `f32`, ~1e-6 relative error on large accumulations [src] | `f32` storage; the routing surface and the receivers both read the same `f32` slice [ours] |
| Licence | GPL-3.0-only | MIT |

**Verdict.** **Skip as code (GPL), and it adds no parallel flood; the "serial generation floor" row gains nothing from it.** Two uses:

1. **Oracle.** `TERRAIN_COMPUTE_METHODS_RESEARCH.md` section 2 already says "diff filled elevations against RichDEM's Priority-Flood on 3 worlds (it must be zero)" [ours]. richdem-rs is a ready Rust-native CLI for that: `richdem depressions-flood dem.tif filled.tif --gradient` [src: `docs/depressions.md`], run as a separate process on an exported height raster, **never linked**. Our `Breadth` tilt equals Priority-Flood+epsilon with FIFO pits, so a zero diff against its epsilon output is the expected outcome [inf]; a non-zero diff is a finding (tie order in the queue), not a bug. Needs the `.tif` height export to be f32 (our BigTIFF export is, `FORMAT_NAMES`) and the oracle to read f32, not f64.
2. **Wei 2018 / Zhou 2016 reduce heap pushes** (the published idea behind its faster non-epsilon floods). Our fill is 0.21 s of a multi-second stage, so this is a late and small candidate; if it ever matters, implement from the papers, and it is exact for the non-epsilon fill surface only [inf].

Effort S for the oracle diff. Belongs to the refactor's "depression fill / priority flood" family and the Performance row "Serial generation floor".

---

## 6. The f32 fill-to-flow precision bug (RustGIS issue #237)

**What it was [src: issue body]:** GeoLibre's `fill_depressions` with `fix_flats` wrote an `f64` DEM with 0.0001 m gradients on flats; RustGIS stored every raster band as `Vec<f32>`, which cannot hold a 0.0001 m step at hundreds of metres elevation, so the flats came back and `d8_flow_accum` stopped on them. Measured by the reporter on Copernicus 30 m tiles of the Simeto basin: 2 674 km2 with `f64` between steps against 1 115 km2 through RustGIS, and 18.8 km2 when the filled DEM was only converted with `gdal_translate -ot Float32`. The bug is a **type boundary between two tools**, not the fill algorithm. Closed; the issue's workaround was breaching with `fill_deps`.

**Ours [ours]:** the failure cannot arise inside our fill-to-flow chain *as built*, because the epsilon is not a decimal step: `build_routing_surface_with` raises by `f32::next_up`, and `flow_receivers` reads the same `f32` slice. There is one storage type from fill to receiver. The facts it depends on:

- `build_routing_surface*(field: &[f32], ...) -> Vec<f32>` and `flow_receivers*(field: &[f32], ...)`; `compute_flow_with(.., field: &[f32], ..)` [ours].
- Normalised heights 0 to 1 with a 4 000 m peak: one `f32` ULP near 0.5 is 6e-8 units, about 0.24 mm [inf: arithmetic, `peak_m / (1 - sea)`], so the spacing is far below anything a world needs and far above zero.
- The `Floor` tilt rises "5 to 7 ULPs a step", up to 0.94 m above a spill on the four delta-research worlds (`FillTilt` doc, measured by their verifier [ours]).

**Where it could still bite** [inf; each is a thing to check, not a finding]:

1. A **narrower store** between fill and flow: any stage that keeps the routing surface as `u16`, a quantised tile, or an `f32` in *metres* with block-local offsets (the world-scale plan stores heights per block) loses the ULP ladder. Rule: the surface that `flow_receivers` reads must be the surface the fill returned, bit for bit.
2. A **GPU** `cpu_receivers` / GPU fill path (`cartalith-gpu`) is `f32` on both sides but must not use fused or reordered arithmetic on the raise.
3. A **re-fill** of an already filled surface (the `Floor` tilt on a `Breadth` output) is exact in `f32` only while no cell is rounded.
4. An exported height raster re-routed in another tool (a 16-bit heightmap export would flatten every fill; whether one exists was not checked).

**Verdict: learn.** Add one regression test that is the issue's chain in miniature: a wide flat basin, fill, then `flow_receivers`, then a lossless-store round trip (whatever type the world-scale blocks use), and assert every land cell still has a strictly lower neighbour; mutate the store type to `u16` and expect red. Effort S. Belongs to the refactor's depression-fill family and to `WORLD_SCALE_TERRAIN_PLAN.md`'s block-storage section.

---

## 7. The seven PRs and issues, as they actually are [api]

| # | What it is | Used in this study |
|---|---|---|
| #2896 | PR: Raster Functions, Function Editor and resample **a block at a time** on a large tiled GeoTIFF, with a one-cell margin; `cell_size_m_on` / `slope_on` / `aspect_on` / `hillshade_on` take the whole raster's ground; byte hillshade; measured 83 517 x 78 739, 3 bands, 9 min 28 s, 587 MB peak, one run | section 4 |
| #1122 | PR: terrain constants (cell size, light sines) computed once per operation, not per pixel; 1.76 s to 1.56 s slope | section 4 (not "caller-passed") |
| #237 | Issue: Float32 storage breaks fill to flow-accumulation chains; flats lose their 0.0001 gradient | section 6 |
| #640 | PR: label classes with SQL queries, up to 64, first match wins | row 3 |
| #1048 | PR: pie and bar diagram symbology | row 7 |
| #359 | PR: edit one class's colour and legend label; hand edits survive a re-apply on the same field | row 7 |
| #1215 | PR: `raster-dem` sources drawn as hillshade and colour relief; Horn with Mercator-corrected distances; small-scale steepening up to 32x; "I didn't take code from any other project" | row 12 |

---

## 8. Crate layering, against `CODEBASE_INVENTORY.md` and `CODEBASE_REFACTOR_PROPOSAL.md`

**RustGIS [src: `docs/architecture.md`, `README`]:** thirteen library crates in eight numbered layers; a crate may depend only on a lower layer; `cargo xtask ci` runs fmt, clippy, tests, **layering** and schema checks; `deny.toml` lists permitted dependency licences. Rules in the same document:
*never crash* (production code forbids `unsafe`; library crates deny clippy `unwrap`, `expect`, `panic`, `todo`, `unreachable`; the session catches an escaped panic as a last resort), *never silent* (anything dropped or approximated gives a notice with a loss code), *everything is a command* (one registry feeds ribbon, shortcuts, CLI, Python and MCP).

**Ours [ours]:** the dependency graph in `CODEBASE_INVENTORY.md` section 1 is a DAG with `jsmath`, `noise`, `rng`, `vault` at the bottom and `godot` on top (depends on 15 crates; `civ` depends on `engine`, and `gpu` has dev-dependencies back on `engine` and `civ`: "a test-only cycle"). 20 workspace crates [ours: `ls crates`]. `cartalith-godot` is 153 753 lines in 94 files [ours: inventory section 2].
`ARCHITECTURE.md` states the layering in prose (not re-read for this study); I found no CI check that enforces it [inf: not searched exhaustively].

**Learn, three small things:**

1. A **layering check as a test or xtask**: encode the target graph from the refactor's `CRATE_GRAPH_TARGET.md` as an allow-list and fail on a new edge. Land it with R1's output, so R2's moves cannot regress the layers. S.
2. The panic rule is ours already (`cartalith-rust-conventions`: a panic crossing the gdext boundary can kill Godot). RustGIS's version is *denying the lints in library crates*, which turns the rule into a compile error. A candidate `[workspace.lints]` entry, **after** the refactor and only for crates without legacy `unwrap`s. S, but a wide change; not now.
3. "Never silent" loss codes are a design we do not need.

**Skip:** the command registry (`Session::run`) duplicates our `CommandIndex` / bridge design; we are not re-architecting for it.

---

## 9. Follow-up rows (routed into `OUTSTANDING_WORK.md`)

These replace the single "RustGIS study" row. Order is by value; none is scheduled ahead of the owner's list.

1. **Print sheet (PDF), step one: a raster-page PDF** (Rendering, 3D and export; the existing "Print sheet (PDF) export" row). M. Scope first (a page size in mm, a title block, optional scale bar, legend rows from `sample_bridge::legend`, north arrow), then a writer; adapt RustGIS's picture-page path or write it (Apache-2.0, attribution per section 1), or an existing PDF crate. A vector sheet and SVG wait on a layout model and a vector overlay (L).
2. **Labels that follow a river or a ridge, and candidate-position placement** (Rendering; labels). M. Learn from `line_labels.rs` (25 degree turn limit, spread floor, upright flip) and the QGIS placement ideas; river names as a generated class is a separate owner call. `arc_label_layout`, `_ensure_live_label_cull`.
3. **Latitude-aware ground cell size for the display slope** (Rendering; with the refactor's "slope / gradient" family). S-M. One shared gradient helper with a per-row east-west size on the equirect world; user-visible change for world-mode maps, so owner call and a switch; the generation passes go to `WORLD_SCALE_TERRAIN_PLAN.md`, not here.
4. **Fill-to-flow precision guard** (Performance; refactor family "depression fill / priority flood"). S. The regression test of section 6 with a named mutant.
5. **richdem-rs as an out-of-process oracle for the fill** (Performance, "Serial generation floor"). S. Diff `Breadth` against `priority_flood_epsilon` on 3 worlds as `TERRAIN_COMPUTE_METHODS_RESEARCH.md` already requires; GPL: run it, do not link or copy it.
6. **Layering check in CI** (Discipline; with refactor R1 `CRATE_GRAPH_TARGET.md`). S.
7. **Derived-field mask with feather for adjustment stacks and paint marks** (Rendering; `EDITING_TOOLS_SCOPE.md` / `COLOUR_PAINT_SCOPE.md`). S-M. Only if the owner wants "apply where slope is above X".

**Skipped, with the reason:** SQL label classes, per-class symbology and diagrams, layer extrusion, GeoPDF, command registry (no attribute tables or features; built or owned elsewhere).

**Licence housekeeping (not a row, an owner question):** the root `LICENSE` is MIT while `Cargo.toml` says `MIT OR Apache-2.0`. Adapting any RustGIS code is fine either way, but a `NOTICE`/`PROVENANCE.md` entry should exist before the first file is copied.
