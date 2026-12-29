# Editing tools (PhotoCraft- and MapTiler-inspired) — scope document

> **Lean since 2026-11-29 (Ruling IG).** Milestones D, C, E and F are built (`STATUS.md`); the original, with every built milestone's design, acceptance and batch text, is frozen as `archive/EDITING_TOOLS_SCOPE_2026-11-29.md`. Kept: what fixes the scope, the sources, the order and gates, the risks, what is not touched, the owner questions, and the milestones with open work (ET-C2, ET-D4, ET-D5) and the two whose wording code quotes (ET-E3, ET-E4). Open rows are in `OUTSTANDING_WORK.md`.

Filed 2026-10-11, from the owner's request of 2026-10-10 (`OUTSTANDING_WORK.md`
row **"PhotoCraft-inspired editing tools: brush engine, gradient editor, colour
management, adjustment layers; and MapTiler-style style handling"**). This
document **defines** milestones; it carries no status column. Whether any of it
is built is `cartalith-native/docs/STATUS.md`'s answer, per `CLAUDE.md`'s "One
place holds state" rule. Where this document says what exists, it says which
symbol was opened to establish it, on 2026-10-11.

Milestone ids are `ET-` (editing tools). A grep of every `*.md` in the
repository on 2026-10-11 found no other `ET-` numbering.

## 1. What fixes the scope

The scope is not this document's to choose. Three owner rulings set it
(`LARGE_ITEM_RULINGS.md`):

- **Ruling BX item 4 (2026-10-10)**: *"(C) adjustment stacks are PER LAYER
  (terrain, water, labels/overlays), not one whole-map stack; (D) the brush
  engine applies to biome/colour paint, height sculpt, and river/road drawing;
  (E) colour management covers exported PNGs with an embedded profile, a print
  (CMYK) gamut warning in the picker, wide-gamut/HDR display, and importing
  images with profiles; (F) a Look control with hue, saturation and brightness
  sliders plus dark/light/pastel variants of each preset."*
- **Ruling BZ item 1 (2026-10-10)**: *"Editing tools build order: D, C, E, F."*
- **Ruling BZ item 5 (2026-10-10)**, the part that touches this work: (b)
  *"Colour relief (`ramp_strength`) keeps its shipped default of 0"*, with the
  hint under the ramp rows saying why ramp edits are invisible at 0. Milestone
  B's ramp bar therefore edits a ramp that the default look does not show.
  Nothing below changes that default.

Two older rulings bind parts of it:

- **Ruling BY item 2 (2026-10-10)**: one shared undo/redo history for look
  edits, *"ramp stops, biome colours, style presets and later adjustment
  stacks"*, one entry per gesture, separate from the heightmap undo. Milestone
  C must extend that history; it must not grow a second one.
- **The 2026-08-31 interrogation rulings** (top of `LARGE_ITEM_RULINGS.md`):
  *Paint brush falloff* is a deliberate divergence from the reference and must
  be recorded in `DECISIONS.md` (it is, §7k); *Colour management* "touches the
  one surface every golden-parity fixture pins", so it ships behind a default
  that leaves sRGB byte-identical or re-baselines deliberately and says so.
- **Ruling AN (2026-09-23)**: build toward HDR/wide-gamut output; the three
  finishing stages became one pass with one quantiser (`render::finish_rgb`).
  HDR output itself was explicitly **not** part of that ruling.
- **`DECISIONS.md` §7p (2026-09-23)**: a deliberate engine or graphics change
  away from the legacy HTML is the correct behaviour, and the superseded
  approach is scrubbed rather than dual-pathed. Every milestone below is new
  engine or shell work with no reference counterpart; none is a parity port.

## 2. Sources read, and how they were used

**This repository's code** is the primary evidence. Each section names the
symbols it opened.

**External sources**, read on 2026-10-11 as documentation only. No code was
copied, and none may be: PhotoCraft is MIT/Apache-2.0 and egui-based, so its
patterns can be adapted, and any adapted code needs attribution in the style of
an `ATTRIBUTION.md`. Several of these pages were read through a
summarising fetch rather than line by line. A figure taken from one is marked
*(as read via summary)*, and it must be re-read at the source before it is
pinned in code.

| Source | URL | What it was used for |
|---|---|---|
| PhotoCraft repository front page | https://github.com/storytold/photocraft | Licence (MIT or Apache-2.0); crate layout; the "engine first, thin egui UI" split |
| PhotoCraft `crates/paint/src/dynamics.rs` | https://raw.githubusercontent.com/storytold/photocraft/main/crates/paint/src/dynamics.rs | Dynamics inputs (pressure, tilt, rotation, direction, fade, speed). The scalar control law `(min + (1 − min) × control) × (1 − jitter × random)`, clamped to `min`. A seeded RNG keyed by stroke seed, dab index and stream, so that *"feed points in any chunking, get the same dabs"* *(as read via summary)* |
| PhotoCraft `crates/paint/src/brush.rs` | https://raw.githubusercontent.com/storytold/photocraft/main/crates/paint/src/brush.rs | Spacing as a fraction of diameter (default 0.1). Scatter: both axes, count 1–16, count jitter, maximum amount 10.0 (= 1000 %) *(as read via summary)* |
| PhotoCraft `crates/paint/src/symmetry.rs` | https://raw.githubusercontent.com/storytold/photocraft/main/crates/paint/src/symmetry.rs | Symmetry modes vertical, horizontal, dual and diagonal. An axis is a centre plus a rotation. Reflected passes keep pressure and tilt *(as read via summary)* |
| PhotoCraft `ui-egui/src/gradient_ui.rs` | https://raw.githubusercontent.com/storytold/photocraft/main/crates/ui-egui/src/gradient_ui.rs | Already the model for milestone B. Its tear-off distance is 36 pt and its grab zone 8 pt; `ramp_bar.gd` uses its own 24 px `DELETE_DIST`, labelled a judgement |
| PhotoCraft `ui-egui/src/color_picker_ui.rs` | https://raw.githubusercontent.com/storytold/photocraft/main/crates/ui-egui/src/color_picker_ui.rs | Print-gamut warning: an RGB→CMYK→RGB round trip; out of gamut when ΔE > 3.0; a warning triangle plus a clickable "nearest printable colour" swatch *(as read via summary)* |
| PhotoCraft `crates/cms/src/gamut.rs`, `builtin.rs` | https://raw.githubusercontent.com/storytold/photocraft/main/crates/cms/src/gamut.rs and `.../builtin.rs` | The gamut check is a relative-colorimetric round trip to Lab, judged by ΔE76 with a default threshold of 4.0. Soft-proof CLUTs are 33³ (RGB) and 17⁴ (CMYK). The built-in "coated CMYK" profile is *synthetic* (300 % total ink, medium GCR) and CC0, **not** FOGRA or SWOP characterisation data *(as read via summary)*. **Note:** the picker's 3.0 and `gamut.rs`'s 4.0 disagree, so neither is adopted here (§6, ET-E3) |
| MapTiler, "Maps and styles basics" | https://docs.maptiler.com/guides/map-design/maps-and-styles-basics/ | Vocabulary: a *style* is a `style.json`; *layers*; *layer groups ("blocks")*; a *Quick edits* panel for palette and fonts |
| MapTiler, "Quick map editing" | https://docs.maptiler.com/guides/map-design/quick-map-editing/ | Quick edits adjusts colours by a picker **or** by hue, saturation and lightness. The page does not say whether the sliders are global or per group |
| MapTiler, style editor announcement (2023-08) | https://www.maptiler.com/news/2023/08/design-amazing-maps-with-our-new-style-editor/ | *"Using sliders, you can instantly remove all the color from the style or completely change the hue."* *"Selecting groups or individual layers gives you increasing levels of control over their appearance."* |
| MapTiler SDK, map styles | https://docs.maptiler.com/sdk-js/api/map-styles/ | Variants: *"Each reference style offers a range of variants that contain the same level of information and serve the same purpose, but use different color schemes"* (e.g. `BRIGHT.DARK`, `.LIGHT`, `.PASTEL`). An unknown variant falls back to the default style |
| Krita manual, brush tips and brush options | https://docs.krita.org/en/reference_manual/brushes/brush_settings/brush_tips.html, `.../options.html` | Spacing; scatter axes (X along the stroke, Y perpendicular, *"has the most effect"*); sensors drive options. Krita's sensor page returned 404, so the sensor-curve mechanism was **not verified** there |
| Godot 4.7 class reference, `InputEventMouseMotion`, `InputEventScreenDrag` | https://docs.godotengine.org/en/stable/classes/class_inputeventmousemotion.html, `.../class_inputeventscreendrag.html` | Both carry `pressure` (0..1), `tilt` (−1..1 per axis) and `pen_inverted` |
| Godot 4.7 class reference, `ColorPicker` | https://docs.godotengine.org/en/stable/classes/class_colorpicker.html | Modes RGB, HSV, LINEAR and OKHSL. **No CMYK mode** |
| Godot, "HDR output arrives in Godot 4.7" | https://godotengine.org/article/hdr-output-arrives-in-godot-4-7/ | HDR output on **Forward+ and Mobile only, not Compatibility**. Windows needs D3D12. Android is *"planned for a future Godot release"* |
| W3C PNG Specification, Third Edition (Recommendation, 24 June 2025) | https://www.w3.org/TR/png-3/ | Colour-chunk precedence cICP > iCCP > sRGB > cHRM/gAMA. iCCP and sRGB should not both be present. cICP carries BT.2100 PQ/HLG for HDR |
| ICC, specification page | https://www.color.org/icc_specs2.xalter | The current specification is ICC.1:2022 (profile version 4.4.0.0). The PDF itself could not be read here, so rendering-intent wording is cited from the lcms2 and PhotoCraft pages, not from ICC.1 |
| Little CMS | https://www.littlecms.com/color-engine/ | MIT; soft-proofing and gamut checking exist as features. Its API names were **not verified** (the API PDF was not read) |
| Björn Ottosson, "A perceptual color space for image processing" (2020-12-23) | https://bottosson.github.io/posts/oklab/ | Oklab/OkLCh, for hue, saturation and lightness edits that keep perceived lightness and hue independent |
| `png` 0.18.1 and `moxcms` 0.8.1 sources, in this machine's cargo registry | `~/.cargo/registry/src/*/png-0.18.1`, `.../moxcms-0.8.1` | See §6. Read, not run |

**Not read, and labelled wherever used:** the CIEDE2000 formula paper
(Sharma, Wu and Dalal, 2005). It is named as the better ΔE in §6 from general
knowledge only.

## 3. What exists today

### 3.1 Milestones A and B, and the shared look history (commits read with `git show --stat`)

What the look history and milestones A and B shipped when this scope was written; the shipped shape is read at the symbols (`look_history.gd`, `adjust.rs`, `adjust_panel.gd`). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### 3.2 The brushes (for D)

The brush inventory when scoped (paint, sculpt, road and splat brushes and their constants) that D1-D5 replaced with one stroke engine, `cartalith-spatial`'s `stroke.rs`. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### 3.3 The look pipeline (for C, E and F)

The look pipeline when scoped (`finish_rgb`, the style presets, the colour terms, and the "Imports" path, `decode_png`); read it at the symbols. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

## 4. Milestone D — the brush engine (first, per Ruling BZ item 1)

**Goal.** Give the three drawing tools one deterministic stroke engine:
- pressure and tilt dynamics;
- spacing;
- symmetry;
- scatter;
- falloff on top of `PaintStamp::with_falloff`.

The tools are biome/colour paint, height sculpt (including the River feature)
and road drawing.

**Shared invariants for every D batch:**
- With every new control at its default, each tool emits **exactly** today's
  stamps. This is identity by control flow (a gate that skips the engine), not
  identity by arithmetic.
- `golden_parity_paint`, `golden_parity_sculpt` and every `golden_parity_*`
  stay unmoved.
- Pressure that the device did not report is **absent**, never `1.0` or `0.0`:
  *"never encode no value as a plausible value"*. *Not verified:* what
  `pressure` a plain mouse reports in Godot 4.7 on Windows. ET-D2 measures it
  before any default is chosen.
- Randomness (scatter, jitter) is a pure function of `(stroke seed, dab index,
  stream)`, as in PhotoCraft's `dynamics.rs`. The same input samples, delivered
  in any chunking, give the same dabs.
- Recording obligation: when D lands, `DECISIONS.md` gains a §7k-adjacent entry
  for the brush engine's divergences: spacing, dynamics and symmetry all have no
  reference counterpart. The 2026-08-31 falloff ruling set this precedent.

### ET-D1 — the stroke engine core (Rust, `godot`-free)

Built: `cartalith-spatial` `stroke.rs`, a `godot`-free stroke engine (spacing along the polyline with the remainder carried, optional pulled-string smoothing, dynamics from pressure, tilt, speed or fade, scatter capped at 16). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-D2 — paint on the engine (biome / terrain / splat)

Built: paint (biome, terrain, splat) on the engine; owner question OQ-4 (default yes): the `stroke_end` group is one draft-history unit. Open: a pen press point carries no pressure, by construction (`OUTSTANDING_WORK.md`). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-D3 — sculpt on the engine (height, including River)

Built: sculpt (height, including River) on the engine. Open: the same pen press point. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-D4 — road drawing on the engine

**Design.**
- The Way tool gains a **drag-to-draw** gesture. The pointer path runs through
  D1 with spacing in **cells** (not diameters; a road has no tip) and smoothing,
  and each emitted point becomes a waypoint (`way_append_point`).
- Commit still routes every leg by least-cost Dijkstra. The module doc's "no
  freehand way mode" stands unless OQ-6 overturns it.
- Symmetry commits mirrored waypoint lists as separate ways.
- Pressure, tilt and scatter have no meaning for a way (a way has a type, not a
  width per point), so they are not offered. The options row must not draw them
  (no enabled-and-inert control).
- Clicks keep working exactly as today.

**Files.**
- `godot-project/shell/workspaces/infrastructure_workspace.gd`
- `crates/cartalith-godot/src/infra_tools_bridge.rs`, only if symmetry needs an
  engine-side multi-draft commit. Otherwise the shell commits N drafts in
  sequence.

**Untouched.** `civ_commit_way` and its routing, Route, Measure, Region select.

**Acceptance:**
- A scripted drag with spacing *k* cells yields waypoints no further than *k*
  apart along the path, and the committed way passes within one cell of every
  waypoint (snap rules unchanged).
- A click-only way commits byte-identically to today (same `ways` entry).
- A mirrored drag commits two ways whose geometry mirrors within the routing's
  own tolerance. Measure it, then state the bar: least-cost routing over
  asymmetric terrain is **not** expected to mirror exactly, and saying so is
  part of the acceptance.

**Verification.** A windowed probe, the parse check, and `cargo test
--workspace` if Rust moved.

**Risks.**
- Many waypoints make many Dijkstra legs. Measure commit time for a 200-waypoint
  drag (median with min..max, harness run alone) before choosing the default
  spacing.
- Snap-to-place on every dense waypoint may zig-zag. Snap only the first and
  last point of a drag (judgement), and say so in the code.

**Batch.** One lane (GDScript), plus a Rust lane only if the engine-side commit
is needed.

### ET-D5 — the brush controls (tool options bar and dock)

**Design.**
- Add `spacing`, `pressure` (on/off plus target: size / softness for paint,
  strength for sculpt), `symmetry` (mode plus a centre picked on the map, drawn
  by `tool_overlay.gd`) and `scatter` to the tool options rows.
- These follow `archive/design/Cartalith Paint Toolbar.dc.html`'s two-row bar and its
  drawn defaults (`spacing 18 %`, `pressure on`, `symmetry off`).
- `presets ▾` stays out of this milestone (no design for its contents).
- `scatter` has no artboard. Derive its row from the bar's own vocabulary
  (`CLAUDE.md`'s canvas rule), or leave it to the dock.

**Files.** `godot-project/shell/tool_bar.gd`,
`godot-project/shell/workspaces/world_workspace.gd` (tool-option builders),
`godot-project/shell/tool_overlay.gd` (the symmetry axis), and
`godot-project/shell/workspaces/infrastructure_workspace.gd` (Way row).

**Acceptance:**
- Each control changes the engine state it names. Read it back through the
  bridge, then draw a stroke and measure the effect (D2/D3/D4's bars).
- On the phone layout, every new control is reachable through the real tab and
  sheet path with no forced reveal (`MISTAKES.md`, Ruling BR), and meets the
  44 px floor.

**Verification.** A windowed probe at desktop, tablet and phone densities,
pressing edges rather than centres, plus the parse check.

**Batch.** Two lanes, file-disjoint: (1) `tool_bar.gd` + `tool_overlay.gd`; (2)
the two workspace files.

## 5. Milestone C — per-layer, non-destructive adjustment stacks

**Goal (Ruling BX item 4).** One ordered, toggleable adjustment list **per
layer**: terrain, water, and labels/overlays. Each adjustment is
non-destructive (it never writes a field or a committed colour table) and is
undoable through the shared look history.

**Adjustment kinds** (from the row): **Levels** (in-black, in-white, gamma,
out-black, out-white), **Curves** (a fixed small number of control points,
monotone interpolation; the count is a judgement), **Hue/Saturation/Lightness**
in OkLCh (Ottosson 2020; hue rotates without shifting perceived lightness), and
**Gradient map** (luminance → an `ElevationRamp`-shaped stop table, reusing
`ElevationRamp::sample`). Each entry has `{kind, enabled, opacity 0..1,
params}`.

### ET-C1 — the adjustment model and its maths (Rust)

Built: the adjustment model and its maths in Rust (`adjust.rs`: levels, curves, hue/saturation/lightness). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-C2 — terrain and water stacks inside `finish_rgb`

**Design.**
- `finish_rgb` gains a fourth input: `layers: Option<(&AdjustStack,
  &AdjustStack, &[u8])>`, meaning terrain stack, water stack, and a per-pixel
  **water weight** `0..=255`.
- In `finish_px` the stacks run **after the grade and before the display
  matrix**. The display transform stays last, and still only the single
  quantiser exists: `c' = mix(terrain.apply(c), water.apply(c), w/255)`.
- The weight buffer is **empty** whenever both stacks are identity or the two
  are equal. In that case the per-pixel cost is one length check, the same rule
  `build_grade_influence` follows.
- **Why after the light and grade, not inside `land_color`/`sea_color_core`.**
  `cell_color` quantises to a byte before `finish_rgb`, so adjusting there would
  add a second quantisation, contrary to Ruling AN. It would also act before the
  hillshade multiply, so a user's Levels would be reshaped by lighting, which is
  not what adjusting the look of the water means.
- **Where `w` comes from: each consumer's own water decision, never a second
  classifier** (`MISTAKES.md` "Add a capability…": derive from every consumer
  path).
  - **Screen** (`build_color_texture`): the per-cell water classification the
    texture's own sea/lake branch uses. The antialiased coast is the shader's
    blend of two already-adjusted texels, so no fractional weight is needed.
  - **River colour texture** (`river_color`, *"the map with every river at full
    coverage"*): `w` is the river coverage that texture paints with, maximised
    with cell water.
  - **Export bake and banded export** (`BakeFields::pixel`, `bake_export_band`):
    the branch that chooses sea, lake (`bake_lake_at`) or river paint
    (`river_field::pixel_paint`).
  - **LOD tiles** (`render_biome_tile_rgba`): its own water branch.
- **Memory.** One byte per pixel on top of `export_raster.rs`'s measured 23 B/px
  `PEAK_BYTES_PER_PIXEL`. The gate's measurement must be **redone**, not
  incremented by assumption.

**Files.**
- `crates/cartalith-render/src/render.rs` (`finish_rgb`, `finish_px`,
  `finish_raster`, the four call sites' weight plumbing)
- `crates/cartalith-godot/src/lib.rs` (`build_color_texture`, the river colour
  texture, `#[func] get/set_adjust_stack(layer)`)
- `crates/cartalith-godot/src/export_raster.rs`
- `crates/cartalith-render/src/lod_bridge.rs` (tile caller)
- `crates/cartalith-render/src/river_field.rs` (only if the weight is read
  there)

**Untouched.** `LayerStack` and its blend modes, the grade, `ColorSpace`,
`cell_color`, `land_color`, `sea_color_core`.

**Acceptance:**
- **Byte identity at rest:** `tests/render_it/color_space.rs`'s `FINISHED_RENDER_FNV1A`
  and `tests/render_it/layer_stack.rs`'s digests are unmoved, and every `golden_parity_*`
  is unmoved.
- A water-only Levels move changes bytes only where `w > 0`. Count the moved
  pixels inside land cells away from the coast band: it must be 0. Count inside
  water: > 0. Do this for **each** of the four consumers (screen, export, banded
  export, LOD tile) plus the river colour texture. A consumer that does not move
  is the `with_lakes` defect again.
- Screen equals export in the working space, byte for byte, with a non-identity
  water stack (extend `_exportraster_probe.gd` §13).
- The cache keys include the stacks: `lod_cache_key` and `river_paint_key`
  change when a stack changes, and a stale LOD tile after a stack edit is a
  failure.

**Verification.**
- `cargo test --workspace`.
- A windowed probe from a scratch copy: before/after captures at a pinned view.
  Assert on a palette-agnostic measure or a forced palette (`MISTAKES.md`
  "Assert on pixels").
- The export probe.
- The `.dll`/`.rs` mtimes stated.

**Risks.**
- The shore and river shader (`map_shore.gdshader`) blends texels and paints
  rivers from `river_color`. A seam at a river bank is possible if the base
  texture and `river_color` disagree on `w`. Acceptance: no colour step greater
  than 1 LSB across a river bank in a capture with a strong water-only
  adjustment (the RIM seam method).
- Cost: measure the stack pass at 2048² (median with min..max, run alone)
  against `finish_rgb` at rest.

**Batch.** Two lanes, file-disjoint:
- (1) `render.rs` and `lod_bridge.rs`;
- (2) `export_raster.rs`, the `lib.rs` texture builders and the `#[func]`s.

They are joined by a signature agreed in the brief. The verifier owns the
cross-consumer byte census.

### ET-C3 — the labels/overlays stack (GDScript)

Built: the labels and overlays stack in GDScript. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-C4 — the stack panel, history and persistence

Built: the stack panel (`adjust_panel.gd`), history and persistence. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

## 6. Milestone E — colour management

**Standing constraint.** The default must leave sRGB byte-identical
(2026-08-31 ruling). Embedding a profile changes the **file** bytes of an export
but not its **pixel** bytes. Which of the two the existing export probes compare
must be checked at `_exportraster_probe.gd` before E1's acceptance is written.
OQ-3 asks the owner about the default.

**Library.**
- `moxcms` 0.8.1 is already in `Cargo.lock` as a dependency of `image` 0.25.10.
  It is BSD-3-Clause OR Apache-2.0 and pure Rust.
- Its source (read, not run) has `ColorProfile::new_srgb`, `new_display_p3`,
  `new_display_p3_pq`, `new_bt2020_pq` and `new_from_slice`. It has 8-bit
  transforms, a profile `encode()` (`writer.rs`) and CMYK⇄RGB support. It has
  **no built-in CMYK profile**.
- Using it directly needs a `Cargo.toml` edit in `cartalith-godot` and/or
  `cartalith-assets`, which this document may not make. The coordinator must
  authorise it.
- `png` 0.18.1's encoder (read) writes `sRGB` (`Encoder::set_source_srgb`),
  `gAMA`/`cHRM` and `iCCP` (`Info::icc_profile`).
- Its encoder has no cICP writer: grep found `cICP` only in the decoder and the
  chunk table. The raw `Writer::write_chunk` route is unverified.
- `image` 0.25.10's PNG encoder has `ImageEncoder::set_icc_profile` (read in
  `codecs/png.rs`).

### ET-E1 — tagged PNG exports

Built: tagged PNG exports (`export_options.rs`, `export_raster.rs`). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-E2 — importing images with profiles

Built: importing images with profiles (`colour_import_tests.rs`; same bytes as `decode_png`). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-E3 — the print (CMYK) gamut warning in the picker

**Design.**
- A `#[func] color_print_gamut(c: Color) -> Dictionary` round-trips sRGB → CMYK
  (relative colorimetric) → sRGB and returns `{delta_e, in_gamut, nearest}`.
- It **omits every key** when no CMYK profile is loaded. It never reports "in
  gamut" for "not checked".
- `confirmable_color`'s was/now row gains a warning glyph plus a clickable
  nearest-printable swatch. That is PhotoCraft's picker pattern; Godot 4.7's
  `ColorPicker` has no CMYK mode, so no CMYK sliders are built.
- **The ΔE threshold is not adopted from PhotoCraft**, whose two files disagree
  (3.0 in the picker, 4.0 in `gamut.rs`, both as read via summary). This
  document recommends CIEDE2000 (not verified here) with the threshold put to
  the owner as part of OQ-2, or measured against the chosen profile's own
  round-trip noise floor on in-gamut colours.
- The profile source is OQ-2.

**Files.**
- a new `crates/cartalith-render/src/print_gamut.rs`
- `lib.rs` (one `#[func]`)
- `godot-project/shell/dcc_widgets.gd` (`confirmable_color` only)
- `godot-project/shell/engine_bridge.gd`

**Acceptance:**
- Without a profile, the warning is absent: the probe asserts the glyph is not
  drawn, and the bridge dictionary is empty.
- With a profile, a known in-gamut neutral (128, 128, 128) is in gamut, and
  saturated sRGB blue (0, 0, 255) is flagged. Confirm that against the profile
  before pinning; it is expected for coated-paper profiles, not assumed.
- Clicking the swatch sets the picker to `nearest`, which is itself in gamut.
- Mutation: invert the threshold comparison, and both literal tests go red.

**Batch.** Two lanes: Rust (`print_gamut.rs`, `lib.rs`) and GDScript
(`dcc_widgets.gd`, `engine_bridge.gd`).

### ET-E4 — wide-gamut display everywhere, and HDR

**Design, the wide-gamut part (buildable).** `ColorSpace::DisplayP3` reaches the
terrain raster only; overlays and chrome stay sRGB numbers (`apply_color_space`'s
own stated boundary). Extend it to the map overlays: ET-C3's
`overlay_adjust.gd` applies the same `SRGB_TO_P3` encode last when the display
space is P3. The DCC chrome stays sRGB, and the panel says so.

**Design, the HDR part (blocked, not designed further here).**
- Godot 4.7 supports HDR output on Forward+ and Mobile only, **not** on
  Compatibility.
- This project ships `gl_compatibility`. `forward_plus` and `mobile` lose the
  device on the owner's RX 7800 XT (`3D_TERRAIN_RENDER_RESEARCH.md`).
- Android HDR is not in 4.7.
- HDR display is therefore unbuildable without a renderer change that has failed
  on the owner's hardware. OQ-1 asks what to do.
- The engine-side HDR step Ruling AN names (dropping `finish_px`'s per-stage
  clamps and writing a deeper encoder, e.g. 16-bit PNG plus cICP PQ) is
  renderer-independent. It is listed as a possible alternative in OQ-1, not
  scheduled.

**Files (wide-gamut part).** `godot-project/shell/overlay_adjust.gd` (from C3),
`godot-project/map_overlay.gd` (no new resolution points; C3's function is
reused).

**Acceptance.**
- In P3 mode, an overlay ink of sRGB (255, 0, 0) is drawn as the `SRGB_TO_P3`
  encode of it, matching the Rust value to 1/255.
- In sRGB mode nothing moves, value for value.

**Batch.** One GDScript lane. It depends on C3.

## 7. Milestone F — the Look control

**Goal (Ruling BX item 4).** Hue, saturation and brightness sliders, plus dark,
light and pastel variants of each style preset. The model is MapTiler's Quick
edits (sliders over the whole map or a layer group) and its reference-style
variants: *"the same level of information… different color schemes"*.

### ET-F1 — Look sliders as a quick edit over C's stacks

Built: Look sliders as a quick edit over C's stacks. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-F2 — dark, light and pastel variants per preset

Built: Dark, Light and Pastel variants per preset (`STYLE_VARIANTS`). Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

### ET-F3 — variants in history, saves and saved looks

Built: variants recorded in history, saves and saved looks. Cut 2026-11-29 (Ruling IG); the design, acceptance and batch text is in `archive/EDITING_TOOLS_SCOPE_2026-11-29.md` under the same heading.

## 8. Order, batches and gates

- **Order (Ruling BZ item 1):** D (D1 → D2 → D3 → D4 → D5), then C (C1 → C2 →
  C3 → C4), then E (E1, E2, E3, E4; E4 needs C3), then F (F1 → F2 → F3).
- **At most two agents per batch, file-disjoint** (standing instruction). No two
  batches at once, and no dispatch while a verifier runs.
- **Every batch's verifier checks:**
  - the `cargo test --workspace` total, quoted from the run;
  - a parse check of every touched `.gd` plus `shell/app.gd`;
  - a windowed probe from a scratch project copy with its own `config/name`;
  - `.dll`/`.rs` mtimes;
  - that every new probe fails against the pre-change tree;
  - the annotation rule (Ruling BK): every new function, type and constant
    documented, every constant sourced or labelled a judgement, every test
    opening with what it protects.
- **Goldens:** no milestone here moves a `golden_parity_*` test, and none has a
  ruling to. A milestone that finds it must stops and asks.

## 9. Risks across the whole scope

1. **Consumers missed.** C2 and E1/E4 each have four or five render/export
   consumers. The 2026-09-24 `with_lakes` defect (attached to both export paths
   and moved 0 bytes) is the pattern. Every acceptance above is a per-consumer
   byte census.
2. **Pressure from devices that do not report it.** If a mouse reports `0.0`,
   pressure-to-size would shrink every mouse dab to the minimum. ET-D2 measures
   the devices first, and absence stays absence.
3. **`lib.rs` and `map_overlay.gd` are shared, very large files.** Most batches
   touch one of them, so batches must be serial.
4. **Phone reachability.** Every new control must be reached through the real
   phone path (Ruling BR).
5. **Licence hygiene.** PhotoCraft is read as documentation only. Any
   adaptation needs attribution. `moxcms` and `png` are permissive.

## 10. What this scope does not touch

- generation, erosion, hydrology and civ;
- `LayerStack`'s compositing categories and blend modes;
- the grade's existing axes;
- `ramp_strength`'s default of 0 (Ruling BZ item 5);
- the heightmap undo stack;
- sculpt's thirteen feature formulas and `Falloff`;
- `civ_commit_way`'s routing;
- the renderer choice (OQ-1 asks rather than assumes);
- HDR encoders.

## 11. Owner questions, with recommended defaults

Each was searched for in `LARGE_ITEM_RULINGS.md` (terms `freehand`, `CMYK`,
`FOGRA`, `pastel`, `per stroke`, `HDR`, `gamut`) on 2026-10-11. None is already
ruled. The premises were read at the symbols cited in §3.

1. **HDR display.** Godot 4.7 offers HDR only on Forward+/Mobile. This project
   runs Compatibility because Forward+/Mobile lost the device on your RX 7800
   XT, and Android HDR is not in 4.7. Should "wide-gamut/HDR display" ship as
   wide-gamut only (ET-E4), with HDR display deferred until a renderer change
   works on your hardware? Or should the engine-side HDR step (16-bit PNG plus
   cICP export, no display) be built instead?
   **Default:** ship wide-gamut (ET-E4) now; defer HDR display; do not build the
   HDR export until asked.
2. **Which CMYK profile, and which ΔE threshold, for the print warning?** No
   profile is built into `moxcms`. The options:
   - (a) you load a press ICC file (accurate; nothing shown until you do);
   - (b) a synthesised generic coated profile shipped with the app (PhotoCraft
     ships a CC0 one: 300 % total ink, not press-characterised);
   - (c) a standard characterisation such as FOGRA39, whose licensing was not
     verified here.

   **Default:** (a) plus (b) as a labelled fallback ("generic, not a press
   profile"). CIEDE2000 with the threshold measured from the profile's in-gamut
   round-trip noise, proposed back to you.
3. **Should every PNG export carry an `sRGB` tag by default?** This changes
   every export file's bytes but not its pixels, and makes colour-managed
   viewers show it as intended.
   **Default:** yes, sRGB tag on by default; Display P3 export as an explicit
   option.
4. **Paint undo granularity.** Spacing turns one drag into many dabs. Should one
   stroke be one undo step?
   **Default:** yes, one step per stroke, matching Ruling BY's one entry per
   gesture.
5. **Dark/light/pastel variants: generated by rule, or hand-tuned per preset?**
   **Default:** generated by one rule per variant, with hand overrides only
   where a contrast or faction guard fails. That is 51 renders verified, not 51
   bundles authored.
6. **Road brush.** Drag-to-draw roads still route every leg by least-cost, as
   the reference does. The DCC spec's "freehand" routing mode was declined for
   having no reference algorithm, and `DECISIONS.md` §7p now permits new
   behaviour. Do you want freehand (straight, unrouted) roads as well?
   **Default:** no; keep least-cost routing and add only drag-to-draw, spacing
   and symmetry.
