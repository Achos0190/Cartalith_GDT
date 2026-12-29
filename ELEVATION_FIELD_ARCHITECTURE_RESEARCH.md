# Elevation field architecture — research and proposed design

Owner-requested 2026-09-20, in conversation, not from a design canvas. The
owner's own framing, verbatim where it matters: *"I want the one where we can
have high detail on zoom, where rivers and mountains are more detailed when
you zoom in. Without upsampling data."* And, on scope: *"If this breaks
compatibility with the html, that's not an issue at this moment."*

This is **research and a proposed design, not a scope document**. It was
written with no milestone scheduled; EF-0, EF-1, EF-3, EF-6 and Ruling N's
two halves have since been built from it, and EF-9 was authorised by Ruling
AZ — its build plan is §8. Status is `cartalith-native/docs/STATUS.md`'s, not
this file's. It follows `archive/REFERENCE_MAP_RECONSTRUCTION_RESEARCH.md`'s
own shape: findings checked at the symbol, a numbered design, then owner
questions.

**Explicit deviation, recorded per `DECISIONS.md`'s own rule** ("do not
deviate from `DECISIONS.md` silently — raise it, then record the new
reasoning"): everything below is **new capability, not a port**. The
reference does not do multi-resolution hydrology refinement at zoom — its own
`amplifyRegion`/`refineTile` are elevation-only, exactly like this port's
current `amplify_region` (below). `cartalith-porting-discipline`'s rule for
this case applies directly: *"flag it, explain why, get it confirmed rather
than assumed correct"* — which is what the owner questions in §7 are for.

## 1. What's actually causing the blockiness today

Checked at the symbol, not assumed. Two independent causes, both already
diagnosed in the live code's own comments — this was not a mystery to solve,
only to read:

- **`viewport_host.gd`'s `_raster()` sets `TEXTURE_FILTER_NEAREST` on
  `map_view`.** The comment above it quotes the owner directly: *"the moment
  a cell occupies more than one screen pixel the base raster shows visibly
  blocky single-cell squares"* — the exact complaint `archive/LOD_TILING_INTEGRATION_SCOPE.md`
  was written to fix.
- **Below the LOD-tile threshold, that's the whole picture.** Above it,
  `lod_tile.gdshader` composites `lod_bridge::synthesize_tile_rgba`'s output —
  which, per `OUTSTANDING_WORK.md`'s own DIAGNOSED row, is a **shade ratio
  over one grid-resolution colour texture**, not real per-pixel colour.
  `renderBiomeTileRGBA` (the reference's own per-tile colour renderer) is
  unported. `LOD_DETAIL_SCOPE.md`'s D0–D3 already cover this half.

**Neither of these needs anything below.** They are presentation defects over
data that already exists, and fixing them (already scheduled) removes visible
artifacts. What this document is about is a different, larger ambition the
owner named explicitly: not just removing artifacts, but making genuinely
**more real information** appear as you zoom — new tributaries, new ridge
structure — rather than a smoother rendering of the same coarse samples.

## 2. What exists today, checked at the symbol

- **The canonical field is `Vec<f32>`**, full 32-bit float, both at runtime
  (`WorldState::field`) and on disk (`rasters/heightmap.f32`, raw,
  uncompressed). Already past any bit-depth ceiling worth chasing —
  `RC_ENGINE_CHANGES.md` §6h.1 measured the reference's own 24-bit atlas
  packing recovers everything an f32 source carries; 32-bit recovered "not
  one more" level. This document does not touch that finding.
- **`cartalith_terrain::amplify_region`** (`archive/UNIFIED_TOOL_PLAN.md` milestone
  E) already synthesizes real new elevation detail — *"an upsample of a
  height field plus world-space fBm detail tapered by local relief and faded
  out underwater"* (the module's own header). It is deterministic (pure
  function of the coarse field, a region, and `fbm`/`ridged`'s existing
  seeding), golden-tested, and **elevation-only** — zero references to flow,
  river or discharge fields anywhere in it (checked by grep, not assumed).
- *(Corrected 2026-09-27, at the symbol: `QuadTree` and `TiledField` no
  longer exist. Both were retired from `cartalith-spatial` in `5c99cc9`
  (2026-09-22, "Retire QuadTree and TiledField; DirtyTracker kept (has real
  callers)"); `cartalith_render::lod_bridge`'s module doc keeps the reasoning.
  `DirtyTracker` remains, called from `cartalith-engine/src/sculpt_commit.rs`.
  The bullet below is kept as written.)*
- **`cartalith_spatial::{QuadTree<T>, TiledField<T>, DirtyTracker}`** are
  real, generic, tested primitives — and **unwired**. `archive/LOD_TILING_INTEGRATION_SCOPE.md`
  says so itself: *"no quadtree-driven viewport exists at all... zero [live
  wiring]."* `DirtyTracker` already tracks per-tile `dirty`/`reason`/`version`
  and is the mechanism `PassBuffer` uses for sculpt-draft edits — the same
  shape as "don't clobber an edited region when a neighbour regenerates."
- **Rivers are already vector data**, not raster. `cartalith_hydrology::compute_flow`
  (D8 flow accumulation), `build_channels` (thresholds flow into channel
  cells) and `trace_river_polylines` (walks receiver chains into real
  `Vec<Vec<(f64,f64)>>` polylines) run **once, at world resolution**, as part
  of `generate_terrain`. Nothing re-derives them at zoom. `amplify_region`
  does not touch any of them.
- **The reference's own equivalent has the same gap.** `amplifyRegion`/
  `refineTile` are elevation-only there too (confirmed by reading the ported
  header, which states this explicitly). So "rivers gain real detail on
  zoom" is not a parity gap this port is behind on — it is new ground for
  both.

## 3. Why "just re-run the hydrology locally" doesn't work naively

This matters enough to state plainly, because the honest version of this
design is harder than "amplify the elevation and re-run the same functions
on the amplified tile."

**Flow *direction* is local.** Each cell's D8 downhill neighbour depends only
on its own 3×3 neighbourhood of elevation — checked in `build_channels`,
which is already written as an embarrassingly-parallel per-cell pass for
exactly this reason (the function's own comment: *"no cross-cell write, no
dependency on any other output cell"*). Once you have a refined elevation
field for a tile (`amplify_region` already gives you this), computing local
flow direction at that resolution is cheap and correct with no global
context.

**Flow *accumulation* is global.** `compute_flow` is a strict
descending-height scatter — a cell's accumulated flow is literally "how much
area drains through here," which can span the whole continent for a major
river's headwaters. **You cannot correctly compute accumulated flow for a
tile using only that tile's data.** A naive "amplify the tile, re-run
`compute_flow` on just that rectangle" would invent a small local watershed
and get the wrong answer for anything but the tile's own rainfall — a real
river passing through would read as a trickle.

**The fix is a boundary condition, and the data for it already exists.**
`WorldState` already retains `flow_discharge: Vec<f32>` — the *coarse*
simulation's own per-cell accumulated flow, computed once, globally, and
correct. A tile's local refinement doesn't need to re-derive that number; it
needs to **inherit it at the tile's boundary**: read the coarse
`flow_discharge` value(s) along the tile's edge, and seed the tile-local
accumulation pass with that inflow instead of `compute_flow`'s default
`acc.fill(1.0)`. This is the standard technique real hydrology software uses
for nested high-resolution DEM analysis inside a coarser regional model —
not invented for this document, applied to it.

## 4. Acceptance bar — stated as a hard, measurable target

**Owner, 2026-09-20: "whatever happens we get a worldmap that is always
correctly detailed and have no pixilated/square artifacts, no matter the
zoom."** Turned into numbers, the way `LOD_DETAIL_SCOPE.md`'s own bar is.
The three bars are labelled **A1–A3** (labels added 2026-09-27 so §8 can cite
them; the text is unchanged):

- **A1 — Elevation/terrain surface: unconditional, at any zoom depth.**
  Achievable by construction, not by luck — `fbm`/`ridged` have no inherent
  resolution floor (a noise function can always be evaluated finer, unlike a
  stored image running out of pixels), linear sampling holds at every level
  (see §1's `NEAREST`-filter gap, already scheduled to close), and
  `LOD_DETAIL_SCOPE.md` D3's parent-fallback-plus-morph is what stops a
  loading tile from popping or seaming. Test: one continuous zoom, three
  seeds, sampled at a dense sequence of depths, zero flat/blocky runs at any
  depth.
- **A2 — Rivers: real detail, not manufactured detail, and that has a floor —
  stated honestly rather than promised away.** A river's structure comes
  from actual computed hydrology (EF-1). Past the physical scale where no
  more real drainage exists, there is no more river to reveal — and there
  should not be an invented one. This does **not** violate the bar above:
  the *ground* at that scale is still fully detailed (EF-0/EF-2 keep
  synthesizing regardless of what hydrology has left to say), it simply has
  no additional river drawn on it, which is correct, not a defect.
- **A3 — The one real, named limit is a device budget, not a mathematical one.**
  Synthesis takes real time; `LOD_DETAIL_SCOPE.md` D6 (off-main-thread,
  budgeted per device) and the existing `QualityTier` system are what keep a
  slow device showing a frame-rate cost instead of a visible artifact. This
  bounds *how fast* "always detailed" is delivered on a given device, not
  *whether* it eventually is.

## 5. Proposed design — two tracks, deliberately not one

### EF-0. `sample_elevation(x, y, lod)` as a first-class generation primitive

Not a display trick bolted onto `WorldState.field`. A queryable function:
coarse macro raster (tectonics, basins, mountains — what generation already
produces) plus deterministic procedural refinement at any requested `(x, y,
lod)`, seeded by world seed + tile coordinate + level so a re-query is
byte-identical. This is `amplify_region` generalized from "one Region-select
export operation" into "the thing every deep-zoom tile asks for," addressed
through the already-built, currently-unwired `QuadTree`/pyramid machinery
(`cartalith_spatial::pyramid`'s `ChunkId{z,col,row}` addressing already
exists and matches the reference's own `(z,col,row)` scheme). *(2026-09-27:
`QuadTree` was retired in `5c99cc9`; the pyramid addressing is what remains,
and it is what EF-0 was built on — see §2's correction.)*

**Built, tested, verified — `cartalith-engine/src/elevation.rs`.** The seam
property (adjacent tiles agree bit-for-bit at a shared coarse-column edge)
and the no-upsampling property (real added frequency content, not a
smoothed enlargement of the coarse field) both independently reproduced by
an adversarial verifier, not just claimed. One correction to how the point
and tile entry points are used: `world_elevation_tile`'s returned tile is
**not** `tile_size × tile_size` — its footprint aspect-fits
(`bake::tile_dims`) — so a caller must read the tile's own reported `w`/`h`,
never assume the requested size. `world_sample_elevation` (the point query)
is unaffected and is what EF-1 actually composes through — see EF-1's own
composition note.

### EF-1. Hydrology refinement — the actual "not upsampled" answer for rivers

Per §3's mechanism: at each requested tile/LOD, (a) take the tile's refined
elevation from EF-0, (b) read the coarse `flow_discharge` along the tile's
boundary cells as an inflow boundary condition, (c) run a **tile-bounded**
version of `compute_flow`'s D8 accumulation, seeded with that inflow instead
of uniform rainfall, (d) run `build_channels` and `trace_river_polylines` on
the result. Output: genuinely new tributary polylines for that tile,
deterministic.

**Built, tested, verified — `cartalith-hydrology/src/tile.rs`.** The one
claim in the paragraph above that shipped **corrected**: the boundary
inflow *total* agrees with the parent exactly, bit-for-bit (an independent
adversarial verifier's own oracle confirmed it) — but the resulting channel
*geometry* (which cells draw as a river, where the peak lands) agrees only
approximately, breaching the module's own ±25% agreement band on roughly a
third to half of tiles. "By construction" overstated it; `tile.rs`'s module
doc carries the corrected claim and the measurement. Two further disclosed
limits, same source: a coarse flow path that exits and re-enters a tile is
double-counted, up to 2× on this engine's own real terrain in a meaningful
minority of tiles; and feeding this a live `WorldState` needs a
self-consistent `field`/`flow_discharge` pair, which `carve_rivers = true`
(the default) currently does not produce — this module takes both as
explicit parameters and is not yet wired to any live caller, so the hazard
is for the integration pass, not a defect here.

**What this buys, concretely:** a coarse world might show one river as a
single line at world zoom. Zooming into its middle reach reveals the actual
tributaries feeding it — resolved fresh at the tile's resolution, not a
thicker or wigglier rendering of the same line the coarse pass already
computed.

**What this does not attempt:** re-deriving accumulated flow anywhere at
full-world fine resolution (prohibitively expensive and not what "zoom
reveals more" needs — only the tiles actually in view need it, computed on
demand and cached, exactly like the reference's own baked-chunk atlas).

**Composing with EF-0, checked, not assumed:** the two verify through the
point query `world_sample_elevation`, not the tile-shaped
`world_elevation_tile` — the latter's footprint (`pyramid_tile_bounds`) is
generally fractional and its actual pixel count comes from an aspect-fit
(`bake::tile_dims`), which `TilePlacement`'s integer `x0/y0/cols/rows/refine`
cannot express in general. A future integration pass should know this before
reaching for the tile-shaped entry point first.

### EF-2. Mountain/ridge detail — EF-0 covers it, with one honest caveat

`amplify_region`'s fBm/ridged synthesis already gives statistically
mountain-like fine texture. It does **not** guarantee erosion-consistent
structure (ridges aligning with drainage divides, valleys aligning with
rivers) — that is a property of running erosion, not adding noise. Whether
that matters is an owner question (§6) — a fully honest design does not
promise physically-consistent fine ridges from EF-0 alone, only
statistically plausible ones. **EF-3, below,** is what closes that gap if
it's wanted.

### EF-3. Erosion-consistent mountain detail (the answer to owner question 1, if wanted)

The same boundary-condition technique EF-1 uses for rivers, applied to
erosion instead of noise: a tile-bounded re-run of the engine's own erosion
passes (`cartalith-erosion`'s hydraulic/thermal/glacial kernels — already
built, already golden-tested, currently run once at world resolution like
everything else), seeded with the coarse eroded field as a boundary
condition the same way EF-1 seeds flow. This is materially larger than
EF-0/EF-2 (erosion is iterative, not a single pass, and its cost at tile
resolution needs measuring before committing to it) — proposed as a track,
not designed in detail here, pending owner question 1.

**Built, tested — `cartalith-erosion/src/tile.rs` (`stream_power_kernel_bounded`
in `lib.rs`, `tile_erode` on top), `cartalith-engine/tests/engine_it/ef3_tile_erosion.rs`.**
The mechanism (a pinned base-level ring, bit-identical in/out; an
`area_seed` inflow in EF-1's own `1/refine²` units so a tile's drainage area
lands on the world path's own scale; a `k·refine` correction) is
independently verified sound — 13/13 mutation survivors killed — and
`stream_power_kernel` delegates to the bounded version with `(None, None)`,
so the whole-world golden fixtures are unaffected.

**The erosion-consistency claim is conditional, not universal — measured
against a drainage network traced once from the pre-erosion field and held
fixed (the first acceptance test measured against the tile's own eroded
output, which is circular: any groove certifies itself).** At `deposit =
0.0` (incision only), EF-3 raises transverse-incision/log-drainage-area
correlation by +0.058 to +0.087 across three tile shapes and two radii, six
of six cases positive — the claimed direction holds. At `deposit = 0.3`,
**this engine's own shipped default**, the same measure *falls* by −0.050
to −0.148, six of six negative. This is not an EF-3 defect: the same
kernel run over the *whole world*, no tile, no pin, no seed, does the same
thing on the same fixed network (+0.036 at `deposit 0.0`, −0.055 at
`deposit 0.3`, reproduced to three decimals by a `refine = 1` tile) — with
`uplift = 0`, deposition refills a valley floor to its own
start-of-iteration height every iteration, smoothing the trunk back out
while hillslopes keep their incision. **EF-3 is faithfully reproducing what
this engine's own erosion kernel already does at its shipped parameters,
not introducing a new one.** A caller wanting erosion-consistent detail at
the engine's own default deposition rate does not get it from this alone —
that is a property of the kernel's deposition term, open as its own
question if it matters, not something this tile-boundary technique can fix
by construction.

### EF-4. Author edits survive refinement

`DirtyTracker` already exists for exactly this shape of problem
(`PassBuffer`'s sculpt-draft mechanism). A tile whose refined output has been
hand-edited (sculpt, or a future direct edit at a deep LOD) is marked dirty
with a reason and a version; a later regeneration of that tile (a parameter
change, a re-seed) must not silently overwrite it. This generalizes existing,
tested machinery rather than inventing a new one.

### EF-5. Storage — cache, don't precompute

Neither EF-0 nor EF-1's output needs to be stored for the whole world at
every level — that reproduces the "one enormous raster" problem this design
exists to avoid. A tile is synthesized on demand (deterministic, so
re-deriving it is always an option) and cached (per the reference's own
`baked`/`cached`/`edited`/`unexplored` chunk-state vocabulary, confirmed
verbatim at `Cartalith Gen1 v2.11.html:10974` — real code, not a design
guess) for as long as it's useful. `cartalith-io`'s already-proposed
`LodTiles` persisted-pyramid save-archive entry (`SAVEFILE_COMPAT.md`,
`archive/LOD_TILING_INTEGRATION_SCOPE.md`) is the natural home for baked/edited tiles
that should survive a save/load, distinct from tiles that are cheap to
re-derive and don't need to.

### EF-6. Vector constraints, generalized beyond rivers

Rivers already exist as vectors (`trace_river_polylines`). Nothing else
does — checked directly, not assumed: `boundary_mask`/`boundary_type` (plate
boundaries) are raster masks, `Vec<u8>`, one flag per cell, and there is no
contour or coastline vectorization anywhere in this codebase (grepped for
`marching_squares`/`contour`/`trace_coastline`, zero hits). Three more
feature classes are natural extensions of the same idea, and two of them
share one new primitive:

- **Coastline.** The sea-level contour of the field — a boundary-trace of
  where `field == sea_level`, the same "find the edge of a region and walk
  it" operation `trace_river_polylines` already does for channel cells.
- **Fault lines.** The same boundary-trace applied to the existing
  `boundary_mask`/`boundary_type` raster instead of a sea-level threshold —
  no new source data, only a new consumer of data already computed every
  generation.
- **Ridges.** A different technique, not the same primitive — a ridge is a
  local drainage divide, not a threshold boundary. `cartalith_terrain::analysis::tpi`
  (topographic position index) already exists and already distinguishes
  ridge-like from valley-like cells (it is the same field `LANDMARK_GENERATION_SCOPE.md`
  cites as "a TPI-equivalent buried inside the 2D renderer's AO"); tracing its
  local-maxima ridgeline into a polyline is closer to `trace_river_polylines`'s
  receiver-chain walk run on TPI instead of flow.

**One new shared primitive — a boundary/contour tracer — covers coastlines
and faults.** Ridges need a second, TPI-based tracer, structurally similar to
the existing river tracer. Neither exists today; both are new work, smaller
than EF-1 because neither needs EF-1's boundary-condition problem (a
coastline or fault, unlike accumulated flow, is a local property of the
field at that resolution — no global watershed to get wrong).

### EF-7. Settlement river/coastal binding — real geometry, not a proxy, feeding the existing suitability ranking (Ruling N)

**Reframed 2026-09-20 from "importance-driven refinement" by the owner, after
a targeted investigation.** The owner's original complaint — "a settlement
should be properly rendered on a coast and along/around a river" — is a real,
named, checkable defect, not a hypothetical. Full findings in the
investigation transcript; the essentials:

**The defect, in both the legacy HTML and this port, byte-for-byte the same
design.** A settlement's "has river" / "has coast" status is decided at
*siting time* by per-cell statistical proxies with no reference to any real,
connected waterway or coastline: `build_settlement_suitability`'s river term
(`cartalith-civ/src/lib.rs`, ~line 3340) samples `flow[i]`/Strahler order at
the settlement's own cell; `civ_is_coastal` (~line 4305) is "any ocean cell
within radius R." Neither asks "does a real, single, traced river or
coastline actually reach here." Downstream, at *rendering* time,
`cartalith-urban`'s `build_site` does pick one real traced river polyline —
but its binding test is `riverPath` truthiness, which passes for an empty or
one-point path. This is a **known, deliberately-reproduced** bug
(`URBAN_MORPHOLOGY_SCOPE.md` milestone 5, finding 3, golden-pinned as `pathOfOne`/
`pathEmpty`) — carried over for parity, never recognized as something to fix.

**Owner ruling, 2026-09-20 (Ruling N — recorded in `LARGE_ITEM_RULINGS.md`):
the large option.** Siting itself changes, not just the downstream render
binding. A settlement only scores as river/coastal when a real, connected
waterway or coastline genuinely reaches it — **and this must stay a term
inside the existing suitability ranking, not a separate gate that bypasses
it**: *"this should also always be in proximity of the best settlement
locations as per the layer for it."* The layer that already balances food,
defensibility, resources and the rest keeps deciding where settlements go
overall; only the river/coastal sub-term's definition changes, from a raw
proxy value to real-geometry proximity.

**Concretely, what changes:**
- The suitability river term becomes a function of distance to the nearest
  point on a real traced river polyline (`cartalith_hydrology::trace_river_polylines`'s
  output — already computed globally, every generation, no new field needed
  for the coarse/siting-time version), not a raw `flow[i]`/order sample.
  A cell with high local flow accumulation but no real connected river
  nearby no longer scores as river-adjacent.
- The coastal term becomes the equivalent proximity check against a real
  traced coastline — **blocked on EF-6**, since no coastline vector exists
  yet. The river half of this fix has no such dependency and can proceed
  first.
- `build_site`'s `riverPath`-truthiness bug is fixed in the same pass, same
  family of defect (bind to something real, not an object's mere existence):
  require a minimum real length/point count before a site draws as
  river-bound. The golden fixtures `pathOfOne`/`pathEmpty` are the ones this
  necessarily re-baselines — expected, and the point of the fix.

**This is a deliberate divergence from the reference, disclosed per
`DECISIONS.md`'s own rule, not assumed correct.** It re-baselines
`build_settlement_suitability`'s and `civ_is_coastal`'s golden tests, and
ripples into anything downstream of settlement placement — economy, urban
layout, faction territory. That blast radius is the reason this got a design
pass and a recorded ruling before any build, not a straight "the owner said
so" build order.

**What this does not change:** the ranking process itself (score every cell,
pick top candidates respecting spacing/food-shed/other existing
constraints) — that machinery is untouched. Only the river/coastal terms
that feed into it stop being proxies.

### EF-8. The tile's data structure, grounded in what's already real

Not a new type family invented from nothing — an extension of `ChunkId{z,
col, row}` (`cartalith_spatial::pyramid`, already real, already matches the
reference's own `(z,col,row)` addressing) and `DirtyTracker`'s per-tile
`TileStatus{dirty, reason, version}` (already real, already used for sculpt
drafts):

```
TileRecord {
    id: ChunkId,                    // already exists
    bounds: FloatRegion,            // already exists (cartalith_spatial)
    elevation: Vec<f32>,            // EF-0's output for this tile
    rivers: Vec<Vec<(f64, f64)>>,   // EF-1's output — same shape trace_river_polylines already returns
    vectors: Vec<VectorFeature>,    // EF-6, new: coastline/fault/ridge segments touching this tile
    status: TileStatus,             // already exists (DirtyTracker) — dirty/reason/version
    state: ChunkState,              // new, but the vocabulary is the reference's own:
                                     //   unexplored | cached | baked | edited
}
```

`representation`/`min_elevation`/`max_elevation`/`error_metric` (candidate
fields a design like this often carries) are deliberately left out of the
proposal above — `min`/`max` and an error metric are exactly EF-9's inputs,
so they belong in that milestone once EF-9 exists, not hardcoded into every
tile whether or not importance-driven refinement is built.

### EF-9. Importance-driven refinement — the data already exists, the decision logic doesn't

**Separated 2026-09-20 from what is now EF-7** (settlement/river binding is a
generation-correctness fix; this is a display-refinement heuristic — related,
not the same). A tile doesn't need to refine purely because the camera is
close to it. A flat plain at high zoom gains little from refinement; a river
corridor or a settlement does, even at a middling zoom. What's notable,
checked at the symbols: **every input this needs is already computed**,
every generation, by existing code — this is a new *decision* over old
*data*, not new simulation:

- geometric: `cartalith_terrain::analysis::{slope, curvature, tpi}`
- hydrological: `strahler_from_receivers`'s channel order, already computed
- geological: `boundary_type`/`volcanic_field`, already computed
- human: settlement and road positions, already known to `cartalith-civ`

The new work is a subdivision rule (a screen-space-error-style test,
weighted by which of the above a tile's footprint contains) deciding *when*
to call EF-0/EF-1/EF-6, not a new field to compute. Proposed, not designed in
detail — this is the least de-risked piece here and the one most likely to
need iteration once EF-0/EF-1 exist to measure against. ~~**Not yet asked about
the owner**~~ — *answered by Ruling AZ (`LARGE_ITEM_RULINGS.md`, 2026-09-28):
"Research tracks to start: … importance-driven refinement (EF-9)". The build
plan is §8.* Two claims above were re-opened at the symbol for §8 and are
narrower than written: `slope`/`curvature`/`tpi` are functions computed on
demand, not fields retained every generation; and settlement/road positions
are held in `cartalith-godot`'s private `CivData`, not by `cartalith-civ` or
`WorldState`. §8.1 has both.

## 6. What this document deliberately does not propose

- **Replacing the raster as the simulation substrate** (vertices/TIN/point
  cloud generation). Every simulation algorithm in this engine — erosion,
  `compute_flow`'s D8 accumulation, climate diffusion, the tectonic height
  formula — is a regular-grid algorithm, and that is not an implementation
  accident; it is how this class of problem is normally solved, because a
  grid gives every cell a known area and a known neighbourhood. Moving
  *generation* itself onto an irregular mesh would mean re-deriving all of
  that from scratch, for the same visual payoff EF-0/EF-1 already deliver at
  far lower cost and risk. Vectors still matter — see EF-1 and EF-6 — but as
  constraints/outputs *layered on* a raster substrate, not as the substrate
  itself.
- **Full-world fine-resolution re-simulation of anything.** Only tiles
  actually queried (in view) are ever refined.
- **Erosion re-simulation as the default** — **RESOLVED, owner 2026-09-20:
  erosion-consistent from the start.** EF-3 is in scope, not deferred; see §5.
- **Importance-driven refinement** (EF-9, renumbered — was EF-7 until the
  settlement/river-binding finding took that slot) — flagged as the least
  de-risked piece here; proposed as a target, not designed, because there's
  nothing yet to measure it against.

## 7. Owner questions

**Resolved, 2026-09-20:**

- **EF-3 (erosion-consistent mountains):** the owner chose erosion-consistent
  from the start, not statistical-only. In scope.
- **EF-1 (river refinement depth):** confirmed as designed — reveal the
  tributaries the coarse simulation's own watershed implies, not artificially
  finer than the coarse channel threshold would ever call a river.
- **EF-6 (coastline/fault/ridge vectors) timing:** confirmed as designed —
  after EF-0/EF-1 land and verify, not alongside.
- **EF-7 (was "importance-driven refinement," now settlement/river/coastal
  binding):** reframed entirely by the owner's answer — see EF-7 and Ruling N
  in `LARGE_ITEM_RULINGS.md`. The large option: fix siting itself, not just
  the downstream render binding, with the explicit constraint that the fix
  stays a term inside the existing suitability ranking rather than a separate
  gate.

**Still open:**

1. **Where should this live in the document set** — extend `LOD_DETAIL_SCOPE.md`'s
   existing D-ladder (colour/appearance), or stay a separate document since
   this changes what "the elevation field" fundamentally *is*, not just how
   it's drawn? (This document assumes separate; §6.6-style renaming — heightmap
   to "elevation field" — would need to propagate wherever the old name is
   load-bearing prose, not just here.)
2. **Priority against the GUI-first standing rule** — this is engine work,
   not GUI. The owner has since run GUI and engine batches in parallel
   (2026-09-20), which answers this in practice; stated here for the record
   rather than left implicit.
3. *(Resolved by Ruling AZ, 2026-09-28: schedule it. §8 is the plan, and its
   first milestone measures whether zoom depth alone would have been enough.)*
   **EF-9 (importance-driven refinement — a river corridor or a settlement
   refines sooner than open plain):** design it in detail once EF-0/EF-1
   exist, or is "refine by zoom depth alone" enough? Not yet asked — this is
   the one question from the original six that the owner's EF-7 answer did
   not actually address, because it answered a different, related question
   instead (see above).

~~**Not scheduled**, except where a Ruling says otherwise. No build rows exist
for EF-0 through EF-9 beyond what Ruling N (§5, EF-7) explicitly authorises.~~
*(Stale as of 2026-09-27: EF-0, EF-1, EF-3 and EF-6 were built from this
document, and Ruling AZ authorised EF-9. What is built is `STATUS.md`'s
answer; what is left is `OUTSTANDING_WORK.md`'s.)*

## 8. EF-9 build plan

> **Lean since 2026-11-29 (Ruling IG).** The full original is frozen as `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md`. The design reasoning of EF-0 to EF-8, the bars (4, 8.2), the continuous effective level (8.5) and the owner questions are kept; the 8.1 re-opening, the built EF-9.0 to EF-9.4 milestone bodies and the 8.4 findings were cut. **Open:** EF-9.5 only (keep importance current after an edit; no function yet, see its note below). The dead-code check of `ef9_bridge.rs` was done 2026-11-29: the discrete model's `lod_ef9_select` and `lod_request_tile_conformed` were removed (`STATUS.md`).

Written 2026-09-27 after Ruling AZ (`LARGE_ITEM_RULINGS.md`, dated 2026-09-28:
*"Research tracks to start: … importance-driven refinement (EF-9)"*). EF-9.0 …
EF-9.5 below. The plan stays in this document, not a new scope file. EF-0,
EF-1, EF-3 and EF-6 were all built from sections of this document. The
backlog row routes here. The plan's acceptance bars are this document's own
§4.

### 8.1 What exists, re-opened at the symbol (2026-09-27)

What existed on 2026-09-27 (`ChunkId`, `DirtyTracker`, the importance inputs already computed, `LodBudget`, `lod_worker.rs`) is superseded by the code; `cartalith-engine/src/importance.rs`, `ef9_bridge.rs` and `LodBudget::ef9_refine` are the symbols. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

### 8.2 Bars

Every milestone below is graded against §4's **A1–A3** and one bar borrowed
from `LOD_DETAIL_SCOPE.md`. Together they give four invariants that hold for
every milestone:

- **I1 (from A1).** Importance changes **which level** a tile is drawn at and
  **when** it is synthesized. It never changes the content of a tile at a
  given `(z, col, row)`. Every tile drawn still passes EF-0's harness bars:
  ratio against the upsample > 5×, `max |refined − upsampled|` > 0.003, and
  peak-to-peak > 0.001. These are `a_continuous_zoom_keeps_adding_structure_at_every_depth`'s
  own asserts.
- **I2 (from A2).** Importance never moves `tile_channel_thresh`, or any
  river threshold. It decides when, never what counts as a river.
- **I3 (from A3).** No tile is drawn deeper than `lod_max_level()` or the
  LOD-D6 tier's `max_level`. Synthesis per update stays within the tier's
  `tiles_per_update`.
- **I4 (mixed levels).** `LOD_DETAIL_SCOPE.md` D3's own bar: *"Seam ratio ≤ 1.5
  with adjacent-level tiles on screen together"*, measured by
  `cartalith_godot::lod_sweep::seam_ratio`. EF-9 makes mixed levels the
  normal case rather than a transition, so this bar stops being occasional.

### 8.3 Milestones

#### EF-9.0 · What "refines sooner" buys — measurement only, no output change

A re-runnable `#[ignore]`d test, `crates/cartalith-civ/tests/civ_it/ef9_refinement_gain.rs`, measuring what refining sooner buys; no output change. Built; result in 8.4. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

#### EF-9.1 · Importance weights, fitted by measurement

Importance weights fitted by measurement. Built; weights in `cartalith-engine/src/importance.rs`. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

#### EF-9.2 · The subdivision rule, engine-side — no display change

The subdivision rule, engine-side, no display change. Built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

#### EF-9.3 · Mixed-level edges, engine-side

Mixed-level edges, engine-side. Built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

#### EF-9.4 · Wire it into the viewport, behind a setting

Wired into the viewport behind a setting, then redesigned as the continuous effective level of 8.5. Built. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

#### EF-9.5 · Keep importance current after an edit

**Status 2026-11-29: not built, not dropped by any ruling, and its premise has moved.** The per-tile score and policy cache this milestone was written to refresh belonged to the discrete display model and was removed with it (`ef9_bridge.rs`). The continuous model's boost field is rebuilt whole on its own thread when its key moves (Ruling CL item 4: 191 ms at 4096x2621, measured off the main thread, no hitch), so an edit costs one background rebuild. Build this only if an edit-to-redraw delay is measured; the file list below predates the removal.

**What it is.**

- A sculpt commit re-derives features for the tiles its `DirtyTracker`
  marks.
- A civ regeneration refreshes the settlement and road terms.

**Done means:**

- sculpting a ridge onto a plain raises that tile's importance;
- undo restores every feature bit for bit;
- a world regenerated with no civ layer reports the human terms missing from
  `terms_used`, not zero.

**Bar:** I1. Importance may change a tile's level, but the tile at a given
level stays EF-0's.

**Files:**

- `crates/cartalith-engine/src/importance.rs`;
- `crates/cartalith-godot/src/lib.rs`;
- `crates/cartalith-engine/src/sculpt_commit.rs` (read only, unless a hook is
  missing).

### 8.4 Findings

**EF-9.0: GO at Q3's gate, marginal at depth** (`cargo test --release -p cartalith-civ --test civ_it ef9_refinement_gain:: -- --ignored --nocapture`, six worlds). The later findings (the weights fitted in EF-9.1, the rule in EF-9.2, the mixed-level edges in EF-9.3, the viewport wiring in EF-9.4 and the budgets per tier) led to Ruling CL: **EF-9 ships on by default on every tier but Performance** (`LodBudget::ef9_refine`, `lod_worker.rs::budget_for_tier`). Every table and command is in the archived original. Cut 2026-11-29 (Ruling IG); the full text is in `archive/ELEVATION_FIELD_ARCHITECTURE_RESEARCH_2026-11-29.md` under the same heading.

### 8.5 The continuous effective level -- EF-9.4's display model, redesigned (2026-10-18)

**Why.** §8.4's last entry measured the cause of D3: the first display model
promoted whole `z0` tiles to their `z0 + 1` children, re-selected at every
level, so a region promoted at `z` showed `z + 1` by the end of the level and
fell back to `z` one frame after the switch (children from alpha 0.998 to
0.00002, seed 24601, 512x384, zoom-while-pan, frames 19 -> 20). A promotion
decided per level makes the drawn level jump wherever the decision changes, and
at a level boundary it is re-taken everywhere at once. No edge or colour rule
reaches that.

**Principle.** Strugar's CDLOD (*Continuous Distance-Dependent Level of Detail
for Rendering Heightmaps*, JGGT 14(4), 2009; cited in `docs/research/lod extra
info.md` §3.3 and `archive/TERRAIN_ARCHITECTURE_RESEARCH.md`) picks every vertex's level
from a continuous function of position (distance) and morphs over the end of
each level's range, so neighbouring nodes of different levels agree where they
meet. EF-9.4 now does the same with **importance in place of distance**, in
level units, per pixel.

**The effective level.** With `lam_zoom = log2(max(1, gw · px_per_cell /
TILE_PX))` (the unrounded number `level_for_zoom` rounds and LOD-D3's morph fades
over; `lod_bridge::continuous_level`):

```text
L(x, zoom) = lam_zoom + gain(zoom) · BOOST_LEVELS · b(x)        BOOST_LEVELS = 1
w_k(x)     = smoothstep01(L - k + 0.5)                          (LOD-D3's morph at b = 0)
```

- `b(x)` in `[0, 1]` is **zoom-independent**: EF-9.1's fitted score
  (`FITTED_WEIGHTS`, unchanged) evaluated once per world on the tiles of a fixed
  level whose footprint is about 8 coarse cells (`boost_level`: z6 at 512 wide,
  z8 at 2048), mapped by a smoothstep ramp from the 62.5th to the 87.5th
  percentile of the world's scores (centred on EF-9.2's 25 % cut; the low end
  raised to `SCORE_FLOOR` 0), stored as an `n x n` texture with texel `(i, j)` at
  pyramid index-space `((i + 0.5)/n, (j + 0.5)/n)`, and interpolated bilinearly
  between texel centres. Index space is used because a tile `(z, c, r)` is
  exactly `[c, c+1]/2^z x [r, r+1]/2^z` at every level, so one texture serves
  every level. An absent score gives `b = 0` (today's picture), never a guess.
- `gain(zoom) = smoothstep01(log2(zoom / zoom_entry))`, with `zoom_entry`
  `_update_lod()`'s own entry gates (`max(LOD_AUTO_ZOOM, 1 / native_scale)`):
  0 at LOD entry, 1 one octave later, so the layer comes up exactly as without
  EF-9.
- **Drawn layers**, back to front: `z0 - 1` (or the base map in the entry band),
  `z0`, `z0 + 1`, where `z0 = round_half_up(lam_zoom)` is today's level, and the
  `z0` and `z0 - 1` sets are today's sets unchanged. Each tile's alpha is its
  own level's `w_k` at the pixel. The `z0 + 1` tiles drawn are those whose
  boost can lift their weight above 0 within `PREFETCH_LEVELS` = 0.25 of the
  current zoom (`plus_one_threshold`, `BoostField::tiles_over`, a conservative
  bound: a bilinear value never exceeds the largest of its four texels).

**The continuity condition.** A pixel's colour is continuous in zoom and in
position iff (1) `L` is continuous in `(x, zoom)` -- true, since `lam_zoom`,
`gain` and `b` each are and none depends on `z0`; (2) the composite is a
function of `L` alone wherever two choices of `z0` are both valid; and (3)
every tile with a non-zero weight in view is live (otherwise it is a hole in
LOD-D3's existing sense, which `PREFETCH_LEVELS` exists to avoid).

**Proof of (2).** Stack `z0` composites to `C = a1·T(z0+1) + (1-a1)·(a0·T(z0) +
(1-a0)·T(z0-1))` with `a_k = w_k(L)`. Since `lam_zoom` is in `[z0 - 0.5, z0 + 0.5)`
and `0 <= gain·b <= 1`, `L` is in `[z0 - 0.5, z0 + 1.5)`. If `L <= z0 + 0.5` then
`a1 = 0` and `C = mix(T(z0-1), T(z0), a0)`; if `L >= z0 + 0.5` then `a0 = 1` and
`C = mix(T(z0), T(z0+1), a1)`. Both are `P(L) = mix(T(k-1), T(k),
smoothstep01(L - k + 0.5))` with `k = round(L)`, a function of `L` only, and
`P` is continuous at `L = k + 0.5` because the weight there is exactly 1 and
`P` hands over to `mix(T(k), T(k+1), 0) = T(k)` -- LOD-D3's own invariant. At
the switch `lam_zoom = z0 + 0.5` every pixel has `L >= z0 + 0.5`; the old stack
shows `mix(T(z0), T(z0+1), a1)` and the new stack `z0 + 1` the same expression
(its bottom `T(z0)` is covered where `w_{z0+1} = 1`, its `z0 + 2` layer has
weight `w_{z0+2}(L) = 0` because `L < z0 + 1.5`). Zooming out is the mirror
case. So the switch changes no pixel, and every weight moves by at most
`max smoothstep' = 1.5` per level of `L`. `BOOST_LEVELS <= 1` is part of the
condition: a larger boost would need a fourth layer. Spatially, a `z0 + 1` tile
next to one that is not wanted has weight 0 along their shared edge (the
neighbour's boost is below the threshold everywhere, so on the edge too), so no
tile edge carries a step; the conformed tiles and the colour-blend half of
§8.4 are not needed on this path.

**Tested** (`cartalith_engine::continuous_lod`, 12 tests; 10 mutants of its weights, rounding, clamps, prefetch, bound and ramp all killed): no level's
contribution moves by more than `3 x step` over a sweep of `lam_zoom` through
four level boundaries in steps of 1e-4 at seven boosts from 0 to 1; old and new
stacks composite identically at the boundary for 21 boosts; Lipschitz in `b`;
`b = 0` is LOD-D3's morph exactly; partition of unity and the cap; the boost
field's bilinear sampling, its conservative `max_over` and `tiles_over`, and the
score ramp on hand values; the literal constants. `lod_bridge`'s
`the_continuous_level_is_what_the_level_switch_rounds` pins that the shell's
level is `round(lam_zoom)` over a dense sweep.

**What the shader samples.** `lod_tile.gdshader` gains `per_pixel` (default
false: the off path is `morph` exactly as before, by control flow), `lam_zoom`,
`boost_gain`, `tile_level`, the tile's index-space footprint and the boost
texture, read with four `texelFetch`es and interpolated by hand so no GPU
filter enters (`BoostField::sample`'s arithmetic). Both adjacent levels are
available because the shell keeps today's `z0 - 1` / `z0` sets and adds the
`z0 + 1` tiles over them; each tile is drawn once with its own weight, so no
shader needs two tiles' textures.

**Cost and memory.** One `n x n` `FORMAT_RF` texture per world (16 KB at 512
wide, 256 KB at 2048), built once per cache key on the main thread (`4^level`
footprint aggregations; not timed separately). Main thread per camera step,
measured windowed (seed 24601, 512x384, relief pivot, 60 steps per state, two
runs each): `_update_lod()` 0.58-0.85 ms on against 0.24-0.43 ms off;
`_refresh_lod_blend()` 0.12-0.20 ms against 0.03-0.05 ms. The real cost is
tiles: the `z0 + 1` layer adds its tiles on top of today's set (zoom 16: 105 live
tiles on against 41 off; zoom 40: 80 against 26), each one synthesis and one
texture.

**Interaction with §8.4's work.** The discrete model's viewport code (roles,
fallbacks, stand-ins, the hold rule, the build gate, conformed keys) is removed
from `viewport_host.gd`; its engine side (`select_tiles`, `conform_plan`,
`conform_tile_in_place`, `conform_colour_in_place`) and its three `#[func]`s
stay callable and tested but the viewport no longer calls them -- removing them
is an open row. Nothing here changes a tile's content (I1), a river threshold
(I2) or the cap (I3, `plus_one_threshold` is `None` when `z0 + 1 > z_cap`).

**Toggle.** Unchanged: `LodBudget::ef9_refine`, `false` on every tier;
`set_ef9_refine` overrides per session. Off, `_ef9_on` is false and every branch
is today's; the materials' `per_pixel` is reset on live and parked tiles the
first blend after EF-9 stops.

**One fix found by reading frames.** The first measurement of this model failed
D3 on 10 of 12 runs, worst 5.71 (seed 71077345, 512x384, sweep, level 8 -> 9:
T_i 5.84 and 5.87 on the two frames either side of the switch against about 1.0
around them). Frame 221 showed the right half of the view washed to the base
map for one frame. Instrumented: on the switch frame no tile was blending over
its parent, because a level-9 tile requested earlier as a `z0 + 1` tile landed
after the switch outside the view, its level-8 parent was not in the new parent
set, and `_refresh_lod_blend()`'s all-or-none rule sent the whole level to the
base-map blend. With EF-9 on, the drain now installs only what the last plan
wanted (`viewport_host.gd::_ef9_wanted`); with EF-9 off nothing is requested a
level ahead, so today's drain is unchanged. After it, that boundary reads 1.35.

**Measured** (2026-10-18). Windowed, scratch `git archive` roots of `de1a07ff`,
debug DLLs built from `de1a07ff` and from `de1a07ff` + this change in separate
worktrees with separate target dirs; `_lodsweep_probe.gd --no-sheet --ef9
on|off`, one world per run, clean user directory per run, each run alone.
Off: one run per world. On: one run per world after the drain fix. Near-bar
configurations re-run twice more in each state (values listed).

| Bar | EF-9 off | EF-9 on (continuous) |
|---|---|---|
| Toggle off byte-identical (`--frames`, 24 settled captures vs `de1a07ff`) | 24/24 (`--ef9 off`), 24/24 (tier default) | -- |
| I4 seam median <= 1.5 over mixed-level frames | (all frames) 17/18, 24601/512 pan 1.565 | **18/18**, max 1.415 (24601/512 zoompan; 1.327 in an earlier run) |
| D3 level-boundary ratio <= 1.5 | 8/12 | **8/12** (was 4/12 for the discrete model) |
| D3 runs near or over the bar, three runs each | 24601/2048 zp 1.58 1.58 1.58; 483920/2048 sweep 1.83 1.83 1.83; 483920/512 zp 1.99 1.54 1.54 (1.54 in a fourth); 71077345/2048 sweep 1.50 1.50 1.50 | 1.58 1.58 1.58; 1.83 1.83 1.83; 1.64 1.68 1.64 (1.88 in a fourth); 1.51 1.51 1.51 |
| I3 frames past the cap | 0 | 0 (deepest 10 at cap 10) |
| Pops, all 18 runs | 13 | **0** |
| Holey frames after the first built frame, all runs | 258 | 217 |
| Payoff: views with detail ratio over the `z0 + 1` tiles >= 1 | -- | 33/34 (median 1.54, 0.997..2.98; the one below is 483920/512 river view, zoom 40, 0.9973) |
| Frame time, median of run medians (min..max) | 1.74 ms (1.31..2.14) | 2.60 ms (1.49..3.57) |
| Camera-step cost, same | 33.0 ms (32.7..33.3) | 35.4 ms (32.5..41.3) |

**Reading.** I4 now passes everywhere, including the one configuration EF-9 off
fails. D3 is 8/12 in both states and is **not met**; the four failing runs are
the same configurations in both states, two of them at identical values
(1.58, 1.83: those are today's display path, which the toggle-off identity
requires this change not to touch). On 483920/512 zoom-while-pan both states
alternate large and small T_i frame to frame through the whole run (dumped,
off: 2.60 at the boundary beside 2.76 two frames later, not at a boundary; on:
4.46 beside 4.21), so the boundary frame is not special there; EF-9 raises all
T_i there by about 1.5x (more detail under the same pan) and the ratio moves
with it. 71077345/2048 sweep is 1.51 on against 1.50 off in all three runs. So
the remaining D3 failures are not a level dropping at a switch.

**Frames read** (24601/512 zoom-while-pan, the former failing configuration,
frames 18-21 across the level-6 -> 7 switch at frame 20; and 71077345/512 sweep
219-222 before and after the drain fix; and 483920/512 zoom-while-pan 19-22):
the same ground keeps the same detail across the switch, moving only with the
pan; no region falls back a level, no straight edge at a tile boundary.
Before the drain fix the 71077345 frame 221 showed the one-frame wash
described above; after it, it does not.

**Why it stays off.** D3 is 8/12 with EF-9 on, which is not every bar; it is
the same 8/12 as EF-9 off, and the four failures belong to today's display
path. Whether that is enough to ship EF-9 on is the owner's (Q5), not this
change's. Also open: the camera-step and frame-time cost above (the `z0 + 1`
layer is real extra tiles), and the boost field's first build on the main
thread (not timed separately).

**Update 2026-10-18 -- shipped ON (Ruling CL).** The owner ruled that EF-9 ships on
by default. `LodBudget::ef9_refine` is `true` on Balanced, Quality and Ultra and
`false` on Performance (the Android tier): Q5's recorded default keeps that tier
off until a phone shows no frame over one vsync per level change, and no phone
timing exists, so this is a labelled judgement, not a measurement. *(Corrected
2026-11-01, Ruling EA item 16: no device starts on Performance, so it is not
the Android tier; see Q5 in §8.6.)* The two items
this section left open are closed as follows.

- **The boost field's first build** was timed (`_ef9firstbuild_probe.gd`, debug
  DLL built with optimisation, this machine, three seeds per grid): 3.4 ms at
  512x384, 44.5 ms at 2048x1311, **191 ms at 4096x2621** on the main thread, and
  again after every sculpt or sea-level change. It now runs on its own thread
  over an owned copy of its inputs and the shell polls (`ef9_bridge.rs::BoostSlot`,
  `viewport_host.gd::_ef9_wait`); until it lands the view draws today's picture.
  Main-thread cost of the first call: 0.1-0.3 ms / 0.8-0.9 ms / 2.5-2.8 ms; ready
  after about 16 / 50-67 / 217-237 ms; a poll costs under 0.1 ms.
- **Cost, default arm against `--ef9 off`, same session** (18 runs each; median of
  run medians, min..max): frame 2.64 ms (1.49..3.46) against 1.49 ms
  (1.27..1.76); camera step 35.0 ms (32.6..43.0) against 33.0 ms (32.8..33.1).
  About +1.2 ms per frame and +2.0 ms per step, in line with §8.5's +0.9 / +2.4.
- **A cost the table did not show:** the `z0 + 1` layer outgrows the parked-tile
  cache (`cache_tiles` 32-35, bound by LOD-D6's memory bar): in `_d6async_probe`
  section 6 about 54 promoted tiles were live against 35 parked, and panning away
  and back re-synthesised 1-4 of them. With EF-9 off the strict "no synthesis on
  return" bar holds. Whether to raise `cache_tiles` when EF-9 is on is a memory
  decision, not taken here.

### 8.6 Owner questions — each with the default the plan assumes

1. **Q1. Promote only, or promote and demote?** Demoting open plain below
   today's level frees budget for important tiles. It also draws less than
   today on some tiles.
   - **Default:** promote only, at most `+1` level. A1 then cannot regress
     anywhere.
   - Revisit only if EF-9.0 shows that budget, not level, is what binds.
2. **Q2. Settlement and road terms.** These express what matters to the
   owner, not measured geometric gain.
   - **Default:** they raise synthesis *order*, so those tiles build first at
     the level they already get. They do not promote a level on their own.
   - They promote only if EF-9.0 shows that settlement or road tiles have
     above-median G_scr anyway.
3. **Q3. EF-9.0's go/no-go threshold.**
   - **Default:** proceed if the oracle order captures **≥ 1.5×** today's
     centre-distance order's G_scr at the 25 % budget, median across the six
     worlds.
   - Below that, EF-9 closes as "zoom depth alone is enough", with the
     measurement as evidence.
4. **Q4. Rivers and vectors per tile.** EF-1's `tile_rivers` and EF-6's
   tracers have no per-tile display path, so EF-9 as planned drives only the
   elevation/colour tile.
   - **Default:** file "EF-1 on the LOD tiles" as its own row. EF-9 still
     uses channel order as a *predictor*.
   - The integration needs a self-consistent `field`/`flow_discharge` pair,
     and §5 EF-1 notes that `carve_rivers = true` breaks it. That is a reason
     to keep it out of EF-9.
5. **Q5. Shipping default.**
   - **Default:** off until EF-9.4 passes every bar.
   - Then on for the desktop tiers, and off for the Android Performance tier
     unless EF-9.4's phone timing shows no frame over one vsync per level
     change. That is LOD-D3's own phone budget.
   - **Answered 2026-10-18 (Ruling CL):** ship on. Built as the tier default:
     on for Balanced, Quality and Ultra, off for Performance (no phone timing).
   - **Answered 2026-11-01 (Ruling EA item 16, "Keep it off on
     Performance"):** Performance stays the cheap tier for good. The premise
     is corrected: Performance is not the Android tier. Every device starts
     on Quality (`quality: QualityTier::Quality`) and
     `recommended_quality_tier` is applied nowhere, so the 6T already runs
     EF-9, and the 6T timing in the owner's device pass is on Quality.
6. **Q6. Where the plan lives.**
   - **Default:** here, for the reasons in §8's opening paragraph.
   - A separate scope file only if EF-9.4's display work grows past this
     section.
