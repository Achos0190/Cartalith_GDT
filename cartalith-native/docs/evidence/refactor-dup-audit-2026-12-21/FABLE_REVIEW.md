# Fable review of the near-duplicates, for owner gate OG-11 (2026-12-21)

Read-only. Tree: worktree at `cbbc4b51` (branch `refactor-dup-fable`). Reviews `README.md` in this folder (the
duplicate audit, Ruling LC items 15 and 16). No code was changed and nothing was run: **every judgement below is
by reading the code at the named symbols; no world was generated and no number here is a measurement.**

Read for this review: the audit in full; Ruling LC (all items); `REFACTOR_PLAN.md` §1 (D-2), §3.3 and §6;
`DECISIONS.md` §7p; the `MISTAKES.md` row "Remove or merge a duplicate call, pass or function";
`CAUSAL_ORDER_DESIGN.md` §3.6, §3.8 and §4.2 to §4.4 (the stages these floods sit in; the rest by its section
list only);
`POST_REFACTOR_DECISIONS.md` §1 (lake loss).

Not opened: `phone_menu.gd`'s walker (S-03), the S-01 shell pairs, the proof of L-04, the `DefaultHasher` sites.
`STATUS.md` and `OUTSTANDING_WORK.md` were not edited; the coordinator records the result.

---

## 1. Owner summary (one screen)

Each line is one decision to approve or decline. "Moves" says what a yes would change.

**Fix (a real defect; each is small unless noted)**

| Id | In plain words | Recommendation |
|---|---|---|
| L-05 | The channel atlas export ignores lakes you forced; it treats them as land | **FIX**: pass the forced-lake mask. Moves atlas PNGs on worlds with forced lakes only |
| L-06 | After opening a project that has forced lakes but no civilisation layer, you can paint on those lakes | **FIX**: pass the mask. Narrower than the audit said (with a civ layer it is already right) |
| L-07 | A maar lake the map restores gets no water-edge band | **FIX**: give the band the volcano table. Moves the band at maar lakes only |
| L-08 | The export gate tests a simpler lake rule than the real export uses | **FIX** the gate (test only), re-record once in RR |
| L-13 | On a world map, one lake across the seam gets two different names | **FIX** the naming (one lake, one name; a label on each visible half). Medium: it renames later lakes on such worlds. The no-wrap was deliberate; the reason holds for label placement, not for names |
| F-04 | Volcano flank pits at the world seam are not filled | **FIX**: wrap on world maps. Moves a few cells on wrapped worlds with a volcano at the seam |
| F-05 / O-09 | The belt breach treats the seam columns as map edge, and has its own idea of "open sea" | **FIX**: wrap, and use one ocean rule. Medium. **Overlaps the parked lake-loss row: flagged, not folded in** |
| F-14 | Dry craters: on a world whose ocean does not touch the top or bottom row, the pool level is computed too high, so a crater floor can be raised too far | **FIX**: seed the classifier's ocean. Moves only such worlds |
| H-02 | The lake flood has no guard against a not-a-number height | **FIX**: state and assert "heights are numbers" at entry; then the heap merge (H1) is identity |
| X-08 | The map sampler can read outside its row at the seam (a possible crash on the last row) | **MERGE** to the terrain sampler (already planned as FU-01). Moves wrapped render samples in the last bits |
| S-04 | The dock's town thumbnail crops the river the City Viewer shows | **MERGE** to the viewer's rule. Moves thumbnails of river towns |

**Merge (no visible change expected)**

| Id | In plain words | Recommendation |
|---|---|---|
| S-02 | Three ways to write thousands | **MERGE** into FX-13's one helper (sign-aware form). The odd form is never given a negative number today |
| S-03 | Two menu walkers with different rules | **MERGE** to one walk; each surface keeps its own row filter. Gate: both lists unchanged |
| S-05 | Two sRGB thresholds (0.03928, 0.04045) | **MERGE** to 0.04045. No 8-bit colour falls between them |

**Keep both (each gets a comment saying why)**

| Id | In plain words | Recommendation |
|---|---|---|
| L-14 | Five test helpers count lakes in different ways | **KEEP**; the plan names one counter for "lake counts" (cells and bodies, seam-aware, on the drawn lakes) |
| L-18 | The shoreline is computed three ways (screen, export, deep-zoom tiles) | **KEEP**; they agree up to rounding and cannot agree exactly (the screen reads half-floats). Fix the docs that say "exactly" |
| L-20 | Settlements stay off a wider band round a lake than the drawn shore | **KEEP**; an intended margin, the reference's rule. Its missing seam wrap is golden-bound; not worth a switch alone |
| F-06 | The dome pocket fill does not wrap | **KEEP**; it works inside a small window round one dome and domes are never sited at the map edge. Not a seam defect |
| F-11 | Lakes and rivers come from two floods with different tie-break raises | **KEEP**; they need not match bit for bit, and neither can become the other without moving goldens or every river |
| others | L-19, X-09, X-10, X-11, M-02, M-03, M-04, M-06, N-05, D-01, O-04 | **KEEP**: frozen oracles, reference forms, or different functions that share a name |
| D-02 | `chamfer_dist` has no seam wrap | **FIX one side**: already in the plan as RX-07; no new decision |

**Needs measurement:** none as a blocker. F-05 and F-14 should bring a count of changed cells as evidence; F-11
has an optional agreement count (section 2).

**TRUE verdicts:** 5 flags, none turns a TRUE into a separate pass (section 3).
**Audit readings corrected:** 8 (section 4).

---

## 2. Per-item judgement

Format: what differs · which is right · deliberate? · recommendation · what it moves · risk and size.

### Lakes

**L-05 atlas without forced lakes.** `export_raster::AtlasFields::build` passes `forced = None`;
`compute_civilisation` (through `water_bodies_at`, `lib.rs`) passes `forced_lakes`. Audit reading confirmed.
- Right: the civ side. A forced lake is water because the user said so (Ruling BO), and the civ copy always
  carries it (`erode_bridge::force_lakes` writes `civ.water_bodies`). The atlas's own doc promises "what the civ
  layer scored against".
- Deliberate: no. The comment "no forced-lake mask, as before" came with the lake floor (`6f36b146`,
  2026-10-11); it records a carry-over, not a reason. No ruling exempts the atlas.
- **FIX one side:** pass `wg.forced_lake_mask()`.
- Moves: the atlas channels built from the classification (biome and wetland read it directly; what is
  derived from them follows) on worlds with forced lakes. No JS golden (forced lakes are a post-pass the goldens do not run). No saved data.
- Risk small, size small. Also correct the doc line.

**L-06 paint gate after project open.** `project_bridge::loaded_water_mask` passes `forced = None` on its
classify path.
- **Audit reading corrected (narrower).** The function first returns `civ.water_bodies` when a civ layer of the
  right length is loaded, and `project_open` restores civ (`self.civ = Some(civ)`) earlier in the same function
  than both `PaintEditor::new` sites. That copy includes forced lakes. The `None` path runs only for a project
  with no civ layer.
- Right: the mask should be passed; `merge_forced_lakes` has already run by then.
- Deliberate: no ("no mask, as before", `0bba2f97`, 2026-09-03).
- **FIX one side:** pass `self.forced_lake_mask()`.
- Moves: where new dabs may land after opening such a project. Paint already sitting on forced-lake cells in an
  old save stays (the fix gates new dabs; it deletes nothing). No golden.
- Risk small, size small.

**L-07 biome edge band without maar lakes.** `render::grid_biome_boundary_dist` passes `keep = None`; the drawn
map passes the volcano table. Confirmed.
- Right: the drawn map. The band exists to follow the water the map shows (its own doc: so the cached and
  uncached paths "cannot disagree about which cells are water").
- Deliberate: no. The band leg (`586718b0`) predates the maar exemption (`1153bbee`, Ruling DJ item 2).
- **FIX one side:** pass the table. `RenderCtx` holds a `VolcanoIndex`, not the `PlacedEdifice` slice, so both
  callers (`GridPrecompute::build_forced`, `RenderCtx::with_map_scale_forced`) need the slice plumbed.
- Moves: the water-edge band round restored maar lakes, only with `sdf_biomes > 0`. Frames only.
- Risk small, size small to medium (plumbing).

**L-08 the export gate's classification (test).** `export_digest::with_ctx` uses bare `build_water_bodies` and
`shore_field_forced`; the live export uses the floored, balanced classification. Confirmed.
- **FIX one side:** the gate calls `water_bodies_floored_balanced` and `shore_field_forced_with`. Test only;
  re-recorded once in RR. Until then the gate's doc should say what it does not cover.
- Risk small, size small.

**L-13 lake labels at the seam.** `labels::lake_features_styled` and `label_bridge::line::lake_cells` do not
wrap x; the classification does.
- **Audit reading corrected: this is deliberate.** `lake_features`' doc says: "No x-wrap, because a lake spanning
  the seam would be two bodies on screen anyway and the map is drawn flat" (`45b368d3`).
- Does the reason hold? For **where labels sit**, yes: a flat map shows two pieces and each needs its own label.
  For **the name**, no: one lake gets two different names (a printed world map labels both halves of a split
  feature with the same name). For **the size test**, no: a 30-cell lake split 15 / 15 fails
  `LAKE_LABEL_MIN_CELLS` (24) and gets no name at all.
- **FIX one side:** find lakes with wrap on world maps (one name, one size); keep one label per visible piece.
  `lake_cells` follows the same rule so the line stays on the named lake.
- Moves: wrapped worlds with a seam lake only. Names come from one stream in size order, so that lake's name
  and the names of all smaller lakes change. Not golden (`CIV_LAKE_NAME_RNG_SEED_INPUT`'s doc: the reference has
  no named lakes). **Owner point:** labels are saved (`annotations/labels.json`), and an override over a
  generated label survives a save (the F3 test in `project_bridge.rs`). How an override finds its generated
  label was **not traced**; a lake the user renamed is user data (Ruling LC item 12, NQ-2), so that key must be
  read before this lands.
- Risk medium (names move), size medium. Low priority.

**L-14 lake counters (harness).** Five counters differ in seam handling and in which classification they count.
Confirmed.
- **KEEP both** (each test counts what it tests). Adopt the audit's plan correction 9: C-2 and Q-2 report cells
  and 4-connected bodies with world wrap, over the drawn classification. Comment each counter with what it
  counts. `gf9_karst_carve::lake_bodies` needs wrap only if that test ever runs a world map.
- Moves nothing. Risk small.

**L-18 three shore bilinears.**
- **Audit reading corrected.** The shader does not read an f32 field: it reads a **half-float** texture
  (`render::f16_bits`, "the shore field's `RH` texture"). And only `is_lake_pixel` is a hard test (`s > 0`); the
  shader and the bake (`BakeFields::shore_cover`) both turn the value into anti-aliased coverage
  (`0.5 + v / fwidth`), so a last-bit difference moves coverage by a last bit, not a pixel.
- Right: all three contour the same field by the same convention. Exact equality between a GPU half-float and a
  CPU f64 is not achievable and not needed. Estimate, not measured: a half-float keeps 11 significant bits, so
  each corner value is off by at most 1 part in about 2000, and the zero contour between two corners moves by
  about that share of a cell.
- Deliberate: the half-float is (memory: its doc gives 86 MB against 172 MB at 8192 wide). The CPU grouping
  difference is accidental.
- **KEEP both**, and fix the prose: "exactly the water the base map draws" becomes "the same contour, equal up
  to rounding (the shader reads half-floats)".
- Moves nothing. Risk small. (Making the two CPU forms share one helper would move tile digests for no visible
  gain; not recommended.)

**L-19 `legacy_build_water_bodies`.** A frozen oracle; its doc forbids calling the live rule. **KEEP.**

**L-20 `civ_lake_flooded`.** `fill > h`, 8-neighbour, no x wrap, against the drawn shore's
`fill - LAKE_DEPTH > h` with wrap. Confirmed.
- Right: the wider test is right for its job. It keeps settlements off ground that is dry on the coarse map but
  inside the shore band; a margin, not a second shoreline.
- Deliberate: yes, the reference's `_civLakeFlooded`. The missing wrap is the reference's too.
- **KEEP both**, with a comment that the band up to `LAKE_DEPTH` is intended.
- The wrap: civ goldens do run wrapped worlds (`p.world = true` in at least five `golden_parity_*` tests), so a wrap fix
  here is golden-bound and would need a D-2 switch. Its effect is one column of sites beside a seam lake. Not
  worth a switch by itself; take it only if RX-07 / RX-08 already add one.
- Risk small.

### Late floods and the ocean

**F-04 flank-pit fill ignores the seam.** `edifice_pits::fill_edifice_flank_pits` has no `world`; its `nb` stops
at x = 0 and x = gw - 1, and a flank cell on the map edge is seeded as "drains off the map". Confirmed.
- Direction of the error: on a world map a flank cell in a seam column is an outlet that does not exist. A pit
  there is left unfilled, and a hollow that continues across the seam is under-filled. The classifier wraps, so
  it pools those cells: the small edifice lakes Ruling CO removes everywhere else.
- Right: wrap, as `dry_active_craters` in the same file does.
- Deliberate: no (no seam comment; `a0d0d1af`, shipped `21874074`).
- **FIX one side:** `fill_edifice_pits` and `fill_edifice_flank_pits` take `world`.
- Moves: wrapped app worlds with an edifice at the seam: a few cells by one f32 step, and the lakes those cells
  made. Not golden: `fill_edifice_pits: false` in `WorldParams::defaults`. No saved data; a regenerate of an old
  save gets the fix (D-2).
- Adjacent, not verified: `EdificeFrame::from_volcanic_field` measures distance without wrap, so an edifice
  across the seam may be recovered as two.
- Risk small, size small. It moves lake counts slightly: flag beside the parked lake-loss row.

**F-05 / O-09 the belt breach and "open sea".** `orogen::breach_belt_pits` does not wrap. The S22 open-sea flood
in `generate_terrain_inner` does not wrap and seeds x = 0 and x = gw - 1 on world maps too. Confirmed.
- Two separate things are wrong on world maps:
  1. **No wrap:** as F-04, belt cells in the seam columns are false outlets.
  2. **The ocean rule:** S22 says "open sea = below-sea cells connected to any map edge". The classifier says, on
     a world, "ocean = the largest below-sea component" (Ruling T), and it never treats the seam as an edge. A
     below-sea hollow that touches the seam is open sea to S22 (left alone) and a lake to the classifier.
- Right: the seam is not an edge. For the ocean, wrapping alone is not enough, and copying Ruling T alone is
  risky: a second, smaller sea that touches no pole row would become a "hollow", and the breach raises below-sea
  belt floors (the CB-4 `deep_sea` guard exists because that already happened once: land share 0.30 to 0.336).
  The safe rule on a world is the union: **below-sea cells wrap-connected to a pole row, or in the largest
  below-sea component**. That never fills what either rule calls sea.
- Deliberate: no (`782ec8c7`, Ruling CU item 1; no `world` in the block).
- **FIX one side:** one helper for the open-sea mask with `world`, used by S22 and by F-14; `breach_belt_pits`
  takes `world`.
- Moves: wrapped app worlds with belt relief: hollows at the seam, and any enclosed sea whose status changes.
  Not golden (`orogen_relief: false` at defaults, so `orogen_belt` is `None` on the parity path). No saved data.
- **Flag (Ruling LC item 2):** `POST_REFACTOR_DECISIONS.md` §1 (lake loss) names `breach_belt_pits`. This fix
  changes which hollows the breach drains on wrapped worlds, so it is put to the owner beside that row, not
  folded into R1.5 silently. It also sits inside C-2's moved stages; land it after C-2 so worlds re-baseline
  once.
- Evidence it should bring: the count of cells whose open-sea flag changes on the wrapped baseline worlds.
- Risk medium, size medium.

**F-06 `volcano_kinds::fill_new_pockets`.**
- **Audit reading corrected: not a seam defect.** The flood is local to a window round one dome, and the window's
  whole border is its outlet. The window is built clipped to the map (`late_kinds`), and a site must keep its
  disc clear of the map edge (the "edge" refusal: a dome's whole footprint, a maar's crater). So the map edge is
  one more window border, and a wrap would change nothing the dome made.
- What is true: `late_kinds` has no `world`, so on world maps no dome or maar is ever placed near the seam. That
  belongs with RX-07 / RX-08 if the owner wants it; it is not this flood.
- **KEEP both** (a separate, window-local pass), with that comment. Latent only: the neighbour test checks
  `a < 0` but not `a >= gw`, harmless while a window is narrower than the map.
- Moves nothing. Risk small.

**F-11 the lake raise against the routing raise.** `civ::build_water_bodies` raises by `1e-6` with the JS heap;
the routing surface (`hydrology::build_routing_surface_with`) raises by one f32 step or ε with index ties.
Confirmed, with one correction: the decision behind the routing surface is `DECISIONS.md` **§7o**
(depression-filled routing), not §7f (which is the skipped pre-carve flow).
- Must they agree bit for bit? No. Both raises are numerical devices to order a flat; a real lake surface is
  flat. What must agree is which depressions are lakes, and that is set by `LAKE_DEPTH`, the rain or balance
  test and the area floor, not by the raise. A `1e-6` step is 1/4000 of `LAKE_DEPTH`; it can only matter on a
  flat thousands of cells long.
- Which is right? The smaller raise is the more faithful one, but the `1e-6` is the reference's and the lake
  goldens are captured on it. Neither can be merged into the other as identity.
- Deliberate on both sides (JS golden; §7o).
- **KEEP both**, each with a comment naming the other and saying why they need not match.
- Optional evidence, inside C-2's "lake counts before and after": count depressions the carve kept as lakes that
  the classifier does not draw, and the reverse. If that count is material, one flood for lakes and rivers is a
  post-refactor candidate; it would move every lake and overlaps the parked lake-loss row, so it is not for R1.5.
- Moves nothing. Risk small.

**F-14 the dry-crater pool level's ocean.** `dry_active_craters` seeds the edge rows (and columns on flat maps)
and the below-sea cells connected to them. `build_water_bodies` also seeds every ocean cell, and on a world the
ocean is the largest below-sea component. Confirmed.
- Sign of the error: when the ocean touches neither pole row, this flood never starts from the sea. It crosses
  land from the pole rows, so every cell inland reads a pool level at least as high as the lowest pole-row
  cell. That is **too high**. A crater floor is then raised to that level less the margin, which can be above
  the crater's real spill: the crater is flattened or stands as a table. The function's own "must never raise a
  cell to or above its pool level" is broken in that case.
- Right: the classifier's seeding; the function's doc already claims to restate it. The same gap exists on a
  flat map with no below-sea cell on any edge (the classifier's "largest" fallback).
- Deliberate: the restatement is (terrain cannot call civ); the gap is not.
- **FIX one side:** seed the open-sea mask of F-05's helper (edge-connected, plus the largest component).
- Moves: only worlds whose ocean misses the pole rows and that have an active volcano with a pooled summit. Not
  golden (`dry_active_craters: false` at defaults). No saved data.
- Evidence it should bring: how many baseline worlds have such an ocean.
- Risk small, size small (shares F-05's helper).

### Heaps and samplers

**H-02 NaN in the water-body heap.** `wb_visit` pushes `filled[j]` with no NaN test; with a NaN the two heap
forms pop in different orders. Confirmed (both `pop` bodies read case by case; they agree for every NaN-free
input, ties included).
- Right: neither order is "right" with a NaN; a NaN height is a defect upstream. Generation's
  `clamp(0.0, world_top)` passes a NaN through, and no finite check on a loaded heightmap was found by grep
  (`cartalith-io`, `project_bridge.rs`), so NaN-freedom is assumed, not enforced.
- Deliberate: no.
- **FIX one side:** `build_water_bodies` states the precondition and asserts it at entry (debug), then H1 merges
  the heap as identity. Separately, a new small row: a loaded heightmap with a non-finite cell is reported at
  open (reported, never replaced with a plausible value). Whether such a save should still open is an owner
  question (user data).
- Moves: nothing on any valid world. Risk small, size small.

**X-08 `sample_bridge::bil_c` against `terrain::bil_c` (FU-01).**
- **Audit reading extended.** Two things, not one:
  1. For a tiny negative `fx`, `rem_euclid` returns `ww`, so `x0 = ww`. On the last row that index is past the
     slice: a panic inside a `#[func]` path, not only a wrong sample.
  2. The two wrap forms differ **for every wrapped sample**, not only that one: the terrain form
     `((fx % ww) + ww) % ww` rounds through `fx + ww`, so `tx` differs from the exact remainder in the last bits.
- Right: either form is fine for a render sample. Estimate, not measured: the difference is under 1e-12 of a
  cell on a 4096-wide grid (half the f64 spacing just above 4096). What matters is that
  one form exists and it cannot leave the row. The terrain form always lands in `[0, ww)`.
- Deliberate: no.
- **MERGE to `cartalith_terrain::bil_c`** in FU-01 itself, keeping the zero-size guard at the bridge. Then the
  later R2 move is identity, which D-4 requires. If FU-01 instead patches `rem_euclid` in place, the two stay
  different functions and X1 must not merge them.
- Moves: render-only samples on wrapped worlds, in the last bits (GT-lod and GT-info may move on wrapped worlds;
  re-recorded in RR). No golden, no saved data.
- Risk small, size small.

**X-09 `erosion::passes::bilin`.** The reference's four-weight sum; JS golden. **KEEP.**
**X-10 `planet_window::bilinear`.** Equal to `bil_c` on every finite field (read: at the edge it computes
`v(gw-2)*0 + v(gw-1)*1`). **KEEP**; merging buys nothing.
**X-11 `analysis::{box_h, box_v}`.** Count-normalised edges on purpose; its doc refuses the running sum. **KEEP.**

### Shell

**S-02 thousands helpers.** Confirmed. The `str(n)` form (`export_dialog._thousands`, `view3d_gate._grouped`)
would print `- 123 456`, but its callers pass pixel sizes and triangle counts, never negative.
- **MERGE** into FX-13's one helper, sign-aware, U+202F (`right_dock._thousands` already has that shape).
- Moves: the separator character, as FX-13 already plans. Risk small.

**S-03 menu walkers.** `command_index._walk_popup` skips blank and separator rows before it looks for a submenu
and never lists a submenu row; `shortcuts_dialog._walk_popup` descends always and records an accelerator on a
submenu row. Confirmed. One more difference: the command index refreshes dynamic popups before walking; the
shortcuts walk does not.
- Right: the jobs differ (commands against accelerators), so the **row filters** are both right. The **descent**
  rule should be one: descend into every submenu. Skipping a blank-titled submenu is an accident of statement
  order; a command inside one is still a command.
- Deliberate: the submenu accelerator is (its comment names `Preferences ▸ Art packs`); the blank-submenu skip
  is not (`deb68c75`, `f694934e`, both 2026-08-30).
- **MERGE** to one traversal with a per-surface row visitor. Gate: dump both lists before and after; they must
  be equal. If a blank-titled submenu exists, the command index gains its rows, and that is the correct result.
- Moves: nothing expected. Risk small, size small. `phone_menu.gd`'s walker was not opened; it must be read
  before it joins.

**S-04 `_plan_fit_box` without the water step.** Confirmed.
- Right: the viewer's. The thumbnail is the preview of that same view, and a river town drawn without its river
  reads as a dry town.
- Deliberate: no. The dock's comment says "If one moves the other must move with it". `fit_with_water` reached
  the viewer on 2026-11-15 (`3c863e07`) and never the dock. The dock's stated reason for a copy (the viewer's is
  an instance method) no longer holds for the water step: `fit_with_water` is `static`.
- **MERGE to the viewer's rule:** one static fit function both call.
- Moves: dock thumbnails of river towns whose water lies outside the built frame (the viewer's commit counted 37
  of 221 on seed 483920); those towns draw a little smaller (bounded by `WATER_FIT_MAX_GAP`). Frames only.
- Risk small, size small. Not an S1 identity step: a block-C frame change.

**S-05 luminance threshold.** `0.03928` (`map_overlay._lin`, `markdown_highlighter._luminance`, two tool
drives) against `0.04045` (`overlay_adjust.gd`, `adjust.rs`, the colour profile code). Confirmed.
- Right: `0.04045` is the sRGB standard's value (IEC 61966-2-1). `0.03928` is the figure printed in WCAG 2.0 and
  2.1. No 8-bit channel lies between them (10/255 = 0.0392, 11/255 = 0.0431), so every colour written as hex
  gives the same result. In between, the two arms differ by under 1e-6 (computed: 7.6e-7 at 0.03928, 4.8e-7 at
  0.04, 2e-9 at 0.04045), in line with the audit's figure.
- Deliberate: no; each was copied from its own source (`2dd5159d`, `3c8386c9`).
- **MERGE to `0.04045`**, with that comment. The probes and tool drives are independent oracles and may keep
  their own copy.
- Moves: nothing visible. Risk small.

### Confirm-keeps (opened at the code unless noted)

- **M-02 `landmark_seed`:** FNV step then a murmur finaliser per word (read at `landmark.rs`). Feeds generation.
  **KEEP**; must never be "simplified" to the shared fold.
- **M-03 `asset_store::content_hash`:** a multiply-xorshift on 8-byte words (read). Persisted in file names.
  **KEEP** whole.
- **M-04 `knowledge::gate::fnv`:** seeded basis (read). **KEEP.**
- **M-06 `assets::raster::item_hash`:** 32-bit, sampled bytes, the reference's `itemHash` (read). **KEEP.**
- **N-05 the paint material's noise:** its own SplitMix hash (read); `cartalith-spatial` has no noise
  dependency. **KEEP**; a UI texture, and switching it would change how existing colour paint draws.
- **D-01 `1.4142` in `build_age_field`:** golden-pinned; its comment says so (read). **KEEP.**
- **D-02 `chamfer_dist` without wrap:** its doc says "matching the reference". Already RX-07. No new decision.
- **O-04 the two climate refresh orders:** §7p and golden-pinned (doc read). **KEEP**; RX-01 covers it.

---

## 3. TRUE verdicts the plan merges as identity (X1 additions, H1, M1)

Read for this section: `sample_arr` (render, climate) and `terrain::bil_c`; the three `slope_at`; `box_h`
(diff), both `box_v`, `blur_once`, `smooth_orogeny`; `erosion::MinHeap`, `civ::DijkstraHeap`, `civ::MinHeap`;
every step-cost site; both `path_cost`; the fold line at every FNV basis site (scripted, then read);
`world_structure_derived` and `apply_world_structure_derivation`. X-01 and X-02 rest on the audit's empty diffs
(checked: both files are 0 bytes). S-01 was not re-read.

**None of these is a separate pass in disguise.** Each pair runs the same arithmetic on whatever it is given;
none hides a change of data or of causal place the way the two `consolidate` calls do. Five flags:

1. **H-03, the step-cost helper's signature.** The audit says `sea_lanes::search`'s `base` is "SQRT_2 or 1". It
   is not always: the caller's `base` closure can return `edge_cost`'s value (`civ/src/lib.rs`, the
   `Some(f) => f(i, j, dx, dy)` arm), and that closure is what `LaneIn { base: &base, .. }` hands to
   `sea_lanes::lane_paths`, whose `search(inp, ..)` multiplies it (`(inp.base)(gi, gj, dx, dy)`). A helper taking `diag: bool` is not identity there. Define it on the
   length: `step_cost(len: f64, a: f64, b: f64) = len * 0.5 * (a + b)`. With that, every site is identity (all
   widen to f64 before the add: checked at `road_dijkstra_multi`, `spheres`, `way_merge::step`, both
   `path_cost`, urban `astar`).
2. **X-04 and X-07, equal values, different cost.** `terrain::box_v` is the blocked, parallel form with a
   `w * h` scratch; `render::box_v` is serial with none. The merge must go **to terrain's** (the other direction
   loses its measured speed-up), and then the render callers (`smooth_sea_h`, `blur_once`, the sculpt-live path)
   gain a scratch buffer of four bytes a cell: about 172 MB at the 8192-wide ceiling (the figure `f16_bits`' doc
   gives for four bytes a cell). Identity for digests; check OG-7's timing and the memory
   ceiling on the devices.
3. **X-05, true only for a grid of at least one cell.** On an empty grid the copies fail differently (render
   underflows `gw - 1`; the others panic in `clamp`). Callers guard today (`shore_cover` returns early). Keep
   the guard at each caller when merging.
4. **X-08 is a precondition of X1's `bil_c` family** (see X-08 above): after FU-01, `sample_bridge::bil_c` is
   identity with `terrain::bil_c` only if FU-01 adopts the terrain form. Decide that in FU-01, not in R2.
5. **M-01, sites missing from the framing table.** `cartalith_terrain::stage_trace::fnv` (not a test module) and
   the gate module `world_digest` produce values the R2-0 gates record. They belong in the "must stay
   bit-identical" row. Every fold read is xor-then-multiply (FNV-1a); no multiply-first site was found. Not
   read: the two folds in `device_stage_bench` (the basis lines were found, the fold lines were not in the
   window read) and `lod_worker`'s word-wise digest (M-07, a different function by its own doc).

Confirmed without a flag: X-01, X-02, X-03 (keep the audit's length assertions), X-06 (all three end in
`cartalith_jsmath::js_hypot`), H-01 (erosion's moving-hole heap against the swap form in `civ::DijkstraHeap`
and urban `astar`'s `push` / `pop`, all read; given H-02's precondition; the design already makes the storage
grow),
H-04 (keep the audit's note: the two differ only for a path of fewer than two cells, by the sign of zero),
M-05, O-05 (the three formulas are token-equal; only the gate differs).

---

## 4. Audit readings corrected

1. **L-13** is deliberate (a seam comment exists in `lake_features`' doc), not accidental-looking.
2. **L-06** affects only a project opened without a civ layer.
3. **L-18:** the shader reads half-floats, and only `is_lake_pixel` is a hard test.
4. **F-06** is a window-local flood whose sites avoid the map edge; no seam defect in it.
5. **F-05:** wrapping alone does not fix it; the ocean rule differs too, and Ruling T's rule alone is unsafe
   for the breach.
6. **F-11** cites `DECISIONS.md` §7f; the routing decision is §7o.
7. **X-08:** the two forms differ on every wrapped sample (last bits), and the out-of-row read can panic.
8. **H-03:** `sea_lanes`' step length is not always SQRT_2 or 1.

## 5. False prose found in files this review does not own

- `export_raster.rs`, `AtlasFields::build`: "Same call order and arguments as `compute_civilisation`" (L-05).
- `render.rs`, the shore docs: "exactly the water the base map draws" (L-18).
- `edifice_pits.rs`, `dry_active_craters`: "`build_water_bodies`' rule" (it omits the ocean seeding, F-14).
- `right_dock.gd`, `_plan_fit_box`: "in `_fit_box()`'s order and for its reasons" (S-04).
- `export_digest.rs`, `with_ctx`: says it transcribes the live call order (L-08).

## 6. Suggested order if the owner approves

- **With FU-01:** X-08.
- **Block C (frames only):** S-04, then S-02 with FX-13, S-03 and S-05 with S1 / FX-15c.
- **Block D, small, any time:** L-05, L-06, L-07, H-02's assert.
- **Block D, after C-2 (they sit in its moved stages):** F-04, F-14, then F-05 with the owner's lake-loss
  decision in view.
- **RR:** L-08.
- **Last, owner's call:** L-13.
